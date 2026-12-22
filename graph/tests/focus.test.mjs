import test from 'node:test';
import assert from 'node:assert/strict';
import { focus } from '../dist/focus.js';

const node = id => ({ id, label: id, kind: 'item' });
const edge = (source, target) => ({ source, target, kind: 'link' });

test('uses deterministic bidirectional BFS and retains every internal link', () => {
  const graph = { nodes: ['a', 'b', 'c', 'd', 'e'].map(node), edges: [edge('b', 'a'), edge('b', 'c'), edge('c', 'a'), edge('d', 'c'), edge('e', 'd')] };
  const result = focus(graph, 'a', 1, 10);
  assert.deepEqual(result.graph.nodes.map(n => n.id), ['a', 'b', 'c']);
  assert.deepEqual(result.graph.edges, graph.edges.slice(0, 3));
  assert.deepEqual([result.omittedNodes, result.omittedEdges, result.truncated], [2, 2, true]);
});

test('handles cycles, self-loops, hostile IDs and a hard node limit', () => {
  const ids = ['__proto__', 'constructor', 'toString', 'hasOwnProperty', 'a'];
  const graph = { nodes: ids.map(node), edges: [edge('__proto__', 'constructor'), edge('constructor', 'toString'), edge('toString', '__proto__'), edge('toString', 'toString'), edge('hasOwnProperty', '__proto__'), edge('a', 'hasOwnProperty')] };
  const result = focus(graph, '__proto__', 20, 3);
  assert.deepEqual(result.graph.nodes.map(n => n.id), ids.slice(0, 3));
  assert.deepEqual(result.graph.edges, graph.edges.slice(0, 4));
  assert.equal(result.graph.edges.every(e => result.graph.nodes.some(n => n.id === e.source) && result.graph.nodes.some(n => n.id === e.target)), true);
});

test('handles large graphs without recursion and honors depth', () => {
  const count = 10000;
  const graph = { nodes: Array.from({ length: count }, (_, i) => node(String(i))), edges: Array.from({ length: count - 1 }, (_, i) => edge(String(i), String(i + 1))) };
  const result = focus(graph, '5000', 2, 10);
  assert.deepEqual(result.graph.nodes.map(n => n.id), ['4998', '4999', '5000', '5001', '5002']);
});

test('rejects invalid bounds, malformed graphs and absent centers', () => {
  const graph = { nodes: [node('a')], edges: [] };
  for (const [depth, limit] of [[-1, 2], [1.2, 2], [1, 0], [1, Infinity]]) assert.throws(() => focus(graph, 'a', depth, limit));
  assert.throws(() => focus(graph, 'missing', 1, 2));
  assert.throws(() => focus({ nodes: [node('a')], edges: [edge('a', 'b')] }, 'a', 1, 2));
});
