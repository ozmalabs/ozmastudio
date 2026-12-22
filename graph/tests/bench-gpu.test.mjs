import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

test('optional EGL/GLES3 10k-node pan/zoom benchmark', (t) => {
  const script = fileURLToPath(new URL('../bench_gpu.py', import.meta.url));
  const result = spawnSync('python3', [script], { encoding: 'utf8', timeout: 120_000 });
  if (result.error?.code === 'ENOENT') {
    t.skip('python3 unavailable; optional hardware benchmark not run');
    return;
  }
  if (result.status !== 0) {
    const reason = `${result.stderr || result.stdout}`.trim();
    if (/libEGL|libGLESv2|EGL device enumeration unavailable|No EGL devices|EGL initialization|GLES3 config|Current context|software renderer/i.test(reason)) {
      t.skip(`EGL/GLES3 hardware unavailable: ${reason}`);
      return;
    }
    assert.fail(`GPU benchmark failed (${result.status}): ${reason}`);
  }
  const report = JSON.parse(result.stdout);
  assert.equal(report.api, 'EGL / GLES3');
  assert.equal(report.nodes, 10_000);
  assert.equal(report.frames, 60);
  assert.ok(report.renderer && !/llvmpipe|softpipe|swiftshader|software/i.test(report.renderer));
  assert.ok(report.pixel.some(Boolean), `empty center pixel: ${report.pixel}`);
  assert.ok(Number.isFinite(report.medianMs) && report.medianMs >= 0);
  assert.ok(Number.isFinite(report.p95Ms) && report.p95Ms >= report.medianMs);
});
