import test from 'node:test';
import assert from 'node:assert/strict';
import {fixture} from '../bench.mjs';

test('fixture is deterministic synthetic graph with sparse directed parallel edges',()=>{
  const a=fixture(30),b=fixture(30);
  assert.deepEqual(a,b);
  assert.equal(a.source,'synthetic-benchmark-fixture');
  assert.equal(a.graph.nodes.length,30);
  assert.ok(a.graph.edges.length<30*2);
  assert.ok(a.graph.edges.some(e=>a.graph.edges.some(other=>other!==e&&other.source===e.source&&other.target===e.target&&other.kind===e.kind)));
  assert.ok(a.graph.edges.some(e=>e.source!==e.target));
  assert.ok(a.graph.edges.every(e=>e.source.startsWith('synthetic-')&&e.target.startsWith('synthetic-')));
});

test('fixture handles zero and rejects invalid counts',()=>{
  assert.deepEqual(fixture(0).graph,{nodes:[],edges:[]});
  assert.throws(()=>fixture(-1),RangeError);
  assert.throws(()=>fixture(1.5),RangeError);
});
