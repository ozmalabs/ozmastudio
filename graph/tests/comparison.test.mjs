import test from 'node:test';
import assert from 'node:assert/strict';
import { compareViews } from '../dist/comparison.js';

const snapshot = {
  source: 'workflow', revision: 1,
  aperture: { id: 'aperture', generation: 1, scope: 'all', omittedNodes: 0, omittedEdges: 0, stale: false },
  graph: {
    nodes: [
      { id: 'a', label: 'A', kind: 'stage', group: 'North' },
      { id: 'b', label: 'B', kind: 'store', group: 'South' },
      { id: 'c', label: 'C', kind: 'stage', group: 'North' },
    ],
    edges: [{ source: 'a', target: 'b', kind: 'handoff' }, { source: 'b', target: 'c', kind: 'save' }],
  },
};
const experience = (layout, nodeKinds) => ({ schema: 'ozma.experience/v1', layout, style: 'stars', nodeKinds });

test('composes detached projections and shares only visible stable identities', () => {
  const result = compareViews(snapshot, experience('orbit', ['stage']), experience('layers'), { width: 640, height: 480 });
  assert.deepEqual([...result.shared], ['a', 'c']);
  assert.deepEqual(result.primary.marks.map(mark => mark.node.id), ['a', 'c']);
  assert.equal(result.primary.links.length, 0);
  assert.equal(result.secondary.links.length, 2);
  assert.notEqual(result.primary.marks[0], result.secondary.marks[0]);
  assert.notEqual(result.primary.marks[0].node, snapshot.graph.nodes[0]);
  assert.notEqual(result.primary.marks[0].node, result.secondary.marks[0].node);
});

test('camera affects only the primary spatial projection', () => {
  const options = { width: 600, height: 400 };
  const a = compareViews(snapshot, experience('spatial'), experience('spatial'), options);
  const b = compareViews(snapshot, experience('spatial'), experience('spatial'), options, { yaw: 1 });
  assert.notDeepEqual(b.primary.marks.map(({ x, y }) => [x, y]), a.primary.marks.map(({ x, y }) => [x, y]));
  assert.deepEqual(b.secondary, a.secondary);
});

test('admits the snapshot once and does not compose stale/inadmissible input', () => {
  const stale = structuredClone(snapshot);
  stale.aperture.stale = true;
  // Staleness is provenance, not permission to widen the graph; the admitted content remains bounded.
  const result = compareViews(stale, experience('orbit', ['stage']), experience('layers'), { width: 100, height: 100 });
  assert.deepEqual([...result.shared], ['a', 'c']);
  const invalid = structuredClone(snapshot);
  invalid.graph.nodes[0].extra = 'not admitted';
  assert.throws(() => compareViews(invalid, experience('orbit'), experience('layers'), { width: 100, height: 100 }));
});
