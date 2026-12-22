import test from 'node:test';
import assert from 'node:assert/strict';
import { readDocument } from '../dist/document.js';

const snapshot = (revision = 1) => ({
  source: 'source', revision,
  aperture: { id: 'aperture', generation: 2, scope: 'scope', omittedNodes: 0, omittedEdges: 0, stale: false },
  graph: { nodes: [{ id: 'n', label: 'Node', kind: 'worker', detail: 'secret' }], edges: [] },
});

test('reads a single admitted snapshot at time zero and redacts details', () => {
  const frames = readDocument(JSON.stringify(snapshot()));
  assert.equal(frames.length, 1);
  assert.equal(frames[0].at, 0);
  assert.equal(frames[0].snapshot.graph.nodes[0].detail, undefined);
});

test('reads an existing v1 recording', () => {
  const doc = { schema: 'ozma.graph-recording/v1', frames: [{ at: 5, snapshot: snapshot() }] };
  assert.equal(readDocument(JSON.stringify(doc))[0].at, 5);
});

test('reads JSONL full snapshot followed by a delta', () => {
  const delta = { source: 'source', apertureId: 'aperture', scope: 'scope', generation: 2,
    baseRevision: 1, revision: 2, upsertNodes: [{ id: 'n', label: 'Changed', kind: 'worker' }],
    removeNodeIds: [], addEdges: [], removeEdges: [] };
  const result = readDocument(`${JSON.stringify({ at: 0, snapshot: snapshot() })}\n${JSON.stringify({ at: 10, delta })}`);
  assert.equal(result.length, 2);
  assert.equal(result[1].snapshot.graph.nodes[0].label, 'Changed');
});

test('rejects malformed captures, invalid timestamps, and JavaScript input', () => {
  assert.throws(() => readDocument('({})'));
  assert.throws(() => readDocument('{"at":-1,"snapshot":{}}'));
  assert.throws(() => readDocument(`${JSON.stringify({ at: 0, snapshot: snapshot() })}\nnot json`));
});
