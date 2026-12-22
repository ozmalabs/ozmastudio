// Optional cross-check against an adjacent checkout of the experimental SDK profile.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {bindWorkload,parseWorldView,parseAuthoredWorld,worldRequirements} from '../dist/index.js';
const read=label=>JSON.parse(readFileSync(join(process.argv[2],'conformance','golden',`graph-workload-v1-${label}.json`),'utf8'));
const base={source:'ozagia',revision:12,aperture:{id:'mesh-a/studio',scope:'mesh-a',generation:7,stale:false,omittedNodes:null,omittedEdges:null},
  graph:{nodes:['node-a','node-b'].map(id=>({id,label:id,kind:'worker'})),edges:[]}};
const bind=value=>bindWorkload(base,value,new Set(['workload-counts/v1']));
assert.equal(bind(read('positive')).graph.nodes[0].metrics.running,2);
for(const vector of read('negative'))assert.throws(()=>bind(vector.envelope),vector.case);
console.log('SDK workload vectors passed');
const world=label=>JSON.parse(readFileSync(join(process.argv[2],'conformance','golden',`world-view-v1-${label}.json`),'utf8'));
const caps=new Set(['camera/v1','environment/v1']);
assert.equal(parseWorldView(world('positive'),caps).revision,1);
for(const vector of world('negative'))assert.throws(()=>parseWorldView(vector.envelope,caps),vector.case);
console.log('SDK world view vectors passed');
const authored=label=>JSON.parse(readFileSync(join(process.argv[2],'conformance','golden',`authored-world-v1-${label}.json`),'utf8'));
assert.deepEqual(parseAuthoredWorld(authored('positive'),new Set(worldRequirements)),authored('positive'));
assert.throws(()=>parseAuthoredWorld(authored('positive'),new Set()));
for(const vector of authored('negative'))assert.throws(()=>parseAuthoredWorld(vector.envelope,new Set(worldRequirements)),vector.case);
console.log('SDK authored world vectors passed');
