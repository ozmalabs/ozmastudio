import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {admit, bindTraversal, decodeRecording, MAX_TRAVERSAL_VISITS} from '../dist/index.js';

const fixture = name => JSON.parse(readFileSync(new URL(`../examples/ozmaspan.${name}.json`, import.meta.url)));
const snapshot = fixture('snapshot'), overlay = fixture('traversal');
const [first, second] = overlay.visits;
const bind = visits => bindTraversal(snapshot, {...overlay, visits});
const partial = fixture('partial');
const [gap, child] = partial.visits;

test('v2 indexes parallel edges in admitted order and detaches known and missing evidence', () => {
  const parallel = structuredClone(snapshot);
  parallel.graph.edges.push({...parallel.graph.edges[0]});
  const input = {...partial, visits:[{...child,missingPredecessors:true,predecessors:['v1']}, {...gap,edgeIndex:3}]};
  const bound = bindTraversal(parallel,input);
  assert.deepEqual(bound,input);
  input.visits[0].predecessors.pop();
  input.visits[1].edgeIndex = 0;
  assert.deepEqual(bound.visits[0].predecessors,['v1']);
  assert.equal(bound.visits[1].edgeIndex,3);
  assert.throws(() => bindTraversal(parallel,overlay));
  for (const complete of [true,false]) {
    const value = {...partial,complete,visits:[{...gap,missingPredecessors:false}]};
    assert.deepEqual(bindTraversal(snapshot,value),value);
  }
});

test('v2 rejects mixed shapes, false completeness, mismatched edges and invented references', () => {
  const reject = value => assert.throws(() => bindTraversal(snapshot,value), /^Error: Invalid traversal for this snapshot$/);
  for (const patch of [{complete:true},{complete:0},{complete:'false'},{schema:'ozma.traversal/v3'},
    {schema:overlay.schema,complete:true},{private:'secret'},{generation:1},{revision:6},{scope:'other'}]) {
    reject({...partial,...patch});
  }
  for (const patch of [{missingPredecessors:1},{edgeIndex:1},{source:'nodeB'},{target:'nodeC'},
    {kind:'retry'},{predecessors:['v9']},{predecessors:['v2']},{payload:'private'},
    ...[-1,0.5,3,'0',null,false].map(edgeIndex=>({edgeIndex}))]) {
    reject({...partial,visits:[{...gap,...patch},child]});
  }
  for (const field of ['edgeIndex','missingPredecessors']) {
    const incomplete = {...gap};
    delete incomplete[field];
    reject({...partial,visits:[incomplete,child]});
  }
  assert.throws(() => bindTraversal({...snapshot,aperture:{...snapshot.aperture,stale:true}},partial));
  assert.throws(() => decodeRecording(JSON.stringify(partial)));
});

test('detaches repeated visits and causal joins, even in reverse file order', () => {
  const input = fixture('traversal');
  input.visits.reverse();
  const bound = bindTraversal(snapshot, input);
  assert.deepEqual(bound, input);
  input.visits[0].predecessors.pop();
  assert.deepEqual(bound.visits[0].predecessors, ['v1','v3']);
  assert.deepEqual(snapshot, fixture('snapshot'));
  assert.throws(() => admit({...snapshot, graph:{...snapshot.graph, edges:[first]}}));
  assert.throws(() => decodeRecording(JSON.stringify(overlay)));
});

test('requires exact fresh pins, closed shapes, complete v1 and visible directed edges', () => {
  for (const patch of [{source:'other'}, {scope:'other'}, {apertureId:'other'}, {generation:3}, {revision:8},
    {revision:'7'}, {schema:'ozma.traversal/v2'}, {complete:false}, {extra:true}, {visits:null}]) {
    assert.throws(() => bindTraversal(snapshot, {...overlay, ...patch}));
  }
  assert.throws(() => bindTraversal({...snapshot, aperture:{...snapshot.aperture, stale:true}}, overlay));
  for (const patch of [{source:'nodeB',target:'nodeA'}, {target:'unknown'}, {kind:'retry'}, {id:'other'},
    {basis:'expected'}, {phase:'ok'}, {extra:1}, {predecessors:null}]) {
    assert.throws(() => bind([{...first,...patch}]));
  }
  const parallel = structuredClone(snapshot);
  parallel.graph.edges.push({...parallel.graph.edges[0],kind:'other'});
  assert.deepEqual(bindTraversal(parallel,overlay),overlay);
  parallel.graph.edges.push(parallel.graph.edges[0]);
  assert.throws(() => bindTraversal(parallel,overlay));
});

test('rejects duplicate, dangling and cyclic visit references', () => {
  for (const visits of [[first,first], [second], [{...first,predecessors:['v2']},second],
    [first,{...second,predecessors:['v2']}], [first,{...second,predecessors:['v1','v1']},overlay.visits[2]]]) {
    assert.throws(() => bind(visits));
  }
});

test('handles a full chain iteratively and rejects overflow', () => {
  const chain = Array.from({length:4096}, (_,i) => ({...first,id:`v${i+1}`,predecessors:i?[`v${i}`]:[]}));
  assert.equal(bind(chain).visits.length, MAX_TRAVERSAL_VISITS);
  assert.throws(() => bind([...chain,{...first,id:'v4097'}]));
});
