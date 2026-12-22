import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

const sample = (patch = {}) => ({
  source: 'local', revision: 1,
  aperture: { id: 'view', generation: 1, scope: 'public', stale: false },
  graph: { nodes: [
    { id: 'stable-a', label: 'Alpha', kind: 'worker', state: 'running', metrics: { running: 1, queued: 2, attempts: 4 } },
    { id: 'stable-b', label: 'Beta', kind: 'queue' },
  ], edges: [{ source: 'stable-a', target: 'stable-b', kind: 'feeds' }] }, ...patch,
});
const run = (file, ...args) => spawnSync('python3', ['desktop.py', file, ...args], { encoding: 'utf8', cwd: new URL('..', import.meta.url) });

test('desktop module is headless-importable; graph identity/layout and workload render safely', () => {
  const code = `import desktop\nc=type('C',(),{'delete':lambda *a:None,'create_text':lambda *a,**k:None,'create_oval':lambda *a,**k:None,'create_line':lambda *a,**k:None,'winfo_width':lambda s:800,'winfo_height':lambda s:600})()\nv=desktop.GraphView(c);s={'source':'local','revision':1,'aperture':{'id':'v','scope':'public','generation':1},'graph':{'nodes':[{'id':'a','label':'Alpha','kind':'worker','metrics':{'running':1,'queued':2,'attempts':4}}],'edges':[]}};v.update(s);p=v.positions['a'];v.update(dict(s,revision=2));assert v.positions['a']==p;v.selected='a';v.draw()`;
  const r = spawnSync('python3', ['-c', code], { encoding: 'utf8', cwd: new URL('..', import.meta.url) });
  assert.equal(r.status, 0, r.stderr);
});

test('CLI admission rejects stale and malformed snapshots, accepts smoke flag when available', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ozma-desktop-'));
  try {
    const file = join(dir, 'snapshot.json');
    writeFileSync(file, JSON.stringify(sample({ aperture: { id: 'view', generation: 1, scope: 'public', stale: true } })));
    assert.notEqual(run(file).status, 0);
    writeFileSync(file, '{'); assert.notEqual(run(file).status, 0);
    writeFileSync(file, JSON.stringify(sample()));
    const smoke = spawnSync('xvfb-run', ['-a', 'python3', 'desktop.py', file, '--smoke'], { encoding: 'utf8', cwd: new URL('..', import.meta.url) });
    if (smoke.error?.code === 'ENOENT' || smoke.stderr?.includes("No module named 'tkinter'")) return;
    assert.equal(smoke.status, 0, smoke.stderr);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
