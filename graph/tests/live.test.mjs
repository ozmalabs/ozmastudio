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
     const match = stream.buffer.match(/(?:id: ([^\n]*)\n)?event: (snapshot|clear|gap)\ndata: ([^\n]*)\n\n/);
    if (match) {
      stream.buffer = stream.buffer.slice(match.index + match[0].length);
       return { id: match[1], event: match[2], data: JSON.parse(match[3]) };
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
  assert.equal(first.id, '1:1');
  assert.equal(first.data.revision, 1);
  assert.equal(first.data.graph.nodes[0].detail, undefined);
  assert.equal(JSON.stringify(first).includes(file), false);
  await writeFile(file, JSON.stringify(snapshot(2)));
  let update;
  do { update = await nextEvent(stream); } while (update.event !== 'snapshot');
  assert.equal(update.data.revision, 2);
  await writeFile(file, '{invalid');
  assert.deepEqual((( {event,data} ) => ({event,data}))(await nextEvent(stream)), { event: 'clear', data: {} });
  await writeFile(file, JSON.stringify(snapshot(3)));
  do { update = await nextEvent(stream); } while (update.event !== 'snapshot');
  assert.equal(update.data.revision, 3);
  await stream.reader.cancel();
});

test('resumes missed snapshots from a valid sidecar; invalid sidecar yields gap and current', async t => {
  const dir = await mkdtemp(join(tmpdir(), 'studio-live-history-'));
  const file = join(dir, 'snapshot.json');
  await writeFile(file, JSON.stringify(snapshot(3)));
  await writeFile(`${file}.history`, [snapshot(1), snapshot(2), snapshot(3)].map(JSON.stringify).join('\n') + '\n');
  const feed = createFeed(file, { intervalMs: 25 });
  const server = createServer((req, res) => feed.subscribe(req, res));
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(async () => { feed.close(); await new Promise(resolve => server.close(resolve)); await rm(dir, { recursive: true, force: true }); });
  const connect = async last => {
    const response = await fetch(`http://127.0.0.1:${server.address().port}/events`, { headers: last ? { 'last-event-id': last } : {} });
    return { reader: response.body.getReader(), buffer: '' };
  };
  const stream = await connect('1:1');
  assert.equal((await nextEvent(stream)).id, '1:2');
  assert.equal((await nextEvent(stream)).id, '1:3');
  await stream.reader.cancel();
  const oldGeneration=await connect('0:1');
  assert.equal((await nextEvent(oldGeneration)).event,'gap');
  assert.equal((await nextEvent(oldGeneration)).id,'1:3');
  await oldGeneration.reader.cancel();
  const conflict=snapshot(3);conflict.graph.nodes[0].label='conflicting data';
  await writeFile(`${file}.history`,[snapshot(1),snapshot(2),conflict].map(JSON.stringify).join('\n'));
  const incorrect=await connect('1:1');
  assert.equal((await nextEvent(incorrect)).event,'gap');
  assert.equal((await nextEvent(incorrect)).data.graph.nodes[0].label,'revision 3');
  await incorrect.reader.cancel();
  await writeFile(`${file}.history`, '{bad json');
  const bad = await connect('1:2');
  assert.deepEqual((( {event,data} ) => ({event,data}))(await nextEvent(bad)), { event: 'gap', data: {} });
  assert.equal((await nextEvent(bad)).data.revision, 3);
  await bad.reader.cancel();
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
    return { reader: stream.reader, event: (({event,data}) => ({event,data}))(await nextEvent(stream)) };
  };
  assert.deepEqual((await connect()).event, { event: 'clear', data: {} });
  feed.close(); feed = createFeed(huge, { intervalMs: 25 });
  assert.deepEqual((await connect()).event, { event: 'clear', data: {} });
});
