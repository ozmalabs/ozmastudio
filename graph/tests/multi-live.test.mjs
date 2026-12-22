import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { mkdtemp, writeFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createMultiFeed } from '../multi-live.mjs';

const snap = (source, revision, generation = 1) => ({ source, revision, aperture: { id: source, generation, scope: 'owner', omittedNodes: 0, omittedEdges: 0, stale: false }, graph: { nodes: [{ id: 'n', label: `${source}-${revision}`, kind: 'task' }], edges: [] } });

async function event(stream) {
  while (true) {
    const match = stream.buffer.match(/(?:id: ([^\n]*)\n)?event: (snapshot|clear)\ndata: ([^\n]*)\n\n/);
    if (match) { stream.buffer = stream.buffer.slice(match.index + match[0].length); return { id: match[1], event: match[2], data: JSON.parse(match[3]) }; }
    const result = await Promise.race([stream.reader.read(), new Promise((_, reject) => setTimeout(() => reject(new Error('SSE timed out')), 3000))]);
    if (result.done) throw Error('closed');
    stream.buffer += Buffer.from(result.value).toString();
  }
}

test('multi feed composes complete vectors and clears on loss without partial snapshots', async t => {
  const dir = await mkdtemp(join(tmpdir(), 'studio-multi-live-'));
  const paths = [join(dir, 'a.json'), join(dir, 'b.json')];
  await writeFile(paths[0], JSON.stringify(snap('a', 1)));
  await writeFile(paths[1], JSON.stringify(snap('b', 4)));
  const feed = createMultiFeed(paths, { intervalMs: 25 });
  const server = createServer((req, res) => feed.subscribe(req, res));
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(async () => { feed.close(); await new Promise(resolve => server.close(resolve)); await rm(dir, { recursive: true, force: true }); });
  const response = await fetch(`http://127.0.0.1:${server.address().port}/`);
  const stream = { reader: response.body.getReader(), buffer: '' };
  const first = await event(stream);
  assert.equal(first.event, 'snapshot');
  assert.equal(first.data.source, 'universe');
  assert.equal(first.data.revision, 1);
  assert.equal(first.data.graph.nodes.length, 2);
  await writeFile(paths[0], JSON.stringify(snap('a', 2)));
  let changed; do { changed = await event(stream); } while (changed.event !== 'snapshot');
  assert.equal(changed.data.revision, 2);
  await rm(paths[1]);
  assert.equal((await event(stream)).event, 'clear');
  await writeFile(paths[1], JSON.stringify(snap('b', 5)));
  let recovered; do { recovered = await event(stream); } while (recovered.event !== 'snapshot');
  assert.equal(recovered.data.revision, 3);
  await stream.reader.cancel();
});
