import test from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {encodeRecording,serializePreset,parseMaterials} from '../dist/index.js';

test('file hosts respect rule precedence after admission and reject invalid selectors',t=>{
  const dir=mkdtempSync(join(tmpdir(),'studio-style-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const preset=join(dir,'preset.json'), recording=join(dir,'recording.json');
  const source='examples/observatory.json';
  const rule={kind:'sensor',state:'ready',color:'#135acd',scale:1.8};
  writeFileSync(preset,serializePreset({schema:'ozma.graph-preset/v1',name:'Weather',
    experience:{schema:'ozma.experience/v1',layout:'orbit',style:'stars',nodeKinds:['sensor']},
    materials:[rule,{kind:'sensor',scale:1,color:'#ff0088'}]}));
  writeFileSync(recording,encodeRecording([{at:1,snapshot:JSON.parse(readFileSync(source,'utf8'))}]));
  for(const args of [['render.mjs',source,preset],['replay.mjs',recording,preset,'0']]){
    const svg=execFileSync(process.execPath,args,{encoding:'utf8'});
    assert.match(svg,/Wind.*#135acd/);assert.match(svg,/Rain.*#ff0088/);assert.doesNotMatch(svg,/Dome shutter/);
  }
  for(const kind of ['', ' ', 'a'.repeat(201)])assert.throws(()=>parseMaterials([{...rule,kind}]));
});
