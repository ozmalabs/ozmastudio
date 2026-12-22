import test from 'node:test';
import assert from 'node:assert/strict';
import { HistoryBuffer } from '../dist/history.js';

const snap = (revision, opts = {}) => ({
  source: opts.source ?? 'source', revision,
  aperture: { id: opts.id ?? 'aperture', generation: opts.generation ?? 1, scope: opts.scope ?? 'scope', omittedNodes: 0, omittedEdges: 0, stale: opts.stale ?? false },
  graph: { nodes: [{ id: 'n', label: opts.label ?? `n${revision}`, kind: 'test' }], edges: [] },
});

test('stores detached snapshots and returns detached frames', () => {
  const history = new HistoryBuffer(3);
  const input = snap(1);
  history.push(input, 4);
  input.graph.nodes[0].label = 'mutated';
  const result = history.frames();
  assert.equal(result[0].snapshot.graph.nodes[0].label, 'n1');
  result[0].snapshot.graph.nodes[0].label = 'also mutated';
  assert.equal(history.frames()[0].snapshot.graph.nodes[0].label, 'n1');
});

test('bounds entries and treats exact duplicates as quiet', () => {
  const history = new HistoryBuffer(2);
  history.push(snap(1), 1);
  history.push(snap(1), 2);
  history.push(snap(2), 3);
  history.push(snap(3), 4);
  assert.deepEqual(history.frames().map(x => x.snapshot.revision), [2, 3]);
});

test('resets on source, scope, aperture and generation switches', () => {
  for (const change of [{ source: 'other' }, { scope: 'other' }, { id: 'other' }, { generation: 2 }]) {
    const history = new HistoryBuffer(5);
    history.push(snap(1), 1);
    history.push(snap(2), 2);
    history.push(snap(1, change), 3);
    assert.deepEqual(history.frames().map(x => x.snapshot.revision), [1]);
  }
});

test('clears on invalid observations and stale aperture observations', () => {
  const history = new HistoryBuffer(4);
  history.push(snap(1, { stale: true }), 0);
  assert.equal(history.frames().length, 0);
  history.push(snap(1), 1);
  assert.throws(() => history.push({ nope: true }, 2));
  assert.equal(history.frames().length, 0);
  history.push(snap(2), 3);
  history.push(snap(3, { stale: true }), 4);
  assert.equal(history.frames().length, 0);
});

test('rejects time/revision regressions and revision conflicts without altering frames', () => {
  const history = new HistoryBuffer(4);
  history.push(snap(2), 10);
  assert.throws(() => history.push(snap(3, {generation: 0}), 12), /generation regressed/);
  assert.throws(() => history.push(snap(3), 9), /time regressed/);
  assert.throws(() => history.push(snap(1), 11), /revision regressed/);
  assert.throws(() => history.push(snap(2, { label: 'conflict' }), 11), /Conflicting/);
  assert.deepEqual(history.frames().map(x => x.snapshot.revision), [2]);
});

test('validates and caps configured capacity', () => {
  assert.throws(() => new HistoryBuffer(0));
  assert.throws(() => new HistoryBuffer(1.5));
  const history = new HistoryBuffer(Number.MAX_SAFE_INTEGER);
  for (let i = 1; i <= 10_001; i++) history.push(snap(i), i);
  assert.equal(history.frames().length, 10_000);
  history.clear();
  assert.deepEqual(history.frames(), []);
});
