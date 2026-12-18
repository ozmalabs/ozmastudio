# R00 · Shared room contract inventory

Ozagia task `ozmastudio:delivery:R00`, Studio input `04af54e608fc80ebc4ea00c2c45357af9b8a06cb`.
Scope: [architecture §3](../../architecture.md#3-reference-model-and-commit-protocol),
against Ozma SDK `ab904667abf524cd904f78c51938d6ec0d480c9b`. Paths in the
inventory are relative to that SDK snapshot. This is a paper crosswalk; names
such as `editTitle` denote proposed local operations, never registered services.

## Input gates

`docs/world-workspace-plan.md` WW0 asks for a pinned identity/units/authority/
loss crosswalk and rejection of unsupported obligations. This room supplies
one case for that work. PW1 asks for one replayable trace, stable actor/object
bindings, guards and accessible alternatives across presentations. R01 and R03
must supply the trace and independent oracle. The room alone cannot establish
WW0, PW1's other grammars or terminal-source parity, or PW2 live host evidence.

| Key | SDK file and JSON Pointer | Owner, usable meaning and limit |
|---|---|---|
| ID | `spec/schemas/display/application-identity-draft-1.schema.json#/$defs/instance` | Host binds app, host and instance. Window identity cannot identify a plate or prove a principal |
| REF | `spec/schemas/core/storage-reference-v1.schema.json#/properties/selection` | Storage owner resolves authority, collection and item plus head or explicit revision. A head follows changes; resolve a take to immutable source revisions |
| APP | `spec/schemas/display/application-draft-1.schema.json#/properties/state/additionalProperties` | Core declares local versus service slots. Session-shared drafts require an explicit service owner and scope; they are not a third schema enum |
| TASK | `spec/schemas/display/application-draft-1.schema.json#/properties/tasks/additionalProperties` | Application binds exact contract, revision, operation, permissions and confirmation. Labels and hints cannot bind an operation |
| CALL | `spec/schemas/core/service-contract-v1.schema.json#/$defs/operation` | Document owner declares typed input, output, failures, assumptions and guarantees. Name effects explicitly. An edit is never safe to blindly repeat |
| ACT | `spec/schemas/display/interaction-draft-1.schema.json#/oneOf` | Local, invoke, return and fail are distinct. `request_id` correlates one attempt. Interaction `revision` is the application revision; supply the expected document head separately |
| UI | `spec/schemas/display/interface-intent-draft-1.schema.json#/$defs/control` | Presentation host binds activation, target and feedback to the application revision. Offer inspect/select and pending-state feedback in text and spatial hosts |
| RL | `spec/schemas/core/resource-lease-v1.schema.json#/$defs/lease` | Host validates owner, host/lease epochs, task claim, fence, enforcement and expiry for resource use. Neither the resource fence nor a task claim is the draft writer generation |

Use `spec/prose/profiles/world-graph.md` for scoped subject and incarnation,
`spec/prose/core/control.md` for disclosure and `spec/prose/profiles/application-interaction.md`
for invocation, confirmation and recovery. The trusted adapter supplies caller,
session, scope and current grant evidence separately. No identifiers below
confer authority. Keep spatial frames explicit; label unknown coordinates and
withhold alignment claims. Logical title operations need no metric location.

## Outcome oracle for subsequent fixtures

Start at `room-A/r17`, arch `arch-A`, virtual lamp `lamp-A`, title plate
`plate-A` reading `Dusk`. Pin approved `t1` to `r17`. A observes live and
selects privately. B writes draft `d1` at generation 4. C can read only the
approved take. A and C have no technical patch disclosure.

| Step and binding | Required observation | Negative case and owner |
|---|---|---|
| 1 · ID, APP, ACT, UI | A's orbit and selection are local. A screen reader can report the selected target and revision. No head, writer or history change | Host cannot invoke an edit from a view change. If orbit is unavailable preserve inspect/select; do not claim spatial parity |
| 2 · REF, TASK, CALL, ACT, RL | B proposes `editTitle` for plate-A at r17, d1:4, key k1, value Dawn. Owner verifies live grant, base and writer at publication. Atomically publish r18, history and receipt. A sees Dawn; C retains Dusk | Missing required confirmation or expired authority denies a new write. Never publish a provisional title as a confirmed head |
| 3 · ACT, CALL | Drop the successful reply. B sees unknown, then asks the owner for k1 using a fresh request ID. Reconcile to r18. An identical retry returns the prior authorised receipt, even though the original base is now stale | Denied receipt read discloses no outcome. Missing or expired evidence remains unresolved without a second edit |
| 4 · CALL, REF | B reuses k1 with altered content: conflict. New k2 at stale r17: stale base. Both leave r18 unchanged | Bind k1 to the document owner and principal scope, and compare its canonical fingerprint (contract, target, normalised arguments, base and draft generation). A request to another owner using k1 cannot resolve the original receipt or mutate the original document. Never reactivate an old grant |
| 5 · APP, UI, RL | Explicitly grant A editing rights and fence generation 4 before issuing a new generation. Reject late B writes. C cannot edit, inspect d1 or discover patch data through search | Session owner suspends writes if transfer is uncertain. Document owner rechecks at publish; UI visibility and resource leases cannot substitute for permission |
| 6 · REF, TASK, CALL | A uses a new key, current generation, head r18 and exact history entry. Compensating edit yields r19 reading Dusk. r18 survives; t1 still references r17 | Document owner rejects stale undo. No recording, replay, undo or navigation dispatches a physical lamp effect |

**Label collision:** give another plate `plate-B` the same visible title `Dusk`.
Reordering the outliner must leave the `plate-A` target unchanged. A label-only
request is ambiguous and fails without mutation. If `plate-A` is replaced under
the same local name, its new incarnation cannot inherit the old draft or grant.
Never reveal a hidden match to explain a denial.

## Gaps and handoff

- Studio owns the edit fingerprint, durable outcome lookup, transaction boundary,
  writer handoff, ordered delta resync and take manifest. The above schemas alone
  cannot prove atomicity or effect recovery. At C04 inject a crash before commit
  (retain r17 without a successful receipt) and after commit before reply (recover
  r18 exactly once). A torn or invalid journal tail must never invent success;
  withhold the affected outcome until the durable boundary is established.
  Preserve an inert synthetic lamp.
- In the pinned SDK, `$defs.enforcement` occurs twice in the RL source. Strict
  duplicate-key readers must reject that source. RL identifies the intended
  lease boundary only. Record the conflict; do not silently adopt last-key-wins
  behaviour or substitute the SDK graph branch. Require a reviewed replacement
  pin before any lease conformance claim. Local document fixtures need no lease
  execution.
- R01 should encode actor-scoped inputs and the collision as separate cases.
  R02 should require independent scope, event order, before/after head, receipt
  and absence-of-effect evidence. R03 should compare actor projections against
  these outcomes without importing the implementation. A flattened recording
  cannot supply live editability, a new viewpoint or permission to inspect a draft.
