import test from 'node:test';
import assert from 'node:assert/strict';
import { composeSources } from '../dist/universe.js';

const snap = (source, overrides = {}) => ({
  source, revision: 1,
  aperture: { id: 'ap', generation: 1, scope: 'scope', omittedNodes: 2, omittedEdges: null, stale: false, ...overrides.aperture },
  graph: overrides.graph ?? { nodes: [{ id: 'same', label: source, kind: 'task' }], edges: [] },
});

test('namespaces identities by source tuple and groups nodes by source', () => {
  const result = composeSources([snap('one'), snap('two')]);
  assert.equal(result.graph.nodes.length, 2);
  assert.notEqual(result.graph.nodes[0].id, result.graph.nodes[1].id);
  assert.deepEqual(result.graph.nodes.map(n => n.group), ['one', 'two']);
  assert.equal(result.aperture.omittedNodes, 4);
  assert.equal(result.aperture.omittedEdges, null);
});

test('keeps edges within each source and does not treat membership as events', () => {
  const graph = { nodes: [{ id: 'a', label: 'A', kind: 'task' }, { id: 'b', label: 'B', kind: 'task' }], edges: [{ source: 'a', target: 'b', kind: 'link' }] };
  const result = composeSources([snap('one', { graph }), snap('two')]);
  assert.equal(result.graph.edges.length, 1);
  assert.ok(result.graph.edges.every(e => result.graph.nodes.some(n => n.id === e.source) && result.graph.nodes.some(n => n.id === e.target)));
});

test('rejects invalid cardinality, stale inputs, duplicate tuple identities and excessive size', () => {
  assert.throws(() => composeSources([snap('one')]));
  assert.throws(() => composeSources([snap('one'), snap('one')]));
  assert.throws(() => composeSources([snap('one'), snap('two', { aperture: { stale: true } })]));
  const many = Array.from({ length: 10_001 }, (_, i) => ({ id: String(i), label: '', kind: '' }));
  assert.throws(() => composeSources([snap('one', { graph: { nodes: many, edges: [] } }), snap('two')]));
});
