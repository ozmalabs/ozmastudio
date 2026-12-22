# Studio graph experiences

## Workspace files and dependency views

Open a graph, select **Dependencies** for either layout and choose **Paths** on the primary view for arrowheads. The dependency layout starts with cycle-safe left-to-right ranks, then orders each column by average neighbor position to reduce crossings. Parallel links retain their identities and may overlap. Choose **Layers** to keep input order within ranks.

**Export workspace** stores the preset, comparison layout and primary camera in `ozma.workspace/v1`. Pan is relative to the fitted scene. Open a graph before importing a workspace. The document excludes the graph, source URL, live key, search, selection, playback and local sound, tracking and rendering controls. Import interrupts camera tracking. Preset names, filters and rules are user-entered text; check them before sharing. For Ozagia or the file hosts use **Export preset** instead.

## Mark rules, rendering and camera tracking

In **Mark rules**, enter an exact kind, state or both, then choose a color and a radius multiplier (0.5–2). For the bundled example try `sensor` / `ready`. The first matching rule overrides the palette. Add specific rules before general ones. Remove a rule with its row button. Up to 32 rules travel with **Export preset** as an optional `materials` array, for example `[{"kind":"worker","state":"running","scale":1.5,"color":"#81efcf"}]`. Older strict readers may reject presets containing this field. Both file hosts and SVG export apply the same rules. Rule values are included in exported files; avoid sensitive names.

**GPU graph** requests WebGL2 on the primary view for node fills and batched curves. Lines use 16 straight segments per curve and a single device pixel width. Labels, moving link cues, selection rings and comparison stay on Canvas. Node picking uses screen coordinates on the CPU. The renderer falls back to Canvas if the context is unavailable, colors require another format than `#RRGGBB`, or links exceed one million vertices. **Follow changes** eases toward a visible change in live or forward replay, prioritizing state, activity, appearance and new links. Manual primary camera input cancels following. Reduced-motion preferences suppress automatic motion. These controls are local and off by default.

With Firefox and Playwright available, `STUDIO_TEST_GL=1 xvfb-run -a node tests/browser.mjs` additionally checks a rendered pixel and forced context loss. See the [graph systems review](../plans/graph-systems-research.md) for implementation alternatives and benchmark criteria.

## Local live view and comparison

Use **Compare** to view one admitted observation in two layouts. Select a node in either canvas or the records list to highlight its identity in both views. The primary camera remains independent. The secondary view stays fitted; SVG export uses the primary layout. This works with the bundled example and local recordings as well as a live source.

From `graph/`, after `npm ci --ignore-scripts`, run:

```sh
npm run studio -- --live /absolute/path/to/current.json
```

Open the **private URL** printed in the terminal and press **Connect live**. Anyone with access to this machine and the link can read that projection; do not share the link or forward the port. The fragment is removed on opening. Reopen the terminal link after a page reload. No source is exposed by default. Use only on a trusted single-user system with an owner-controlled file and directory.

The loopback server samples that one file every second while subscribed. A publisher must atomically replace the file when its admitted graph changes, increase revision, and renew its file modification time at least every 15 seconds. The reader pins source, scope and aperture ID on the first valid observation. Restart the server to change sources. Stale, missing, conflicting, oversized or malformed files cause the view to clear. Hidden tabs disconnect. Reconnect explicitly after returning to a hidden tab. A new connection receives the latest valid observation. Live mode keeps only the latest frame and never writes to the source.

This transport sends whole observations over server-sent events. The publisher may miss events between samples. An unchanged graph produces no new visual or audio signals. See the [Ozagia local publisher](https://github.com/ozmalabs/ozagia/blob/dev/inference-mesh/docs/results/studio-feed.md) for a working source.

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
