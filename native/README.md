# Ozma Native — Rift Station

Original, offline first-person 3D vertical slice. Simulation, wgpu rendering, HUD and synthesized audio live in this Rust application. It does not embed a browser, Python, Tk, an external game executable or game data.

## Build and play

On Linux with Rust 1.85+, a Vulkan-capable graphics driver (or Mesa lavapipe for software qualification), X11/Wayland windowing support and ALSA development headers:

```sh
cd native
cargo build --release --offline
./target/release/ozma-native
```

`--offline` uses the local Cargo cache; omit it if the cache is incomplete. Audio starts only if CPAL can open a device; failure leaves the game running muted. `--mute` disables it explicitly. The first release targets Linux x86-64 with the GTX 1660 SUPER-class Vulkan host available in development. Software Vulkan is suitable for tests, not a hardware performance claim.

### Imported level fixtures

The two original CC0 play-test fixtures run under the same native application and renderer:

```sh
./target/debug/ozma-native --sector-wad fixtures/relay_lock.pwad MAP01
./target/debug/ozma-native --bsp fixtures/parallax.bsp
./target/debug/ozma-native --bsp-pak fixtures/parallax.pak maps/parallax.bsp
```

Relay Lock imports classic sector-map geometry (stairs, keyed shutter, lift, sentry/guard things, credential, pickups and exit switch). Parallax Atrium imports BSP29 static model geometry plus the moving `*1` shuttle, ramp/gallery/return deck and trigger entities. Controls are the same as Rift Station; **E** uses keyed doors, exits and interacts with the scene. Source units are scaled 32 per metre. Imported files are read only; no archive extraction or network fetch occurs.

| Input | Action |
|---|---|
| Mouse | Look (captured while focused) |
| W A S D | Move and strafe |
| Left / Right arrows | Turn |
| Shift | Sprint |
| Space | Jump |
| Left mouse | Fire hitscan weapon |
| E | Use lift console / extraction pad |
| P | Pause or resume |
| R | Restart deterministic encounter |
| M | Mute or unmute |
| Ctrl+Q | Quit; window close also exits |

Collect both cyan energy cells (one ground-floor, one upper deck). Walk beneath the bridge to the cyan lift, stand on it and press **E** to power and ride it upward. Reach the green upper extraction pad and press **E**. Red survey machines attack; shoot them and collect amber ammunition or the white/mint repair kit. Watch the status line for current objective and feedback. Amber console means lift inactive; green means powered.

## Evidence commands

```sh
cargo test --offline
cargo run --offline -- --capture /tmp/rift.ppm
cargo run --offline -- --sector-wad fixtures/relay_lock.pwad MAP01 --capture /tmp/relay.ppm
cargo run --offline -- --bsp-pak fixtures/parallax.pak maps/parallax.bsp --capture /tmp/parallax.ppm
cargo run --offline -- --benchmark-frames 120
xvfb-run -a ./target/debug/ozma-native --smoke 90 --mute
cargo run --offline -- archives /path/to/local.wad /path/to/overlay.pak
cargo run --offline -- assets-wad /path/to/local.wad
cargo run --offline --example record_route_traces
```

- `--capture` renders the initial frame offscreen (1280×720) with the same wgpu scene and HUD pipeline into a P6 PPM. It does not prove input or surface presentation.
- `--benchmark-frames` measures 1080p offscreen rendering plus readback, not presentation or scanout; inspect the reported adapter.
- `--smoke` opens the real native window and surface, feeds a deterministic input script through the render loop for N frames, then exits with JSON statistics. Xvfb exercises the actual window path but may select software Vulkan.
- `archives` lists bounded WAD/IWAD/PWAD, WAD2 and PAK catalogues and reports ordered mount conflicts. It never extracts archives or supplies playable game rules.

## Fixtures and third-party manifest

