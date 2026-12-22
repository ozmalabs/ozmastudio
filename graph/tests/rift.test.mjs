import test from 'node:test';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {admit} from '../dist/index.js';
const options={cwd:new URL('..',import.meta.url),encoding:'utf8',timeout:15000};
test('Rift combat, collisions, door, collection, exit and Studio admission',()=>{
  const result=spawnSync('python3',['-B','-c',`
import json,rift
g=rift.Station()
for i in range(8):g.step({'space'},.05)
assert len(g.objects)==12
for i in range(30):g.step({'s'},.05)
assert g.x>=1.18
g.x,g.y=9.5,3.5
g.step({'e'},.01)
assert g.tile(10,3)=='.'
for k in 'XcccX':
    o=next(o for o in g.objects if o['kind']==k)
    g.x,g.y=o['x'],o['y']
    assert g.phase=='active'
    g.step(set(),.01)
assert g.phase=='won'
print(json.dumps(g.snapshot()))`],options);
  assert.equal(result.status,0,result.stderr);
  assert.equal(admit(JSON.parse(result.stdout)).graph.nodes[0].state,'won');
});
test('Studio desktop renders Rift Station',t=>{
  const result=spawnSync('xvfb-run',['-a','python3','desktop.py','--rift','--smoke'],options);
  if(result.error?.code==='ENOENT'||/No module named 'tkinter'/.test(result.stderr))return t.skip('Tk or Xvfb unavailable');
  assert.equal(result.status,0,result.stderr);
});
