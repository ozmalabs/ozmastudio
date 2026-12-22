import test from 'node:test';
import assert from 'node:assert/strict';
import { GraphStream } from '../dist/stream.js';

const snap = (revision = 1) => ({ source: 'src', revision, aperture: { id: 'a', generation: 2, scope: 's', omittedNodes: 0, omittedEdges: 0, stale: false }, graph: { nodes: [{ id: 'x', label: 'X', kind: 'n' }, { id: 'y', label: 'Y', kind: 'n' }], edges: [{ source: 'x', target: 'y', kind: 'k' }, { source: 'x', target: 'y', kind: 'k' }] } });
const delta = (overrides = {}) => ({ source: 'src', apertureId: 'a', scope: 's', generation: 2, baseRevision: 1, revision: 2, upsertNodes: [], removeNodeIds: [], addEdges: [], removeEdges: [], ...overrides });

test('accept and patch are detached; edge removals preserve multiplicity', () => {
  const stream = new GraphStream(); const input = snap();
  const accepted = stream.accept(input); input.graph.nodes[0].label = 'changed'; accepted.graph.nodes[0].label = 'also changed';
  assert.equal(stream.current().graph.nodes[0].label, 'X');
  const result = stream.patch(delta({ removeEdges: [{ source: 'x', target: 'y', kind: 'k' }] }));
  assert.equal(result.graph.edges.length, 1);
  result.graph.edges.pop(); assert.equal(stream.current().graph.edges.length, 1);
});

test('upserts/removes nodes and drops incident edges', () => {
  const stream = new GraphStream(); stream.accept(snap());
  const result = stream.patch(delta({ removeNodeIds: ['y'], upsertNodes: [{ id: 'z', label: 'Z', kind: 'n' }], addEdges: [{ source: 'x', target: 'z', kind: 'k' }] }));
  assert.deepEqual(result.graph.nodes.map(n => n.id), ['x', 'z']);
  assert.deepEqual(result.graph.edges, [{ source: 'x', target: 'z', kind: 'k' }]);
});

test('revocation, stale bases, identity mismatch and gaps clear unsafe state', () => {
  for (const bad of [delta({ source: 'other' }), delta({ apertureId: 'other' }), delta({ baseRevision: 0 }), delta({ revision: 1 })]) {
    const stream = new GraphStream(); stream.accept(snap()); assert.throws(() => stream.patch(bad)); assert.equal(stream.current(), undefined);
  }
  const stream = new GraphStream(); stream.accept(snap());
  assert.throws(()=>stream.accept({ ...snap(), aperture: { ...snap().aperture, stale: true } }));
  assert.throws(() => stream.patch(delta())); assert.equal(stream.current(), undefined);
});

test('conflicting node operations discard the base',()=>{
  const stream=new GraphStream(), node=snap().graph.nodes[0];
  for(const bad of [{upsertNodes:[node,node]}, {upsertNodes:[node],removeNodeIds:['x']}, {removeNodeIds:['missing']}]) {
    stream.accept(snap());
    assert.throws(()=>stream.patch(delta(bad)));
    assert.equal(stream.current(),undefined);
  }
});

test('refuses absent edge removal and invalid endpoint without retaining prior state', () => {
  const stream = new GraphStream(); stream.accept(snap());
  assert.throws(() => stream.patch(delta({ removeEdges: [{ source: 'x', target: 'y', kind: 'missing' }] })));
  assert.equal(stream.current(), undefined);
  stream.accept(snap());
  assert.throws(() => stream.patch(delta({ addEdges: [{ source: 'x', target: 'missing', kind: 'k' }] })));
  assert.equal(stream.current(), undefined);
});
