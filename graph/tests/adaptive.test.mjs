import { test } from 'node:test';
import assert from 'node:assert/strict';
import { significantEvent, QualityController, probeGpu } from '../dist/adaptive.js';

const snap = (revision, nodes) => ({source:'s',revision,aperture:{id:'a',generation:1,scope:'x',omittedNodes:0,omittedEdges:0,stale:false},graph:{nodes,edges:[]}});
const node = (id,state='ok',seq=0) => ({id,label:id,kind:'task',state,seq});
const scene = nodes => ({marks:nodes.map(node=>({node,x:0,y:0,r:1})),links:[],width:10,height:10});

test('significantEvent prioritizes observed failures and stable IDs', () => {
  const before=snap(1,[node('z'),node('a')]);
  const after=snap(2,[node('z','failed'),node('a','ok',1)]);
  assert.equal(significantEvent(before,after,scene(after.graph.nodes)),'z');
});
test('significantEvent ignores stale/cross-scope snapshots and invisible events', () => {
  const before=snap(1,[node('a')]), after=snap(2,[node('a','ok',1)]);
  assert.equal(significantEvent(before,{...after,aperture:{...after.aperture,stale:true}},scene(after.graph.nodes)),undefined);
  assert.equal(significantEvent(before,after,scene([])),undefined);
});
test('quality adapts with hysteresis, recovers and resets', () => {
  const q=new QualityController();
  assert.equal(q.sample(30),'full'); assert.equal(q.sample(30),'full'); assert.equal(q.sample(30),'balanced');
  for(let i=0;i<24;i++) q.sample(35);
  assert.equal(q.sample(35),'economy');
  for(let i=0;i<8;i++) q.sample(8);
  assert.equal(q.sample(8),'balanced'); q.reset(); assert.equal(q.sample(16),'full');
  assert.throws(()=>q.sample(NaN)); assert.throws(()=>q.sample(-1));
});
test('probeGpu reports WebGL2 limits without exposing identity', () => {
  const canvas={getContext:()=>null};
  assert.deepEqual(probeGpu(canvas),{available:false,maxTextureSize:0,maxPointSize:0});
});
