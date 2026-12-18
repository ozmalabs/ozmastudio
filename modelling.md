# 3D modelling and animation · the stage arch

The fifth workspace must support making an object from scratch. A viewer that
opens a finished model passes none of these authoring tests. The worked object
is a virtual stage arch with two instances, an animated panel, a camera and a
painted title. The [reveal](production.md) supplies timing. No machinery moves.

## S17 · Edit the source, keep the instances intelligible

**Start.** Model a half arch in metres. Select an edge loop, extrude it, mirror
the half and apply a non-destructive bevel. Place two instances of this shared
source at different stage positions. Assign a UV-mapped title from the image
workspace. The outliner shows both instances and the source they share.

**Decision.** While orbiting, the artist must still know whether they are
selecting objects, faces or control points; which coordinate system a numeric
move uses; and whether the edit changes one instance or both. Moving the left
instance moves only that placement. Increasing the shared bevel affects both.
Making the right instance independent first limits later source edits to the
left. Undo restores the reference relationship, not just the old vertex values.

**Failure.** A face selection is anchored to the source revision and topology.
After remeshing, old face 17 may refer to a different surface. Require a proven
correspondence or mark the selection unresolved. Never reattach paint, a light
or a constraint by coincidental face number. A view-only orbit creates no edit.

**Owner and retest.** Studio owns topology, modifier evaluation, snapping and
undo. Media IR describes sources, derivatives and surviving anchors. Repeat
after reordering the outliner and after a topology change. Only the latter can
require geometric remapping. Check that an unrelated audio bus remains untouched.

## S18 · One rig, three representations

**Start.** Parent a panel to a hinge pivot; animate a local rotation of 0° at
8 s to 90° at 10 s with linear angular interpolation. At 25 fps the test samples
are 0°, 45°, 90° at frames 200, 225, 250. At radius 1 m, the middle point in
the hinge plane is approximately (0.7071, 0.7071) m relative to the pivot.
The film camera frames the moving title; the game camera is free.

| Target | Require | Explicitly test for loss |
|---|---|---|
| Authoring | Native history, shared sources, modifiers, rig controls and external texture revision | Editing a control must still drive the evaluated mesh |
| Film | Composed shot, camera, approved material interpretation, motion samples and colour configuration | A baked cache may reproduce motion without retaining a rig; compare highlights and silhouette under the named renderer |
| Game | Bounded mesh and texture resources, required animation channels and stable interaction target | A sampled animation cannot establish that constraints, collision shapes or game rules survived |

**Failure.** Remove a texture, change the pivot, mirror with negative scale,
or supply an unsupported required material extension. Report each affected
feature. Reject the affected use if mandatory. A visually plausible thumbnail
cannot satisfy an editable-rig request. Preserve the authorised native master.

**Owner and retest.** The exporter reports feature-level evidence; the consumer
checks its use requirements. Evaluate the three poses in source and destination
space, test an intermediate sample, and change the bevel after export. Only
the editable representation must recompute. Check normals, winding, texture
identity and animation interpolation separately. See [format roles](frameworks.md).

## S19 · Place the arch in a venue

**Start.** Compare a designed 2 m opening, a composed USD span of 200 units at
0.01 m/unit and a glTF span of 2 m. Convert a right-handed Z-up source to a
right-handed Y-up destination using `(x,y,z) → (x,z,−y)` after unit conversion.
Source landmark `(100,200,300)` maps to `(1,3,−2)` m. Apply each transform once,
including parent transforms. Preserve the original frame and conversion record.

**Decision.** Place the design in a virtual rig using an explicit registration
between stage and venue frames. A measured opening of 1.92 m differs from the
design by 80 mm. Show both claims with provenance, uncertainty and revision.
An operator can inspect the discrepancy. Never overwrite the observation with
the design or infer that the scenery fits safely.

**Failure.** Remove the registration or substitute unitless STL. Keep a local
preview available; withhold dimensional and alignment claims. A USD fallback
unit is a format interpretation, not proof of what was built. A fixture drawn
in the model confers no permission to patch or drive its physical counterpart.

**Owner and retest.** World Graph owns evidence links to physical identities;
the venue authority validates registration and any operational decision.
Re-register with a changed survey and check that affected overlays become
stale while the approved film shot and game asset stay unchanged.
