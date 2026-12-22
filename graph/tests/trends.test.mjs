import test from 'node:test';
import assert from 'node:assert/strict';
import { Trends } from '../dist/trends.js';

const snapshot = (revision, nodes = [], overrides = {}) => ({
  source: 'src', revision,
  aperture: { id: 'a', generation: 1, scope: 'team', omittedNodes: null, omittedEdges: null, stale: false, ...overrides.aperture },
  graph: { nodes, edges: [] }, ...overrides.top,
});
const worker = (id, running = 1) => ({ id, label: id, kind: 'worker', metrics: { running, queued: 0, attempts: running } });

test('records only forward, fresh measured visible workers and returns detached series', () => {
  const trends = new Trends();
  trends.accept(snapshot(1, [worker('w'), { id: 'x', label: 'X', kind: 'task', metrics: { running: 1, queued: 0, attempts: 1 } }]));
  trends.accept(snapshot(2, [worker('w', 2)]));
  const series = trends.series('w');
  assert.deepEqual(series, [
    { revision: 1, running: 1, queued: 0, attempts: 1 },
    { revision: 2, running: 2, queued: 0, attempts: 2 },
  ]);
  series[0].running = 99;
  assert.equal(trends.series('w')[0].running, 1);
  trends.accept(snapshot(2, [worker('w', 8)]));
  assert.equal(trends.series('w').length, 2);
});

test('bounds series to the latest 60 observed samples', () => {
  const trends = new Trends();
  for (let revision = 1; revision <= 65; revision++) trends.accept(snapshot(revision, [worker('w', revision)]));
  assert.equal(trends.series('w').length, 60);
  assert.equal(trends.series('w')[0].revision, 6);
  assert.equal(trends.series('w').at(-1).revision, 65);
});

test('evicts on disappearance, missing metrics, stale or stream change and revision regression', () => {
  const trends = new Trends();
  trends.accept(snapshot(4, [worker('w')]));
  trends.accept(snapshot(5, []));
  assert.deepEqual(trends.series('w'), []);
  trends.accept(snapshot(6, [worker('w')]));
  trends.accept(snapshot(7, [{ id: 'w', label: 'w', kind: 'worker' }]));
  assert.deepEqual(trends.series('w'), []);
  trends.accept(snapshot(8, [worker('w')]));
  trends.accept(snapshot(9, [worker('w')], { aperture: { stale: true } }));
  assert.deepEqual(trends.series('w'), []);
  trends.accept(snapshot(10, [worker('w')]));
  trends.accept(snapshot(11, [worker('w')], { aperture: { scope: 'other' } }));
  assert.equal(trends.series('w').length, 1);
  trends.accept(snapshot(2, [worker('w')], { aperture: { scope: 'other' } }));
  assert.deepEqual(trends.series('w'), []);
});

test('clear removes all samples', () => {
  const trends = new Trends(); trends.accept(snapshot(1, [worker('w')])); trends.clear();
  assert.deepEqual(trends.series('w'), []);
});
