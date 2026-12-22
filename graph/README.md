# Studio graph experiences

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
