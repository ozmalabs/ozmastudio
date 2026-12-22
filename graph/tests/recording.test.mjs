import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { encodeRecording, decodeRecording } from '../dist/recording.js';

const snapshot = (revision = 1, overrides = {}) => ({
  source: 'source', revision,
  aperture: { id: 'aperture', generation: 2, scope: 'scope', omittedNodes: 0, omittedEdges: 0, stale: false, ...overrides.aperture },
  graph: { nodes: [{ id: 'n', label: 'Node', kind: 'worker', detail: 'secret' }], edges: [] },
});
const frame = (revision = 1, at = revision) => ({ at, snapshot: snapshot(revision) });

test('recordings round-trip admitted frames and redact node details', () => {
  const decoded = decodeRecording(encodeRecording([frame()]));
  assert.equal(decoded[0].at, 1);
  assert.equal(decoded[0].snapshot.graph.nodes[0].detail, undefined);
});

test('rejects bad schema, timestamps, stale and mixed scopes', () => {
  assert.throws(() => decodeRecording('{}'));
  assert.throws(() => encodeRecording([{ at: -1, snapshot: snapshot() }]));
  assert.throws(() => encodeRecording([{ at: 1, snapshot: snapshot(1, { aperture: { stale: true } }) }]));
  assert.throws(() => encodeRecording([frame(), { at: 2, snapshot: snapshot(2, { aperture: { scope: 'other' } }) }]));
});

test('enforces frame bound and monotonicity', () => {
  assert.throws(() => encodeRecording(Array(10_001).fill(frame())));
  assert.throws(() => encodeRecording([frame(2, 2), frame(1, 3)]));
  assert.throws(() => encodeRecording([frame(1, 2), frame(2, 1)]));
  const conflict = frame(1,2);
  conflict.snapshot.graph.nodes[0].label='different';
  assert.throws(() => encodeRecording([frame(), conflict]), /Conflicting/);
});

test('offline replay prints only the requested frame and rejects invalid indexes', t => {
  const dir = mkdtempSync(join(tmpdir(), 'studio-replay-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const path=join(dir,'recording.json');
  const next=frame(2);
  next.snapshot.graph.nodes[0].label='Changed';
  writeFileSync(path,encodeRecording([frame(),next]));
  const run=index=>spawnSync(process.execPath,['replay.mjs',path,'examples/orbit.json',index],{encoding:'utf8'});
  const result=run('1');
  assert.equal(result.status,0,result.stderr);
  assert.match(result.stdout,/Changed/);
  assert.doesNotMatch(result.stdout,/secret/);
  assert.equal(run('2').status,1);
});
