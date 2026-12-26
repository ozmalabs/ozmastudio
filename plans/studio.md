# Studio delivery DAG

Canonical Ozagia work packages. Namespace `ozmastudio:delivery`. `Needs` lists
all direct prerequisites. Each row gives the primary output and acceptance test;
apply [architecture](../architecture.md) and [execution rules](../execution.md)
to every row. Roles identify accountability, never grants. ST gates are
independent acceptance tasks. No Simulation IR, S21b or live effects here.

[R00 evidence](../evidence/R00.md) records a manual edit and independent review.
Use the table for this checkout. The [Graph track](graph-experience.md) and
[native status](native-shooter-status.md) cover different deliverables. A pilot
receipt from a separate worktree cannot substitute for the room fixtures or
close an ST gate here.

## ST0 · Freeze questions, authority and evidence

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| R00 | — | done | contracts | In docs/contracts/baseline.md map architecture.md §3 to SDK ab90466 WW0/PW1, exact schemas, owners, mandatory losses and gaps. Verify each cited path and show a counterexample to inferring identity by label. Documentation only. |
| R01 | R00 | planned | fixtures | Create fixtures/room/start.json and actions.jsonl for room-A actors A/B/C, scopes, generations and t1. Include all §3 transitions, forbidden patch lookup and duplicate IDs. Parse offline; no real assets. |
| R02 | R00 | planned | assurance | Write docs/contracts/evidence.md with required receipt fields, privacy exclusions, independent reference method, host budgets and stale/missing failure rules. Reject a pass without observed outcome or clock basis. |
| R03 | R01, R02 | planned | oracle | Author fixtures/room/expected.jsonl and tests/room_oracle.py independently of the reducer. Check per-actor projections, r17→r18→r19, one k1 and zero external effects. Mutate an expected head and ensure rejection. |
| ST0 | R03 | planned | review | Review room inputs against SDK and oracle. Record evidence/ST0.md with exact pins and reproduce the denied reader and lost reply by hand. Block ambiguous effects or an unbounded implementation gap. |

## ST1 · Portable core and local authority

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| C00 | ST0 | planned | integrator | After separate prototype approval, create rust workspace, reserved packages from architecture §2, pinned lock and tests/check.py ID offline entrypoint. Check native plus WASM portable subset and deny sibling workspace dependencies. No build output in Git. |
| C01 | C00 | planned | model | Implement crates/model revision IDs, typed quantities, canonical edit fingerprints and errors. Reject duplicate fields, nonfinite parameters, unknown mandatory features and cross-incarnation aliases. |
| C02 | C01 | planned | core | Implement crates/core typed proposals, immutable transitions, expected-head guards and compensating undo. Replay room trace without I/O; two edits on the same base cannot both advance it. |
| C03 | C01 | planned | security | Implement crates/owner authority adapter with scoped reads, separate disclosure grants, explicit denied/unknown and generation validation. Test empty scope and forged UI caller fields. |
| C04 | C02, C03 | planned | owner | Add crates/owner transactional local journal and receipt lookup. Inject precommit and postcommit crashes, changed k1 payload and expired proof. Recover exactly the oracle head or explicit unknown. |
| C05 | C04 | planned | cli | Implement hosts/cli inspect, edit, reconcile and replay with structured output. Verify scriptable exit states, no GUI dependency and no repeated mutation after dropped reply. |
| ST1 | C05 | planned | review | Run CLI from two fresh processes over copied fixtures. Compare terminal outcomes with the independent oracle and verify restart, invalid journal and inaccessible receipt cases in evidence/ST1.md. |

## ST2 · Multiple encounters, one authority

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| H01 | ST1 | planned | session | Build crates/session live and pinned reads, scoped snapshots, delta sequence and fencing. Drop a delta, rejoin, transfer B→A; stale B cannot write and C retains t1. |
| H02 | ST1 | planned | intent | Implement crates/intent task binding, mandatory constraint checks and optional hints against pinned revisions. Reorder labels and remove a hint without changing operations; refuse unknown must rules. |
| H03 | H01, H02 | planned | host | Add hosts/local loopback test host serving the shared owner through a bounded transport. Deny unauthenticated reads, stale epochs and oversized payloads; never listen on public interfaces. |
| H04 | H03 | planned | native | Build hosts/native room inspector. Select plate, expose target and pending state accessibly, orbit without mutation and observe operator changes. Compare trace with CLI. |
| H05 | H03 | planned | web | Build hosts/web WASM spatial room from the same bindings. Reuse Workshop interaction evidence. Verify withheld patch never reaches browser and lost reply shows uncertainty without duplicate dispatch. |
| H06 | H03 | planned | terminal | Build hosts/tui text and rich-capable inspector via shared operations. Resize and restore a draft, transfer focus and deny a stale write. No assumed graphics or forced VT emulation. |
| H07 | H03 | planned | cli | Bind hosts/cli to live session and take reads. Compare machine output before/after title edit and prove no arbitrary task or external command can be inferred from presentation labels. |
| ST2 | H04, H05, H06, H07 | planned | review | Run S21a concurrently with four clients and one owner. Compare application events, per-role reads, accessible controls and pinned take after disconnect and writer transfer. Record evidence/ST2.md. |

