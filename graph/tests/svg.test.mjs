import test from 'node:test';
import assert from 'node:assert/strict';
import { renderSvg } from '../dist/svg.js';
import { compose } from '../dist/experience.js';

const exp = (layout, style, extra = {}) => ({ schema: 'ozma.experience/v1', layout, style, grouping: 'kind', ...extra });

test('renders accessible standalone SVG and escapes hostile node text', () => {
  const scene = compose({ nodes: [{ id: 'x', label: '<script>alert("x")</script>&', kind: 'web', state: 'ready', detail: '" onload="x' }], edges: [] }, exp('orbit', 'stars'), { width: 320, height: 200 });
  const svg = renderSvg(scene, exp('orbit', 'stars'));
  assert.match(svg, /role="img"/);
  assert.match(svg, /&lt;script&gt;/);
  assert.doesNotMatch(svg, /<script\b/i);
  assert.doesNotMatch(svg, /<g[^>]*\sonload=/i);
  assert.match(svg, /<filter/);
});

test('renders multiple domains and rejects unsafe palette paint values', () => {
  const graph = { nodes: [
    { id: 'a', label: 'API', kind: 'service', state: 'up', group: 'platform' },
    { id: 'b', label: 'DB', kind: 'storage', state: 'down', group: 'data' },
  ], edges: [{ source: 'a', target: 'b', kind: 'uses' }] };
  for (const [layout, style] of [['orbit', 'stars'], ['layers', 'paths'], ['matrix', 'tiles']]) {
    const experience = exp(layout, style, { palette: { up: 'url(https://evil)', down: '#ff3344' } });
    const svg = renderSvg(compose(graph, experience, { width: 600, height: 400 }), experience);
    assert.match(svg, /API/);
    assert.match(svg, /DB/);
    if (style === 'tiles') {
      assert.doesNotMatch(svg, /edge-0/);
      assert.equal(svg.match(/<rect /g).length, 3);
    } else assert.match(svg, /edge-0/);
    assert.doesNotMatch(svg, /url\(https:/);
    assert.match(svg, /#ff3344/);
  }
});
