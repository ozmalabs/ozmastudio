import test from 'node:test';
import assert from 'node:assert/strict';
import { parseMaterials, applyMaterials } from '../dist/material.js';

test('parses bounded declarative material rules strictly', () => {
  assert.deepEqual(parseMaterials([{ kind: 'task', state: 'ready', color: '#aBc123', scale: 1.5 }]), [
    { kind: 'task', state: 'ready', color: '#aBc123', scale: 1.5 },
  ]);
  for (const value of [null, [{}], [{ color: '#ffffff', scale: 1 }], [{ kind: 3, color: '#ffffff', scale: 1 }],
    [{ state: 'x', color: 'red', scale: 1 }], [{ state: 'x', color: '#ffffff', scale: Infinity }],
    [{ kind: 'x', color: '#ffffff', scale: 2.1, extra: true }], Array(33).fill({ kind: 'x', color: '#ffffff', scale: 1 })]) {
    assert.throws(() => parseMaterials(value));
  }
});

test('applies first matching rule to detached mark geometry and remaps links', () => {
  const a = { node: { id: 'a', kind: 'task', state: 'ready' }, x: 1, y: 2, r: 4 };
  const b = { node: { id: 'b', kind: 'task', state: 'busy' }, x: 3, y: 4, r: 5 };
  const scene = { marks: [a, b], links: [{ from: a, to: b, edge: { source: 'a', target: 'b', kind: 'uses' } }], width: 10, height: 20 };
  const rules = parseMaterials([
    { kind: 'task', color: '#112233', scale: 1.5 },
    { state: 'ready', color: '#ffffff', scale: 2 },
  ]);
  const result = applyMaterials(scene, rules);
  assert.deepEqual(result.colors, new Map([['a', '#112233'], ['b', '#112233']]));
  assert.deepEqual(result.scene.marks.map(mark => mark.r), [6, 7.5]);
  assert.equal(result.scene.links[0].from, result.scene.marks[0]);
  assert.notEqual(result.scene.marks[0], a);
  assert.equal(a.r, 4);
});
