import test from 'node:test';
import assert from 'node:assert/strict';
import { dependencies } from '../dist/dependencies.js';

const options={width:640,height:480};
const node=id=>({id,label:id,kind:'task'});
test('lays prerequisites left-to-right, keeps parallel links, isolates, loops and identities',()=>{
  const a=node('a'),b=node('b'),c=node('c'),z=node('z');
  const e1={source:'a',target:'b',kind:'requires'},e2={source:'a',target:'b',kind:'parallel'},loop={source:'c',target:'c',kind:'loop'};
  const scene=dependencies({nodes:[a,b,c,z],edges:[e1,e2,loop]},options);
  const mark=id=>scene.marks.find(m=>m.node.id===id);
  assert.ok(mark('a').x<mark('b').x); assert.equal(mark('a').node,a);
  assert.equal(scene.links.length,3); assert.equal(scene.links[0].edge,e1); assert.equal(scene.links[1].edge,e2);
  assert.equal(scene.links[2].from,mark('c')); assert.equal(scene.links[2].to,mark('c')); assert.ok(mark('z'));
});
test('reorders crossed pairs without changing the input sequence',()=>{
  const nodes=['a','b','c','d'].map(node);
  const edges=[{source:'a',target:'d',kind:'x'},{source:'b',target:'c',kind:'x'}];
  const scene=dependencies({nodes,edges},options);
  assert.ok(scene.links.every(link=>link.from.y===link.to.y));
  assert.deepEqual(scene.marks.map(m=>m.node.id),['a','b','c','d']);
});
test('condenses cycles and validates endpoints',()=>{
  const scene=dependencies({nodes:['a','b','c'].map(node),edges:[{source:'a',target:'b',kind:'x'},{source:'b',target:'a',kind:'x'},{source:'b',target:'c',kind:'x'}]},options);
  assert.equal(scene.marks[0].x,scene.marks[1].x); assert.ok(scene.marks[1].x<scene.marks[2].x);
  assert.throws(()=>dependencies({nodes:[node('a')],edges:[{source:'a',target:'missing',kind:'x'}]},options),/endpoint/);
});
test('handles a 10000-node chain without recursion',()=>{
  const nodes=Array.from({length:10000},(_,i)=>node(String(i)));
  const edges=nodes.slice(1).map((n,i)=>({source:String(i),target:n.id,kind:'requires'}));
  const scene=dependencies({nodes,edges},options);
  assert.equal(scene.marks.length,10000); assert.ok(scene.marks[0].x<scene.marks.at(-1).x);
});
