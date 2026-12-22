import test from 'node:test';
import assert from 'node:assert/strict';
import {parseWorkspace,serializeWorkspace,pickIndex} from '../dist/index.js';
const workspace={schema:'ozma.workspace/v1',comparison:'dependencies',
  preset:{schema:'ozma.graph-preset/v1',name:'Watch',experience:{schema:'ozma.experience/v1',layout:'spatial',style:'stars'}},
  camera:{zoom:2,panX:.1,panY:-.3,yaw:1,pitch:-.2}};
test('workspace round trip excludes authority, data and automation',()=>{
  assert.deepEqual(parseWorkspace(serializeWorkspace(workspace)),workspace);
  for(const patch of [{source:'live'},{graph:{}},{follow:true},{comparison:['orbit']},{comparison:'bad'},
    {camera:{...workspace.camera,zoom:101}},{camera:{...workspace.camera,yaw:null}},{preset:{...workspace.preset,token:'x'}}]){
    assert.throws(()=>parseWorkspace(JSON.stringify({...workspace,...patch})));
  }
});
test('screen picking handles bucket boundaries, overlap, square corners and replacement',()=>{
  const a={x:30,y:32,r:20},b={x:33,y:35,r:5};
  assert.equal(pickIndex([a,b])(29,31),b);
  assert.equal(pickIndex([a,b])(49,51),undefined);
  assert.equal(pickIndex([a,b],true)(49,51),a);
  assert.equal(pickIndex([])(29,31),undefined);
});
