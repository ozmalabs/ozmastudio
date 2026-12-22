import test from 'node:test';
import assert from 'node:assert/strict';
import {Timeline,dragAnchor,projectWorld,Trends} from '../dist/index.js';
const sample=(revision,running=1)=>({source:'test',revision,aperture:{id:'a',generation:1,scope:'test',stale:false,omittedNodes:null,omittedEdges:null},graph:{nodes:[{id:'w',label:'W',kind:'worker',metrics:{running,queued:0,attempts:running}}],edges:[]}});
test('timeline requires observed transitions, expires, and clears on revocation',()=>{
  const t=new Timeline();t.observe(sample(1),0);t.observe(sample(2),5);assert.ok(!t.active(6));
  t.observe(sample(3,2),10);assert.ok(t.active(20));assert.ok(!t.active(3010));
  const event=sample(4);event.graph.nodes.push({id:'evt',kind:'intent',seq:2,label:'Change'});
  t.observe(event,3011);assert.ok(t.active(3012));event.aperture.stale=true;t.observe(event,3013);assert.ok(!t.active(3014));
});
test('drag in rotated camera space preserves depth and follows the cursor',()=>{
  const angle={yaw:1.2,pitch:-.6},origin={x:.1,y:.1,z:0};
  const project=p=>projectWorld({width:500,height:500,marks:[{node:{id:'w'},r:5}],links:[]},500,500,{x:0,y:0,zoom:1},angle,undefined,new Map([['w',p]]))[0];
  const a=project(origin),b=project(dragAnchor(origin,22,17,500,500,1,angle));
  assert.ok(Math.abs(b.x-a.x-22)<1e-6&&Math.abs(b.y-a.y-17)<1e-6&&Math.abs(b.depth-a.depth)<1e-6);
  assert.ok(Object.values(dragAnchor(origin,2000,40,500,500,1,angle)).every(v=>Math.abs(v)<=1));
});
test('resource history rejects unknown fields and preserves unavailable samples',()=>{
  const t=new Trends(),s=sample(1);const node=s.graph.nodes[0];
  node.resources={thread_cpu_ns:2,process_peak_rss_bytes:3,gpu_memory_bytes:null,input_tokens:9,output_tokens:4};
  t.accept(s);node.resources.input_tokens=10;assert.equal(t.resources('w')[0].input_tokens,9);
  assert.equal(t.resources('w')[0].gpu_memory_bytes,null);node.resources.prompt='secret';
  assert.throws(()=>t.accept(s));assert.deepEqual(t.resources('w'),[]);
});
