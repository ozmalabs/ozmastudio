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
cargo run --offline -- --benchmark-frames 120
xvfb-run -a ./target/debug/ozma-native --smoke 90 --mute
cargo run --offline -- archives /path/to/local.wad /path/to/overlay.pak
```

- `--capture` renders the initial frame offscreen (1280×720) with the same wgpu scene and HUD pipeline into a P6 PPM. It does not prove input or surface presentation.
- `--benchmark-frames` measures 1080p offscreen rendering plus readback, not presentation or scanout; inspect the reported adapter.
- `--smoke` opens the real native window and surface, feeds a deterministic input script through the render loop for N frames, then exits with JSON statistics. Xvfb exercises the actual window path but may select software Vulkan.
- `archives` lists bounded WAD/IWAD/PWAD, WAD2 and PAK catalogues and reports ordered mount conflicts. It never extracts archives or supplies playable game rules.

## Fixtures and third-party manifest

Original deterministic archive fixtures live in `fixtures/` with `PROVENANCE.md`, `SHA256SUMS` and `generate_fixtures.py`. They are CC0 catalogue/header seeds only, not playable levels. Verify with `python3 fixtures/generate_fixtures.py --check`.

`SBOM.cdx.json` and `THIRD_PARTY_LICENSES.md` inventory all 132 resolved Linux Cargo packages plus platform requirements from the locked build. Regenerate or check with `python3 tools/generate_sbom.py --check`. Retain the relevant notices when distributing a binary.

## Current scope

This implements the first original vertical slice from [the native shooter plan](../plans/native-shooter.md). It is not yet a Doom/Quake level player. `archive.rs` provides the N02 catalogue groundwork, while sector/BSP geometry import, compatibility gameplay and the remaining plan gates are unqualified. The original game uses authored geometry under its own rules. No proprietary games, levels, sounds, artwork, WADs or WAD2 graphics are included or fetched.

See `DESIGN.md` for Astra's original Rift Station art direction and HUD grid. `../plans/native-shooter-status.md` records the runtime/SDK audit and known limits.
