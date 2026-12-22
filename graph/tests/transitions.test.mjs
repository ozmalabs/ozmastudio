import test from 'node:test';
import assert from 'node:assert/strict';
import { transitions } from '../dist/transitions.js';

const snapshot = (nodes = [], edges = [], patch = {}) => ({
  source: 'source', revision: 1,
  aperture: { id: 'ap', generation: 1, scope: 'scope', omittedNodes: 0, omittedEdges: 0, stale: false },
  graph: { nodes, edges }, ...patch,
});
const node = (id, rest = {}) => ({ id, label: id, kind: 'task', ...rest });
const edge = (source, target, kind = 'uses') => ({ source, target, kind });
const pair = (before, after, patch = {}) => transitions(before, { ...after, revision: 2, ...patch });

test('initial snapshots are quiet; admissions distinguish appearances, states and activity', () => {
  const after = snapshot([node('a', { state: 'ready', seq: 3 }), node('b')]);
  assert.deepEqual(transitions(undefined, after), []);
  const before = snapshot([node('a', { state: 'old', seq: 3 })]);
  assert.deepEqual(pair(before, after), [
    { id: 'a', kind: 'state', from: 'old', to: 'ready' },
    { id: 'b', kind: 'appeared' },
  ]);
  assert.deepEqual(pair(snapshot([node('a', { state: 'ready', seq: 3 })]), snapshot([node('a', { state: 'ready', seq: 4 })])),
    [{ id: 'a', kind: 'activity' }]);
});

test('new links report endpoints once, after node changes, and never expose removed ids', () => {
  const before = snapshot([node('a'), node('b'), node('gone')]);
  const after = snapshot([node('a', { seq: 1 }), node('b'), node('new')], [edge('a', 'b'), edge('a', 'new')]);
  assert.deepEqual(pair(before, after), [
    { id: 'a', kind: 'activity' }, { id: 'new', kind: 'appeared' },
    { id: 'b', kind: 'linked' },
  ]);
});

test('stale, unknown stream, scope changes and regressions are quiet', () => {
  const before = snapshot([node('a')]);
  const after = snapshot([node('a', { seq: 1 })]);
  for (const patch of [
    { aperture: { ...after.aperture, stale: true } },
    { source: 'other' },
    { aperture: { ...after.aperture, scope: 'other' } },
    { aperture: { ...after.aperture, generation: 2 } },
    { revision: 1 },
  ]) assert.deepEqual(transitions(before, { ...after, revision: 2, ...patch }), []);
  const staleBefore = { ...before, aperture: { ...before.aperture, stale: true } };
  assert.deepEqual(pair(staleBefore, after), []);
});
