# Studio graph experiences

From the repository root with Node 20+ and npm, run `npm --prefix graph ci --ignore-scripts` and `npm --prefix graph run studio`. The latter builds before serving. Open the printed loopback URL. Stop the foreground server with Ctrl+C. For commands below, change to `graph/` unless a different directory is named.

**Before sharing:** treat workspace files as private. They include presentation settings and may include scenes, behaviours and landmarks. Confirming the landmark prompt can include names, region labels, record IDs and source scope. Cancel to stop export. Inspect the file before sharing. See the [export handler](studio/studio.mjs). A traversal is local to the bound frame. A recipient needs their own permitted data and overlay. When a frame changes or a binding goes stale, bind again against the new source. A gap in a partial traversal stays unknown.

## OzmaSpan traversal in the browser

From `graph/`, run `npm run studio`. Open [the synthetic snapshot](examples/ozmaspan.snapshot.json), then use **OzmaSpan traversal → Bind traversal** with [its separate overlay](examples/ozmaspan.traversal.json). Use the visit selector's arrow keys or Previous/Next visit. The primary graph highlights the selected edge in gold and rings its declared target. Switch to record detail if regions hide the edge. File order is for navigation; only explicit predecessors express causality. Repeated visits retain separate IDs, basis and phase. A declared or inferred visit does not prove execution.

`bindTraversal(snapshot, value)` requires owner-filtered input on both sides. The owner must authorize every visible fact and supply opaque local IDs. Studio checks consistency only. The closed `ozma.traversal/v1` JSON shape in the fixture requires `complete: true`, matching source, aperture ID, scope, generation and revision, and a fresh admitted snapshot. Up to 4,096 visits are allowed (10 MiB file limit). IDs use `v` followed by a positive decimal integer without leading zeros. Predecessors must be distinct, resolvable and acyclic. Each visit names exactly one visible `(source, target, kind)` in graph orientation, including for reverse lookups. Duplicate matching triples are ambiguous. Basis is `observed`, `inferred` or `declared`; phase is `started`, `completed` or `failed`. Extra fields are rejected. Keep private identifiers, payloads and logs out of both files.

The separate [`ozma.traversal/v2` example](examples/ozmaspan.partial.json) binds to the same snapshot. It keeps the v1 fields, limits, pins and causal checks. `complete` is a required boolean. Every v2 visit requires two additional fields:

- `edgeIndex` is the zero-based integer position in the admitted snapshot's `graph.edges`, before any display filtering. The indexed source, target and kind must match exactly. Parallel edges with identical triples have distinct indices. Their highlights can overlap; read the index in the visit details.
- `missingPredecessors` is a boolean. Set it to `true` only with `complete: false`. Studio marks an **unknown gap** and lists any known predecessors. Never supply placeholder IDs or inferred links for missing evidence. All listed IDs must resolve within the file. Partial evidence can also have no identified predecessor gaps, including an empty visit list.

Binding pauses recording playback. Replacing the snapshot, changing frames, clearing or attempting a replacement overlay discards prior visits. A live clear or stale observation also invalidates pending reads. The local highlight and visit data stay outside recordings, exports and Studio display feeds. No traversal fields are added to graph edges.

Run `npm run build` then `npm test` from `graph/`. With Python Playwright installed, run `python3 tests/traversal_browser.py` for Firefox and `OZMA_TEST_CHROMIUM=/path/to/chrome-headless-shell python3 tests/traversal_browser.py` for Chromium. These exercise navigation, partial evidence, SVG privacy and simulated live revocation.

## Rift Station — native desktop game

Run `python3 graph/desktop.py --rift` from the Studio repository with Python 3 and Tk on a desktop. The optional Linux `aplay` utility plays synthesized sounds. No game binaries, external levels, network or browser are required. The simulation runs in the Studio process and the map uses Studio's graph admission and line-of-sight edges.

Find three cyan cells and reach the green lift. WASD moves, left/right arrows turn, Shift sprints, E opens nearby amber doors, Space or left click fires. Hold M to inspect the map. P pauses, R restarts and Escape closes the window.

## Paired endurance checks

Use adjacent `ozmastudio/` and `ozagia/` checkouts on Linux with a running systemd user manager, Node 22, and Ozagia installed in `ozagia/.venv` with Python 3.11+. From the Studio repository root:

```sh
npm --prefix graph ci --ignore-scripts
npm --prefix graph run build
python3 tools/run_endurance.py --seconds 7200 --output "$HOME/ozma-runs"
```

