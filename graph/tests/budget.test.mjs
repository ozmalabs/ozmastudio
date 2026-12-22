import test from 'node:test';
import assert from 'node:assert/strict';
import { FrameBudget } from '../dist/budget.js';

test('FrameBudget degrades and recovers with bounded hysteresis', () => {
  const budget = new FrameBudget();
  for (let i = 0; i < 11; i++) budget.sample(50);
  assert.equal(budget.report().quality, 'full');
  for (let i = 0; i < 3; i++) budget.sample(50);
  assert.equal(budget.report().quality, 'economy');
  for (let i = 0; i < 120; i++) budget.sample(10);
  assert.equal(budget.report().quality, 'economy');
  budget.sample(10);
  assert.equal(budget.report().quality, 'full');
  assert.equal(budget.report().samples, 120);
});

test('FrameBudget bounds samples, ignores invalid values and resets', () => {
  const budget = new FrameBudget();
  budget.sample(-1); budget.sample(NaN); budget.sample(Infinity);
  for (let i = 0; i < 200; i++) budget.sample(i);
  assert.equal(budget.report().samples, 120);
  budget.reset();
  assert.deepEqual(budget.report(), { quality: 'full', medianMs: 0, p95Ms: 0, samples: 0 });
});
