import test from 'node:test';
import assert from 'node:assert/strict';
import {regions} from '../dist/regions.js';
test('drilldown and totals respect filters and clear missing regions',()=>{
  const graph={nodes:Array.from({length:200},(_,i)=>({id:String(i),label:'X',kind:i?'worker':'hidden',group:'A',metrics:{running:1,attempts:1,queued:0}})),edges:[]};
  const r=regions(graph,['worker'],'auto',1);
  assert.equal(r.level,'overview');assert.equal(r.graph.nodes[0].metrics.running,199);
  const dive=regions(graph,['worker'],'regions',1,undefined,r.graph.nodes[0].id);
  assert.equal(dive.graph.nodes.length,199);assert.ok(dive.graph.nodes.every(n=>n.kind==='worker'));
  assert.equal(regions({nodes:[],edges:[]},undefined,'regions',1,undefined,dive.entered).entered,undefined);
  assert.equal(regions(graph,undefined,'auto',8).level,'detail');
});