The launcher prints a fresh private directory. `status.json` records progress. Use `--seconds 65 --wait` for a short synchronous check. The service runs independently of the invoking terminal. Host shutdown or user manager termination can interrupt it; a missing success status leaves the result unqualified. Keep both source trees unchanged during the run. The summary records their starting HEADs; it does not attest to uncommitted changes.

One process publishes eight synthetic files and withdraws one every 1,200 rounds. Recovery requires all 256 worker nodes to show at least the restored revision. Another process observes 256 disposable asyncio attempts across eight independent local journals. Neither process invokes a model. Each writes a JSON file and separate stderr log. Successful validation creates `summary.json` and an offline `report.html`. These include observed timings and memory samples. They set no production performance threshold.

To review completed reports separately, run `python3 tools/endurance_report.py --studio DIR/studio.json --journals DIR/journals.json --seconds 7200 --output NEW.html`. Open the new file locally. Expand each chart to inspect the numeric samples. Earlier reports omit recovery and event timing details; the report displays only available metrics.

## Interactive production controls

1. In 3D, select a record, give it a landmark name, and assign a region path such as `Fleet/West/Inference`. Pin it and enable **Drag** to move the selected sphere at fixed camera depth. Numeric X/Y/Z controls also accept explicit placement. Each axis stops at ±1. The boundary overlay draws padded screen-space hulls for up to four path levels. Other records keep their original positions.
2. Choose a comparison layout. Enable 3D in Camera B for an independent perspective. Drag to rotate, Shift-drag to pan, use the comparison zoom buttons or enable Orbit. Reduced motion suspends orbit. Workspace exports save the second pose; orbit stays off on import. The fitted comparison remains available by disabling 3D. Open the two displays in separate windows. Both receive rendered pixels and clear when their source disappears. Choose Cut or Fade before recalling a named camera scene. The optional network relay carries the primary view only.
3. Enable activity pulses for observed sequence changes or running-count increases. The workspace saves the color, enable flag and duration (100–3000 ms). Initial snapshots stay quiet. Reduced motion and economy quality suppress pulses. Adaptive quality reports median and p95 draw submission time over up to 120 samples.
4. The worker resource selector offers thread CPU time, process peak RSS, GPU memory and reported input/output tokens when a trusted publisher supplies them. Missing values remain gaps. The last 60 graph revisions are observations of the latest reported value; they are not independent calls to sum. Memory measurements may overlap across workers.
5. Export or import a [draft authored world](https://github.com/ozmalabs/ozma-sdk/blob/01739e4/docs/authored-world-v1.md) to transfer landmarks, conditional materials and scenes. Landmark names, region paths, IDs and source scope can be private. Only placements matching the active source binding are restored. The standalone view format remains available for sharing just camera and environment.

Run `python3 gpu_desktop.py /path/to/current.json` with Tk and EGL/GLES3 to watch a fresh file in a native GPU-rendered window. Drag to pan and scroll to zoom. The circular layout reuses an EGL context, surface, programs and vertex buffer for the window lifetime. It still transfers 640×480 PPM frames into Tk. Restart for a new generation. `--interval 1000` sets milliseconds between refreshes. `--benchmark` drives 30 pan events, so provide a fresh disposable file. `node tests/motion.mjs` exercises 60 Firefox pointer updates using Playwright and an available display.

## Authoring and live history

Select a measured worker to inspect up to 60 observations of running and queued counts. Columns represent observed revisions, with no interpolation. Losing the feed clears history. **Mark rules** accepts up to 16 conditions on measured running, queued or attempt counts. The first matching threshold sets the color and scales the radius. Rules have no execution effects.

Select a record, name a landmark and set X, Y and Z between −1 and 1. Optionally assign a region, then pin it. Switch to Regions to see the new grouping. The 3D stage uses instanced sphere impostors with depth and workload rim lighting. Workspace exports can store 64 placements. **Treat landmark workspaces as private**: confirmation includes names, region labels, IDs and source bindings. Reopen the same source and generation before restoring positions.

If the source, aperture, scope or generation differs, Studio asks before skipping any workspace landmarks. Cancel to keep the current workspace, open the original graph and retry. Continuing restores only matching landmarks. Keep the original file: the next export omits the skipped placements.

Save up to 12 named camera scenes and click a name to switch the primary layout, comparison, depth, camera and environment. Use Export view for just the camera and environment. The [SDK draft](https://github.com/ozmalabs/ozma-sdk/blob/904fd62/docs/world-view-v1.md) requires camera and environment capabilities. Run `node tests/sdk-interop.mjs /path/to/ozma-sdk` after building to check both profiles.

For a separate desktop window, run `python3 desktop.py /path/to/snapshot.json --watch` with Tk installed. Drag to pan, scroll to zoom and click to select. This CPU canvas watches one source; restart after a generation change. Omit `--watch` for an offline snapshot. For the Ozagia journal sequence view, start `python -m ozagia.studio_events --root OWNER --project ID` and open `OWNER/.ozagia/studio/events/ID.json` as a live file.

## Live worlds and navigation

Run `npm run studio -- --live /absolute/a.json --live /absolute/b.json` from `graph/` after installing dependencies. Repeat `--live` for up to eight distinct owner-projected files. Keep the private controller URL local. Use only sources with a common permitted audience. The server concurrently samples each file and publishes the complete set with a local revision. It rechecks files before delivery, pins source identities and rejects stale, regressing or conflicting revisions. If any input is lost both views clear. A publisher generation change resets comparison history. Inputs are independently sampled; this is not an atomic transaction across owners. Multi-source mode resumes at the latest complete view. Use the single-source feed for history replay.

Choose **Regions** to group by source or project and **Automatic** for zoom-dependent group, group/kind and record views. Filters apply before aggregation. Pick a region in the records list and use the region navigation buttons to inspect its members. Counts sum only the measured members. **Center selection** recenters either the planar or the 3D camera.

The 3D stage derives stable sphere positions from IDs, so adding a record leaves existing anchors in place. Background color, light level and depth haze are included in workspace exports. **GPU particles** animates up to six points per measured running count-bearing node (4,096 total); queued work alone never emits. Reduced motion, economy mode and missing WebGL2 suppress this animation. Particle speed is illustrative.

### Native and scale checks

On a Linux EGL/GLES3 system, `python3 native.py examples/observatory.json /path/to/new.ppm` writes a private 640×480 P6 frame using the first EGL device. Output must be a new file. This offscreen host draws a circular layout and links; interactive navigation stays in the browser. Run `python3 qualify_gpu.py` separately to distinguish a physical GPU from software GL.

The optional Firefox test exercises a 256-worker synthetic projection alongside an independent second source, including invalidation. The Ozagia script `scripts/qualify_studio_fleet.py --workers 256` separately exercises concurrent disposable attempts in eight journals. These are bounded load tests, not a production capacity guarantee.

## Workload, composition and quality

**Compose snapshots** opens 2–8 fresh, independently projected JSON snapshots (10 MiB combined; 10,000 nodes plus links). Each source keeps its own namespace. This creates a static scene without cross-source links or a shared operational clock. Combine only data that all viewers may see. Totals count visible records; the same underlying work observed by two sources can be counted twice.

**Workload colors** scales nodes by running plus queued attempts. Blue-grey indicates zero active attempts, mint 1–2, amber 3–5 and coral 6 or more. Up to six dots show running attempts in 2D. Explicit material rules override the color. Missing metrics remain unknown. **Prioritize failures** turns on following and ranks visible failures before blocked work and ordinary transitions. **Adaptive quality** uses observed draw submission cost: three draws over 24 ms lower the overlay quality; eight under 13 ms raise it. Balanced disables Canvas glow; economy also limits pixel density and suppresses dots and unselected labels. The records list stays available.

**Bind workload** applies a separate `ozma.graph-workload/v1` envelope to a single offline observation. It checks the capability, visible IDs, count bounds, revision, generation and scope before replacing the presentation. The [SDK draft](https://github.com/ozmalabs/ozma-sdk/blob/7ed3edf/docs/graph-workload-v1.md) registers `org.ozma.graph-workload/1` on its feature branch; GRAPH-001 tracks remaining lifecycle qualification. Run `node tests/sdk-interop.mjs /path/to/ozma-sdk` with the draft checkout to exercise shared vectors. The browser checks decoded JSON objects; use the SDK strict reader to reject duplicate raw JSON keys.

## Additional hosts

`python3 terminal.py /path/to/current.json --watch` runs the independent terminal view. Watch mode pins source, scope and generation, checks a 15-second lease and clears a TTY on failure. Restart for a new publisher generation. Omit `--watch` for a single offline report. Terminal scrollback and redirected output may retain visible labels.

`npm run studio -- --display` enables an optional browser receiver. For a live source use `npm run studio -- --display --live /absolute/path/to/current.json`. Use **Display link**, confirm, then open only the generated viewer URL in the receiving browser. The controller URL is private. The receiver gets JPEG pixels including visible labels, never graph JSON. The in-memory relay accepts one active viewer token, expires it after ten minutes, and stops serving frames older than four seconds. Revoke with **Revoke display**; clearing or hiding the controller also revokes. A viewer can retain images. Access is bearer-based; use only trusted machines. The server binds to loopback. For a second trusted device use an authenticated SSH tunnel on the same loopback port (for example `ssh -N -L 127.0.0.1:4178:127.0.0.1:4178 user@studio-host`). Keep both ends private. No public listener or automatic network discovery is provided.

`python3 qualify_gpu.py` is an optional Linux EGL/GLES3 hardware smoke check. It builds the actual 2D shader pair from `src/gpu.ts` and reads a pixel from an offscreen surface. The local GTX 1660 SUPER returned `[255,0,0,255]`. This does not measure browser frame rate or qualify the 3D renderer on that GPU.

## Presenting a graph

**Open display** opens a primary companion window. Move it to another monitor and use the browser's fullscreen shortcut. With **Compare** active, **Open comparison display** adds the secondary view in a separate window. The windows receive rendered pixels and presentation labels. They clear when the source clears. Keep the controller visible for live monitoring. No display placement permission or network receiver is required.

Use **Add camera** to capture the current position, adjust the view, then add another. The seconds field sets travel time from that camera to the next (0.5–30 seconds). **Play sequence** interpolates up to 24 positions. Playback is explicit, respects reduced motion and stops on manual camera input or source loss. Workspace files can include `shots`; a preset alone omits the sequence. Camera changes describe presentation only.

**Activity flows** adds a short cue on visible links when either endpoint's recorded sequence advances. It also shows newly observed connections. This represents a change near a link; it does not establish traffic direction, volume, or elapsed work. Initial, stale or mismatched samples remain quiet. The Canvas overlay supplies these cues on 2D views, including **GPU graph**.

**3D stage** replaces the primary 2D layout with deterministic spherical placement, perspective, depth-tested lit spheres and links, then a tone mapping and vignette pass. Drag to rotate, Shift-drag to pan. Depth is illustrative. Use the records list for labels. The comparison and SVG use the underlying 2D layouts. Automatic event following is for 2D views. The 3D renderer has its own resource limits and falls back to the underlying view when WebGL2 or the palette is unsupported.

**GPU graph** keeps node and link buffers between pan and zoom redraws. Same-sized changes upload a range from the first to last changed float per buffer. Hosts can opt in with `paintGpu(canvas, scene, options, true, version)` and must advance `version` on in-place changes. `gpuStats(canvas)` reports allocations/uploads, partial writes and bytes submitted since layer creation. Browser checks exercise these counters, depth rendering, camera restoration and clearing a second window.

## Workspace files and dependency views

Open a graph, select **Dependencies** for either layout and choose **Paths** on the primary view for arrowheads. The dependency layout starts with cycle-safe left-to-right ranks, then orders each column by average neighbor position to reduce crossings. Parallel links retain their identities and may overlap. Choose **Layers** to keep input order within ranks.

**Export workspace** stores the preset, comparison layout and primary camera in `ozma.workspace/v1`. Pan is relative to the fitted scene. Open a graph before importing a workspace. The document excludes the graph, source URL, live key, search, selection, playback and local sound, tracking and rendering controls. Import interrupts camera tracking. Preset names, filters and rules are user-entered text; check them before sharing. For Ozagia or the file hosts use **Export preset** instead.

## Mark rules, rendering and camera tracking

In **Mark rules**, enter an exact kind, state or both, then choose a color and a radius multiplier (0.5–2). For the bundled example try `sensor` / `ready`. The first matching rule overrides the palette. Add specific rules before general ones. Remove a rule with its row button. Up to 32 rules travel with **Export preset** as an optional `materials` array, for example `[{"kind":"worker","state":"running","scale":1.5,"color":"#81efcf"}]`. Older strict readers may reject presets containing this field. Both file hosts and SVG export apply the same rules. Rule values are included in exported files; avoid sensitive names.

**GPU graph** requests WebGL2 on the primary view for node fills and batched curves. Lines use 16 straight segments per curve and a single device pixel width. Labels, moving link cues, selection rings and comparison stay on Canvas. Node picking uses screen coordinates on the CPU. The renderer falls back to Canvas if the context is unavailable, colors require another format than `#RRGGBB`, or links exceed one million vertices. **Follow changes** eases toward a visible change in live or forward replay, prioritizing state, activity, appearance and new links. Manual primary camera input cancels following. Reduced-motion preferences suppress automatic motion. These controls are local and off by default.

With Firefox and Playwright available, `STUDIO_TEST_GL=1 xvfb-run -a node tests/browser.mjs` additionally checks a rendered pixel and forced context loss. See the [graph systems review](../plans/graph-systems-research.md) for implementation alternatives and benchmark criteria.

## Local live view and comparison

Use **Compare** to view one admitted observation in two layouts. Select a node in either canvas or the records list to highlight its identity in both views. The secondary view starts fitted and can switch to an independent 3D camera. SVG export uses the primary layout. This works with the bundled example and local recordings as well as a live source.

From `graph/`, after `npm ci --ignore-scripts`, run:

```sh
npm run studio -- --live /absolute/path/to/current.json
```

Open the **private URL** printed in the terminal and press **Connect live**. Anyone with access to this machine and the link can read that projection; do not share the link or forward the port. The fragment is removed on opening. Reopen the terminal link after a page reload. No source is exposed by default. Use only on a trusted single-user system with an owner-controlled file and directory.

The loopback server samples that one file every second while subscribed. A publisher must atomically replace the file when its admitted graph changes, increase revision, and renew its file modification time at least every 15 seconds. The reader pins source, scope and aperture ID on the first valid observation. Restart the server to change sources. Stale, missing, conflicting, oversized or malformed files cause the view to clear. Hidden tabs disconnect. Reconnect explicitly after returning to a hidden tab. A new connection receives the latest valid observation. Live mode keeps only the latest frame and never writes to the source.

This transport sends whole observations over server-sent events. Each event has a `generation:revision` ID. On automatic reconnect the browser supplies `Last-Event-ID`. An optional sibling `current.json.history` holds up to 32 whole snapshots as JSON lines (10 MiB total). The server checks that the fresh current file matches the last history entry and that revisions are contiguous in one scope and generation. A missing resume point produces a gap notice and the current frame. Explicitly disconnecting starts a new subscription. The browser retains only the latest observation; a burst of recovered snapshots may render as one screen update. The publisher may miss events between samples. See the [Ozagia local publisher](https://github.com/ozmalabs/ozagia/blob/dev/inference-mesh/docs/results/studio-feed.md) for a working source.

## Standalone workspace

From `graph/` run `npm ci --ignore-scripts` and `npm run studio`, then visit `http://127.0.0.1:4178/` (override with `PORT`). The loopback server only serves the workspace, compiled modules and bundled example. Selected files stay in the browser. No Ozagia installation, credentials or cloud service is needed.

Open a snapshot, JSON recording or JSONL capture (10 MiB maximum). Inspect a record, search, pan, zoom, edit the layout and colors, or drag a spatial view to rotate. Export a preset for reuse in another host or the full current scene as SVG. SVG output contains graph labels; it excludes transient search, selection and canvas pan/zoom. The workspace does not persist changes across reloads.

Playback steps through observations at one per second, independent of capture timing. Sound is off until enabled. Up to four quiet tones represent observed appearances, state changes, sequence advances and new links with stable stereo positions. These cues are a summary, not a complete event log. Hide the tab or press Pause to stop playback.

`readDocument` accepts JSONL beginning with `{at,snapshot}` followed by `{at,delta}`. `encodeCapture` derives these patches from ordered samples with a common aperture. `GraphStream.patch` validates the exact base revision, source, scope and generation; on refusal reload a full authorized snapshot. Patches support node replacement/removal and directed edge additions/removals, including duplicate links. Recordings allow up to 10,000 frames. JSONL expansion is limited to 500,000 total node and edge entries. This is a local replay format, not a live transport.

Run `node tests/browser.mjs` with Playwright and its Firefox binary available to exercise the workspace at desktop and mobile sizes. This optional test is separate from the dependency-free Node suite.

## Spatial camera, semantic zoom and presets

`compose(graph, experience, viewport, {yaw, pitch, distance})` supports `layout: 'spatial'`. Angles are radians; the camera defaults to distance 3. It projects groups onto a sphere and returns the same 2D scene contract as the planar layouts. Rotation changes observation geometry only. Geometry is deterministic and does not imply physical location.

`semanticLevel(count, zoom, previous)` chooses detail, type groups or project-independent group overview. At 1× the initial thresholds are 40 and 160 nodes. Pass the previous level for a 10% deadband. `semanticGraph` returns the aggregate or `null` at detail. Apply it after disclosure and filtering.

A portable preset wraps the experience in `{"schema":"ozma.graph-preset/v1","name":"My view","experience":...}`. Use `parsePreset` and `serializePreset` to validate local files. Both file hosts accept a preset instead of a plain experience. Hosts must retain control of required filters and grants.

```sh
node render.mjs examples/observatory.json examples/spatial.json > globe.svg
```

## Scale, motion and portable recordings

- `aggregate(graph, 'group-state')` preserves node membership, per-state counts and counts of internal and directed external links. Other keys: `group`, `kind`, `state`, `group-kind`. Keep the returned maps with the scene for drill-down. Group membership and arbitrary identifiers are scoped to the input aperture.
- `newLinks(before, after)` compares two fresh observations from the same stream. Supply the returned set to Canvas `paint` with `pulse` decreasing from 1 to 0. A moving marker denotes a newly observed connection. It provides no evidence of bytes transferred, latency or intermediate events.
- `encodeRecording(history.frames())` exports up to 10,000 fresh same-scope frames. `decodeRecording(text)` validates the sequence before playback. Labels and IDs remain visible. Export only data authorized for retention; the format does not enforce downstream access or delete exported files.

After building, render a zero-based frame without contacting the original source:

```sh
node replay.mjs recording.json examples/orbit.json 0 > first.svg
```

## Observation history and focus

`new HistoryBuffer(24)` retains at most 24 detached observations. Call `push(snapshot, timeMs)` after each authorized read. `frames()` returns detached copies ordered oldest first. `clear()` on sign-out, access loss or errors. Stale observations clear the buffer. A different scope begins a new history. History is memory-only and cannot infer a missing event or establish continuing access.

`transitions(previous, current)` reports at most one change per visible ID, prioritizing appearance, state change, sequence increase, then new connection. `focus(snapshot.graph, id, hops, maxNodes)` restricts geometry to a bidirectional neighborhood, preserving directed links between retained nodes. `truncated` means the view omits data for either depth or capacity reasons. Neither function calls the data source.

Try the other three visualizations of the same example observatory after building. Run from `graph/`:

```sh
npm ci --ignore-scripts
npm run build
node render.mjs examples/observatory.json examples/orbit.json > orbit.svg
node render.mjs examples/observatory.json examples/layers.json > layers.svg
node render.mjs examples/observatory.json examples/matrix.json > matrix.svg
```

The layers example keeps services and tasks; the sensor nodes remain in the other two views. The CLI reports revision and coverage to stderr. An exported file is a snapshot; later access changes cannot retract it.

This standalone TypeScript pilot takes **a projected graph, a limiting aperture and an authored experience**. It produces scene geometry for a host. No application, browser, network, simulation clock or credentials are required to compose a scene. The original layout and Canvas code was extracted from `ozmalabs/ozagia` at `7a3210c0`.

Run the [delivery DAG](../plans/graph-experience.md) to build `dist/` and test it. The ES modules and declarations are portable and have no runtime dependencies. Use `present` at the data boundary; the lower-level layout functions expect prevalidated inputs.

```js
import {present, renderSvg} from './dist/index.js';
const input = {
  source: 'observatory', revision: 8,
  aperture: {id:'weather', generation:1, scope:'public', stale:false,
             omittedNodes:0, omittedEdges:0},
  graph: {nodes:[
    {id:'probe', kind:'sensor', label:'Wind', state:'normal'},
    {id:'dome', kind:'structure', label:'Roof', state:'closed'}
  ], edges:[{source:'probe', target:'dome', kind:'informs'}]}
};
const experience = {schema:'ozma.experience/v1', layout:'layers', style:'paths'};
const frame = present(input, experience, {width:800, height:500});
const svg = renderSvg(frame.scene, experience);
```

Use another document from `examples/` to change the experience. Layouts are orbit, layers and matrix. Canvas styles are stars, paths and tiles. Hosts may provide their own mapping to colors, accessible text or other surfaces. Pass `frame.snapshot` as the fourth argument on a subsequent observation. `changed` contains observed changes, never simulated traffic. Polling may miss intermediate events. Geometry is deterministic for stable input order.

The owner filters data **before** this module sees it. Scope and generation are opaque identifiers, not grants. Set omission counts to `null` if unknown. The adapter strips `detail`; retain privileged drill-down content in its owner. On revocation or failure remove old presentation and selection immediately. This is a local experimental schema, not a registered SDK standard or a published npm release.
