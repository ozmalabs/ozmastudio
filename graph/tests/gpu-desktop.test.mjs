import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

const cwd = new URL('..', import.meta.url);
const sample = { source: 'local', revision: 1, aperture: { id: 'view', generation: 1, scope: 'public', stale: false }, graph: { nodes: [
  { id: 'a', label: 'Alpha', kind: 'worker' }, { id: 'b', label: 'Beta', kind: 'queue' },
], edges: [{ source: 'a', target: 'b', kind: 'feeds' }] } };

test('native EGL/GLES3 produces PPM bytes for an admitted graph', t => {
  const code = `import native,json; s=json.loads(${JSON.stringify(JSON.stringify(sample))}); p=native.render_bytes(s); assert p.startswith(b'P6\\n640 480\\n255\\n'); assert len(p)>900000`;
  const r = spawnSync('python3', ['-c', code], { encoding: 'utf8', cwd });
  if (r.status !== 0 && /EGL|GLES|device|No EGL|unavailable/i.test(r.stderr)) { t.skip('EGL/GLES3 GPU unavailable'); return; }
  assert.equal(r.status, 0, r.stderr);
});

test('persistent renderer redraws without retaining prior graph pixels',t=>{
  const code=`import native,json
s=json.loads(${JSON.stringify(JSON.stringify(sample))})
with native.renderer() as frame:
    a=frame(s)
    assert a!=frame(s,(1.,.1,.1))
    blank=frame({'graph':{'nodes':[],'edges':[]}})
    assert len(set(zip(*[iter(blank.split(b'\\n',3)[3])]*3)))==1
    assert a==frame(s)`;
  const r=spawnSync('python3',['-c',code],{encoding:'utf8',cwd});
  if(r.status!==0&&/libEGL|libGLES|No EGL devices|EGL initialization|GLES3 config|EGL context/.test(r.stderr))return t.skip('EGL unavailable');
  assert.equal(r.status,0,r.stderr);
});

test('GPU desktop smoke displays multiple live frames under xvfb', t => {
  const dir = mkdtempSync(join(tmpdir(), 'ozma-gpu-desktop-'));
  try {
    const file = join(dir, 'snapshot.json'); writeFileSync(file, JSON.stringify(sample));
    const r = spawnSync('xvfb-run', ['-a', 'python3', 'gpu_desktop.py', file, '--smoke'], { encoding: 'utf8', cwd });
    if (r.error?.code === 'ENOENT' || /No module named 'tkinter'/.test(r.stderr)) { t.skip('xvfb or tkinter unavailable'); return; }
    if (r.status !== 0 && /EGL|GLES|device|No EGL|unavailable/i.test(r.stderr)) { t.skip('EGL/GLES3 GPU unavailable'); return; }
    assert.equal(r.status, 0, r.stderr);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test('GPU desktop clears on scope regression and stale snapshot', () => {
  const code = `import gpu_desktop as g; from unittest.mock import patch; app=object.__new__(g.GpuDesktop); app.path='x'; app.interval=1; app.pinned=('local','view','public',1); app.revision=4; app.content='old'; app.image='frame'; app.label=type('L',(),{'configure':lambda self,**kw:setattr(self,'text',kw.get('text'))})(); app.root=type('R',(),{'after':lambda *a:None})(); s={'source':'local','revision':4,'aperture':{'id':'other','generation':1,'scope':'public','stale':False},'graph':{'nodes':[],'edges':[]}};\nwith patch.object(g.terminal,'read_snapshot',return_value=s): app.refresh()\nassert app.image is None and app.label.text=='Snapshot unavailable.'`;
  const r = spawnSync('python3', ['-c', code], { encoding: 'utf8', cwd });
  assert.equal(r.status, 0, r.stderr);
});
