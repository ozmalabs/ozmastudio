import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync, unlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

const snapshot = (patch = {}) => ({
  source: 'local', revision: 1,
  aperture: { id: 'view', generation: 1, scope: 'public', stale: false, omittedNodes: 0, omittedEdges: 0 },
  graph: { nodes: [
    { id: 'a', label: 'Alpha', kind: 'worker', group: 'Jobs', state: 'running', detail: 'SECRET', metrics: { running: 1, queued: 2, attempts: 4 } },
    { id: 'b', label: 'Beta', kind: 'worker', group: 'Jobs', state: 'queued' },
  ], edges: [{ source: 'a', target: 'b', kind: 'feeds' }] },
  ...patch,
});

function run(file, ...args) {
  return spawnSync('python3', ['terminal.py', file, ...args], { encoding: 'utf8', cwd: new URL('..', import.meta.url) });
}

test('renders admitted groups, states, links and optional metrics without details', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ozma-terminal-'));
  try {
    const file = join(dir, 'snapshot.json'); writeFileSync(file, JSON.stringify(snapshot()));
    const r = run(file);
    assert.equal(r.status, 0);
    assert.match(r.stdout, /\[Jobs\]/); assert.match(r.stdout, /Alpha \(worker\) · running/);
    assert.match(r.stdout, /running 1 queued 2 attempts 4/); assert.match(r.stdout, /Alpha --feeds--> Beta/);
    assert.doesNotMatch(r.stdout, /SECRET/);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test('escapes terminal controls and rejects stale or malformed input', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ozma-terminal-'));
  try {
    const file = join(dir, 'snapshot.json');
    const s = snapshot(); s.graph.nodes[0].label = 'bad\u001b[31m'; writeFileSync(file, JSON.stringify(s));
    const r = run(file); assert.equal(r.status, 0); assert.doesNotMatch(r.stdout, /\u001b/); assert.match(r.stdout, /bad\?\[31m/);
    writeFileSync(file, JSON.stringify(snapshot({ aperture: { ...snapshot().aperture, stale: true } })));
    assert.match(run(file).stdout, /Snapshot unavailable/);
    writeFileSync(file, '{'); assert.match(run(file).stdout, /Snapshot unavailable/);
    unlinkSync(file); assert.match(run(file).stdout, /Snapshot unavailable/);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
