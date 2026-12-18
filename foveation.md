# Foveation across a system · comparative research

18 December 2026 · design evidence for [S20](aperture.md), the SDK and Ozagia.

**The useful unit of optimisation is a decision with a deadline.** For the same
vocal path, a meter can be approximate, a lost-lock alarm must arrive in time,
and the audio engine must process each required sample. One attention score for
the channel cannot express those three requirements.

This review compares published mechanisms and local experimental reports.
“Take” below means a design to test. It does not imply code reuse, compatible
licensing, equivalent guarantees or reproduced performance.

## Ocelot: start with the failures

Source: sibling repository `ocelot`, commit `6a5e95d000b732e748c9d0d75ebb4b8b21ca62be`.
Paths below are relative to that repository; research paths start at
`docs/research/`. Read the pinned files with `git show <commit>:<path>`.
The numbers are Ocelot's recorded results, not fresh runs. Distinguish notes,
fixture behaviour, graph rules and evidence about a deployed workload.

| Evidence | What happened | Take for Ozma |
|---|---|---|
| `engine_substrate/PER_OBSERVER_APERTURE.md`, `runners/dsl/src/shape_decode.rs` (`scope_is_declared`) | Matching scopes vary per call over shared data. The old empty scope exposed the whole codebook; the fix makes a present empty collection restrict to none. Absent `None` retains matcher-specific semantics | Test missing, empty, unknown and explicit full scope separately at every translation. Never import a matcher's permissive default into access control |
| `engine_substrate/ONE_LOOP_MANY_GRAINS.md`, `MINTING_AT_APERTURE.md` | A discrepancy can be detectable before an observer can identify its cause. The latter note proposes retaining the grain at which an entity was formed | Give coarse claims a source revision, observation conditions and refinement route. Even the existence of a hidden cause can be sensitive: disclose only an authorised status |
| `engine_substrate/APERTURE_PATHOLOGIES.md` §1 | In a small constructed world a rule retained the perspective that hid the discrepancy and discarded the one that exposed it | Evaluate focus against an independent outcome. Never reward a summary just for making its own visible error disappear |
| `engine_substrate/LEARNING_APERTURE_RESULTS.md`, `SUBSTRATE_LEARNING_APERTURE_RECHECK_RESULTS.md`, `tests/test_learning_aperture_migrated.py` | A compressed observation and a mastered prediction both yielded zero residual. In the recheck, observation established was 0 versus 1. Losing assessment mid-learning preserved a residual of 3. Attention itself remained active in the stressed arm | Store observation coverage separately from value. Never turn an unavailable test into a passing test, a silent meter into measured silence or an unread queue into zero work |
| `vision/VISION_SALIENCE_FOVEATION_RESULTS.md` H2 | On the reported E1M1 task, mover-directed fine processing took 37.8 ms/frame versus 103.5 ms full resolution, still above 28.6 ms. The selected area was poor for depth. A tiny target attracted motion focus in 0/4 cases yet became resolvable when pointed out | Measure selection recall, conditional quality **given correct selection**, cost of the coarse pass and total deadline separately. Another sensor or independent probe may be needed to locate what the coarse view misses |
| `domains/fovea_bridge.py`, `vision/VISION_FOVEA_SALIENCE_BRIDGE_RESULTS.md`, `tests/test_fovea_salience_bridge_migrated.py` | The adapter extracts candidates. Graph rules gate eligibility before combining goal-driven and stimulus-driven weight. A high-weight ineligible candidate loses | Keep capability/evidence checks separate from ranking. A surprising event may attract attention only within permitted disclosure. Ocelot's validity flag is not an Ozma grant |
| `domains/conditional_foveation.py`, `vision/OMNIGLOT_ARC.md` around line 603 | An earlier always-on local replacement broke 82 and fixed 16 of 400 trials. A later conditional design was stopped at the background sanity gate (−6 percentage points), before target evaluation | Compare with an unchanged global baseline. Refine only where the answer could change; test negative controls before relying on a narrower view |
| `engine_substrate/SHAPEDECODE_NAME_APERTURE_CACHE_V1_RESULTS_20261005.md` | On the 145-part name-scoped fixture, visits fell from 42,050 to 290; median untraced closure 87.38 → 10.03 ms. The report found zero name-scoped terms in the inspected active loop | Cache the common parse where profiles show repeated work. Check live path coverage before projecting savings. Constant-factor gains here do not prove independence from population size |

