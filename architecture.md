# Studio runtime architecture · proposed decisions

Scope: the [delivery DAG](plans/studio.md). Validate these decisions using local,
invented inputs. Nothing here registers an SDK type. The SDK baseline is
`ab90466`, Ozagia `4f3c1fa7`, Bigville `84850d4` for future discussion only.
The first runtime is a Rust library linked by four thin hosts. The first room
has a single local authority. Concurrent clients connect to that authority;
compiling the core to WASM does not make a browser a second owner.

## 1. Decisions to keep independent

| Question | Owner | Inputs → output | Failure boundary |
|---|---|---|---|
| Which object? | World/asset resolver | scope, entity, incarnation, revision → typed reference | unknown identity stays unresolved; a matching label is insufficient |
| What may happen? | Application core | pinned service contract, task, target, preconditions → typed proposal | unsupported schema or stale target rejected before mutation |
| Who may do it? | Trusted host and resource authority | caller, grants, approved scope, current leases → execution context | view identity and request fields never grant access |
| How to ask? | Interaction resolver | available actions, phase, mandatory rules, capabilities → admissible bindings | no satisfying mapping means explicit unavailability |
| What to calculate? | Demand planner | required distinctions, retained evidence and dependency index → bounded work | missing coverage is unknown; mandatory work cannot be dropped |
| How to compute? | Specialist provider | versioned request, payload references, deadline and fenced resources → derivative and evidence | stale results cannot advance a head |
| What happened? | Owner of each effect | operation key, fingerprint, outcome log → current receipt | missing reply is uncertain; verify before retry |
| What to show? | Each host | authorised snapshot, pending drafts and local view → presentation | rendering never performs a command |

Do not force these into separate services. Keep local calls local. A transport
or provider boundary must preserve the same preconditions and observable results.

## 2. Repository and dependency direction

Proposed Rust workspace under `rust/`. Core modules depend on portable types;
hosts and providers depend inward. Avoid host types, paths, network calls,
wall clocks and device handles in the reducer. Use pinned SDK types where
available; otherwise confine experimental records to Studio. Do not generate
new public IR from these names.

| Path under `rust/` | Contract |
|---|---|
| `crates/model` | Stable IDs and revision references, quantities, rational time, content digests, typed errors, projection evidence. No engine dependency |
| `crates/core` | Pure proposal validation and transition over current state and trusted observations; emit intended changes, never perform external effects |
| `crates/owner` | Serialise publication, journal, reconcile and recover. Trusted adapter supplies principal, clock and grant/lease validators. Reject untrusted context injection |
| `crates/session` | Participant scopes, draft writer generations, pending operations, live and pinned subscriptions, delta gaps and snapshot recovery |
| `crates/intent` and `crates/demand` | Resolve operational rules before optional hints. Plan projection, invalidation and resource requests separately from evaluation |
| `crates/provider` | Immutable capability descriptors, provider lifecycle, payload and result validation. No runtime loading of arbitrary plugins |
| `hosts/{cli,tui,native,web}` | Bind user actions and render projections. Native and web can present rich media. CLI and TUI must work without a graphical shell |
| `workspaces/{image,audio,video,lighting,model}` | Independent optional domain modules. No sibling imports. Exchange only declared assets, events and capabilities through shared contracts |
| `crates/production`, `crates/experience` | Revisioned composition, rehearsal and participant playback. Neither owns device interlocks or world evolution |
| `tests/`, `fixtures/`, `evidence/` at repository root | Independent expected outcomes, synthetic assets, qualification tests and small sanitised evidence records. No machine state, user data or build products |

Keep the root manifest, workspace lockfile and shared exports under one
integrator. Reserve package slots in the scaffold before parallel work. Submit
dependency requests to that owner; no concurrent lockfile writes. A failed or
missing optional provider must leave core and unrelated workspaces usable.

## 3. Reference model and commit protocol

Use different identities for a world entity, an occurrence of an entity, a
document revision, an edit operation, a transport request and a playback epoch.
An asset revision pins bytes and the interpretation used to decode them. A
mutable name such as `latest` is resolved once when accepting a take. Keep
native sources separately addressable from projected derivatives.

**Minimal fixture:** room `room-A`, head `r17`, plate `plate-A` titled `Dusk`,
arch `arch-A`, virtual lamp `lamp-A`, take `t1` pinned to `r17`. Artist A may
inspect and select. Operator B holds draft `d1` generation 4. Viewer C sees
the approved take only. Technical patch details are withheld from A and C.
The journal starts empty; these identifiers are examples, never credentials.

