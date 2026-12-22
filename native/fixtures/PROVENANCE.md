# Original format fixture provenance

Both files in this directory were generated from constants and format layouts in
`generate_fixtures.py` for Ozma Native. They contain no third-party game assets,
maps, names, sounds, artwork or code. The author dedicates these fixture bytes
and generator to the public domain under **CC0 1.0 Universal**
(https://creativecommons.org/publicdomain/zero/1.0/), to the extent permitted by law.

Regenerate or verify deterministically:

```sh
python3 generate_fixtures.py
python3 generate_fixtures.py --check
sha256sum -c SHA256SUMS
```

| File | SHA-256 | Authored content | Permitted use / limitation |
|---|---|---|---|
| `original_room_catalogue.pwad` | `11f06cf0a05faf65708fad6827fdce776043e3d0ff0b8cd271c1f8cc4697389c` | Valid 16-byte PWAD directory with six original lumps: `MAP01`, one synthetic `THINGS` spawn record, four square `VERTEXES`, four `LINEDEFS`, four `SIDEDEFS`, one `SECTORS` record using original `OZAWALL0` / `OZAFLOOR` / `OZACEIL1` names. | **Catalogue and structural fixture only.** It deliberately omits BSP segs/subsectors/nodes, reject and blockmap data and real textures. It is not a complete playable map and must not be reported as compatibility-qualified. |
| `original_resource_catalogue.pak` | `dfe485b746a9d6ffdc48ebe71686f4c8c52c30c12a79394efbd8ab467c8b167a` | Valid PACK directory with four original paths: `README.txt`, `gfx/original.meta`, a **header-only** BSP29 seed `maps/original_atrium.bsp`, and a deterministic 768-byte palette `palette/original.pal`. | **Catalogue/header seed only.** The BSP has an original version-29 header and 15 empty lump descriptors; it is not playable geometry. |

The bridge-room game world is originally authored in `../src/game.rs` and its
visual direction in `../DESIGN.md`; no external game content is included there.
The installed system `doom1.wad` used for one read-only catalogue smoke is not
copied into this repository and is not a fixture.
