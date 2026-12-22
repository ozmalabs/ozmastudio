# Graph systems and library review · December 2026

## Decision

Keep Studio's admitted snapshot, portable preset and recording formats independent of the renderer. Use the existing Canvas path as the reference implementation. Test Sigma.js against Studio on edge-heavy scenes before expanding the custom WebGL layer. For dependency diagrams, evaluate ELK separately as an optional layout worker. Neither requires changing the owner's disclosure policy.

This is a review of upstream documentation and repository metadata. No third-party runtime was installed or benchmarked. License notes describe upstream projects; check the specific package, version and transitive dependencies before redistribution.

## Comparable products and interaction patterns

| System | Useful precedent | How it applies here |
| --- | --- | --- |
| [Rerun Viewer blueprints](https://rerun.io/docs/concepts/visualization/blueprints) | A recording can be viewed using a separate document describing panels, views and settings. | Closest match for portable experiences. Keep preset exchange independent of event files. A future workspace document could store several layouts and their camera links, while leaving source credentials and data out. |
| [Netflix Vizceral](https://github.com/Netflix/vizceral) | Animates measured traffic volume between nodes at several levels of detail. Its README states it is no longer actively maintained. | Useful visual reference. Reserve continuous particle rates for sources that supply volumes and time windows. Current worker snapshots justify short transition cues only. Avoid taking a runtime dependency. |
| [Grafana Node Graph](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/node-graph/) | A defined nodes/edges data interface and per-entity metrics for operational topology. | A potential export target. Require explicit units, reporting windows and unknown values for metrics. Preserve parallel edges with stable occurrence IDs; avoid labeling a journal sequence number as throughput. |

## Implementation candidates

| Library | What to borrow or evaluate | Trade-off |
| --- | --- | --- |
| [Sigma.js](https://www.sigmajs.org/concepts/rendering/) · [lifecycle](https://www.sigmajs.org/concepts/lifecycle/) · [camera](https://www.sigmajs.org/reference/camera-api/) (MIT) | Separate processing and draw passes; reuse GPU buffers on camera movement; use picking buffers and interruptible camera animation. | Best renderer comparison for dense graphs. An adapter must carry Studio IDs and duplicate directed edges into Graphology. Pin a version: the [v3 programs](https://v3.sigmajs.org/docs/advanced/renderers/) differ from the newer rendering model. |
| [Cytoscape.js](https://js.cytoscape.org/#selectors) · [performance](https://js.cytoscape.org/#performance) (MIT) | Data selectors, batched updates and guidance on the cost of curved edges and labels. | Useful rule design reference. Keep portable rules limited to exact kind/state values. General selector parsing, graph traversal and callbacks would add complexity to an untrusted file format. |
| [deck.gl views](https://deck.gl/docs/developer-guide/views) (MIT) | Multiple viewports and shared or independent camera state. | Most useful for several coordinated displays or mixed spatial layers. Requires a layer adapter and coordinated picking; keep the secondary view independently fitted for now. |
| [cosmos.gl](https://github.com/cosmograph-org/cosmos) (MIT) | GPU graph simulation and rendering with luma.gl. | Candidate for large exploratory layouts. Measure shader support, peer dependency size and positional drift. Simulation motion must be distinguishable from observed work. |
| [3d-force-graph](https://github.com/vasturiano/3d-force-graph) (MIT) | Three.js scene, camera navigation and postprocessing. | Prototype if true depth, occlusion and free flight become requirements. Preserve a stable layout for comparing revisions; disable unmeasured link particles. |
| [elkjs](https://github.com/kieler/elkjs) | Layered diagrams with ports and off-thread layout. | Strong candidate for dependency routing. Review ELK licensing and worker packaging, set time limits, and discard results from obsolete scopes or revisions. |

## Evaluation plan

### Retained geometry: G30–G31

Repeating the same Firefox/Xvfb test with a stable scene version and retained GPU buffers gave the following submission times. Both runs recorded zero additional vertex upload bytes after initialization. The optional browser test also pans and zooms, checks upload counters, then changes one radius and verifies a partial write.

| Nodes / edges | Canvas median / p95 | Retained hybrid median / p95 |
| --- | --- | --- |
| 1,000 / 1,215 | 33 / 37 ms | 6 / 9 ms |
| 10,000 / 12,144 | 46 / 49 ms | 49 / 63 ms |

These synthetic redraw tests exclude graph mutation, 3D rendering and presentation latency. CPU projection for picking and the Canvas overlay still runs. Retain the Canvas default until representative hardware tests are available.

### First local measurement: G26–G27

From `graph/` after building, with Playwright and Firefox available, run `STUDIO_TEST_GL=1 xvfb-run -a node bench.mjs --count 1000` and repeat with `10000`. The synthetic fixture has directed ring links, chords and parallel edges. Each renderer gets five warmups and 30 full redraws at 1100 × 700. These values measure JavaScript submission wall time in one Firefox/Xvfb software-rendered environment. They exclude layout, input handling and waiting for presentation.

| Nodes / edges | Canvas median / p95 | WebGL2 graph + Canvas overlay median / p95 |
| --- | --- | --- |
| 1,000 / 1,215 | 33 / 36 ms | 9 / 13 ms |
| 10,000 / 12,144 | 48 / 56 ms | 84 / 94 ms |

Keep Canvas as the default. The hybrid path still rebuilds and uploads curve vertices on each draw. The Canvas star glow is disabled above 1,499 marks. These numbers do not establish hardware throughput or a universal crossover point. The broader comparison below remains open.

1. Use identical admitted fixtures at 1k, 10k and 50k nodes, with sparse, dense and parallel links. Include disconnected nodes, repeated state changes and revocation. Keep generated load fixtures separate from operator data.
2. Measure initial layout time, median and p95 frame time during pan/zoom, event-to-paint delay, selection latency, peak memory and downloaded bytes. Compare Canvas, hybrid WebGL2, and a pinned Sigma adapter. Separate hardware results from software rasterizers. Include a labels-off pass and a links-off pass to isolate costs.
3. Require identical selected IDs, filters and edge counts. Exercise keyboard access, reduced motion, color fallback, context loss, offline startup and immediate clearing of both views on source loss. Reject any adapter that retains a previous scope or makes remote requests.
4. Prefer a library if it measurably improves the limiting workload within the host's bundle and compatibility budgets. The current hybrid implementation still projects on the CPU and uploads marks on each draw. WebGL availability alone establishes no frame-rate improvement.
