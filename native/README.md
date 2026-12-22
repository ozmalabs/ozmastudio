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

Original deterministic archive fixtures live in `fixtures/` with `PROVENANCE.md`, checksum files and generators. The two catalogue seeds are verified with `python3 fixtures/generate_fixtures.py --check`; the original Relay Lock sector layout and Parallax Atrium BSP/PAK play-test fixtures are verified with `python3 fixtures/generate_level_fixtures.py --check`. All are CC0 and contain no third-party game content. The play-test fixtures intentionally omit engine BSP visibility/lightmap/node/hull data and are not complete Doom- or Quake-engine maps.

`SBOM.cdx.json` and `THIRD_PARTY_LICENSES.md` inventory all 139 resolved Linux Cargo packages plus platform requirements from the locked build. Regenerate or check with `python3 tools/generate_sbom.py --check`. Retain the relevant notices when distributing a binary.

## Current scope

For the N09 offline inspection gate and SVG previews, see [SDK interoperability](INTEROP.md).

This now implements the original vertical slice plus an imported-level slice: classic sector-map geometry/gameplay (N07 fixture) and Quake BSP29 rendering/gameplay (N08 fixture). `DoomAssets` decodes PLAYPAL, PNAMES/TEXTURE patches and composite textures, sprite namespace pictures and DMX `DS*` sounds. Quake importer modules decode palette pixels, loose/nested WAD2 mip textures, style-0 per-face lightmaps, node/leaf visibility RLE and clipnode hulls. The original fixtures include all those structures, and tests cover valid/malformed inputs plus fixed headless spawn-to-exit input traces for Relay Lock and Parallax (`fixtures/traces/`, recorded by `cargo run --offline --example record_route_traces`). A locally installed `doom1.wad` E1M1 was parsed/rendered as a local inspection check without packaging it. These remain **original-rules import slices**, not a qualified Doom/Quake compatibility engine: watchers/scripts/game-specific logic, original-engine special behavior, texture-atlas GPU mapping, full BSP node-based collision and real map compatibility remain unsupported. Complex sector holes/nested rooms remain unsupported. No proprietary games, levels, sounds, artwork, WADs or WAD2 graphics are included or fetched.

See `DESIGN.md` for Astra's original Rift Station art direction and HUD grid. `../plans/native-shooter-status.md` records the runtime/SDK audit and known limits.
