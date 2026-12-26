# Ozma Studio implementation plan · proposal 1

**Scope:** proposed production stages. For runnable work see the
[Graph workspace](graph/README.md) and [native feasibility record](plans/native-shooter-status.md).
Those pilots do not close the production stages here.
The [canonical Ozagia DAG](plans/studio.md) expands each stage into work
packages. Use its task IDs, dependencies and states for execution; the stage
table here is a roadmap only. See [architecture](architecture.md) and
[execution rules](execution.md). No worker dispatch is authorised by a plan.
Stop at any gate if the design question has been answered. Record a
reproducible SDK limitation as a finding rather than hiding it in a host.

**Target:** author one world and let different participants encounter it as a
workspace, a performance, a film, a game or an operational view. A game is one
interactive experience. It needs no privileged presentation path. **Simulation
IR is deferred and must be developed jointly with Bigville.** Neither a new
simulation engine nor a Game IR is a prerequisite for Studio.

## First useful result: one room, three encounters

Use an invented rehearsal room containing a stage arch, title plate, virtual
lamp and an editable cue. Give them stable identities and a pinned starting
revision. The artist selects the plate in a spatial view. A second operator
changes its title through a terminal inspector. The spatial view updates in
place. A third participant watches the approved take; their title stays pinned
until a new take is selected. Let a reader inspect the lamp and attempt a
denied edit. No real device, continuous world simulation or network service is
needed. This establishes the difference between shared state, a live view and
a recorded experience before adding specialist engines.

**First milestone if authorised:** freeze this trace and its negative cases
in `fixtures/room/`, record the SDK crosswalk in `docs/contracts/`, and write
the expected outcomes before the first Rust code. Include two distinct actors,
one shared object, two revisions, a stale edit, a lost reply, a writer transfer
and a forbidden observation. A reviewer must be able to determine the outcome
of each step without a screenshot or knowledge of the intended host.

## Ownership and reuse