| Input | Expected observable result |
|---|---|
| A orbits and selects the plate | A's view changes, no document mutation or implicit invocation |
| B submits `k1` for `plate-A`, `r17`, `d1:4`, title `Dawn` | Exactly one accepted edit publishes `r18`; A sees `Dawn`, C retains `Dusk` |
| Drop the reply, query as B, then repeat identical request with fresh transport ID | Pending → reconciled `r18`; original receipt returned, no second edit |
| Reuse `k1` with another title, or submit `k2` against `r17` | Reject conflicting reuse or stale base, respectively; no new head |
| Transfer writer to A after an explicit grant and fence generation 4 | B's late message fails; stale UI cannot confer permission. C cannot read the draft or invoke edits |
| A undoes the title with a new key and current generation | `r19` contains `Dusk`. History retains `r18`. Neither undo nor replay sends a lamp command |

The owner serialises validation and publication. Bind a durable key to owner,
principal scope and canonical edit fingerprint (target, normalized arguments,
base, contract, draft generation). First check current permission to learn the
outcome. Resolve a matching prior operation before checking a **new** write's
base. Never return another principal's receipt. Recheck current authority,
resource fences and expected head at publication. Commit the edit, head change,
history and result as one recoverable unit. Publish deltas only after durability.
Test crashes before commit and after commit before reply. Use a transactional
local store or equivalent atomic journal with replay; a torn or invalid tail
must never produce an invented success. Keep native storage behind the owner.

External effects cannot share that atomic boundary. Record intent durably,
submit once to a qualified provider, then reconcile via provider evidence.
If uncertain, block retries until resolved or explicitly reviewed. Expired
lookup evidence is not proof of absence. Playback of a journal is inert.

## 4. Graph, projection and data flow

Use typed edges over common IDs: containment, contribution, reference, temporal
constraint, dependency, temporary suspension and observation. Check containment
and computation cycles independently. Traverse other links with bounded visits.
Preserve a separate running activity instance and return context for each
participant. An observer can have multiple views and zero writers. Restoring a
temporary tool requires a still-valid target, contract, grant and revision.

For every view select the authorised source **before** materialising details.
Compute restricted summaries at an authorised owner. Pin a snapshot revision
and monotonically ordered deltas within an incarnation. On any gap suspend
dependent operations and resynchronise; never infer a missing event from the
last visible value. A new epoch rejects old deltas. Withhold even the existence
of private objects unless a permitted summary expressly covers that fact.

Split control records from large payloads. Resolve demand backwards from each
sink. A region request includes scale, precision, colour and required overlap;
audio uses bounded blocks, video uses source ranges, a scene uses selected
nodes plus material and transform dependencies. Preserve global dependencies
where an operation requires them. Store payloads by immutable digest; scope
the right to resolve a digest separately. Key cached projections by source,
operator and implementation revisions, parameters, scope, relevant evidence,
frame and fidelity. Track negative lookups and retire stale or revoked entries.
Index reverse dependencies. Revalidate downstream only if the distinctions
they use changed; a change of grant matters even when the bytes are identical.

Reserve ongoing obligations first, peripheral observation second, optional
refinement last. No unbounded queues. Drop superseded presentation frames only;
preserve authoritative transitions and required fault history. Backpressure or
stop an incomplete capture explicitly. Hold no host lease merely because a view
exists. A denial or revocation cannot silently select an unsafe fallback.

## 5. Time, rehearsal and experience

An edit references a marker by revision with an explicit follow or pin rule.
Convert through declared clock segments with integer/rational arithmetic, origin,
epoch, validity range, rounding rule and uncertainty. Crossing a tempo change
requires another segment. Distinguish an instantaneous trigger from recoverable
continuous state. The audio callback consumes preadmitted bounded buffers;
no allocation, discovery, blocking I/O or graph queries on that path.

Rehearsal coordinator prepares an immutable manifest. Each participant returns
readiness bound to that manifest, clock mapping, expiry and resources. Switch
only at an accepted boundary with every mandatory participant still admitted.
On partial start, report observed outcomes by participant; do not claim atomic
physical rollback. Prior approved takes remain available subject to grants.
No live outputs in this plan. Use inert, inspectable protocol sinks. No bindings
to public interfaces, equipment, production databases or paid model routes.

A film fixes the cut. A local authored choice uses an ordinary application
transition. A recording may support a new camera only with retained authorised
world evidence. Branching starts a distinct session. **General behaviours,
autonomous world evolution, simulation fidelity and S21b are deferred** to the
joint [Bigville decision](implementation-plan.md#deferred-joint-track--simulation-ir).

## 6. Architectural acceptance

Use the same recorded inputs for a full authorised reference, a naïve focused
view and the proposed incremental view. Compare decisions and leaked data
before performance. Establish tolerances per host before measurement. Separate
cold discovery, steady graph visits, cache maintenance, bandwidth, latency,
memory and missed deadlines. Publish unsupported cases as residuals. For each
candidate contract require an independent second consumer and negative vector;
if existing contracts suffice, retire the proposal. A scoped failure can keep
an unrelated capability usable, but cannot count as a passed gate.
