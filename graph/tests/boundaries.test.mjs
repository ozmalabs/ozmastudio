import test from 'node:test';
import assert from 'node:assert/strict';
import { hierarchy, paintBoundaries } from '../dist/boundaries.js';

const mark=(id,x,y,r=5)=>({node:{id,label:id,kind:'test'},x,y,r});

test('hierarchy builds ancestor hulls and ignores missing or malformed paths',()=>{
  const marks=[mark('a',0,0),mark('b',20,0),mark('c',50,0)];
  const result=hierarchy(marks,new Map([['a','north/team/one'],['b','north/team/two'],['c','bad//path'],['extra','ignored']]));
  assert.deepEqual(result.map(x=>x.path),['north','north/team','north/team/one','north/team/two']);
  assert.equal(result[0].count,2);
  assert.equal(result[0].depth,1);
  assert.ok(result[0].points.length>=3);
  assert.ok(result[0].points.every(p=>Number.isFinite(p.x)&&Number.isFinite(p.y)));
});

test('hierarchy ignores paths deeper than four levels',()=>{
  assert.deepEqual(hierarchy([mark('a',0,0)],new Map([['a','a/b/c/d/e']])),[]);
});

test('paintBoundaries safely paints a transparent canvas overlay',()=>{
  const calls=[];
  const ctx=new Proxy({save(){calls.push('save')},restore(){calls.push('restore')},beginPath(){},lineTo(){},moveTo(){},closePath(){},fill(){calls.push('fill')},stroke(){},scale(){},fillText(){},}, {set(o,k,v){o[k]=v;return true;}});
  const canvas={width:100,height:100,clientWidth:100,clientHeight:100,getContext:()=>ctx};
  paintBoundaries(canvas,[mark('a',20,20)],new Map([['a','x']]));
  assert.ok(calls.includes('fill'));
  assert.equal(calls[0],'save');
  assert.equal(calls.at(-1),'restore');
});