## ST3 · Nested intent, awareness and foveation

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| F01 | ST2 | planned | intent | Extend crates/intent with typed overlapping groups, nested suspensions and return context. Run S8 double interruption, removed target and pinned GO. Reject containment cycles and duplicate invocations. |
| F02 | ST2 | planned | oracle | Create fixtures/aperture full authorised reference and focus-only baseline per foveation.md. Include real zero, missing, forbidden, expired, transient fault and distracting video. Separate detection from diagnosis. |
| F03 | F02 | planned | demand | Implement crates/demand source-side projections and reverse indexes including negative dependencies. Compare cold and warm visits after 10,000 unrelated inserts; hidden clock change must invalidate the permitted summary. |
| F04 | F03 | planned | assurance | Add demand obligations, peripheral subscriptions and optional detail ordering. Drop a grant and inject stale heartbeat during focus churn. Never report verified silence from absence or release private cause. |
| F05 | F01, F04 | planned | performance | Add tests/aperture S8 workload of 1,000 tasks, 5,000 parameters and 100,000 relations. Check parity, stable placement, misses, bytes, visits, cache costs and timing against R02 bounds. |
| ST3 | F05 | planned | review | Review S8/S20 against full reference across hosts. Require healthy progress, zero false-ready and zero leaks, with mandatory work independent of focus. Record evidence/ST3.md. |

## ST4 · Provider foundation and five parallel creative DAGs

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| P01 | ST2 | planned | provider | Define crates/provider descriptors, typed immutable payload references, capability discovery and loss evidence. Validate examples/reveal.json expectations. Reject unknown required semantics, mismatched digest and absent source permission. |
| P02 | P01 | planned | admission | Add provider admission and inert lease test doubles. Exercise denial, revocation, fenced late completion, bounded buffers and provider loss. Label fixture evidence; no real host authority claims. |
| P03 | P01 | planned | timing | Implement crates/model clock segment maps, rational conversion, follow/pin rules and uncertainty bounds. Verify 8 s, frame 200, sample 384000 plus fractional rates, tempo change, seek and invalid span. |
| P04 | P02, P03 | planned | integrator | Freeze provider interfaces, test kit and package dependency pins before splitting lanes. Require standalone loading and all five workspace tests to run with peers absent. Reject direct peer imports. |
| I01 | P04 | planned | image | In workspaces/image implement immutable crop, mask and exposure with revisioned source and colour metadata. S1 checks exact linear reference values from session.md and undo without source changes. |
| I02 | I01 | planned | image | Implement S2 ordered stylus draft and local preview. Exercise missing samples, pressure loss, cancellation and one-operation commit. Predicted points never become authoritative. |
| I03 | I01 | planned | imaging | Implement bounded tiled blur, dependency halo and proof/export paths. Compare full and tiled results at seams and invalidate only relevant regions in S3. Reject stale colour evidence. |
| I04 | I02, I03 | planned | image-test | Run S4–S7 with independent denoise and relative dial declarations, synthetic provider loss and writer handoff. Check alpha, precision, duplicate input, grant revocation and verified derivative. Record evidence/image.md. |
| A01 | P04 | planned | audio | Build workspaces/audio synthetic take, private monitor and bus routing. A lost block yields an incomplete take; no fallback to public output. Test bounds and route removal. |
| A02 | A01 | planned | audio | Add S9 envelope and latency-compensated bounce. Verify 768000 frames per channel and envelope range with impulse offsets. Instrument callback for allocation and blocking work. |
| A03 | A02 | planned | audio-test | Test audio independently with simulated underrun, headless export and altered tempo. Record evidence/audio.md with timing limits and distinguish offline success from real-time qualification. |
| V01 | P04 | planned | video | Build workspaces/video source/program ranges and locked track edit groups. Run S10 12-frame trim to frame 188 and sample 360960; refuse partial trim on locked audio. |
| V02 | V01 | planned | video | Implement proxy/original resolution and OTIO subset report. Compare gap, transition and retime preservation; refuse final render on missing original where fidelity is mandatory. |
| V03 | V02 | planned | video-test | Round-trip an independently authored cut fixture and verify source pins and all losses, including unsupported effects. Record evidence/video.md without claiming general interchange. |
| L01 | P04 | planned | lighting | Implement workspaces/lighting virtual patch, mode, group and two-dimmer cue. Check the S11 40% midpoint, patch change refusal and requested versus observed state. |
| L02 | L01 | planned | lighting | Add isolated preview, armed rehearsal and virtual blackout. Test independent override, expired grants, duplicates, lost clock and no stale command replay. No equipment APIs. |
| L03 | L02 | planned | lighting-test | Inspect inert output ledger across seeks, loops, reconnect, manual GO and stop. Assert zero real outputs and no invented feedback. Record evidence/lighting.md. |
| M01 | P04 | planned | modelling | Build workspaces/model shared arch source, bevel, instances, separate edit scopes and undo. Run S17 topology change and reject stale face references. |
| M02 | M01 | planned | modelling | Add S18 hinge animation and camera. Compare 0°, 45°, 90° plus off-grid sample. Report editable versus baked losses and missing material with native and runtime fixtures. |
| M03 | M01 | planned | spatial | Implement S19 transform and provenance checks on venue registration. Check landmark (1,3,-2) m, 80 mm discrepancy and unitless input refusal. No inferred safety clearance. |
| M04 | M02, M03 | planned | model-test | Compare source, scene and runtime projections with an independent reader; alter bevel after export and survey after registration. Record evidence/model.md including geometry and editability losses. |
| ST4 | I04, A03, V03, L03, M04 | planned | review | Re-run each workspace with others absent, then load all five. Audit provider contracts and mandatory losses against interop.md. Record evidence/ST4.md and block hidden peer dependencies. |