Original deterministic archive fixtures live in `fixtures/` with `PROVENANCE.md`, checksum files and generators. The two catalogue seeds are verified with `python3 fixtures/generate_fixtures.py --check`; the original Relay Lock sector layout and Parallax Atrium BSP/PAK play-test fixtures are verified with `python3 fixtures/generate_level_fixtures.py --check`. All are CC0 and contain no third-party game content. Relay Lock omits classic engine BSP data; Parallax includes simplified visibility, lightmaps, nodes and hulls. Neither is qualified against an original engine.

`SBOM.cdx.json` and `THIRD_PARTY_LICENSES.md` inventory all 139 resolved Linux Cargo packages plus platform requirements from the locked build. Regenerate or check with `python3 tools/generate_sbom.py --check`. Retain the relevant notices when distributing a binary.

## Studio authoring (N10)

Run from `native/`. Each command opens one read-only source. The optional
overlay is a separate JSON file. Use a writable directory you control.

```sh
cargo run --locked --offline -- --editor --sector-wad fixtures/relay_lock.pwad MAP01 --overlay target/relay.json
cargo run --locked --offline -- --editor --bsp-pak fixtures/parallax.pak maps/parallax.bsp --overlay target/atrium.json
cargo run --locked --offline -- --editor --bsp fixtures/parallax.bsp
```

| Control | Result |
|---|---|
| WASD, Space/E, Shift, left drag, Home | Fly, rise/descend, speed up, look, reframe at spawn. Gameplay is stopped. |
| Tab or 1–4, Up/Down, Page Up/Down | Browse mount entries and sizes, sector → thing or BSP entity → property hierarchy, materials, and supported triggers. |
| C / V | Toggle collision and visibility. Sector red walls show blocking lines and closed portals; green edges mark current and directly open neighbours, not full occlusion. BSP collision uses player wall classification and reports hull 1 contents at the camera. BSP visibility colors faces by leaf PVS (green visible, red excluded). Collision takes precedence on walls. |
| 3 then Enter | Cycle the selected source texture name or BSP miptex ID through four flat color/emission finishes and back to Source. This replaces a material, not texture pixels. |
| 4 then Enter, [ or ] | Enable/disable the selected trigger or offset its activation region along X by 16 source units (0.5 m) per press, up to ±512. Does not move the associated wall or brush. You can make a level unwinnable. |
| F5 | Play from spawn on a copy with edits. F5 again or Escape stops, discards all runtime changes and restores the inspection camera and selections. R restarts during Play. |
| F6 in inspection mode | Write only the overlay. Without `--overlay`, changes live in memory until quit. Ctrl+Q quits without autosaving. |

Reopen with the same arguments to load edits. Version 1 binds changes to
the SHA-256 of the complete input and selected entry. Loose and packaged
levels are different sources. Unknown targets and stale content fail to
load. Saving checks the previous overlay bytes before replacement; use
one writer, not a shared concurrent editing directory. This is not an N11
game save. The editor targets the same original-rule maps as the player,
not arbitrary campaigns, multi-archive editing, or geometry creation.

`cargo test --locked --offline --test author --test editor` checks recorded
routes, disabled and moved exits, reload, runtime isolation while the source
is unavailable, exact source bytes, stale overlays and rendered viewport
pixels. `--editor --smoke 30 --mute` with a level cycles through inspection,
edits, overlays and Play/Stop in the native window without saving.

## Gameplay checkpoints (N11)

From `native/`, build with `cargo build --locked --offline`. Start the first
command, press **F7** during play, then quit. The second command resumes it:

```sh
target/debug/ozma-native --sector-wad fixtures/relay_lock.pwad MAP01 --save target/relay.save
target/debug/ozma-native --sector-wad fixtures/relay_lock.pwad MAP01 --resume target/relay.save
```

