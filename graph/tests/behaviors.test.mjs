import test from 'node:test';
import assert from 'node:assert/strict';
import { applyBehaviors, parseBehaviors } from '../dist/behaviors.js';

test('parses only bounded declarative rules', () => {
  const parsed = parseBehaviors([
    { metric: 'running', threshold: 1, color: '#aBc123', scale: 1.5 },
  ]);
  assert.deepEqual(parsed, [{ metric: 'running', threshold: 1, color: '#aBc123', scale: 1.5 }]);
  for(const patch of [{threshold:1.2},{color:'red'},{extra:true},{metric:'unknown'}])assert.throws(()=>parseBehaviors([...parsed,{...parsed[0],...patch}]));
  assert.throws(()=>parseBehaviors({}));assert.throws(()=>parseBehaviors(Array(17).fill(parsed[0])));
});

test('applies first matching workload rule per measured node without altering links', () => {
  const mark = (id, metrics, r = 4) => ({ node: { id, label: id, kind: 'job', metrics }, x: 1, y: 2, r });
  const a = mark('a', { running: 3, queued: 9, attempts: 12 });
  const quiet = mark('quiet', undefined);
  const link = { from: a, to: quiet, edge: { source: 'a', target: 'quiet', kind: 'x' } };
  const scene = { marks: [a, quiet], links: [link], width: 10, height: 20 };
  const result = applyBehaviors(scene, [
    { metric: 'running', threshold: 2, color: '#ff0000', scale: 1.5 },
    { metric: 'queued', threshold: 1, color: '#00ff00', scale: 2 },
  ]);
  assert.equal(result.colors.get('a'), '#ff0000');
  assert.equal(result.scene.marks[0].r, 6);
  assert.equal(result.scene.marks[1], quiet);
  assert.equal(result.colors.has('quiet'), false);
  assert.equal(result.scene.links[0].from,result.scene.marks[0]);
  assert.equal(scene.marks[0].r, 4);
});