| Boundary | Responsibility |
|---|---|
| Studio Rust core | Application tasks, creative operations, document revisions, drafts, history and accepted take manifests. Share across native, WASM, TUI and CLI. Keep visual layout, device drivers and real-time processing out of the reducer |
| Presentation hosts | Resolve revision-bound interface intent into controls, spatial surfaces and command forms. Keep view state local. Distinguish presentation changes, proposals and confirmed effects |
| SDK | Shared semantics, validation and conformance. Start at `ab90466`; check [existing workspace gates](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/docs/world-workspace-plan.md) before scheduling overlapping work. Use the [Workshop pilot](https://github.com/ozmalabs/ozma-sdk/tree/ab90466/examples/workshop) as a behavioural reference; prove Rust host parity independently |
| World Graph, media and storage owners | Authoritative identity, claims, scoped relationships, asset origins and representations. Studio references these records. Keep the local rehearsal fixture explicitly isolated from physical identities |
| Specialist providers and OzmaOS | Rendering, audio, transport, device access, resource admission and fencing. Validate grants separately from leases. A local fixture may model denial; production claims require actual host evidence |
| Bigville and SDK, with Studio as consumer | Future simulation work. Bigville owns the evolution of its village and validation of proposed actions. Studio cannot decide whether a resident's action occurred |

## Delivery order

Each row names prerequisites, output and a condition that can fail. Independent
branches may run concurrently within admitted resources. No step authorises
publication, physical output or promotion of a candidate SDK contract.

| ID | Requires | Deliver and verify |
|---|---|---|
| ST0 · Contract inventory | — | Produce the room fixture and map each transition to existing Application, Interaction, Interface Intent, Control, Media and World Graph vocabulary. Align with SDK WW0 and PW1. Mark unsupported semantics explicitly. Fail on inferred identity, implicit authority or unspecified loss |
| ST1 · Shared core | ST0 | Implement a local Rust document owner and deterministic replay of authored edits, with a CLI for inspection and commands. Compare expected head, history, receipts and denials. A lost reply followed by reconciliation leaves one edit. Keep old revisions readable |
| ST2 · Independent hosts | ST1 | Present the room through a native inspector, browser WASM spatial view, TUI and CLI. Prove the three-encounter walkthrough. Compare semantic traces, accessible alternatives and writer transfer against PW2 where applicable. A view change emits no application mutation. No host may maintain a second authoritative document |
| ST3 · Nested intent and aperture | ST2 | Run S8 and S20. Add overlapping groups, suspended edits, pinned controls, peripheral fault detection and indexed invalidation. Compare with an independent full authorised reference. A missed inhibit, hidden data crossing the wire or attention degrading compulsory work fails the gate |
| ST4 · Specialist workspaces | ST2 | Build the five thin slices below independently. Publish each capability description and loss report before pairing. Ship no default grab bag of specialist engines. A workspace must open without loading the other four |
| ST5 · Shared production | ST3 + five ST4 slices | Produce the 16-second opening in S12. Pin source and derivative revisions, clock mappings and output permissions. Rehearse the 480 ms disagreement, late acknowledgements and failed admission. The approved take stays intact until the new manifest is accepted |
| ST6 · Experience | ST5 | Exercise S13–S16 using a fixed cut, a local authored choice, a recorded take and optional room-effect plans. The choice is an existing application transition. No general world evolution is implied. Test pause, seek, loop, disclosure, missing capabilities, consent withdrawal and loss of host. No physical actuation |
| ST7 · Independent qualification | ST6 | Freeze declarations and swap a host, fader and processing provider independently. Repeat with constrained memory, degraded links and revoked access. Compare cold setup, steady work and recovery. Publish a local evidence matrix for each supported direction and a rollback procedure. Zero required pair-specific changes |

ST3 and ST4 can proceed in parallel. A blocked specialist slice does not block
other slices. ST5 may rehearse a subset, clearly identified, without passing the
five-way gate. ST0–ST7 have **no Simulation IR dependency**.

### ST4: minimum useful specialist slices

| Slice | Use case and evidence | Stop short of |
|---|---|---|
| Image · S1–S7 | Edit a masked title, cancel and commit a stroke, compare tiled output with a reference, recover after provider loss, export a verified derivative | Complete paint engine and arbitrary plugins |
| Audio · S9 | Route a private synthetic take, automate gain and bounce exactly 768,000 frames per channel. Remove one block and require an incomplete-take report | Live venue routing or unmeasured real-time claims |
| Video · S10 | Assemble picture and sound, ripple-trim 12 frames, preserve source references and reject a locked linked edit | Universal project round-trip |
| Lighting · S11 | Patch two virtual dimmers, preview a fade and distinguish requested from observed output. Scrubbing never sends GO | Physical outputs and venue safety functions |
| 3D · S17–S19 | Author a shared arch, edit an instance, animate its hinge and report what survives in a runtime derivative. Reject stale face anchors and an unregistered venue overlay | Full DCC suite, physics engine or construction approval |

Use [framework research](frameworks.md) to select one provider per experiment.
Preserve native sources. Any shared gap goes through [candidate review](interop.md):
two domains, a failing fixture, a compatible alternative considered, named SDK
owner and independent retest. No private Studio wire format may become the
cross-project contract by accident.

## S21 · One world, multiple experiences

**S21a, included in ST2–ST7:** compare four encounters with the same room.
Record what each can know and change. Repeat with an independently supplied
host after freezing the application's declarations.

| Encounter | Authoritative input | Expected distinction |
|---|---|---|
| First-person exploration | Current room revision and granted actions | Navigation changes local viewpoint; selection refers to the same arch as the inspector |
| Text or management view | Scoped object summaries and available operations | A permitted edit appears in the spatial view. Hidden equipment remains inaccessible, including through search |
| Creative editor | Source asset and editable draft | Editing an instance or shared source has visibly different consequences. Stale writes fail |
| Spectator or film | Approved take and recorded evidence | Viewing, looping or scrubbing never replays real effects. A flat recording offers no invented camera angle |

**S21b, deferred:** repeat with a persistent Bigville village. Compare a human
participant, an agent, a management view and a spectator over the same episode.
Only the world authority may validate actions or reveal their outcomes. A view
that omits a resident cannot erase their commitments. S21a cannot qualify S21b.

## Deferred joint track · Simulation IR

**Entry condition:** Bigville and SDK maintainers agree to a joint design study
using a pinned Bigville scenario and a second, non-game consumer. Until then
record questions only. No schema, evaluator, tick loop, generic actor API,
physics contract, simulation LOD policy or reserved identifiers in Studio.

Bigville `84850d4` already separates resident observations and proposed actions
from world validation, with human, deterministic and Ocelot backends. Begin
there. Do not infer a resident's knowledge from an omniscient world snapshot.

1. **Observe together.** Select an existing recorded episode, such as acquiring
   and eating food. Compare the actor's available information, a spectator's
   projection and the authoritative outcome. Identify gaps in existing SDK
   contracts before proposing any shared abstraction.
2. **Challenge generality.** Pair the village episode with a non-game case such
   as hypothetical venue resource planning. Ask which distinctions about time,
   causality, uncertainty, branching, identity and authority both consumers need.
   Keep resident biology and creative cue rules with their owners.
3. **Test consequential equivalence.** Agree on preserved outcomes before
   comparing different simulation resolutions. Check inventory, obligations,
   causality and observation boundaries. Record where replay requires a capture,
   where divergence is expected and where refinement is unsafe.
4. **Joint decision.** Bigville supplies world evidence, Studio supplies the
   experience traces, SDK owns shared contracts. Decide together whether the
   existing IRs suffice, require extensions or justify Simulation IR. Only then
   plan a separately reviewed prototype and S21b qualification.

## Evidence and stopping rules

Every gate records input revisions, roles, grants, intended decisions, expected
and actual outcomes, residual losses, dependencies visited and reproduction
instructions. Separate design, fixture, independent-host and live evidence.
Include failure cases in every run. Predeclare latency and resource bounds per
host before measuring. Use host admission and isolated data-volume targets;
account for cached work, background observation and cold discovery separately.

Keep the previous qualified reader, source and manifest available. If a new
projection fails, withdraw only the affected capability, reconcile pending
effects and restore the prior approved view where still permitted. Never infer
that rolling back a document reverses an external effect.
