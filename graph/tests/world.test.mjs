import {test} from 'node:test';
import assert from 'node:assert/strict';
import {projectWorld,paintWorld,worldAnchor,setWorldAnchor,parseEnvironment} from '../dist/index.js';
const marks=['a','b','c'].map(id=>({node:{id},x:0,y:0,r:6}));
const scene={marks,width:100,height:100,links:[]};
const camera={zoom:1,x:0,y:0}, angle={yaw:0,pitch:0};
test('perspective is stable across reorder, rotates and keeps screen picks aligned',()=>{
  const project=(s,c=camera,a=angle)=>projectWorld(s,800,600,c,a);
  const before=project(scene);
  assert.equal(before.length,3);
  assert.deepEqual(before,project({...scene,marks:[...marks].reverse()}));
  assert.notDeepEqual(before,project(scene,camera,{yaw:.5,pitch:.1}));
  assert.equal(project(scene,{...camera,x:20})[0].x,before[0].x+20);
  assert.equal(project(scene,{...camera,y:9999}).length,0);
  assert.equal(paintWorld({getBoundingClientRect:()=>({width:100,height:100}),getContext:()=>null},scene,{camera},angle),null);
});
test('anchors are deterministic and unaffected by node insertion/removal',()=>{
  const anchor=worldAnchor('stable');
  assert.deepEqual(worldAnchor('stable'),anchor);
  const p=s=>projectWorld(s,800,600,camera,angle).find(m=>m.node.id==='stable');
  const node={id:'stable'};
  const lone={...scene,marks:[{node,x:0,y:0,r:6}]};
  const before=p(lone);
  assert.deepEqual(p({...lone,marks:[...lone.marks,...marks]}),before);
  assert.deepEqual(p(lone),before);
  setWorldAnchor('stable',{x:0,y:0,z:0});
  assert.equal(p(lone).x,400);setWorldAnchor('stable',null);
});
test('per-scene anchors override authored and deterministic anchors',()=>{
  const node={id:'anchored'},s={...scene,marks:[{node,x:0,y:0,r:6}]};
  setWorldAnchor('anchored',{x:1,y:0,z:0});
  const local=new Map([['anchored',{x:0,y:0,z:0}]]);
  assert.equal(projectWorld(s,800,600,camera,angle,undefined,local)[0].x,400);
  assert.notEqual(projectWorld(s,800,600,camera,angle)[0].x,400);
  setWorldAnchor('anchored',null);
});
test('environment parsing enforces supported ranges',()=>{
  assert.deepEqual(parseEnvironment({background:'#123abc',light:2,haze:1}),{background:'#123abc',light:2,haze:1});
  for(const value of [{background:'red',light:1,haze:0},{background:'#ffffff',light:3,haze:0},{background:'#ffffff',light:1,haze:-1}])assert.throws(()=>parseEnvironment(value));
});
