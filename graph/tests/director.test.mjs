import test from 'node:test';
import assert from 'node:assert/strict';
import { focusEvent, targetCamera, easeCamera } from '../dist/director.js';

const snap = (revision, nodes, edges = [], patch = {}) => ({ source: 's', revision,
  aperture: { id: 'a', generation: 1, scope: 'all', omittedNodes: 0, omittedEdges: 0, stale: false, ...patch },
  graph: { nodes, edges } });
const node = (id, rest = {}) => ({ id, label: id, kind: 'x', ...rest });
const scene = marks => ({ width: 100, height: 100, marks: marks.map((n, i) => ({ node: n, x: 20 + i * 20, y: 50, r: 2 })), links: [] });

test('focuses only visible transitions, prioritizing state/activity/appearance/link deterministically', () => {
  const before = snap(1, [node('a'), node('b'), node('c'), node('d')]);
  const after = snap(2, [node('a', { state: 'ready' }), node('b', { seq: 1 }), node('c'), node('d')], [{ source: 'd', target: 'c', kind: 'link' }]);
  assert.equal(focusEvent(before, after, scene([node('a'), node('b'), node('c'), node('d')])), 'a');
  assert.equal(focusEvent(before, after, scene([node('d')])), 'd');
});

test('does not invent activity and ignores stale, incompatible, reduced-scope, and initial snapshots', () => {
  const before = snap(1, [node('a', { seq: 4 })]);
  assert.equal(focusEvent(before, snap(2, [node('a', { seq: 4 })]), scene([node('a')])), undefined);
  for (const aperture of [{ stale: true }, { scope: 'narrow' }, { generation: 2 }]) {
    assert.equal(focusEvent(before, snap(2, [node('a', { seq: 5 })], [], aperture), scene([node('a')])), undefined);
  }
  assert.equal(focusEvent(undefined, snap(2, [node('a', { seq: 5 })]), scene([node('a')])), undefined);
});

test('computes paint-aligned targets and validates bounds; easing clamps smoothly', () => {
  const s = scene([node('a'), node('b')]);
  assert.deepEqual(targetCamera(s, 'b', 200, 100, 2), { zoom: 2, x: 20, y: -0 });
  assert.equal(targetCamera(s, 'missing', 200, 100, 2), undefined);
  assert.equal(targetCamera(s, 'a', 0, 100, 1), undefined);
  const a = { zoom: 1, x: 0, y: 10 }, b = { zoom: 3, x: 20, y: -10 };
  assert.deepEqual(easeCamera(a, b, 0), a);
  assert.deepEqual(easeCamera(a, b, 1.5), b);
  assert.deepEqual(easeCamera(a, b, .5), { zoom: 2, x: 10, y: 0 });
});
