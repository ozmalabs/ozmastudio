import type { Graph, Node, Edge } from './model.js';
import {resourceFields,type Resources} from './model.js';

export type Snapshot = {
  source: string;
  revision: number;
  aperture: {
    id: string;
    generation: number;
    scope: string;
    omittedNodes: number | null;
    omittedEdges: number | null;
    stale: boolean;
  };
  graph: Graph;
};

const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const safeCount = (value: unknown): value is number => Number.isSafeInteger(value) && (value as number) >= 0;
const text = (value: unknown): value is string => typeof value === 'string' && value.length > 0;
const hasOnly = (value: Record<string, unknown>, allowed: readonly string[]) =>
  Object.keys(value).every(key => allowed.includes(key));

function safeNode(value: unknown): Node {
  if (!record(value) || !hasOnly(value, ['id', 'label', 'kind', 'state', 'group', 'seq', 'detail', 'metrics','resources']) ||
      !text(value.id) || typeof value.label !== 'string' || typeof value.kind !== 'string' ||
      (value.state !== undefined && typeof value.state !== 'string') ||
      (value.group !== undefined && typeof value.group !== 'string') ||
      (value.seq !== undefined && !safeCount(value.seq)) ||
       (value.detail !== undefined && typeof value.detail !== 'string')) throw new Error('Invalid aperture graph node');
  // Detail is intentionally redacted at the aperture boundary.
  const result: Node = { id: value.id, label: value.label, kind: value.kind };
  if (value.state !== undefined) result.state = value.state;
  if (value.group !== undefined) result.group = value.group;
  if (value.seq !== undefined) result.seq = value.seq;
  if(value.resources!==undefined){
    const r=value.resources;
    if(value.kind!=='worker'||!record(r)||!hasOnly(r,resourceFields)||!resourceFields.every(k=>Object.hasOwn(r,k)&&(r[k]===null||safeCount(r[k]))))throw Error('Invalid worker resources');
    result.resources={...r} as Resources;
  }
  if (value.metrics !== undefined) {
    if (!record(value.metrics) || !hasOnly(value.metrics, ['running', 'queued', 'attempts']) ||
        !safeCount(value.metrics.running) || !safeCount(value.metrics.queued) || !safeCount(value.metrics.attempts) ||
        value.metrics.running + value.metrics.queued > value.metrics.attempts) throw new Error('Invalid aperture graph metrics');
    result.metrics = { running: value.metrics.running, queued: value.metrics.queued, attempts: value.metrics.attempts };
  }
  return result;
}

function safeEdge(value: unknown): Edge {
  if (!record(value) || !hasOnly(value, ['source', 'target', 'kind']) ||
      !text(value.source) || !text(value.target) || typeof value.kind !== 'string') throw new Error('Invalid aperture graph edge');
  return { source: value.source, target: value.target, kind: value.kind };
}

/** Validate and detach an already owner-filtered snapshot. This makes no authorization claim. */
export function admit(snapshot: Snapshot): Snapshot {
  const value: unknown = snapshot;
  if (!record(value) || !hasOnly(value, ['source', 'revision', 'aperture', 'graph']) || !text(value.source) || !safeCount(value.revision)) {
    throw new Error('Invalid aperture snapshot provenance');
  }
  const aperture = value.aperture;
  if (!record(aperture) || !hasOnly(aperture, ['id', 'generation', 'scope', 'omittedNodes', 'omittedEdges', 'stale']) ||
      !text(aperture.id) || !safeCount(aperture.generation) || !text(aperture.scope) ||
      !(aperture.omittedNodes === null || safeCount(aperture.omittedNodes)) ||
      !(aperture.omittedEdges === null || safeCount(aperture.omittedEdges)) || typeof aperture.stale !== 'boolean') {
    throw new Error('Invalid aperture provenance');
  }
  const graph = value.graph;
  if (!record(graph) || !hasOnly(graph, ['nodes', 'edges']) || !Array.isArray(graph.nodes) || !Array.isArray(graph.edges)) {
    throw new Error('Invalid aperture graph');
  }
  const nodes = graph.nodes.map(safeNode);
  const ids = new Set<string>();
  for (const node of nodes) {
    if (ids.has(node.id)) throw new Error('Duplicate aperture graph identity');
    ids.add(node.id);
  }
  const edges = graph.edges.map(safeEdge);
  for (const edge of edges) if (!ids.has(edge.source) || !ids.has(edge.target)) throw new Error('Missing aperture graph endpoint');
  return {
    source: value.source,
    revision: value.revision,
    aperture: {
      id: aperture.id,
      generation: aperture.generation,
      scope: aperture.scope,
      omittedNodes: aperture.omittedNodes,
      omittedEdges: aperture.omittedEdges,
      stale: aperture.stale,
    },
    graph: { nodes, edges },
  };
}
