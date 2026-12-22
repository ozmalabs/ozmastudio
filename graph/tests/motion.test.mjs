import test from 'node:test';
import assert from 'node:assert/strict';
import { newLinks, pointOnCurve } from '../dist/motion.js';

const snapshot = (revision, edges = [], overrides = {}) => ({
  source: 's', revision,
  aperture: { id: 'a', generation: 1, scope: 'all', omittedNodes: 0, omittedEdges: 0, stale: false, ...overrides },
  graph: { nodes: [{ id: 'x', label: 'x', kind: 'x' }, { id: 'y', label: 'y', kind: 'y' }], edges },
});
const edge = (kind = 'k') => ({ source: 'x', target: 'y', kind });

test('newLinks returns distinct newly seen edge keys only for a fresh forward stream', () => {
  const before = snapshot(1, [edge()]);
  const after = snapshot(2, [edge(), edge('new'), edge('new')]);
  assert.deepEqual(newLinks(before, after), new Set([JSON.stringify(['x', 'y', 'new'])]));
  assert.deepEqual(newLinks(undefined, after), new Set());
  assert.deepEqual(newLinks(snapshot(2), after), new Set());
  assert.deepEqual(newLinks(before, snapshot(2, [edge('new')], { stale: true })), new Set());
  assert.deepEqual(newLinks(before, snapshot(2, [edge('new')], { scope: 'other' })), new Set());
  assert.deepEqual(newLinks(before, snapshot(2, [edge('new')], { generation: 2 })), new Set());
  assert.deepEqual(newLinks(before, snapshot(1, [edge('new')])), new Set());
});

test('pointOnCurve includes interpolation endpoints and midpoint', () => {
  const line = [{x: 0, y: 0}, {x: 3, y: 0}, {x: 7, y: 0}];
  assert.deepEqual(pointOnCurve(line, 0), {x: 0, y: 0});
  assert.deepEqual(pointOnCurve(line, 1), {x: 7, y: 0});
  assert.deepEqual(pointOnCurve(line, .5), {x: 3.25, y: 0});
});
