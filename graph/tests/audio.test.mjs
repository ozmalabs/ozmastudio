import test from 'node:test';
import assert from 'node:assert/strict';
import { cues } from '../dist/audio.js';

const snapshot = (nodes = [], edges = [], patch = {}) => ({
  source: 'source', revision: 1,
  aperture: { id: 'ap', generation: 1, scope: 'scope', omittedNodes: 0, omittedEdges: 0, stale: false },
  graph: { nodes, edges }, ...patch,
});
const node = id => ({ id, label: id, kind: 'task' });

test('initial, stale, reordered, unchanged and regressing streams are silent', () => {
  const before = snapshot([node('a'), node('b')]);
  const after = { ...before, graph: { nodes: [node('b'), node('a')], edges: [] }, revision: 2 };
  assert.deepEqual(cues(undefined, before), []);
  assert.deepEqual(cues(before, after), []);
  assert.deepEqual(cues(before, { ...after, aperture: { ...after.aperture, stale: true } }), []);
  assert.deepEqual(cues(before, { ...after, revision: 1, graph: { nodes: [node('a', { seq: 2 })], edges: [] } }), []);
});

test('observed transitions map to deterministic bounded cues', () => {
  const before = snapshot([]);
  const after = { ...snapshot(Array.from({ length: 7 }, (_, i) => node(`n${i}`))), revision: 2 };
  const result = cues(before, after);
  assert.equal(result.length, 4);
  assert.deepEqual(result, cues(before, after));
  for (const cue of result) {
    assert.ok(cue.frequency > 0);
    assert.ok(cue.pan >= -1 && cue.pan <= 1);
    assert.ok(cue.duration > 0 && cue.duration <= 0.25);
    assert.equal(cue.kind, 'appeared');
  }
});
