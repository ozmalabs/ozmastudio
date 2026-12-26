import test from 'node:test';
import assert from 'node:assert/strict';
import {parseUniqueJson, parseWorkspace, serializeWorkspace, parseAuthoredWorld,
  worldRequirements, parsePreset, readDocument, decodeRecording, encodeRecording,
  encodeCapture, bindWorkload} from '../dist/index.js';

const workspace = {schema:'ozma.workspace/v1', comparison:null,
  preset:{schema:'ozma.graph-preset/v1',name:'Demo',experience:{schema:'ozma.experience/v1',layout:'orbit',style:'stars'}},
  camera:{zoom:1,panX:0,panY:0,yaw:0,pitch:0}};
const pin = {name:'A',region:'',binding:'a:b',id:'c',x:0,y:0,z:0};
const snapshot = {source:'s',revision:1,aperture:{id:'a',scope:'x',generation:1,
  stale:false,omittedNodes:null,omittedEdges:null},graph:{nodes:[{id:'w',kind:'worker',label:'W'}],edges:[]}};

test('decoded member names are unique per object, including nested objects',()=>{
  for (const raw of ['{"x":1,"x":1}',String.raw`[{"id":1,"\u0069d" :2}]`,
    String.raw`{"🍎":0,"\ud83c\udf4e":1}`,String.raw`{"a\"b":2,"a\u0022b":3}`])
    assert.throws(()=>parseUniqueJson(raw),/Duplicate JSON member/);
  const valid = [{id:'"id":{}}\\',note:'[x]'}, {id:'x',nested:{id:'x'}}];
  assert.deepEqual(parseUniqueJson(JSON.stringify(valid)),valid);
  for (const malformed of ['{"x":1,}', '[1]true', '{"x":"']) assert.throws(()=>parseUniqueJson(malformed),SyntaxError);
  const nested = n=>'['.repeat(n)+'0'+']'.repeat(n);
  assert.deepEqual(parseUniqueJson(nested(64)),JSON.parse(nested(64)));
  assert.throws(()=>parseUniqueJson(nested(65)),/nesting/);
});

test('workspace and preset reject shadowed fields before validation',()=>{
  const shadow = v=>JSON.stringify(v).replace('"name":','"n\\u0061me":"old","name":');
  assert.throws(()=>parseWorkspace(shadow(workspace)),/Duplicate JSON member/);
  assert.throws(()=>parsePreset(shadow(workspace.preset)),/Duplicate JSON member/);
});

test('one placement per opaque binding and id on both read and write',()=>{
  const landmarks=[pin,{...pin,name:'B'}];
  const doc={...workspace,landmarks};
  const world={schema:'org.ozma.authored-world/1',revision:1,required:[...worldRequirements],landmarks,materials:[],scenes:[]};
  assert.throws(()=>parseWorkspace(JSON.stringify(doc)),/Duplicate landmark target/);
  assert.throws(()=>serializeWorkspace(doc),/Duplicate landmark target/);
  assert.throws(()=>parseAuthoredWorld(world,new Set(worldRequirements)),/Duplicate landmark target/);
  for(const change of [{binding:'other'},{binding:'a',id:'b:c'},{id:'other'}]) {
    landmarks[1]={...pin,name:'B',...change};
    assert.deepEqual(parseWorkspace(serializeWorkspace(doc)),doc);
  }
});

test('snapshot, recording and JSONL imports refuse repeated members',()=>{
  const frames=[{at:0,snapshot},{at:1,snapshot:{...snapshot,revision:2}}];
  const duplicate = raw=>raw.replace('"revision":1','"revision":2,"revision":1');
  assert.throws(()=>readDocument(duplicate(JSON.stringify(snapshot))));
  assert.throws(()=>decodeRecording(duplicate(encodeRecording(frames))));
  assert.throws(()=>readDocument(duplicate(encodeRecording(frames))));
  assert.throws(()=>readDocument(encodeCapture(frames).replace('"at":1','"at":0,"at":1')));
  assert.deepEqual(readDocument(encodeCapture(frames)),frames);
});

test('workload rejects repeated members and repeated records without changing the base',()=>{
  const required=['workload-counts/v1'];
  const row={id:'w',running:1,queued:0,attempts:2};
  const wire = records=>JSON.stringify({schema:'ozma.graph-workload/v1',source:'s',revision:1,
    apertureId:'a',scope:'x',generation:1,required,records});
  const apply = raw=>bindWorkload(snapshot,parseUniqueJson(raw),new Set(required));
  const before=structuredClone(snapshot);
  assert.throws(()=>apply(wire([row]).replace('"id":','"id":"x","id":')),/Duplicate JSON member/);
  assert.throws(()=>apply(wire([row,{...row,running:0}])),/duplicate workload target/);
  assert.equal(apply(wire([row])).graph.nodes[0].metrics.running,1);
  assert.deepEqual(snapshot,before);
});
