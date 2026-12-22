import test from 'node:test';
import assert from 'node:assert/strict';
import { particleGeometry } from '../dist/particles.js';

const mark = (id, running, x = 20, y = 30, r = 5) => ({ node: { id, label: id, kind: 'worker', metrics: { running, queued: 99, attempts: 99 } }, x, y, r });

test('only measured running workers receive deterministic bounded orbits', () => {
  const marks = [mark('idle', 0), mark('one', 1), mark('many', 100)];
  const a = particleGeometry(marks), b = particleGeometry(marks);
  assert.equal(a.length, 7);
  assert.deepEqual(a, b);
  assert.equal(particleGeometry([mark('missing', undefined)]).length, 0);
  assert.equal(particleGeometry([mark('invalid', -1)]).length, 0);
  assert.equal(particleGeometry([mark('bad', 1, NaN)]).length, 0);
});

test('particle geometry enforces per-node and global caps', () => {
  assert.equal(particleGeometry([mark('busy', 1_000_000)]).length, 6);
  const all = Array.from({ length: 1000 }, (_, i) => mark(`n${i}`, 6));
  assert.equal(particleGeometry(all).length, 4096);
});
