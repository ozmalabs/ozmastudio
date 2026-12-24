# N12 — native import compatibility

[Map-by-map results](RESULTS.md) · [Machine-readable local observations](local-results.json) · [CC0 provenance](../fixtures/PROVENANCE.md)

The December 24, 2026 run inspected three user-supplied archives independently,
read-only. This is a corpus of specific revisions, not a claim about other
editions or every game in the library. Only identifiers, digests, counts and
diagnostics are published. No commercial archive, extracted lump, screenshot,
geometry, input recording from a commercial game or executable is distributed.
No imported game code ran.

| Source | Entries inspected | Visible meshes | Runtime initialized | Proven wins |
|---|---:|---:|---:|---:|
| DOOM.WAD | 36 | 36 | 2 | 0 |
| DOOM2.WAD | 32 | 32 | 3 | 0 |
| Quake pak0.pak | 70 BSP29 entries | 57 | 57 | 0 |
| CC0 controls | 9 | 7 | 5 | 3 |

Counts overlap. The 13 Quake `maps/b_*.bsp` auxiliary brush assets are not
campaign maps. They remain **catalogued** with a leaf visibility offset error;
the importer did not establish geometry or check their triggers. The other 57
include multiplayer and test scenes, not just campaign levels. Of these, 42
contain change-level triggers without the explicit bounds Studio requires;
the other 15 lack a supported exit too. No `progs.dat` logic is inferred.
Only E1M9, E2M4, MAP06, MAP09 and MAP10 initialized the sector runtime. The
others lack at least one of door 32, lift 88 or exit 11. Initialization is
not a completion test. **No commercial entry is rated playable.**

## How to read a row

* **Catalogued:** an archive entry or resource was identified. A header-only
  seed, invalid geometry or standalone WAD2 is not a level. A WAD2 needs a
  map and palette. Duplicate WAD markers are reported separately, not merged.
* **Viewable:** the native importer emitted triangles and the wgpu offscreen
  render at 320×180 differed from the same camera and HUD without geometry.
  The inspector fits the mesh to an oblique overview. This does not verify
  every surface, original lighting, sector holes, collision or traversal.
  `runtime` tests the corresponding simulation constructor separately, not
  an actual playthrough. `inspect` probes the mesh even when the game/editor
  cannot start. A graphics backend is required for this check.
* **Playable under Studio rules:** exact source SHA-256 plus entry matches a
  tested route. `tests/corpus.rs` drives `app::Player` with original 60 Hz
  inputs from spawn, seed 19. It requires `Won`, exactly one completion and
  no repeat after another tick. Relay Lock wins at input 1,422. Parallax
  wins at 843 of 853 recorded inputs; the terminal player ignores the last
  ten. Loose and packaged forms are tested separately, not counted as two
  designs. The built-in Rift Station is not an import; `tests/gameplay.rs`
  tests its completion separately. Edited levels do not inherit the proof.
* **Verified for a named compatibility profile:** reserved; no such result
  is claimed. Reaching an exit is not campaign progression, exact original
  rules, demo compatibility or a native save from a different engine.

The table lists missing requirements first, then unsupported trigger types,
line/sector specials and mover limitations. Diagnostics cover the implemented
subset, not every unsupported thing, script or game rule. Materials are flat
color substitutions; `materials` lists emitted WAD IDs (`-` is a placeholder)
or BSP miptex indices. A decoded WAD bundle or PAK palette does not mean
texture mapping. Empty lists after a parse failure mean **not assessed**.
The negative controls remove PNAMES, replace exit 11 with 999 or replace
the BSP exit with an unknown trigger. None can acquire a playable label by
retaining geometry or a spawn. The small catalogue PWAD also produces a
visible mesh despite not being a complete game map.

## Reproduce from `native/`

```sh
cargo build --locked --offline
target/debug/ozma-native inspect fixtures/parallax.pak
python3 fixtures/generate_corpus.py --check
python3 tools/check_corpus.py
# Optional, only with permission and the exact local archive revisions:
python3 tools/check_corpus.py --local "$PORTMASTER_ROOT"
```

The last command reads `doomengines/iwads/{DOOM,DOOM2}.WAD` and
`quake/quakepaks/pak0.pak` below the supplied root. It verifies digests
before and after and compares every live result. A separate Python directory
reader checks every IWAD map marker and PAK BSP name and index against the
native inspector, so matching totals cannot hide a missing or swapped entry.
Add `--write` to regenerate
after reviewing changes. The reader fingerprint combines the SHA-256 digests
of the source modules listed in `tools/check_corpus.py`. CI replays all
playable controls, reinspects the CC0 sources and checks the stored private
observations against that fingerprint and the table. It **does not** fetch
or retest private content. New private evidence requires a local rerun.

The BSP29 reader now accepts a single terminating NUL in the entity lump
and reads one grayscale byte per luxel rather than three. Parallax was
regenerated to exercise both conventions. Old source-bound overlays and
checkpoints may therefore need to be recreated; do not edit their digests.
