# From existing frameworks to SDK design · review draft

Read with the [source comparison](frameworks.md) and [original candidates](candidates.md).
The following records are local design examples. They neither modify the SDK
nor claim to be OpenUSD, glTF, MPEG-V, OTIO or DAWproject serialisations.

## What the SDK already gives us

Checked against `ozmalabs/ozma-sdk` at [ab90466](https://github.com/ozmalabs/ozma-sdk/tree/ab904667abf524cd904f78c51938d6ec0d480c9b).
The paths below are relative to `spec/` at that revision.

| Existing contract | Consequence for Studio |
|---|---|
| `prose/profiles/media-ir.md` §§ Layers, meshes and scenes; tracks and time | Already describes native assets, topology, scene instances, coordinate systems, timebases, uncertain mappings, lost anchors and translation reporting. Reuse it for 3D and stills |
| `schemas/media/format-v1.schema.json` and `transform-capability-v1.schema.json` | Current transform operation enum covers passthrough, remux, video/audio encoding, colour conversion, tone mapping and subtitle conversion/burn-in. Predicate track kinds are video, audio, subtitle, caption and metadata. A mesh bake or editable rig cannot be advertised as a supported transform here |
| `schemas/display/physical-scene-v1.schema.json` | Viewport and physical display nodes serve a different purpose from an editable 3D scene. Keep a world anchor and asset reference rather than inserting mesh buffers in a widget |
| `prose/profiles/world-graph.md` §§ Geometry and fidelity, hypothetical change to verified outcome | Separate venue observation, proposed rig, virtual placement and output evidence. Record origin, frame, revision and uncertainty |
| `prose/profiles/interface-intent.md` §§ 2–4 and `schemas/display/translation-evidence-v1.schema.json` | Use overlapping groups and explicit predicates. Reuse the evidence *pattern* for feature loss; its display-specific dialects need not describe interchange files |
| `prose/core/temporal-intent.md`, `prose/core/resource-lease.md` and `prose/profiles/application-interaction.md` | Retain admission, scope, revisions, uncertain outcomes and revocation. A musical grid, media clock or scene timeline alone grants no authority |

## Three proposed additions, in order of review

### 1. A use-specific projection report · S4, S10, S15, S17–S19

First try expressing the [example](examples/reveal.json) with existing Storage
and Media translation records. Extend only missing predicates. Bind immutable
source and derivative references, format profile, converter revision, intended
use, required features and per-feature evidence. Report each as preserved,
converted within a stated tolerance, baked, lost or unknown. Bake means a
result survives while a generating relationship may be gone. A feature required
as editable can pass only with evidence of preserved editing behaviour.

Keep authoring sources, derivative payloads and unsupported residuals separately
addressable with their own permissions. A project package may reference many
native formats. Never require every consumer to parse every format. Translate
each dialect at its own boundary; version the supported subset. A new operation
kind requires a reviewed schema revision or companion. Do not smuggle required
meaning through ignored extension data or label geometry as video.

**Counterexample:** the same game mesh satisfies a visual preview and fails a
bevel edit. A flattened image and a rendered audio stem exhibit the same split.
Verify by actually changing a parameter in the source and attempting the same
change in the derivative. A digest alone cannot prove editable equivalence.

### 2. Event relationships and clock evidence · S9–S15, S18

Keep authored marker, conditional trigger, accepted occurrence and historical
observation distinct. A binding names the source revision, occurrence scope,
follow/pin rule, clock identity, origin, rational rate, valid interval and
error bound. Tempo changes require segments. A pause, seek or discontinuity
invalidates earlier scheduling evidence for the affected epoch. Reuse unchanged
mappings elsewhere. A timebase conversion is valid only over the evidenced span.

For the example's zero origins, `seconds = ticks × denominator / numerator`.
The two-second fade follows the occurrence; its start is not globally fixed.
Movie frame 200 is 8 s. A player accepted at 9.25 s reaches the next 4/4 bar
at 10 s. An edit removing two seconds puts the recording at 8 s again, with
a different origin and occurrence identity. Never sort events by bare ticks.

**Counterexample:** editing a fixed cut cannot reconstruct the condition that
allowed the solo to end. Export a selected take with the condition retained as
an external residual. If uncertainty exceeds the receiver's tolerance, withhold
the synchronised effect and explain why. Never round a no-early onset earlier.

### 3. Optional experience contributions · S11–S16

Compare MPEG-V effect, preference and capability fields first. Reference an
external haptic payload where one exists. Add only the unresolved relationship
to an authorised occurrence, spatial frame, acceptable alternative, recovery
policy and evidence of fulfilment. Keep authored, inferred and device-observed
facts separate. An author can permit omission; local permission can always deny.

| Input change | Expected plan or observation |
|---|---|
| Authorised room, valid anchors and timing, compatible provider | Plan the directional glow and record the chosen evidence. An always-disabled resolver fails |
| No screen frame, only a uniform lamp | Omit the glow in this example. No inferred spatial equivalence |
| Seek to 9 s in the film | Recover the midpoint of the two-second linear glow if admitted. Never replay the accent |
| Duplicate trigger in the same epoch | At most one accent for that occurrence; reconcile unknown delivery before any retry |
| User revokes grant and adjusts lamp | Fence old writes. Preserve the newer local value; no unconditional restoration |
| Caption track exposes the name before frame 200 | Reject the affected rendition despite accurate cue timing |

**Ownership:** Studio owns creative constraints; the player or simulator owns
occurrence identity; the local authority owns consent, arbitration and execution.
The example contains no grants. Loading it cannot schedule a physical action.

## Compatibility decision

Freeze producer and consumer declarations before pairing. For each direction
record version, required features, retained source, residuals, result and a
contradictory fixture. Old readers may ignore optional additions only when the
remaining operation is demonstrably valid. Unknown mandatory fields, unsupported
versions and missing evidence withhold the affected operation. A narrowly scoped
failure need not stop independent playback. Repeat after swapping one provider.
Count required pair-specific edits, prompts and configuration: zero permitted.

Retire any proposal expressible by existing contracts. Promote a shared change
only after two domains, independent implementations and reviewed negative cases
demonstrate the need. No runtime, live-device or format compatibility is claimed.
