# N09 — inspect a cooked level without the player

The [core SDK draft](https://github.com/ozmalabs/ozma-sdk/blob/3c52b5b4c26663a2d8f4da9ec4dc229d38f79fe5/docs/cooked-view-v1.md)
is pinned in native CI. `tests/vectors/` contains its original MIT-licensed
metadata examples from `conformance/golden/cooked-view-v1-{positive,negative}.json`,
not commercial map data. The gate requires byte equality; normal Rust tests
need no SDK checkout. Neither SDK nor Python runs in the shipping player loop.

## Gap review

| Candidate | Decision, owner and alternative |
|---|---|
| Resources | SDK core: one public source label and one size-bounded digest-addressed dependency in `org.ozma.cooked-view/1`. The player can reload it and the preview can reject missing or changed bytes. Raw mount lists would disclose local paths and require duplicate import logic. Archive precedence, private origins, rights and import diagnostics stay in Studio. No new package system. |
| Spatial scene | SDK core: baked flat triangles and a metric perspective camera in that same record. Both consumers need projection and triangle order. A screenshot cannot be reprojected. `world-view/1` describes presentation, `authored-world/1` landmarks and cuts, `physical-scene/1` display bounds and `spatial-presentation/1` emitter effects. None supplies metric geometry plus a lens. Use SDK `apply_view` for explicit yaw/pitch transfer with a loss report, never infer FOV from zoom. No changes to those schemas. UVs, lightmaps, hierarchy and collision are not consumed by this wireframe tool. |
| Input and timing | Studio keeps `PlayerInput`, focus and fixed ticks. A static preview needs no event stream; no new SDK input dialect. |
| Audio and presentation | Studio retains CPAL mixing and wgpu submission. The preview has no sample or presentation clock. Do not substitute display frames for presentation feedback. |
| Replay | Studio owns the N07/N08 trace reader; the preview neither runs rules nor resumes simulation. Defer portable replay until another consumer needs it. No graph workload fields or simulation identifiers reserved. |

## Reproduce

From `native/`, with locked Cargo dependencies cached, Python 3.11+ and a
checkout of `ozmalabs/ozma-sdk` at `3c52b5b4c26663a2d8f4da9ec4dc229d38f79fe5`:

```sh
SDK=/path/to/ozma-sdk
cargo test --locked --offline
python3 tools/check_cooked.py "$SDK" --output target/n09-inspection
```

Use a new output directory or omit `--output` to use temporary storage.
See the SDK draft for Python/schema, unchanged registry and TypeScript gates.
All three validators accepted two and rejected nine shared manifests, including
an unknown mandatory capability. A missing host feature also prevents use.

`examples/cooked_gate.rs` opens the [original CC0 fixtures](fixtures/PROVENANCE.md)
via `LevelGame`, exports at spawn and after 36 ticks of forward movement, yaw
and pitch input, then reloads and checks geometry and camera matrix. The
reference transforms the **original** vertices using `Renderer::view_projection`,
the same matrix uploaded for WGSL. In a separate process the SDK example
reads only the snapshot and local blob, rotates coordinates independently,
clips and writes SVG. No reference results enter that computation.

Local results with a clean SDK checkout (spawn 1280×720, turn 800×800):

| Snapshot | Vertices | In frustum | Max absolute clip delta | Max screen delta (px) |
|---|---:|---:|---:|---:|
| Relay Lock PWAD spawn | 552 | 506 | 1.73e-6 | 0.000063 |
| Relay Lock turn | 552 | 276 | 3.25e-6 | 0.000066 |
| Parallax PAK spawn | 150 | 114 | 1.58e-6 | 0.000062 |
| Parallax turn | 150 | 109 | 2.69e-6 | 0.000065 |

Rounded up. Require ≤2e-5 per homogeneous component including off-screen
vertices and ≤0.02 px per in-frustum axis. Check the final SVG viewport,
bounded polygons and nearest wireframe vertex for every in-frustum player
vertex (Euclidean tolerance 0.02 px). Across 1,005 such samples the largest
distance was 0.000686 px rounded up, including SVG rounding to 0.001 px.
As a negative control, reflecting the Relay turn SVG about its horizontal
midline while leaving the clip output unchanged failed this final check.
This is a projection test, not raster parity. It excludes HUD, cube actors,
occlusion, lighting and original-engine compatibility. The digest is not a
license or signature. Use trusted local directories and authorized geometry.
