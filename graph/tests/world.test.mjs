import {test} from 'node:test';
import assert from 'node:assert/strict';
import {projectWorld,paintWorld} from '../dist/index.js';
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
