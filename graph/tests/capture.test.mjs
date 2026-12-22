import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import {encodeCapture, readDocument} from '../dist/index.js';

test('sampled stream round trip: duplicate links, updates, removals and redaction',()=>{
  const source=JSON.parse(readFileSync('examples/observatory.json'));
  source.graph.nodes[0].detail='never export';
  const frames=[{at:1,snapshot:source}];
  assert.equal(readDocument(encodeCapture(frames)).length,1);
  const next=structuredClone(source);next.revision++;
  next.graph.nodes.shift(); next.graph.edges.shift(); next.graph.nodes[0].state='changed';
  next.graph.edges.push(next.graph.edges[0]);
  frames.push({at:2,snapshot:next});
  const text=encodeCapture(frames);
  assert.ok(!text.includes('never export'));
  assert.deepEqual(readDocument(text)[1],frames[1]);
  assert.throws(()=>readDocument(text.replace('"baseRevision":8','"baseRevision":7')));
});
