import { admit, type Snapshot } from './aperture.js';
import type { Edge } from './model.js';

export const MAX_TRAVERSAL_VISITS = 4096;
export type Visit = Edge & {
  id: string;
  basis: 'observed' | 'inferred' | 'declared';
  phase: 'started' | 'completed' | 'failed';
  predecessors: string[];
};
export type VisitV2 = Visit & {missingPredecessors: boolean; edgeIndex: number};
type Pins = {
  source: string;
  apertureId: string;
  scope: string;
  generation: number;
  revision: number;
};
export type TraversalV1 = Pins & {schema: 'ozma.traversal/v1'; visits: Visit[]; complete: true};
export type TraversalV2 = Pins & {schema: 'ozma.traversal/v2'; visits: VisitV2[]; complete: boolean};
export type Traversal = TraversalV1 | TraversalV2;

function check(ok: unknown): asserts ok {
  if (!ok) throw Error('Invalid traversal for this snapshot');
}
function exact(value: unknown, keys: string[]): value is Record<string, unknown> {
  return !!value && typeof value === 'object' && !Array.isArray(value) &&
    Object.keys(value).length === keys.length && keys.every(k => Object.hasOwn(value, k));
}
const visitId = (id: unknown): id is string => typeof id === 'string' && /^v[1-9]\d*$/.test(id);
const key = (edge: Edge) => JSON.stringify([edge.source, edge.target, edge.kind]);

/** Validate owner-filtered JSON against one exact, fresh snapshot. No authorization or graph mutation. */
export function bindTraversal(snapshot: Snapshot, value: unknown): Traversal {
  const {source, revision, aperture, graph} = admit(snapshot);
  const {id: apertureId, scope, generation} = aperture;
  check(!aperture.stale && exact(value, ['schema','source','apertureId','scope','generation','revision','visits','complete']) &&
    typeof value.complete === 'boolean' && (value.schema === 'ozma.traversal/v2' ||
      (value.schema === 'ozma.traversal/v1' && value.complete)) && value.source === source &&
    value.apertureId === apertureId && value.scope === scope && value.generation === generation && value.revision === revision &&
    Array.isArray(value.visits) && value.visits.length <= MAX_TRAVERSAL_VISITS);

  const pins = {source, apertureId, scope, generation, revision};
  const result: Traversal = value.schema === 'ozma.traversal/v2'
    ? {...pins, schema: value.schema, complete: value.complete, visits: []}
    : {...pins, schema: value.schema, complete: true, visits: []};
  const fields = ['id','source','target','kind','basis','phase','predecessors'];
  const edges = new Map<string, Edge | null>();
  if (result.schema === 'ozma.traversal/v2') fields.push('missingPredecessors','edgeIndex');
  else for (const edge of graph.edges) {
    const k = key(edge);
    edges.set(k, edges.has(k) ? null : edge);
  }
  const pending = new Map<string, number>();
  for (const item of value.visits) {
    check(exact(item, fields));
    const {id, source, target, kind, basis, phase, predecessors} = item;
    check(visitId(id) && !pending.has(id) && typeof source === 'string' && typeof target === 'string' &&
      typeof kind === 'string' && kind.length && (basis === 'observed' || basis === 'inferred' || basis === 'declared') &&
      (phase === 'started' || phase === 'completed' || phase === 'failed') && Array.isArray(predecessors) &&
      predecessors.length <= 128 && predecessors.length < value.visits.length && predecessors.every(visitId) && new Set(predecessors).size === predecessors.length);
    const visit: Visit = {source, target, kind, id, basis, phase, predecessors: [...predecessors]};
    if (result.schema === 'ozma.traversal/v2') {
      const {missingPredecessors, edgeIndex} = item;
      check(typeof missingPredecessors === 'boolean' && !(result.complete && missingPredecessors) &&
        typeof edgeIndex === 'number' && Number.isSafeInteger(edgeIndex) && edgeIndex >= 0 && edgeIndex < graph.edges.length);
      const edge = graph.edges[edgeIndex];
      check(edge.source === source && edge.target === target && edge.kind === kind);
      result.visits.push({...visit, missingPredecessors, edgeIndex});
    } else {
      check(edges.get(key(visit)));
      result.visits.push(visit);
    }
    pending.set(id, predecessors.length);
  }

  // Check the causal DAG independently of producer display order and domain graph cycles.
  const {visits} = result;
  const successors = new Map<string, string[]>();
  const ready: string[] = [];
  for (const {id, predecessors} of visits) {
    if (!predecessors.length) ready.push(id);
    for (const parent of predecessors) {
      check(pending.has(parent));
      if (!successors.has(parent)) successors.set(parent, []);
      successors.get(parent)!.push(id);
    }
  }
  for (const id of ready) {
    for (const child of successors.get(id) ?? []) {
      const left = pending.get(child)! - 1;
      pending.set(child, left);
      if (!left) ready.push(child);
    }
  }
  check(ready.length === visits.length);
  return result;
}