**F9** reloads the slot without changing pause mode. **F8** recreates the
renderer without resetting gameplay. **R** starts a fresh run. Quit, death
and restart do not overwrite the manual checkpoint. `--resume` alone selects
that slot for F7/F9; add `--save OTHER` to continue in a different slot.
Only scripted `--smoke N --save PATH` writes automatically at frame N.
`--resume PATH --capture NEW.ppm` inspects a restored frame without stepping.

Use separate slots for Rift Station (no level flags), PWAD, loose BSP, PAK
and Studio Play. In Studio, F6 saves **edits** while stopped; F7 saves
**gameplay** while playing. Save the desired edits first and reopen with the
same overlay and `--editor --resume PATH` to enter Play directly. Checkpoints
cannot reconstruct a missing overlay or source.

Version 1 JSON records the seed, ordered 60 Hz inputs, content and rules
SHA-256 digests, final gameplay digest and integrity checksum. Imports bind
the complete source bytes and selected entry, not their filesystem location.
Studio also binds the effective edits. Built-in content uses the Rift source.
The rules fingerprint conservatively pins the profile and simulation/import
source code, so even some non-behavioral changes invalidate saves. Load
replays into an isolated session, discards historical audio and swaps only
on an exact match, including timers, actors, pickups, triggers and movers.
Renderer handles, held controls, wall time and audio buffers are not saved.

Limits: one hour (216,000 ticks) per recording, 64 MiB per file. Longer play
continues but saving requires restart or loading an earlier checkpoint.
Load time grows with the recorded prefix. Use a trusted local directory,
one writer and a filesystem supporting hard links and atomic rename. Existing
unrelated files, symlinks and mismatched slots are refused. Checksums detect
corruption, not forgery. No cross-build or cross-platform guarantee.

```sh
cargo test --locked --offline --lib --test persistence
xvfb-run -a python3 tools/check_resume.py
```

The tests compare checkpoint pixels on fresh GPU devices and every remaining
tick against uninterrupted play through the recorded exits. The window gate
compares 60 ticks with 30 + process restart + 30, also recreating the live
renderer halfway through the resumed smoke run. This is deliberate device
recreation, not recovery from an arbitrary GPU driver failure.

## Import compatibility (N12)

Run `target/debug/ozma-native inspect FILE` before trying a map. The JSON
inspector reports each entry's highest proven result, source digest, runtime
initialization, missing requirements, unsupported triggers, substituted
materials and completion trace where available. See the [map table](corpus/RESULTS.md)
and [verification method](corpus/README.md). Unverified launches are experimental,
not a claim that a commercial level is playable.

## Current scope

For the N09 offline inspection gate and SVG previews, see [SDK interoperability](INTEROP.md).

This now implements the original vertical slice plus an imported-level slice: classic sector-map geometry/gameplay (N07 fixture) and Quake BSP29 rendering/gameplay (N08 fixture). `DoomAssets` decodes PLAYPAL, PNAMES/TEXTURE patches and composite textures, sprite namespace pictures and DMX `DS*` sounds. Quake importer modules decode palette pixels, loose/nested WAD2 mip textures, style-0 per-face lightmaps, node/leaf visibility RLE and clipnode hulls. The original fixtures include all those structures, and tests cover valid/malformed inputs plus fixed headless spawn-to-exit input traces for Relay Lock and Parallax (`fixtures/traces/`, recorded by `cargo run --offline --example record_route_traces`). A locally installed `doom1.wad` E1M1 was parsed/rendered as a local inspection check without packaging it. These remain **original-rules import slices**, not a qualified Doom/Quake compatibility engine: watchers/scripts/game-specific logic, original-engine special behavior, texture-atlas GPU mapping, full BSP node-based collision and real map compatibility remain unsupported. Complex sector holes/nested rooms remain unsupported. No proprietary games, levels, sounds, artwork, WADs or WAD2 graphics are included or fetched.

See `DESIGN.md` for Astra's original Rift Station art direction and HUD grid. `../plans/native-shooter-status.md` records the runtime/SDK audit and known limits.
