import test from 'node:test';
import assert from 'node:assert/strict';
import {bindWorkload} from '../dist/index.js';
const snapshot={source:'s',revision:3,aperture:{id:'a',scope:'x',generation:1,stale:false,omittedNodes:null,omittedEdges:null},graph:{nodes:[{id:'w',label:'Worker',kind:'worker'}],edges:[]}};
const row={id:'w',running:1,queued:0,attempts:2};
const envelope={schema:'ozma.graph-workload/v1',source:'s',revision:3,apertureId:'a',scope:'x',generation:1,required:['workload-counts/v1'],records:[row]};
test('workload binding requires visible targets, capability and matching provenance',()=>{
  const bind=patch=>bindWorkload(snapshot,{...envelope,...patch},new Set(envelope.required));
  assert.equal(bind({}).graph.nodes[0].metrics.running,1);
  assert.equal(snapshot.graph.nodes[0].metrics,undefined);
  assert.throws(()=>bindWorkload(snapshot,envelope,new Set()));
  for(const patch of [{revision:4},{generation:2},{scope:'other'},{extra:1},{records:[row,row]},
    {records:[{...row,id:'unknown'}]},{records:[{...row,queued:2}]},{required:['unknown']}])assert.throws(()=>bind(patch));
});
