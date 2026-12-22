import test from 'node:test';
import assert from 'node:assert/strict';
import { admit } from '../dist/aperture.js';
import { workload } from '../dist/telemetry.js';

const snapshot = metrics => ({ source: 'src', revision: 1, aperture: { id: 'a', generation: 1, scope: 'team', omittedNodes: null, omittedEdges: null, stale: true }, graph: { nodes: [{ id: 'n', label: 'Node', kind: 'task', detail: 'secret', ...(metrics === undefined ? {} : { metrics }) }], edges: [] } });

test('admits detached validated telemetry on stale snapshots and retains redaction', () => {
  const input = snapshot({ running: 2, queued: 1, attempts: 4 });
  const result = admit(input);
  assert.deepEqual(result.graph.nodes[0], { id: 'n', label: 'Node', kind: 'task', metrics: { running: 2, queued: 1, attempts: 4 } });
  assert.notEqual(result.graph.nodes[0].metrics, input.graph.nodes[0].metrics);
  result.graph.nodes[0].metrics.running = 0;
  assert.equal(input.graph.nodes[0].metrics.running, 2);
});

test('rejects malformed or inconsistent metrics', () => {
  for (const metrics of [{ running: -1, queued: 0, attempts: 1 }, { running: 0, queued: 1, attempts: 0 }, { running: 0, queued: 0, attempts: Number.MAX_SAFE_INTEGER + 1 }, { running: 1, queued: 1, attempts: 1 }, { running: 0, queued: 0, attempts: 0, extra: true }]) assert.throws(() => admit(snapshot(metrics)));
});

test('workload uses only visible metrics, bounds scale and particles, and relinks marks', () => {
  const a = { node: { id: 'a', label: 'A', kind: 'task', metrics: { running: 99, queued: 4, attempts: 200 } }, x: 1, y: 2, r: 5 };
  const b = { node: { id: 'b', label: 'B', kind: 'task' }, x: 3, y: 4, r: 6 };
  const edge = { source: 'a', target: 'b', kind: 'work' };
  const result = workload({ marks: [a, b], links: [{ from: a, to: b, edge }], width: 10, height: 10 });
  assert.equal(result.scene.marks[0].r, 10);
  assert.equal(result.particles.get('a'), 6);
  assert.equal(result.colors.has('b'), false);
  assert.equal(result.particles.has('b'), false);
  assert.equal(result.scene.links[0].from, result.scene.marks[0]);
  assert.equal(result.scene.links[0].to, result.scene.marks[1]);
});
