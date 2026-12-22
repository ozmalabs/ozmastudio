import { admit, type Snapshot } from './aperture.js';
import { compose, type Experience } from './experience.js';
import type { Options, Scene } from './model.js';
import type { Camera as SpatialCamera } from './spatial.js';

/** Compose two independent projections from one admitted, detached snapshot. */
export function compareViews(
  input: Snapshot,
  primary: Experience,
  secondary: Experience,
  options: Options,
  camera?: SpatialCamera,
): { primary: Scene; secondary: Scene; shared: Set<string> } {
  const snapshot = admit(input);
  const primaryScene = compose(snapshot.graph, primary, options, camera);
  const secondaryScene = compose(structuredClone(snapshot.graph), secondary, options);
  const secondaryIds = new Set(secondaryScene.marks.map(mark => mark.node.id));
  return {
    primary: primaryScene,
    secondary: secondaryScene,
    shared: new Set(primaryScene.marks.map(mark => mark.node.id).filter(id => secondaryIds.has(id))),
  };
}
