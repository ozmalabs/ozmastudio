# Graph experience delivery

This track is independent of the supervised room plan and does not change R00 or claim SDK qualification. The canonical [dependency list](graph-experience.json) is executed by `tools/graph_dag.py` from the Studio root. Requires Python 3.10+, Node 20+ and npm.

```sh
python3 tools/graph_dag.py --through G6 --plan
npm --prefix graph ci --ignore-scripts
python3 tools/graph_dag.py                 # build and test through G4
python3 tools/graph_dag.py --through G6 --consumer ../ozagia
```

`--plan` only lists dependencies. G4 depends on G78 in the current JSON;
the default run therefore includes its prerequisites, beyond the first few
numbered tasks. Use `--through G6 --plan` before a coordinated check and
record both checkout revisions. The G5 and G6 commands run in the consumer.
The synthetic checks do not rerun the two-hour paired qualification.

G0 builds the extracted source. G1 (graph and aperture) and G2 (experience document) are independent. G3 joins them into a revision-aware presentation. G4 runs the complete Studio suite including SVG. G5 verifies the consumer pin and G6 runs the consumer's graph tests. The local runner orders dependencies, rejects unknown references and cycles, and stops at a failed command. It runs the gates serially and never edits a consumer's pin or deploys a host. Install the consumer's web dependencies first for G6. Only run consumer gates against trusted checkouts.

Studio owns the experience document, layout, rendering and change semantics. A host supplies an authorized projection, selects an experience, provides a viewport and routes local interaction. An effect still requires its original owner. Changing a camera or style cannot expand the aperture. A game and a monitoring experience may both take world snapshots as input; this pilot implements no simulation engine.

G7 (bounded history), G8 (observed transitions) and G9 (neighborhood focus) extend G3 independently. G12 adds offline recording replay after G7, G11 adds link animation after G8, and G10 adds graph aggregation after G9. All three branches join at G4. IDs track delivery history; the dependency edges determine execution order.

G13 projects graph geometry through a camera. G14 adjusts aggregation as the user zooms. G15 validates portable presets after the spatial and recording gates. G4 checks that the same presentation document can run against independent data and contains no source authority. The actual snapshot is always supplied by the host.

G16 validates atomic deltas, G17 maps observed transitions to opt-in cues, G18 reads bounded files and G19 exercises the standalone workspace's static asset and data boundaries. Use `graph/tests/browser.mjs` separately for real interaction checks. G19 joins the earlier authoring and semantic zoom branches before G4.

G20 adds opt-in loopback subscriptions to a private owner projection. G21 composes two independent layouts with shared identity. Both depend on the G19 workspace and feed G4. The optional Firefox check exercises live update, paired views and removal of the publisher file.

G22 adds optional WebGL2 node fills. G23 resolves ordered material rules. G24 joins both in the workspace and tests SVG interchange. G25 combines that work with G20 for opt-in camera tracking of observed changes. The [systems review](graph-systems-research.md) covers comparable applications, candidate libraries and performance evaluation.

