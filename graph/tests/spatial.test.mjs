import test from 'node:test';
import assert from 'node:assert/strict';
import { spatial } from '../dist/spatial.js';

test('spatial preserves mark, node and duplicate-edge identities with deterministic projection', () => {
  const a = { id: 'a', label: 'A', kind: 'k', group: 'g' };
  const b = { id: 'b', label: 'B', kind: 'k', group: 'h' };
  const e1 = { source: 'a', target: 'b', kind: 'x' }, e2 = { source: 'a', target: 'b', kind: 'x' };
  const graph = { nodes: [a, b], edges: [e1, e2] };
  const scene = spatial(graph, { width: 800, height: 600 });
  assert.deepEqual(spatial(graph, { width: 800, height: 600 }), scene);
  assert.equal(scene.marks.find(m => m.node === a).node, a);
  assert.equal(scene.links.length, 2);
  assert.equal(scene.links[0].edge, e1);
  assert.equal(scene.links[1].edge, e2);
  assert.equal(scene.links[0].from, scene.marks.find(m => m.node === a));
});

test('spatial constrains camera and rejects malformed graphs and non-finite cameras', () => {
  const graph = { nodes: [{ id: 'a', label: 'A', kind: 'k' }], edges: [] };
  const scene = spatial(graph, { width: 100, height: 80 }, { pitch: 100, distance: 0 });
  assert.ok(scene.marks.every(m => Number.isFinite(m.x) && Number.isFinite(m.y) && Number.isFinite(m.r)));
  assert.throws(() => spatial(graph, { width: 100, height: 80 }, { yaw: Infinity }));
  assert.throws(() => spatial({ nodes: graph.nodes, edges: [{ source: 'a', target: 'missing', kind: 'x' }] }, { width: 100, height: 80 }));
});

test('spatial handles ten thousand nodes', () => {
  const graph = { nodes: Array.from({ length: 10_000 }, (_, i) => ({ id: `n${i}`, label: '', kind: 'k', group: `g${i % 10}` })), edges: [] };
  const scene = spatial(graph, { width: 1000, height: 700 });
  assert.equal(scene.marks.length, 10_000);
});