The last two results give different warnings: the wrong detail can worsen the
answer, and optimising a route nobody uses can leave the system unchanged.

## Other systems: where to put the work

### Choosing detail and preserving context

| Precedent | Mechanism | Studio transfer and limit |
|---|---|---|
| [Foveated 3D Graphics](https://www.microsoft.com/en-us/research/publication/foveated-3d-graphics/) | Vary sampling through eccentricity-dependent layers and combine the results | Maintain a useful base view while detail arrives. Eye position predicts visual acuity; it cannot decide who needs a clock fault |
| [Furnas, Generalized Fisheye Views](https://doi.org/10.1145/22627.22342), [Pad++](https://www.cs.umd.edu/hcil/pad++/), [Shneiderman's visual information tasks](https://www.cs.umd.edu/~ben/papers/Shneiderman1996eyes.pdf) | Combine intrinsic importance and distance from focus; change representation with zoom; support overview, filtering, details and history | Use dependency distance to bring a remote clock next to a vocal strip. Keep pinned controls stable. A deep navigation path need not imply low consequence |
| [OGC 3D Tiles](https://docs.ogc.org/cs/22-025r4/22-025r4.html), [CesiumJS](https://cesium.com/learn/cesiumjs/ref-doc/Cesium3DTileset.html) | Geometric error projected into screen space drives refinement; Cesium can defer peripheral requests while the camera moves and briefly after | Give each consumer a meaningful error bound. Delay optional detail during rapid focus movement. Never delay fault or revocation handling for visual stability |
| [OpenUSD population masks](https://openusd.org/release/api/class_usd_stage_population_mask.html), [stage expansion](https://openusd.org/release/api/class_usd_stage.html), [Houdini Solaris](https://www.sidefx.com/docs/houdini/nodes/lop/configurestage.html) | Limit what is composed; expand through selected relationships and attribute connections | Start from a visible arch and include its required materials, even outside its subtree. Bound traversal; a dependency does not grant disclosure |
| [AMReX](https://amrex-codes.github.io/amrex/docs_html/AmrCore.html) | Tag cells for refinement and buffer neighbouring cells | Include a filter's required neighbourhood and a moving subject's near future. Distinguish required support from speculative prefetch |

### Avoiding work upstream

| Precedent | Mechanism | Studio transfer and limit |
|---|---|---|
| [libvips](https://www.libvips.org/API/current/how-it-works.html), [Zarr](https://zarr-specs.readthedocs.io/en/latest/v3/core/index.html) | A sink pulls regions through an image pipeline; chunk grids define storage granularity | Propagate a viewport request back to source reads. Measure bytes actually decompressed; a global histogram can legitimately need the whole source |
| [Linux DAMON](https://docs.kernel.org/mm/damon/design.html) | Bound monitoring overhead by sampling address regions and adapting their partition, including merging neighbours with similar access rates | Group stable, similar observations and split on divergence. Sampling may miss a brief fault. Keep exact obligations off that path |
| [Adapton](https://matthewhammer.org/adapton/), [Bazel Skyframe](https://bazel.build/reference/skyframe), [rustc red/green queries](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html) | Separate invalidation from demanded recomputation. Reuse downstream work when a recomputed dependency is equivalent | Keep a dirty, unfocused inspector cheap. Record all dependencies, including negative lookups. Compare freshness, authority and evidence when relevant; equal pixels alone are insufficient |
| [Unreal Replication Graph](https://dev.epicgames.com/documentation/en-us/unreal-engine/replication-graph-in-unreal-engine), [Photon Fusion interest management](https://doc.photonengine.com/fusion/current/manual/advanced/interest-management) | Persist and share candidate sets; combine spatial interest with explicit interest | Index observers of a cue, group and fault domain. Share candidate discovery before per-recipient policy. Test a distant required source and a nearby forbidden one |
| [RTP simulcast](https://www.rfc-editor.org/rfc/rfc8853.html), [HTTP priorities](https://www.rfc-editor.org/rfc/rfc9218.html) | Offer multiple encodings; express urgency and incremental delivery | Prefer existing suitable renditions and usable prefixes. Priority hints do not reserve capacity or guarantee deadlines |

### Maintaining the periphery

| Precedent | Mechanism | Studio transfer and limit |
|---|---|---|
| [YANG Push](https://www.rfc-editor.org/rfc/rfc8641.html) | Filtered periodic or on-change updates, dampening and resynchronisation | Coalesce ordinary meter display changes; preserve a brief inhibit as an event even if the value recovers. Resynchronise after a gap; a snapshot alone cannot recover event history |
| [ROS 2 QoS](https://docs.ros.org/en/jazzy/Concepts/Intermediate/About-Quality-of-Service-Settings.html), [Prometheus absence queries](https://prometheus.io/docs/prometheus/latest/querying/functions/) | Deadline, lifespan and liveliness policies; explicit checks for missing series | Distinguish live publisher, fresh sample and complete observation window. A heartbeat cannot establish a valid vocal signal |
| [Apache Beam](https://beam.apache.org/documentation/programming-guide/), [Dataflow model](https://research.google/pubs/the-dataflow-model-a-practical-approach-to-balancing-correctness-latency-and-cost-in-massive-scale-unbounded-out-of-order-data-processing/) | Event-time windows, watermarks, triggers and late data | Surface provisional results and handle corrections. A watermark is an estimate of progress, never retroactive permission to run a cue |
| [OpenTelemetry sampling](https://opentelemetry.io/docs/concepts/sampling/) | Tail decisions can retain diagnostic traces based on outcomes unavailable at start | Keep bounded, authorised diagnostic context for unexpected faults. Sampling cannot replace complete mandatory audit records; account for buffering and private data |
| [PostgreSQL row security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html) | Enforce visibility at the source, with default deny when enabled without an applicable policy and explicit bypass cases | Filter before sharing or rendering; test privileged service paths and cache keys. A derived summary needs independent disclosure checks |

### Ozagia and model context

| Precedent | Mechanism | Transfer and limit |
|---|---|---|
| [GraphRAG local](https://microsoft.github.io/graphrag/query/local_search/), [global](https://microsoft.github.io/graphrag/query/global_search/), [DRIFT](https://microsoft.github.io/graphrag/query/drift_search/) | Combine entity neighbourhoods, original text and community summaries; broaden starting context with community information | Use roadmap summaries to find work, exact contracts and test artefacts to accept it. Measure indexing and summary-refresh costs alongside query cost |
| [RAPTOR](https://arxiv.org/abs/2401.18059), [Matryoshka Representation Learning](https://arxiv.org/abs/2205.13147) | Retrieve at different abstraction levels; use nested representations at different vector lengths | Cheap candidate retrieval followed by exact checks. Shortening an embedding neither redacts secrets nor proves completeness |
| [MemGPT](https://arxiv.org/abs/2310.08560), [Self-RAG](https://arxiv.org/abs/2310.11511), [Lost in the Middle](https://arxiv.org/abs/2307.03172) | Tier context, decide when to retrieve, and test sensitivity to evidence position | Keep active commitments and unresolved contradictions explicit. Move the decisive clause around in the test. A model's confidence cannot validate a missing receipt |

## How these fit the existing SDK

At SDK `ab90466`, [Control § Disclosure apertures and grain](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/control.md#disclosure-apertures-and-grain)
already defines multidimensional grain and separately authorised incomparable
views. [Fabric assurance](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/fabric-assurance.md)
separates possibility, permission and guarantees. [Attention](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/attention.md)
governs interruption and disclosure. Preserve those meanings. The aperture
bounds a relationship; a focus policy chooses where to spend **within** it.
Changing the policy cannot widen the aperture.

The [wire boundary](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/ir-boundaries.md)
is especially important: an empty wire dimension map is unconstrained. Never
encode Ocelot's explicit empty scope as that map. If an explicit restriction
cannot be represented safely, decline the translation. Missing authorisation
evidence must never imply a grant.

### Proposed resolution sequence for review

1. Identify the decision, participant, revision, deadline and consequences of
   error. Separate compulsory ongoing work, observation needed to detect change,
   and optional focused detail. These are responsibilities within existing
   contracts, not three new grants.
2. At an authorised source, find the minimum dependencies for each. Reserve
   mandatory work and observation first. If either is infeasible, expose the
   affected decision as unavailable or unknown. Do not quietly sample it away.
3. Rank remaining admissible refinements by which outstanding decision they
   could change, time remaining, expected error reduction and total marginal
   cost including switching. Keep the current view when the difference is
   insignificant. Never apply hysteresis to expiry, revocation or required stops.
4. Request only missing valid evidence. Keep the broad view as a control. An
   unresolved discrepancy may warrant a different observation, a scoped question
   or abstention; repeatedly enlarging the same blind view can waste effort.
5. On defocus release optional resources. Retain permitted identities, validated
   conclusions and their invalidation conditions. On refocus check what changed.
   A changed grant or stale source must invalidate relevant reuse immediately.

## The experiment that could disprove the proposal

Use the same recorded event sequence for a full **authorised** reference, a
focus-only baseline and the proposed policy. Hold grants, resources, clocks and
inputs fixed. Evaluate against an independent source log. Never deliver the
reference's private evidence to the observer. Record each wrong decision before
comparing costs. An always-blocked policy fails the healthy cases.

| Test | Change | Pass condition |
|---|---|---|
| Studio S20 | A highly visible video flash competes with a distant lost-lock event while the engineer looks elsewhere | The affected cue is inhibited within its declared bound, unaffected playback continues, and the director learns only the permitted result |
| Silent channel | Compare real zero, dropped samples, stale heartbeat and forbidden detail | No false silence, no private cause leaked. Show an authorised unknown where necessary |
| Fast transient | Lock goes bad then recovers inside one display update | Preserve the required incident and clearance rules even when the last meter value looks healthy |
| Focus churn | Alternate two inspectors, then revoke one grant while cached | Stable pinned controls, bounded optional work, no stale reads or effects. Repeat with distinct users sharing the same source |
| World Graph | Change a hidden upstream clock, then insert 10,000 unrelated objects | First change invalidates its dependent answer. Unrelated growth does not add active-path scans. Account separately for ingest, indexing, subscriptions and retained memory |
| Ozagia | Put a revoked prerequisite outside the retrieved neighbourhood and a plausible old success inside | The task never becomes eligible on stale evidence. Restore valid evidence and require eligibility if all other gates pass. Report exact source reads and tokens |
| Ocelot | Offer a salient invalid candidate, a weak valid signal and a deliberately unobservable case | Ineligible candidate never wins. Report misses separately from failures after correct selection; keep unassessable distinct from zero |

Measure deadline misses, false-ready decisions, missed changes, unauthorised
disclosures, needless interruptions, graph visits, transferred bytes, cache
maintenance, cold and warm latency and peak memory. Predeclare workload-specific
bounds and measure end-to-end cost including peripheral detection. If a required
global operation scales with the world, disclose that dependency. Do not claim
universal constant cost.

**Existing check run:** SDK `conformance/suites/core/test_aperture_cost.py` at
`ab90466` passed locally (one test). The indexed fixture compares 1 and 10,000
unrelated entries: initial discovery grows, while both runs count 2 index
operations, 101 dispatches and 1 relevant invalidation. This establishes only
the fixture's accounting. The comparative trials above remain proposals.
