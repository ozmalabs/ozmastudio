import test from 'node:test';
import assert from 'node:assert/strict';
import {parseWorkspace,serializeWorkspace,pickIndex,parseWorldView,parseAuthoredWorld,worldRequirements,parseUniqueJson} from '../dist/index.js';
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
test('cuts, regions and positions survive export with closed world capabilities',()=>{
  const view={schema:'org.ozma.world-view/1',revision:1,required:['camera/v1','environment/v1'],camera:workspace.camera,environment:{background:'#aaaaaa',light:1,haze:.25}};
  const cut={name:'Operations',view,layout:'orbit',comparison:null,depth:true};
  const pin={name:'East',region:'Production',binding:'demo',id:'a',x:0,y:.25,z:-1};
  const authored={...workspace,scenes:[cut],landmarks:[pin]};
  const envelope={schema:'org.ozma.authored-world/1',revision:1,required:[...worldRequirements],materials:[],scenes:[cut],landmarks:[pin]};
  assert.deepEqual(parseAuthoredWorld(envelope,new Set(worldRequirements)),envelope);
  for(const number of ['1e999','-1e999']){
    const invalid=text=>text.replace('"comparison":null',`"comparison":${number}`);
    assert.throws(()=>parseWorkspace(invalid(JSON.stringify(authored))));
    assert.throws(()=>parseAuthoredWorld(parseUniqueJson(invalid(JSON.stringify(envelope))),new Set(worldRequirements)));
  }
  assert.throws(()=>parseAuthoredWorld(envelope,new Set()));
  assert.throws(()=>parseAuthoredWorld({...envelope,scenes:[{...cut,layout:'unknown'}]},new Set(worldRequirements)));
  assert.throws(()=>serializeWorkspace({...authored,timeline:{enabled:true,duration:5000,color:'#000000'}}));
  assert.deepEqual(parseWorkspace(serializeWorkspace(authored)),authored);
  assert.throws(()=>parseWorldView(view,new Set(['camera/v1'])));
  for(const patch of [{scenes:[cut,cut]},{scenes:[{...cut,depth:1}]},{landmarks:[{...pin,x:2}]},{landmarks:[{...pin,execute:true}]}])assert.throws(()=>serializeWorkspace({...authored,...patch}));
});
test('screen picking handles bucket boundaries, overlap, square corners and replacement',()=>{
  const a={x:30,y:32,r:20},b={x:33,y:35,r:5};
  assert.equal(pickIndex([a,b])(29,31),b);
  assert.equal(pickIndex([a,b])(49,51),undefined);
  assert.equal(pickIndex([a,b],true)(49,51),a);
  assert.equal(pickIndex([])(29,31),undefined);
});
