import { admit, type Snapshot } from './aperture.js';
import { parseUniqueJson } from './unique-json.js';

const SCHEMA = 'ozma.graph-recording/v1';
export const MAX_RECORDING_FRAMES = 10_000;

export type RecordingFrame = { at: number; snapshot: Snapshot };

/** Serialize admitted history frames into a bounded, portable recording. */
export function encodeRecording(frames: readonly RecordingFrame[]): string {
  return JSON.stringify({ schema: SCHEMA, frames: checked(frames) });
}

/** Parse and validate a recording; admission detaches data and strips node detail. */
export function decodeRecording(text: string): RecordingFrame[] {
  const value: unknown = parseUniqueJson(text);
  if (!value || typeof value !== 'object' || Array.isArray(value) ||
      Object.keys(value).some(k => !['schema', 'frames'].includes(k)) ||
      (value as {schema?: unknown}).schema !== SCHEMA || !Array.isArray((value as {frames?: unknown}).frames)) {
    throw new Error('Invalid graph recording');
  }
  return checked((value as {frames: RecordingFrame[]}).frames);
}

function checked(input: readonly RecordingFrame[]): RecordingFrame[] {
  if (!Array.isArray(input) || input.length > MAX_RECORDING_FRAMES) throw new Error('Recording frame count exceeds limit');
  const result: RecordingFrame[] = [];
  let identity: string | undefined;
  let previousAt = -1, revision = -1;
  for (const frame of input) {
    if (!frame || typeof frame !== 'object' || !Number.isSafeInteger(frame.at) || frame.at < 0) throw new Error('Invalid recording timestamp');
    const snapshot = admit(frame.snapshot);
    if (snapshot.aperture.stale) throw new Error('Stale snapshots cannot be recorded');
    const current = JSON.stringify([snapshot.source, snapshot.aperture.id, snapshot.aperture.scope, snapshot.aperture.generation]);
    if (identity !== undefined && identity !== current) throw new Error('Mixed recording scopes');
    if (frame.at < previousAt || snapshot.revision < revision) throw new Error('Recording timestamps or revisions regressed');
    if (snapshot.revision === revision && JSON.stringify(snapshot) !== JSON.stringify(result.at(-1)?.snapshot)) {
      throw new Error('Conflicting recording revision');
    }
    identity = current; previousAt = frame.at; revision = snapshot.revision;
    result.push({ at: frame.at, snapshot });
  }
  return result;
}
