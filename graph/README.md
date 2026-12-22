# Studio graph experiences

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

Try three visualizations of the same example observatory after building. Run from `graph/`:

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
