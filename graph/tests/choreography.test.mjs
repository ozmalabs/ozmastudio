import test from 'node:test';
import assert from 'node:assert/strict';
import { parseShots, shotAt, observedFlows } from '../dist/choreography.js';

const shot=(zoom,seconds=2)=>({zoom,panX:0,panY:0,yaw:0,pitch:0,seconds});
test('shots validate exact fields and interpolate with smoothstep over duration',()=>{
  const shots=parseShots([shot(1),shot(5)]);
  assert.equal(shotAt(shots,1).zoom,3);
  assert.equal(shotAt(shots,0).zoom,1);
  assert.equal(shotAt(shots,99).zoom,5);
  assert.throws(()=>parseShots([{...shot(1),extra:true}]));
  assert.throws(()=>parseShots(Array(25).fill(shot(1))));
  assert.throws(()=>parseShots([shot(1,.4)]));
});

test('observedFlows reports visible new links only',()=>{
  const snap={source:'s',revision:1,aperture:{id:'a',generation:1,scope:'x',omittedNodes:0,omittedEdges:0,stale:false},graph:{nodes:[{id:'a',label:'a',kind:'x'},{id:'b',label:'b',kind:'x'}],edges:[{source:'a',target:'b',kind:'calls'}]}};
  const mark=id=>({node:{id,label:id,kind:'x'},x:0,y:0,r:1});
  const scene={marks:[mark('a'),mark('b')],links:[{from:mark('a'),to:mark('b'),edge:snap.graph.edges[0]}],width:1,height:1};
  assert.equal(observedFlows(undefined,snap,scene).size,0);
  const before=structuredClone(snap);before.revision=0;before.graph.edges=[];
  assert.deepEqual([...observedFlows(before,snap,scene)],[JSON.stringify(['a','b','calls'])]);
  before.graph.edges=snap.graph.edges;
  assert.equal(observedFlows(before,snap,scene).size,0);
  before.graph.nodes[0].seq=1;snap.graph.nodes[0].seq=2;
  assert.equal(observedFlows(before,snap,scene).size,1);
  before.aperture.stale=true;
  assert.equal(observedFlows(before,snap,scene).size,0);
});
