import test from 'node:test';
import assert from 'node:assert/strict';
import { parsePreset, serializePreset } from '../dist/preset.js';

const preset = { schema: 'ozma.graph-preset/v1', name: 'Workflow', experience: {
  schema: 'ozma.experience/v1', layout: 'orbit', style: 'stars', grouping: 'state',
  nodeKinds: ['stage', 'store'], palette: { ready: '#12aBcD', active: 'rgb(10, 20, 30)' },
} };

test('preset serialization round trips exactly, including palette strings', () => {
  const spatial = {...preset, experience:{...preset.experience,layout:'spatial'}};
  assert.deepEqual(parsePreset(serializePreset(spatial)), spatial);
  assert.deepEqual(parsePreset(serializePreset(preset)), preset);
  assert.equal(parsePreset(serializePreset(preset)).experience.palette.ready, '#12aBcD');
});

test('rejects malformed, oversized, unknown-field, and unsafe preset input', () => {
  for (const text of ['{', 'null', JSON.stringify({ ...preset, extra: true }), JSON.stringify({ ...preset, experience: { ...preset.experience, extra: 1 } }), JSON.stringify({ ...preset, experience: { ...preset.experience, palette: { ready: 'url(javascript:alert(1))' } } })]) {
    assert.throws(() => parsePreset(text));
  }
  assert.throws(() => parsePreset(' '.repeat(256 * 1024 + 1)));
});

test('serializer rejects unsupported layouts and hostile palette values', () => {
  assert.throws(() => serializePreset({ ...preset, experience: { ...preset.experience, layout: 'spiral' } }));
  assert.throws(() => serializePreset({ ...preset, experience: { ...preset.experience, palette: { x: 'red; background:url(x)' } } }));
});
