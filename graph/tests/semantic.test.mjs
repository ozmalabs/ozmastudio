import test from 'node:test';
import assert from 'node:assert/strict';
import { semanticLevel, semanticGraph } from '../dist/semantic.js';

test('semantic levels follow node density at zoom one and scale with zoom', () => {
  assert.equal(semanticLevel(10, 1), 'detail');
  assert.equal(semanticLevel(40, 1), 'detail');
  assert.equal(semanticLevel(41, 1), 'groups');
  assert.equal(semanticLevel(160, 1), 'groups');
  assert.equal(semanticLevel(161, 1), 'overview');
  assert.equal(semanticLevel(1000, 1), 'overview');
  assert.equal(semanticLevel(1000, 10), 'groups');
  assert.equal(semanticLevel(1000, 30), 'detail');
});

test('previous levels have stable hysteresis at both boundaries', () => {
  assert.equal(semanticLevel(43, 1, 'detail'), 'detail');
  assert.equal(semanticLevel(45, 1, 'detail'), 'groups');
  assert.equal(semanticLevel(36, 1, 'groups'), 'groups');
  assert.equal(semanticLevel(35, 1, 'groups'), 'detail');
  assert.equal(semanticLevel(31, 1, 'groups'), 'detail');
  assert.equal(semanticLevel(170, 1, 'groups'), 'groups');
  assert.equal(semanticLevel(180, 1, 'groups'), 'overview');
  assert.equal(semanticLevel(150, 1, 'overview'), 'overview');
  assert.equal(semanticLevel(143, 1, 'overview'), 'groups');
});

test('invalid values are safe and invalid previous levels are ignored', () => {
  for (const count of [NaN, Infinity, -1]) assert.equal(semanticLevel(count, 1), 'detail');
  for (const zoom of [NaN, Infinity, 0, -1]) assert.equal(semanticLevel(10, zoom), 'detail');
  assert.equal(semanticLevel(100, 1, 'bogus'), 'groups');
});

test('semanticGraph maps overview and groups to deterministic aggregates', () => {
  const graph = { nodes: [
    { id: 'a', label: 'A', kind: 'task', group: 'g' },
    { id: 'b', label: 'B', kind: 'task', group: 'g' },
    { id: 'c', label: 'C', kind: 'service', group: 'g' },
    { id: 'd', label: 'D', kind: 'task', group: 'h' },
  ], edges: [{ source: 'a', target: 'b', kind: 'calls' }] };
  assert.equal(semanticGraph(graph, 'detail'), null);
  assert.equal(semanticGraph(graph, 'overview').graph.nodes.length, 2);
  assert.equal(semanticGraph(graph, 'groups').graph.nodes.length, 3);
});
