import test from 'node:test';
import assert from 'node:assert/strict';
import { aggregate } from '../dist/aggregate.js';

test('aggregates with exact edge conservation, hostile IDs, and explicit clusters', () => {
  const ids = ['__proto__', 'constructor', 'toString', 'hasOwnProperty', 'a'];
  const graph = {
    nodes: ids.map((id, i) => ({ id, label: id, kind: i < 3 ? 'x' : 'y', group: i < 3 ? 'g' : 'h', state: i % 2 ? 'ready' : 'busy' })),
    edges: [
      { source: ids[0], target: ids[1], kind: 'link' },
      { source: ids[1], target: ids[0], kind: 'link' },
      { source: ids[0], target: ids[2], kind: 'link' },
      { source: ids[0], target: ids[3], kind: 'link' },
      { source: ids[0], target: ids[3], kind: 'link' },
      { source: ids[3], target: ids[0], kind: 'other' },
    ],
  };
  const result = aggregate(graph, 'group-kind');
  const reversed = aggregate({...graph,nodes:[...graph.nodes].reverse()},'group-kind');
  assert.equal(result.graph.nodes[0].id,reversed.graph.nodes[1].id);
  assert.equal(result.graph.nodes[0].label,'g / x');
  assert.equal(result.graph.nodes.every(n => n.kind === 'cluster' && typeof n.label === 'string'), true);
  assert.equal(new Set(result.graph.nodes.map(n => n.id)).size, result.graph.nodes.length);
  assert.deepEqual([...result.members.values()].flat().sort(), [...ids].sort());
  assert.equal([...result.internal.values()].reduce((a, b) => a + b, 0) + [...result.weights.values()].reduce((a, b) => a + b, 0), graph.edges.length);
  assert.deepEqual([...result.weights.values()].sort((a, b) => a - b), [1, 2]);
});

test('scales beyond ten thousand nodes and records state counts', () => {
  const count = 12000;
  const graph = { nodes: Array.from({ length: count }, (_, i) => ({ id: `n${i}`, label: `N${i}`, kind: 'item', group: 'one', state: i % 2 ? 'up' : 'down' })), edges: Array.from({ length: count - 1 }, (_, i) => ({ source: `n${i}`, target: `n${i + 1}`, kind: 'next' })) };
  const result = aggregate(graph, 'group');
  assert.equal(result.graph.nodes.length, 1);
  assert.equal(result.members.values().next().value.length, count);
  assert.equal(result.internal.values().next().value, count - 1);
  assert.deepEqual({ ...result.states.values().next().value }, { down: count / 2, up: count / 2 });
  assert.equal(result.graph.nodes[0].state, 'mixed');
});