## ST5 · Shared production

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| J01 | ST3, ST4 | planned | production | In crates/production assemble Opening:4 with five immutable contributions and named reveal. Reject mismatched pins and missing required contributions; record author versus provider provenance. |
| J02 | J01 | planned | production | Implement S12 follow/pin edit preview and manifest-bound readiness. Show 480 ms discrepancy, keep approved take unchanged, reject stale clearance and expired clock evidence. |
| J03 | J02 | planned | recovery | Implement bounded prepare/switch/reconcile over inert sinks. Inject partial start, lost reply and host disappearance; verify no false rollback or blind retry. |
| J04 | J01 | planned | controls | Bind an independent fader to four compatible quantities from production.md. Prove safe pickup on 90→10% bank switch, ambiguous focus refusal and immediate release on revocation. |
| ST5 | J03, J04 | planned | review | Rehearse all 16 seconds with concurrent roles, fault injection and a changed downbeat. Compare ledgers and permitted summaries at each boundary. Record evidence/ST5.md. |

## ST6 · Experience projections

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| E01 | ST5 | planned | film | In crates/experience implement S13 pinned cut and accessible renditions. Test frame 199 versus 200 disclosure, backward seek and absent optional effects. Reject a premature caption. |
| E02 | ST5 | planned | interaction | Implement S14 two-switch local authored choice through the existing application transition mechanism. Check waiting, duplicate activation, 9.25→10 s acceptance, pause and reconnect. No simulation framework. |
| E03 | E01, E02 | planned | recording | Implement S15 consented take and two independent cuts, trim 10→8 s. Deny unsupported viewpoints and preserve originals. Editing never reissues inputs or awards progress. |
| E04 | E01, E02 | planned | experience | Plan S16 optional glow/accent in four synthetic rooms and two editions. Verify compatible plan, justified omission, no early onset, seek midpoint, stale trigger and newer local override. |
| ST6 | E03, E04 | planned | review | Compare approved film, interactive experience, recorded take and environment plan against the same references. Audit authority separation and disclosure. Record evidence/ST6.md. |

## ST7 · Independent composition and disposition

| ID | Needs | Status | Owner | Deliverable and acceptance |
|---|---|---|---|---|
| Q01 | ST6 | planned | independent | Freeze public declarations and test inputs before revealing peers. Independently substitute a host, fader and processing provider one at a time. Record required pairing changes; any nonzero count fails. |
| Q02 | ST6 | planned | resilience | Run tests/qualification with resource denial, bounded memory, degraded links, stale approvals and failed provider. Measure full costs and validate supported fallback and safe withdrawal. |
| Q03 | ST6 | planned | sdk-review | Map every candidate to evidence and second domain. In docs/contracts/disposition.md retire redundant proposals or record minimal failing vectors and compatibility gates. No SDK edits or promotions. |
| ST7 | Q01, Q02, Q03 | planned | review | Publish local evidence/ST7.md covering S1–S20 and S21a by host and direction, provider pins, residuals, stop conditions and rehearsed rollback. Explicitly exclude S21b and physical production. |
