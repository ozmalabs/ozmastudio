import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { mkdtemp, writeFile, symlink, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createFeed } from '../live.mjs';

const snapshot = (revision, extra = {}) => ({
  source: 'explicit-owner-source', revision,
  aperture: { id: 'view', generation: 1, scope: 'owner', omittedNodes: 0, omittedEdges: 0, stale: false },
  graph: { nodes: [{ id: 'n', label: `revision ${revision}`, kind: 'task', detail: 'private' }], edges: [] },
  ...extra,
});

async function nextEvent(stream) {
  while (true) {
    const match = stream.buffer.match(/event: (snapshot|clear)\ndata: ([^\n]*)\n\n/);
    if (match) {
      stream.buffer = stream.buffer.slice(match.index + match[0].length);
      return { event: match[1], data: JSON.parse(match[2]) };
    }
    const result = await Promise.race([
      stream.reader.read(),
      new Promise((_, reject) => setTimeout(() => reject(new Error('SSE event timed out')), 3000)),
    ]);
    if (result.done) throw new Error('SSE stream closed');
    stream.buffer += Buffer.from(result.value).toString();
  }
}

test('HTTP SSE emits admitted updates, clears invalid input, and recovers', async t => {
  const dir = await mkdtemp(join(tmpdir(), 'studio-live-'));
  const file = join(dir, 'snapshot.json');
  await writeFile(file, JSON.stringify(snapshot(1)));
  const feed = createFeed(file, { intervalMs: 25 });
  const server = createServer((req, res) => feed.subscribe(req, res));
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(async () => {
    feed.close();
    await new Promise(resolve => server.close(resolve));
    await rm(dir, { recursive: true, force: true });
  });
  const response = await fetch(`http://127.0.0.1:${server.address().port}/events`);
  assert.equal(response.status, 200);
  const stream = { reader: response.body.getReader(), buffer: '' };
  const first = await nextEvent(stream);
  assert.equal(first.event, 'snapshot');
  assert.equal(first.data.revision, 1);
  assert.equal(first.data.graph.nodes[0].detail, undefined);
  assert.equal(JSON.stringify(first).includes(file), false);
  await writeFile(file, JSON.stringify(snapshot(2)));
  assert.equal((await nextEvent(stream)).data.revision, 2);
  await writeFile(file, '{invalid');
  assert.deepEqual(await nextEvent(stream), { event: 'clear', data: {} });
  await writeFile(file, JSON.stringify(snapshot(3)));
  assert.equal((await nextEvent(stream)).data.revision, 3);
  await stream.reader.cancel();
});

test('refuses symlinks and files larger than 10 MiB without disclosing path', async t => {
  const dir = await mkdtemp(join(tmpdir(), 'studio-live-refuse-'));
  const target = join(dir, 'target.json');
  const link = join(dir, 'link.json');
  const huge = join(dir, 'huge.json');
  await writeFile(target, JSON.stringify(snapshot(1)));
  await symlink(target, link);
  await writeFile(huge, Buffer.alloc(10 * 1024 * 1024 + 1, 32));
  const server = createServer((req, res) => feed.subscribe(req, res));
  let feed = createFeed(link, { intervalMs: 25 });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(async () => { feed.close(); await new Promise(resolve => server.close(resolve)); await rm(dir, { recursive: true, force: true }); });
  const connect = async () => {
    const response = await fetch(`http://127.0.0.1:${server.address().port}/events`);
    const stream = { reader: response.body.getReader(), buffer: '' };
    return { reader: stream.reader, event: await nextEvent(stream) };
  };
  assert.deepEqual((await connect()).event, { event: 'clear', data: {} });
  feed.close(); feed = createFeed(huge, { intervalMs: 25 });
  assert.deepEqual((await connect()).event, { event: 'clear', data: {} });
});
