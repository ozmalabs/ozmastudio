import test from 'node:test';
import assert from 'node:assert/strict';
import { admit } from '../dist/aperture.js';

const snapshot = () => ({
  source: 'source-1', revision: 4,
  aperture: { id: 'view-1', generation: 2, scope: 'team', omittedNodes: 1, omittedEdges: null, stale: false },
  graph: { nodes: [{ id: 'n1', label: 'Node', kind: 'task', detail: 'secret', seq: 0 }], edges: [] },
});

test('admits valid snapshot as a detached, redacted copy', () => {
  const input = snapshot();
  const result = admit(input);
  assert.deepEqual(result.graph.nodes[0], { id: 'n1', label: 'Node', kind: 'task', seq: 0 });
  assert.notEqual(result, input);
  assert.notEqual(result.graph, input.graph);
  assert.notEqual(result.graph.nodes[0], input.graph.nodes[0]);
  result.graph.nodes[0].label = 'changed';
  assert.equal(input.graph.nodes[0].label, 'Node');
});

test('rejects unrecognized fields instead of forwarding them', () => {
  const input = snapshot();
  input.graph.nodes[0].privateData = 'secret';
  assert.throws(() => admit(input));
});

test('rejects invalid provenance and unsafe counters', () => {
  for (const mutate of [
    x => { x.revision = -1; },
    x => { x.aperture.generation = Number.MAX_SAFE_INTEGER + 1; },
    x => { x.aperture.stale = 'false'; },
    x => { x.source = ''; },
  ]) {
    const input = snapshot(); mutate(input);
    assert.throws(() => admit(input));
  }
});

test('rejects malformed graph identity and dangling endpoints', () => {
  const duplicate = snapshot(); duplicate.graph.nodes.push({ ...duplicate.graph.nodes[0] });
  assert.throws(() => admit(duplicate));
  const dangling = snapshot(); dangling.graph.edges.push({ source: 'n1', target: 'missing', kind: 'link' });
  assert.throws(() => admit(dangling));
});
