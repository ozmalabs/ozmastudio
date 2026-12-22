import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const dir = dirname(dirname(fileURLToPath(import.meta.url)));
const py = join(dir, 'native.py');
const available = (result) => /lib(EGL|GLESv2)\.so|EGL device enumeration unavailable|No EGL devices|EGL initialization|GLES3 config|EGL context/.test(result.stderr);

test('native CLI admits snapshot and writes a real GPU-rendered PPM', (t) => {
  const temp = mkdtempSync(join(tmpdir(), 'ozma-native-'));
  t.after(() => rmSync(temp, { recursive: true, force: true }));
  const snapshot = join(temp, 'snapshot.json'), output = join(temp, 'graph.ppm');
  writeFileSync(snapshot, JSON.stringify({
    source: 'test', revision: 1,
    aperture: { id: 'local', generation: 1, scope: 'test', stale: false },
    graph: { nodes: [{ id: 'a', label: 'Alpha', kind: 'service' }, { id: 'b', label: 'Beta', kind: 'job' }], edges: [{ source: 'a', target: 'b', kind: 'uses' }] },
  }));
  const result = spawnSync('python3', [py, snapshot, output], { encoding: 'utf8' });
  if (result.status !== 0 && available(result)) { t.skip(`EGL/GLES3 unavailable: ${result.stderr.trim()}`); return; }
  assert.equal(result.status, 0, result.stderr);
  const ppm = readFileSync(output);
  assert.match(ppm.subarray(0, 20).toString('ascii'), /^P6\n640 480\n255\n/);
  assert.equal(ppm.length, Buffer.byteLength('P6\n640 480\n255\n') + 640 * 480 * 3);
  const offset=Buffer.byteLength('P6\n640 480\n255\n');
  const green=(x,y)=>ppm[offset+(y*640+x)*3+1];
  assert.ok(green(70,240)>180 && green(570,240)>180,'both node centers rendered');
  assert.ok(Math.max(green(320,239),green(320,240))>60,'link rendered');
});

test('native CLI rejects a snapshot that fails terminal admission', (t) => {
  const temp = mkdtempSync(join(tmpdir(), 'ozma-native-'));
  t.after(() => rmSync(temp, { recursive: true, force: true }));
  const input = join(temp, 'bad.json'); writeFileSync(input, '{}');
  const result = spawnSync('python3', [py, input, join(temp, 'out.ppm')], { encoding: 'utf8' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /invalid snapshot/);
});
