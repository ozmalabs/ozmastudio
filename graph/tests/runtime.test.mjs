import test from 'node:test';
import assert from 'node:assert/strict';
import { present } from '../dist/runtime.js';

const snapshot = (revision, label = 'A', overrides = {}) => ({
  source: 'source-1', revision,
  aperture: { id: 'view-1', generation: 1, scope: 'team', omittedNodes: 0, omittedEdges: 0, stale: false, ...overrides.aperture },
  graph: { nodes: [{ id: 'a', label, kind: 'task' }, { id: 'hidden', label: 'Hidden', kind: 'other' }], edges: [], ...overrides.graph },
});
const experience = { schema: 'ozma.experience/v1', layout: 'orbit', style: 'stars', nodeKinds: ['task'] };
const options = { width: 400, height: 300 };

test('presents an admitted detached snapshot and reports visible changes only', () => {
  const first = present(snapshot(1), experience, options);
  assert.deepEqual([...first.changed], []);
  const next = snapshot(2, 'B');
  const result = present(next, experience, options, first.snapshot);
  assert.deepEqual([...result.changed], ['a']);
  assert.equal(result.scene.marks.length, 1);
  assert.notEqual(result.snapshot, next);
});

test('does not pulse on initial, stale, scope-switch or generation-switch frames', () => {
  const base = snapshot(1);
  for (const changed of [
    snapshot(1, 'B', { aperture: { generation: 2 } }),
    snapshot(2, 'B', { aperture: { scope: 'other' } }),
    snapshot(2, 'B', { aperture: { generation: 2 } }),
    snapshot(2, 'B', { aperture: { stale: true } }),
  ]) assert.deepEqual([...present(changed, experience, options, base).changed], []);
});

test('rejects regressing revisions, generations and conflicting duplicate revisions', () => {
  const base = snapshot(5);
  assert.throws(() => present(snapshot(4), experience, options, base), /revision regressed/);
  assert.throws(() => present(snapshot(6, 'B', { aperture: { generation: 0 } }), experience, options, base), /generation regressed/);
  assert.throws(() => present(snapshot(5, 'B'), experience, options, base), /Conflicting/);
});
