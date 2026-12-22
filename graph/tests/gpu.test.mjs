import test from 'node:test';
import assert from 'node:assert/strict';
import { gpuGeometry, gpuEdgeGeometry } from '../dist/gpu.js';

function canvas(width=400,height=200) { return { getBoundingClientRect: () => ({width,height}) }; }
const options = (extra={}) => ({ color: () => '#abcdef', style: 'stars', camera: {zoom:1,x:0,y:0}, ...extra });
function scene(count=1) { return {width:100,height:100,marks:Array.from({length:count},(_,i)=>({node:{id:`n${i}`,label:`node ${i}`,kind:'x'},x:i%100,y:Math.floor(i/100),r:2})),links:[]}; }

test('GPU geometry matches canvas scale, centered projection and radius clamp', () => {
  const marks = gpuGeometry(canvas(),scene(),options());
  assert.equal(marks.length,1);
  assert.deepEqual([marks[0].mark.x,marks[0].mark.y,marks[0].mark.r],[100,0,4]);
});

test('GPU geometry applies tile radius, camera and highlight dimming', () => {
  const s=scene(2); s.marks[1].x=99;
  const marks=gpuGeometry(canvas(),s,options({style:'tiles',camera:{zoom:2,x:3,y:-4},highlight:new Set(['n1'])}));
  assert.equal(marks.length,0); // Camera puts both outside the visible margin.
  const centered=gpuGeometry(canvas(),s,options({style:'tiles',camera:{zoom:1,x:0,y:0},highlight:new Set(['n1'])}));
  assert.equal(centered[0].mark.r,4);
  assert.equal(centered[0].alpha,.22);
  assert.equal(centered[1].alpha,1);
});

test('GPU geometry handles 10k marks without dropping visible marks', () => {
  const marks=gpuGeometry(canvas(1000,1000),scene(10_000),options({style:'tiles'}));
  assert.equal(marks.length,10_000);
  assert.ok(marks.every(m=>m.mark.r>=1.6&&m.mark.r<=22));
});

test('GPU edge geometry keeps parallel links distinct and matches star curves', () => {
  const s=scene(2); s.marks[0].x=20;s.marks[1].x=80;s.marks[0].y=s.marks[1].y=50;
  s.links=[{from:s.marks[0],to:s.marks[1],edge:{source:'n0',target:'n1',kind:'a'}},
    {from:s.marks[0],to:s.marks[1],edge:{source:'n0',target:'n1',kind:'b'}}];
  const lines=gpuEdgeGeometry(canvas(),s,options({linkColor:k=>k==='a'?'#123456':'#654321'}));
  assert.equal(lines.length,64);
  assert.equal(lines[0].color,'#123456');
  assert.equal(lines[32].color,'#654321');
  assert.ok(lines[0].y!==lines[2].y);
});

test('GPU edge geometry emits path arrowheads and is silent for tiles', () => {
  const s=scene(2);s.marks[0].x=20;s.marks[1].x=80;s.marks[0].y=s.marks[1].y=50;
  s.links=[{from:s.marks[0],to:s.marks[1],edge:{source:'n0',target:'n1',kind:'x'}}];
  const paths=gpuEdgeGeometry(canvas(),s,options({style:'paths'}));
  assert.equal(paths.length,36);
  assert.equal(gpuEdgeGeometry(canvas(),s,options({style:'tiles'})).length,0);
});
