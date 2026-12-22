import { admit, type Snapshot } from './aperture.js';
import { compose, type Experience } from './experience.js';
import { changes } from './model.js';
import type { Options, Scene } from './model.js';

/** Admit a detached snapshot before comparing or presenting any of its graph data. */
export function present(input: Snapshot, experience: Experience, options: Options, previous?: Snapshot): { snapshot: Snapshot; scene: Scene; changed: Set<string> } {
  const snapshot = admit(input);
  let before: Snapshot | undefined;
  if (previous) {
    before = admit(previous);
    if (snapshot.source === before.source) {
      if (snapshot.revision < before.revision) throw new Error('Snapshot revision regressed');
      if (snapshot.aperture.id === before.aperture.id && snapshot.aperture.generation < before.aperture.generation) {
        throw new Error('Aperture generation regressed');
      }
      if (snapshot.aperture.id === before.aperture.id && snapshot.aperture.scope === before.aperture.scope &&
          snapshot.aperture.generation === before.aperture.generation &&
          snapshot.revision === before.revision && JSON.stringify(snapshot) !== JSON.stringify(before)) {
        throw new Error('Conflicting snapshots in the same stream');
      }
    }
  }
  const scene = compose(snapshot.graph, experience, options);
  const sameStream = before !== undefined && snapshot.source === before.source &&
    snapshot.aperture.id === before.aperture.id && snapshot.aperture.scope === before.aperture.scope &&
    snapshot.aperture.generation === before.aperture.generation;
  const changed = snapshot.aperture.stale || !sameStream || before?.aperture.stale
    ? new Set<string>()
    : changes(before!.graph, snapshot.graph);
  const visible = new Set(scene.marks.map(mark => mark.node.id));
  return { snapshot, scene, changed: new Set([...changed].filter(id => visible.has(id))) };
}
