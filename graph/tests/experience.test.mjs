import test from 'node:test';
import assert from 'node:assert/strict';
import { compose } from '../dist/experience.js';

const graph = {
  nodes: [
    { id: 'a', label: 'Intake', kind: 'stage', state: 'ready', group: 'North' },
    { id: 'b', label: 'Review', kind: 'stage', state: 'active', group: 'North' },
    { id: 'c', label: 'Archive', kind: 'store', state: 'done', group: 'South' },
  ],
  edges: [{ source: 'a', target: 'b', kind: 'handoff' }, { source: 'b', target: 'c', kind: 'save' }],
};
const base = { schema: 'ozma.experience/v1', layout: 'orbit', style: 'stars' };

test('composes an unrelated workflow graph and filters incident edges', () => {
  const scene = compose(graph, { ...base, nodeKinds: ['stage'], grouping: 'kind' }, { width: 640, height: 480 });
  assert.deepEqual(scene.marks.map(mark => mark.node.id), ['a', 'b']);
  assert.equal(scene.links.length, 1);
  assert.equal(scene.width, 640);
});

test('accepts all documented layouts and styles', () => {
  for (const layout of ['orbit', 'layers', 'matrix']) for (const style of ['stars', 'tiles', 'paths']) {
    assert.equal(compose(graph, { ...base, layout, style, palette: { ready: '#00ff00' } }, { width: 500, height: 300 }).marks.length, 3);
  }
});

test('rejects unsupported declarative values', () => {
  assert.throws(() => compose(graph, { ...base, layout: 'spiral' }, { width: 1, height: 1 }), /layout/);
  assert.throws(() => compose(graph, { ...base, style: 'glow' }, { width: 1, height: 1 }), /style/);
  assert.throws(() => compose(graph, { ...base, grouping: 'owner' }, { width: 1, height: 1 }), /grouping/);
});
