# SDK qualification · paper review

S1–S7 below use the image workspace. [S8–S12](production.md) extend the
same review to nested intent, audio, video, lighting and combined production.
[S13–S16](experience.md) test authored playback, interactive outcomes,
recorded takes and independent fulfilment of effects in the audience's room.
[S17–S19](modelling.md) cover modelling, animation and venue registration.
[S20](aperture.md) tests aperture as a level of detail across all workspaces.
[S21](implementation-plan.md#s21--one-world-multiple-experiences) tests one
room across independent experiences. The persistent village portion and
Simulation IR are deferred for joint work with Bigville.
See [framework research](frameworks.md) for prior art and [IR review](interop.md)
for cross-domain proposals. All compatibility assessments remain provisional.

Baseline [ab90466](https://github.com/ozmalabs/ozma-sdk/tree/ab904667abf524cd904f78c51938d6ec0d480c9b).
**No runtime scenario qualified.** Below, coverage means a published draft
defines the obligation. A gap means the reviewed vocabulary cannot make a
specific distinction across independent endpoints. A service can still carry
a new required profile. Studio owns document meaning and must publish it.
Examples are expected traces; the JSON interaction is a schema example only.

## Reading the evidence

Use [Core](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/reference.md)
and the [World Graph whole-group test](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/world-graph.md#what-a-representation-must-preserve).
For each Graphic Equalisation (GE) decision below, group **all** allowed histories
indistinguishable to that recipient by the deadline. Intersect their acceptable
actions. The chosen action must belong to the intersection. If empty, expose
the missing distinction, change the plan or withhold that claim. Include stale,
redacted and inaccessible evidence. A safe stop cannot pass a required success.

For example, before closing, identical pixels can mean saved, rejected with
the only copy in a draft, or submitted with a lost reply. None justifies an
unconditional “close as saved” across the group. The [owner outcomes](session.md#owner-contract-for-this-trial)
let the artist distinguish safe closure, draft recovery and reconciliation.
Keep the work available while evidence is missing. A read-only wall can group
several denial reasons if all permit only viewing and policy forbids details.

Common contracts, with schema locations used below:

* [Application and Interaction](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/application-interaction.md):
  [application](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/display/application-draft-1.schema.json)
  `state` owners and `tasks` bindings; [interaction](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/display/interaction-draft-1.schema.json)
  `oneOf` local/invoke/return/fail and `$defs.correlation`.
* [Service contracts](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/service-contract.md):
  [descriptor](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/core/service-contract-v1.schema.json)
  `$defs.operation` carries payload schemas, assumptions, guarantees, effects,
  failures and recovery description. Require pinned `profiles` for machine
  interpretation beyond the dialect; `external` requires one. `repeatSafe`
  cannot answer whether an earlier operation took effect.
* [Interface intent §§2–4](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/interface-intent.md):
  [intent](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/display/interface-intent-draft-1.schema.json)
  `$defs.control`, `group`, `rule`; [predicate vocabulary](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/display/interface-predicate-v1.schema.json)
  `predicates[].arguments` and `witness`; [snapshot](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/display/interface-host-snapshot-v1.schema.json)
  `generation`, `capabilities`, `topology`; [resolution](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/display/interface-resolution-v1.schema.json)
  `bindings`, `rules[].witnesses`, `residuals`. Resolve references and inspect
  realized evidence; a string naming a witness proves nothing by itself.

## S1 Portable edit

**Covered:** application binding and correlation. **Studio:** operations,
history, persistence and [destination semantics](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/object-storage.md).
The [portable runtime](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/portable-app-runtime.md)
[schema](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/runtime/portable-app-v1.schema.json)
`$defs.request.operation` offers settings and logging only. Bind the document
service separately; a manifest cannot grant file access.

**Positive.** Reset [D:17](session.md) for each native, WASM, TUI and structured
CLI run. Open read-only first; obtain edit authority separately. Bind task
`crop` to Studio contract `document` revision `1`, operation `crop`, write
permission and explicit Apply. Leave handles in a local slot until invocation.
Illustrative invocation after consent, under a trusted session:

```json
{"schema":"org.ozma.interaction/1","app_id":"studio","revision":"1","kind":"invoke","task":"crop","request_id":"r1","arguments":{"document":"D","base":17,"key":"C","left":100,"top":50,"width":3000,"height":2000}}
```

Owner publishes `[100,3100) × [50,2050)` as head 18. Undo C at 18 → 19,
6000 × 4000. Export 19 to a fresh destination as 1500 × 1000 sRGB PNG,
8 bits/channel, fixed conversion and resampling recipe, no location metadata.
Compare decoded channels exactly for the same pinned deterministic renderer,
profile, extent and ordered history (crop, undo); ignore request IDs and PNG
compression. Verify each receipt against its own bytes. Export adds no entry.

**Negative / GE.** Advance the head to 18 before Apply: the owner rejects
base 17 without a crop. Before retry, show the changed head and retained frame;
require a fresh decision. A shape-valid `local` update to a service slot must
fail binding. Repeat with denied destination: no output, undo still effective.
Retest with hints removed and a lost export reply; CLI exits 5 on uncertainty.

## S2 Pressure stroke

**Covered:** interface cadence, cancellation, preview versus confirmed feedback,
zero-navigation reachability and writer bounds. **Studio:** coordinate mapping,
brush, commit and [recovery](session.md). **Shared gap:** capture completeness.
[InputPen](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/proto/ozma/v1/input.proto)
has phase, display-local coordinates and scalar pressure. [PointerEvent](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/proto/ozma/v1/action.proto)
has optional `pressure_ppt`; `InteractionEvent` can timestamp it. Neither
message establishes a complete ordered contact under a specific binding.
Interaction request correlation covers a different lifetime.

**Positive.** Follow session steps 1–5: captured `(240,120)` → `(100,50)`,
pressure 500 parts per thousand, coverage 0.5, linear result 0.6. Show target,
provisional status and Cancel together throughout. For a future fixture require
visible preview within 32 ms of each acquired sample at 120 Hz on the tablet's
monotonic timeline; report every miss and withhold this mode if unsupported.
This trial threshold is a design choice pending artist evaluation. One owner receipt for K.
**Negative / GE.** Drop event 42: before accepting lift the editor must tell
complete from incomplete even if prediction drew the same edge. Suspend and
recover or abort, zero commits. A hidden Cancel fails even with intact input.
Input profile reviewers: retest [capture vectors](candidates.md#ordered-input)
with a performance recorder; withdraw the proposal if a pinned binding already
proves presence, ordering, termination and generation for both.

## S3 Tile seam

**Covered:** service assumptions and guarantees can require exact input support.
[Media IR](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/media-ir.md)
distinguishes editable layers and flattened appearance. **Studio:** graph order,
cache validity, border math and tolerance. No universal graph scheduler needed.

**Positive.** Render one constant row `0.8` through the [reference mix](design.md#document-and-ownership)
at −1 EV with mask `[0,0,1,1]`, then horizontal three-tap mean, clamp at image
ends. Split after index 1. Request one neighbour on each internal side, trim
to each output. Full and tiled rows must equal `[0.8,2/3,8/15,0.4]` within
`10⁻⁶` absolute per linear channel. Change mask index 2: invalidate mixed index
2 and blurred indices 1–3; source decode and blurred index 0 remain reusable.

**Negative / GE.** Clamping at tile edges produces `0.8,0.4` at the seam.
Before export the renderer needs support and precision evidence; a plausible
thumbnail cannot authorize final reuse. Studio renderer reviewers should
compare multiple splits and a whole-image dependency (invalidate every output).
Where an independent provider supplies support, use S4's boundary.

## S4 Independent denoiser

**Covered:** [media format](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/media-format.md)
distinguishes known, unknown and conflicting facts, capability and ordered
plan. **Shared gap:** [format](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/media/format-v1.schema.json)
`tracks.items.oneOf` has no still branch. [Capability](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/media/transform-capability-v1.schema.json)
`operation` and [plan](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/media/transform-plan-v1.schema.json)
`$defs.Step.operation` exclude denoise; both `$defs.Predicate.track_kind`
exclude stills. Open property names and provider extensions cannot change
those enums or define alpha semantics. Media IR already recognizes stills.

**Positive under candidate.** A scanner and Studio each submit a pinned flat
RGBA region to the same independently declared operation. Resolve identical
precision, ICC identity, alpha and neighbourhood requirements, then verify
output against them. Studio alone reconnects the result to a layer.
**Negative / GE.** Change only straight to associated alpha. Before releasing
pixels the planner must reject that input if the provider accepts straight
only. Matching dimensions and depth are insufficient. Media reviewers: test
[still vectors](candidates.md#still-regions) including an unknown ICC fact and
reject any solution requiring a synthetic video track.

## S5 Unfamiliar dial

**Covered:** intent control `activation`, argument bounds, unit and precision,
focus-sensitive resolution and stale binding retirement. **Shared gap:** snapshot
`capabilities.input` contains strings; `InputWheel.dx/dy` and `PointerEvent.wheel_delta`
do not specify detents, physical sign or scale. Decimal precision alone cannot
choose an increment. **Studio:** target steps, limits and application of edits.

**Positive.** Focus radius at 18 px, range 1–200, step 2 px. One clockwise
detent → 20 px. Show target, value and units before another adjustment. At 199
clamp to 200 and indicate the limit. No document effect until painting. Keep
the binding on panel reflow. **Negative / GE.** Clear focus with radius and EV
eligible. Before accepting movement, let the operator choose once; discard
the ambiguous delta. With a revoked grant retire immediately, even if focus
survives. Input reviewers: repeat [dial vectors](candidates.md#relative-steps)
against audio gain; fail if a device name or repeated prompt determines scale.

## S6 Provider loss

**Covered:** [resource lease](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/resource-lease.md)
[schema](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/schemas/core/resource-lease-v1.schema.json)
`$defs.request`, `claim`, `vector`, `lease`, `renew`, `fence`, `release`,
`reclaim`. **Studio:** checkpoint integrity and publication. **Unresolved:**
deployment must demonstrate enforcement and locality; the schema cannot.

**Positive.** A 16384² RGBA16 source is 2 GiB decoded. Stream bounded tiles.
On A observe 512 MiB, reserve 128, held 192: 192 remain. Request 128 MiB
total memory (`memoryBytes` 112 MiB plus 16 MiB separately retained, per
[reference accounting](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/tools/resource_lease.py)),
500 CPU millis, one process and 64 MiB
storage, TTL 30 s, hard enforcement, other budgets sufficient. Bind owner,
current task claim, workload digest and expected host epoch/revision. Only
the coordinator can grant the full vector. Separately authorize source read,
derived disclosure, route and execution. No GPU or network reservation follows
from `vector`. Reject workloads whose measured peak cannot be bounded.

Lose A after tile 7. Stop accepting A's job generation at the publication owner.
Allow only isolated immutable staging. Recheck the task claim, locality and
grants for B, obtain B's own lease and resume under a new job generation from
authorized, digest-verified final tiles bound to source, recipe, region and
precision. Recompute missing or suspect tiles. Publish once after full coverage
and current owner checks. If A can still write the destination, wait for
confirmed fencing and reconciliation before replacement.

**Negative / GE.** Delay tile 8 from A: reject at assembly. Forbid B's location:
no transfer, retain checkpoint and show Paused before the artist chooses to
wait or cancel. Expiry stops work; keep A charged until a newer host fence
and exact drained release. Then retain 16 MiB until matching reclamation;
require fresh capacity evidence for returned headroom. Host reviewers: inject
lost drain, restart, stale renewal and a 193 MiB request against the original
budget. Require recovery hold or refusal as appropriate; no partial grant.

## S7 Handoff

**Covered:** World Graph subject versus representation, interface intent §4,
snapshot generation and resolution binding owners. **Studio:** session authority
and atomic writer transition. A resolution is evidence of a plan; authority
must be checked independently by the effect owner.

**Positive.** Between contacts share an uncommitted exposure draft S on D:17
with authorized desktop V. Tablet T holds generation 4. A trusted wall sees
only the approved composite. On explicit transfer, suspend input, settle any
pending operation, checkpoint S, invalidate 4 at the commit authority, then
issue 5 to V after grants and realized feedback pass. During the gap permit
zero writers only while suspended. V sees the same EV and target at its own
zoom. T observes if permitted. No edit until V applies. For a submitted stroke
use [session steps 5–7](session.md) instead.

**Negative / GE.** Partition T before retirement is confirmed. V must see
Waiting before attempting Apply. Never infer transfer from a moved control.
Reject delayed generation 4 on reconnect, discard held input and require
release. On audience change hide restricted wall content immediately. Session
reviewers: race both submissions and change wall trust; demand at most one
entry, no disclosure and no document change from reflow.

## Independent composition experiment

Freeze two consumers per candidate and their declarations, policies and
fixtures. A separate author sees only shared contracts and publishes a new
provider. Reveal peers after recording revisions. Run compatible, incompatible,
ambiguous and revoked cases. Count required pair-specific edits to code,
configuration, instructions, mappings, generated translators and prompts:
**zero**. A vocabulary change starts a new trial. Record selected bindings,
reasons, evidence age, observable actions, residuals and effect counts.

Repeat unchanged, then change one dependency. Expect zero repeated discovery,
negotiations or settled questions anywhere in the chain while evidence holds.
Still enforce current grants, preconditions and one-shot consent. Use existing
feedback; repair only invalidated choices. Compare direct safe owner checks
with preflight, and retained tiles with recomputation. Count inquiries, bytes,
peak and retained memory, waiting, recovery and upkeep by participant through
release. Remove prediction to test feedback contribution; remove the halo to
test correctness. Keep the existing arrangement in the comparison.

Future trials must record hardware, workload, sample cadence, clock and
feedback deadline in advance; measure missed samples, input-to-visible latency,
commit delay, resource peaks and verified output. Observe operators recovering
from the negative cases with accessible alternatives. No measurements,
independent implementations or human trials are reported here.