G26 checks a synthetic benchmark fixture. G27 batches GPU links and indexes screen-space picks. G28 reorders dependency columns. G29 exchanges the primary preset, camera and comparison layout as a workspace. The optional browser suite checks restoration and renders real WebGL pixels for both nodes and links. See [measurements](graph-systems-research.md#first-local-measurement-g26g27) before choosing a renderer.

G30–G31 retain geometry and update changed ranges. G32 and G34 cover observed activity and resumable samples. G33 and G35 add a presentation window and portable camera sequences. G36 adds a depth-tested stage. Run `STUDIO_TEST_GL=1 xvfb-run -a node tests/browser.mjs` from `graph/` with Playwright installed to check actual WebGL drawing, buffer updates and the companion display beyond the Node gates.

G37–G44 extend the publisher, workload presentation, direction, offline composition, quality and receiver hosts. G37's Linux notification tests live in the publisher repository (`tests/test_studio_watch.py`). G42's native shader probe, G43's browser receiver and G44's shared SDK vectors require the optional checks described in the [graph README](../graph/README.md). Passing the local DAG does not certify SDK registration or remote deployment.

G45–G54 add owner-side journal and provider measurements, complete live-source sets, GPU particles, persistent world anchors, regional navigation, environment controls, native offscreen output, SDK registration and a bounded fleet exercise. The DAG checks Studio's side of these interfaces. Run the independent Ozagia cursor, provider and review tests, `scripts/qualify_studio_fleet.py --workers 256`, the SDK language suites and the optional Firefox and EGL checks for cross-host evidence. No production capacity or SDK lifecycle approval is implied.

G55–G62 connect a linked-event journal projection to Studio, chart worker history, add region landmarks and instanced materials, present a native Tk window, and support named scene cuts, measured conditions and portable SDK world views. Check the producer separately with `pytest tests/test_studio_events.py` in Ozagia. Run the Firefox workflow for actual instanced rendering, landmark grouping and view switching.

G63: `python3 graph/bench_gpu.py` uses the planar Studio shaders, 10,000 synthetic points and 60 synchronous camera updates at 800×600. On a GTX 1660 SUPER one run measured 0.059 ms median and 0.071 ms p95. This excludes browser scheduling, graph layout, display and input latency.

G64: after building, `node graph/soak.mjs 300` exercised eight synthetic sources and 256 workers for five minutes. One run observed 1,191 publishing rounds, 1,191 complete frames, 28 clear events and recovery, with peak sampled process RSS 117,088,256 bytes. Concurrent file replacement can also cause a clear. The DAG runs a five-second smoke check. Use longer runs for endurance testing; production capacity remains unqualified.

G65–G72 cover concurrent publication, worker resource histories, direct placement, nested world boundaries, native GPU display, dual presentation windows, event pulses and authored-world interchange. Run Ozagia's cursor, events, feed and worker resource tests separately. Test the SDK draft with `node graph/tests/sdk-interop.mjs /path/to/ozma-sdk` and Firefox with the optional browser suite.

G73: a 1,000-node, 999-edge native window benchmark on the local NVIDIA EGL host measured 36.3 ms median and 40.3 ms p95 across 30 drag events, including scheduling, GPU readback and Tk updates under Xvfb. Firefox reported llvmpipe. Its separate 60-event test measured 5 ms median and p95 from pointer dispatch to the next animation callback. Neither test measures physical display scanout.

G74: `node graph/soak.mjs 7200` supports two hours of synthetic eight-project load, a rotating source outage every 1,200 rounds, recovery assertions and one-minute RSS/heap observations. The DAG runs a short smoke variant. A 120-second run observed 476 complete frames, three clears, one injected outage and one confirmed recovery. Concurrent replacement can still trigger a protective clear after one retry.

G74 two-hour qualification completed and validated for Studio `a085164` and Ozagia `15d0c7ea` with 256 disposable workers across eight synthetic sources/journals. Studio observed 28,558 publishing rounds, 28,577 complete frames, 98 clears, 24 injected source outages with 24 confirmed recoveries, 120 memory observations, peak RSS 117,415,936 bytes and sampled RSS delta +12,148,736 bytes. Ozagia observed 229 journal rounds/samples, projection p95 0.501 s and peak RSS delta +3,072 KiB, with worker transitions from 256 running to zero validated. These are local disposable synthetic workloads, not inference dispatch or a production capacity guarantee.

G75 verifies completed G74 reports. Run `python3 tools/qualify_endurance.py --studio studio.json --journals journals.json --seconds 7200` against the two JSON outputs. The DAG runs offline fixtures only. The verifier checks sample timing, source withdrawals, recoveries, worker transitions and resource values. A positive result describes these disposable exercises only.

G76 keeps the native context and shader programs alive between frames. The 1,000-node, 999-edge native test under Xvfb measured 32.6 ms median and 35.7 ms p95 over 30 pan updates on the NVIDIA EGL host. This is one local sample including frame transfer into Tk.

G77 adds independent 3D camera movement, zoom and orbit to the comparison display. The workspace includes the optional second pose. The browser workflow checks primary isolation and pose restoration. The portable SDK scene format is unchanged.

G78 adds a Linux user service for paired exercises, stricter evidence validation and a self-contained HTML report. The graph gates run synthetic smoke checks and offline unit tests. The long exercise is separate. See [running endurance checks](../graph/README.md#paired-endurance-checks).

For a coordinated change: pass G4, commit Studio, import its distribution with `python3 scripts/studio_graphs.py --update --studio ../ozmastudio` from Ozagia, then run G6 and the browser checks before committing the consumer. The pin and bundled web assets roll back together.
