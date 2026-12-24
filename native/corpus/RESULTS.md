# N12 map-by-map results

[Method and limitations](README.md) · [Local diagnostics including substituted material IDs](local-results.json)

Reader fingerprint: `d9048b6f495f2d21904508b8c71080750c066a048b9b3c8488b5132e198cb0a4`. Single-source mounts. Runtime initialization is not a win.

Only **playable** rows have recorded Studio-rules completions. No named engine profile is verified. All rendered materials use flat substitutions. Indices are zero-based directory positions.

## original_room_catalogue.pwad

SHA-256 `11f06cf0a05faf65708fad6827fdce776043e3d0ff0b8cd271c1f8cc4697389c` · Missing("PLAYPAL")

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `MAP01` | 0 | viewable | 12 | sector map has no door special 32 | PLAYPAL, PNAMES, TEXTURE1, door 32, exit 11, lift 88 | no verified completion |

## original_resource_catalogue.pak

SHA-256 `dfe485b746a9d6ffdc48ebe71686f4c8c52c30c12a79394efbd8ab467c8b167a` · palette absent

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `maps/original_atrium.bsp` | 2 | catalogued | 0 | not tested | gfx/palette.lmp | Invalid("lump outside file") |

## relay_lock.pwad

SHA-256 `8fa76125ba8ca35e1da6b8f66b379a17422cecd1029d6f76859260dcb4a45201` · WAD decoded

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `MAP01` | 0 | playable | 184 | initialized | — | Won once at tick 1422 · [relay_lock_route.trace](../fixtures/traces/relay_lock_route.trace) |

## parallax.bsp

SHA-256 `4c3a63a5406409531bf88ebd0baf7d3dd15607a380cbc2a5e3a7c5031349ea03` · flat colors only

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `loose BSP` | — | playable | 50 | initialized | external palette | Won once at tick 843 · [parallax_route.trace](../fixtures/traces/parallax_route.trace) |

## parallax.pak

SHA-256 `3b8e9ad6cea14ef6ee42717d6b00d51ceff16c5f6e06c8d7f6f28cbadba8b709` · palette + WAD2 decoded

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `maps/parallax.bsp` | 1 | playable | 50 | initialized | — | Won once at tick 843 · [parallax_route.trace](../fixtures/traces/parallax_route.trace) |

## parallax.wad2

SHA-256 `cc42d8a1085068bfc998e379863b8c02ec2830f69d6bab55c132153990cf0259` · texture library; supply a palette and map

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `resources` | — | catalogued | 0 | not tested | — | resource only; no map |

## corpus/unsupported.pwad

SHA-256 `25376e590c30577df71badfe7af6dea66f70cd15c0d578cc0b9241e1e7c9cf6d` · WAD decoded

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `MAP01` | 0 | viewable | 184 | sector map has no exit special 11 | exit 11; line 999 | no verified completion |

## corpus/unsupported.bsp

SHA-256 `0982f30bb2a950ba96d51e425920d60aaf0a5a4a57c25d0a8089d52973e6a348` · flat colors only

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `loose BSP` | — | viewable | 50 | initialized | bounded exit, external palette; trigger_unsupported | no verified completion |

## corpus/missing.pwad

SHA-256 `aad4429ac77252d977b158e8ea130afd9f652a3e7f206d087de7851b428a6eeb` · Missing("PNAMES")

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `MAP01` | 0 | viewable | 184 | initialized | PNAMES | no verified completion |

## DOOM.WAD

SHA-256 `6fdf361847b46228cfebd9f3af09cd844282ac75f3edbb61ca4cb27103ce2e7f` · WAD decoded

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `E1M1` | 7 | viewable | 1850 | sector map has no door special 32 | door 32; line 1, line 109, line 36, line 38, line 48, line 63, sector 1, sector 12, sector 7, sector 8, sector 9 | no verified completion |
| `E1M2` | 18 | viewable | 3888 | sector map has no door special 32 | door 32; line 1, line 103, line 28, line 31, line 46, line 62, line 9, sector 1, sector 12, sector 13, sector 2, sector 3, sector 7, sector 8, sector 9 | no verified completion |
| `E1M3` | 29 | viewable | 3702 | sector map has no door special 32 | door 32; line 1, line 103, line 2, line 20, line 26, line 27, line 31, line 35, line 51, line 62, line 63, line 8, line 90, sector 1, sector 16, sector 7, sector 8, sector 9 | no verified completion |
| `E1M4` | 40 | viewable | 3212 | sector map has no door special 32 | door 32; line 1, line 18, line 2, line 26, line 27, line 31, line 36, line 5, line 62, line 86, line 90, sector 1, sector 12, sector 13, sector 2, sector 7, sector 8, sector 9 | no verified completion |
| `E1M5` | 51 | viewable | 3006 | sector map has no door special 32 | door 32; line 1, line 103, line 2, line 22, line 26, line 27, line 31, line 62, line 70, line 90, line 91, line 97, line 98, sector 1, sector 2, sector 7, sector 8, sector 9 | no verified completion |
| `E1M6` | 62 | viewable | 4788 | sector map has no door special 32 | door 32; line 1, line 103, line 16, line 2, line 26, line 27, line 28, line 36, line 62, line 76, sector 1, sector 12, sector 2, sector 3, sector 7, sector 8, sector 9 | no verified completion |
| `E1M7` | 73 | viewable | 3548 | sector map has no door special 32 | door 32; line 1, line 103, line 2, line 22, line 23, line 26, line 27, line 28, line 31, line 34, line 48, line 62, line 63, line 70, line 90, line 91, line 98, sector 1, sector 12, sector 2, sector 3, sector 7, sector 8, sector 9 | no verified completion |
| `E1M8` | 84 | viewable | 1302 | sector map has no door special 32 | door 32, exit 11, lift 88; line 1, line 2, line 23, line 31, line 62, line 7, line 82, line 91, line 97, sector 1, sector 11, sector 7, sector 8, sector 9 | no verified completion |
| `E1M9` | 95 | viewable | 2292 | initialized | line 1, line 103, line 2, line 20, line 31, line 33, line 34, line 36, line 62, line 90, line 97, sector 16, sector 7, sector 8, sector 9 | no verified completion |
| `E2M1` | 106 | viewable | 1416 | sector map has no door special 32 | door 32, lift 88; line 1, line 102, line 103, line 14, line 26, line 28, line 29, line 36, line 37, line 63, line 7, line 97, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E2M2` | 117 | viewable | 5270 | sector map has no lift trigger special 88 | lift 88; line 1, line 10, line 102, line 103, line 13, line 16, line 19, line 2, line 20, line 21, line 23, line 26, line 27, line 30, line 31, line 33, line 38, line 59, line 73, line 74, line 77, line 8, line 87, line 89, line 9, sector 1, sector 16, sector 2, sector 4, sector 5, sector 7, sector 9 | no verified completion |
| `E2M3` | 128 | viewable | 3450 | sector map has no door special 32 | door 32, lift 88; line 1, line 26, line 48, line 87, line 89, sector 1, sector 2, sector 3, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E2M4` | 139 | viewable | 3974 | initialized | line 1, line 102, line 19, line 2, line 20, line 22, line 23, line 24, line 3, line 31, line 34, line 46, line 48, line 56, line 58, line 62, line 7, line 73, line 74, line 77, line 97, sector 1, sector 12, sector 13, sector 16, sector 3, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E2M5` | 150 | viewable | 4574 | sector map has no door special 32 | door 32, lift 88; line 1, line 103, line 104, line 2, line 20, line 31, line 36, line 51, line 62, line 63, line 7, line 97, sector 1, sector 2, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E2M6` | 161 | viewable | 3658 | sector map has no lift trigger special 88 | lift 88; line 1, line 103, line 2, line 20, line 23, line 27, line 31, line 33, line 37, line 48, line 61, line 73, line 74, sector 1, sector 12, sector 2, sector 3, sector 7, sector 9 | no verified completion |
| `E2M7` | 172 | viewable | 6340 | sector map has no lift trigger special 88 | lift 88; line 1, line 102, line 103, line 16, line 20, line 33, line 34, line 65535, line 97, sector 1, sector 13, sector 16, sector 2, sector 3, sector 4, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E2M8` | 183 | viewable | 632 | sector map has no door special 32 | door 32, exit 11, lift 88; line 7, line 75, line 86 | no verified completion |
| `E2M9` | 194 | viewable | 580 | sector map has no exit special 11 | exit 11, lift 88; line 103, line 31, line 33, line 34, line 52, sector 16, sector 8, sector 9 | no verified completion |
| `E3M1` | 205 | viewable | 770 | sector map has no door special 32 | door 32, exit 11, lift 88; line 1, line 18, line 31, line 37, line 42, line 52, line 61, line 62, sector 1, sector 5, sector 9 | no verified completion |
| `E3M2` | 216 | viewable | 1776 | sector map has no exit special 11 | exit 11, lift 88; line 103, line 2, line 23, line 3, line 30, line 31, line 36, line 38, line 46, line 52, sector 16, sector 8, sector 9 | no verified completion |
| `E3M3` | 227 | viewable | 4104 | sector map has no door special 32 | door 32, exit 11; line 1, line 102, line 18, line 19, line 26, line 48, line 52, line 62, line 7, sector 12, sector 16, sector 3, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E3M4` | 238 | viewable | 3856 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 102, line 103, line 18, line 2, line 27, line 31, line 33, line 42, line 52, line 61, line 73, line 74, line 75, line 86, line 97, sector 16, sector 5, sector 7, sector 9 | no verified completion |
| `E3M5` | 249 | viewable | 5260 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 102, line 103, line 2, line 23, line 31, line 34, line 38, line 40, line 44, line 52, line 61, line 73, line 74, line 82, line 90, line 97, sector 16, sector 7, sector 8, sector 9 | no verified completion |
| `E3M6` | 260 | viewable | 2434 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 102, line 103, line 19, line 31, line 37, line 38, line 39, line 48, line 51, line 52, line 56, line 61, line 63, line 75, line 82, line 97, sector 12, sector 16, sector 7, sector 9 | no verified completion |
| `E3M7` | 271 | viewable | 3466 | sector map has no door special 32 | door 32, exit 11; line 1, line 103, line 2, line 20, line 26, line 31, line 33, line 34, line 37, line 52, line 62, line 97, sector 2, sector 5, sector 8, sector 9 | no verified completion |
| `E3M8` | 282 | viewable | 418 | sector map has no door special 32 | door 32, exit 11, lift 88; line 2, line 31 | no verified completion |
| `E3M9` | 293 | viewable | 1710 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 104, line 18, line 23, line 31, line 33, line 37, line 38, line 39, line 42, line 52, line 61, line 62, sector 1, sector 5, sector 8, sector 9 | no verified completion |
| `E4M1` | 304 | viewable | 1674 | sector map has no exit special 11 | exit 11, lift 88; line 102, line 117, line 123, line 126, line 19, line 23, line 31, line 33, line 48, line 52, line 56, line 60, line 97, sector 1, sector 17, sector 7, sector 9 | no verified completion |
| `E4M2` | 315 | viewable | 3018 | sector map has no door special 32 | door 32, lift 88; line 105, line 109, line 112, line 117, line 118, line 133, line 137, line 2, line 20, line 31, line 38, line 51, line 62, line 97, sector 13, sector 17, sector 2, sector 5, sector 8, sector 9 | no verified completion |
| `E4M3` | 326 | viewable | 3156 | sector map has no exit special 11 | exit 11; line 114, line 120, line 123, line 135, line 2, line 20, line 28, line 31, line 45, line 47, line 52, line 62, line 65, line 71, line 83, line 97, sector 5, sector 8, sector 9 | no verified completion |
| `E4M4` | 337 | viewable | 2502 | sector map has no door special 32 | door 32, exit 11, lift 88; line 102, line 114, line 123, line 19, line 31, line 33, line 38, line 52, line 62, line 97, sector 1, sector 16, sector 2, sector 5, sector 9 | no verified completion |
| `E4M5` | 348 | viewable | 4112 | sector map has no door special 32 | door 32; line 1, line 26, line 27, line 28, line 62, line 97, sector 17, sector 5, sector 7, sector 9 | no verified completion |
| `E4M6` | 359 | viewable | 5522 | sector map has no door special 32 | door 32, lift 88; line 109, line 112, line 117, line 118, line 123, line 133, line 134, line 136, line 2, line 22, line 23, line 31, line 38, line 97, sector 17, sector 5, sector 8, sector 9 | no verified completion |
| `E4M7` | 370 | viewable | 4764 | sector map has no door special 32 | door 32; line 1, line 101, line 103, line 109, line 114, line 115, line 120, line 123, line 125, line 135, line 20, line 22, line 23, line 25, line 26, line 27, line 28, line 30, line 48, line 5, line 59, line 62, line 73, line 74, line 97, sector 1, sector 17, sector 2, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `E4M8` | 381 | viewable | 5046 | sector map has no door special 32 | door 32, exit 11, lift 88; line 1, line 117, line 118, line 123, line 127, line 20, line 33, line 34, line 52, line 63, line 97, sector 16, sector 17, sector 5, sector 8, sector 9 | no verified completion |
| `E4M9` | 392 | viewable | 5852 | sector map has no door special 32 | door 32; line 1, line 102, line 27, line 62, line 97, sector 8, sector 9 | no verified completion |

## DOOM2.WAD

SHA-256 `10d67824b11025ddd9198e8cfc87ca335ee6e2d3e63af4180fa9b8a471893255` · WAD decoded

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `MAP01` | 6 | viewable | 1376 | sector map has no door special 32 | door 32, lift 88; line 1, line 102, line 103, line 2, line 31, line 62, sector 9 | no verified completion |
| `MAP02` | 17 | viewable | 2014 | sector map has no lift trigger special 88 | lift 88; line 102, line 109, line 114, line 117, line 135, line 97, sector 3, sector 9 | no verified completion |
| `MAP03` | 28 | viewable | 2380 | sector map has no door special 32 | door 32, lift 88; line 103, line 109, line 114, line 120, line 123, line 19, line 20, line 26, line 33, line 97, sector 2, sector 9 | no verified completion |
| `MAP04` | 39 | viewable | 2114 | sector map has no door special 32 | door 32; line 102, line 109, line 114, line 134, line 136, line 138, line 139, line 141, line 18, line 97, line 99, sector 16, sector 8, sector 9 | no verified completion |
| `MAP05` | 50 | viewable | 3420 | sector map has no lift trigger special 88 | lift 88; line 103, line 106, line 109, line 114, line 115, line 117, line 120, line 123, line 22, line 28, line 3, line 34, line 62, line 86, line 97, sector 2, sector 9 | no verified completion |
| `MAP06` | 61 | viewable | 3630 | initialized | line 109, line 114, line 115, line 117, line 120, line 123, line 136, line 19, line 2, line 20, line 23, line 33, line 49, line 61, line 62, line 74, line 97, sector 1, sector 16, sector 7, sector 8, sector 9 | no verified completion |
| `MAP07` | 72 | viewable | 590 | sector map has no door special 32 | door 32, lift 88; line 23, line 31, line 38, line 71, sector 9 | no verified completion |
| `MAP08` | 83 | viewable | 2304 | sector map has no door special 32 | door 32; line 1, line 103, line 125, line 2, line 20, line 3, line 31, line 33, line 34, line 37, line 38, line 46, line 48, line 61, line 62, line 8, line 97, sector 1, sector 16, sector 5, sector 8, sector 9 | no verified completion |
| `MAP09` | 94 | viewable | 2296 | initialized | line 1, line 100, line 102, line 103, line 109, line 112, line 120, line 123, line 15, line 18, line 2, line 22, line 23, line 3, line 31, line 34, line 38, line 61, line 62, line 63, line 86, line 97, sector 1, sector 16, sector 2, sector 5, sector 7, sector 9 | no verified completion |
| `MAP10` | 105 | viewable | 3744 | initialized | line 1, line 114, line 126, line 2, line 27, line 4, line 46, line 62, line 63, line 71, line 90, line 97, sector 1, sector 13, sector 17, sector 2, sector 3, sector 7, sector 9 | no verified completion |
| `MAP11` | 116 | viewable | 3466 | sector map has no door special 32 | door 32, lift 88; line 1, line 102, line 105, line 109, line 117, line 120, line 123, line 20, line 26, line 28, line 48, line 62, line 97, sector 17, sector 3, sector 7, sector 8, sector 9 | no verified completion |
| `MAP12` | 127 | viewable | 2872 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 103, line 119, line 18, line 2, line 22, line 26, line 27, line 33, line 36, line 37, line 39, line 52, line 59, line 61, line 62, line 71, line 87, line 89, line 97, sector 1, sector 12, sector 16, sector 5, sector 8, sector 9 | no verified completion |
| `MAP13` | 138 | viewable | 4156 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 102, line 103, line 19, line 2, line 23, line 26, line 3, line 31, line 33, line 34, line 36, line 38, line 48, line 52, line 62, line 7, line 73, line 74, line 77, line 83, line 87, line 89, line 97, sector 1, sector 12, sector 16, sector 8, sector 9 | no verified completion |
| `MAP14` | 149 | viewable | 6774 | sector map has no door special 32 | door 32, lift 88; line 105, line 114, line 117, line 120, line 123, line 26, line 33, line 42, line 60, line 61, line 62, line 63, line 73, line 74, sector 17 | no verified completion |
| `MAP15` | 160 | viewable | 6474 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 103, line 105, line 106, line 109, line 117, line 119, line 120, line 123, line 124, line 127, line 13, line 137, line 2, line 23, line 27, line 30, line 31, line 33, line 35, line 52, line 62, line 71, line 97, sector 16, sector 17, sector 2, sector 3, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `MAP16` | 171 | viewable | 2786 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 103, line 106, line 123, line 126, line 31, line 33, line 46, line 52, line 62, line 97, sector 17, sector 5, sector 7, sector 9 | no verified completion |
| `MAP17` | 182 | viewable | 4988 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 102, line 103, line 105, line 109, line 112, line 117, line 118, line 120, line 123, line 16, line 19, line 2, line 20, line 30, line 31, line 33, line 34, line 48, line 52, line 62, line 63, line 97, sector 1, sector 16, sector 17, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `MAP18` | 193 | viewable | 2378 | sector map has no exit special 11 | exit 11, lift 88; line 1, line 102, line 103, line 19, line 23, line 3, line 34, line 35, line 36, line 45, line 46, line 5, line 52, line 62, line 7, line 97, sector 1, sector 12, sector 16, sector 2, sector 3, sector 9 | no verified completion |
| `MAP19` | 204 | viewable | 4972 | sector map has no exit special 11 | exit 11; line 1, line 102, line 103, line 18, line 19, line 23, line 31, line 33, line 34, line 36, line 39, line 47, line 48, line 52, line 61, line 62, line 63, line 67, line 68, line 7, line 71, line 73, line 74, line 87, line 89, line 90, line 97, sector 4, sector 8, sector 9 | no verified completion |
| `MAP20` | 215 | viewable | 3692 | sector map has no door special 32 | door 32, exit 11; line 1, line 103, line 117, line 126, line 18, line 2, line 22, line 31, line 36, line 38, line 46, line 52, line 62, line 70, line 83, line 90, line 91, line 94, line 97, sector 16, sector 2, sector 3, sector 5, sector 8, sector 9 | no verified completion |
| `MAP21` | 226 | viewable | 1142 | sector map has no exit special 11 | exit 11, lift 88; line 103, line 109, line 127, line 23, line 33, line 34, line 36, line 52, line 62, line 71, line 97, sector 7, sector 8 | no verified completion |
| `MAP22` | 237 | viewable | 2252 | sector map has no lift trigger special 88 | lift 88; line 109, line 114, line 117, line 118, line 123, line 33, line 62, line 68, line 97, sector 16, sector 17, sector 3, sector 7, sector 9 | no verified completion |
| `MAP23` | 248 | viewable | 1526 | sector map has no door special 32 | door 32, exit 11, lift 88; line 109, line 118, line 16, line 18, line 2, line 3, line 31, line 34, line 46, line 52, line 61, line 62, line 71, line 97, sector 1, sector 17, sector 2, sector 5, sector 8, sector 9 | no verified completion |
| `MAP24` | 259 | viewable | 4538 | sector map has no exit special 11 | exit 11; line 1, line 102, line 103, line 19, line 2, line 20, line 22, line 23, line 28, line 35, line 36, line 5, line 52, line 62, line 67, line 7, line 97, sector 1, sector 16, sector 2, sector 7, sector 8, sector 9 | no verified completion |
| `MAP25` | 270 | viewable | 3032 | sector map has no exit special 11 | exit 11, lift 88; line 105, line 117, line 120, line 123, line 52, line 60, line 62, line 63, line 97, sector 13, sector 17, sector 3, sector 7, sector 8, sector 9 | no verified completion |
| `MAP26` | 281 | viewable | 3480 | sector map has no exit special 11 | exit 11; line 103, line 105, line 109, line 114, line 115, line 116, line 117, line 118, line 119, line 123, line 2, line 22, line 33, line 34, line 35, line 37, line 52, line 62, line 63, line 90, line 97, sector 1, sector 16, sector 17, sector 3, sector 5, sector 7, sector 8, sector 9 | no verified completion |
| `MAP27` | 292 | viewable | 3660 | sector map has no exit special 11 | exit 11; line 1, line 103, line 109, line 110, line 112, line 114, line 115, line 117, line 120, line 2, line 23, line 27, line 28, line 31, line 35, line 36, line 38, line 39, line 46, line 52, line 60, line 61, line 62, line 7, line 71, line 97, sector 10, sector 17, sector 4, sector 7, sector 8, sector 9 | no verified completion |
| `MAP28` | 303 | viewable | 2884 | sector map has no door special 32 | door 32, exit 11; line 1, line 119, line 138, line 139, line 2, line 3, line 31, line 33, line 34, line 35, line 36, line 46, line 48, line 52, line 61, line 62, line 70, line 97, sector 17, sector 5, sector 9 | no verified completion |
| `MAP29` | 314 | viewable | 4370 | sector map has no door special 32 | door 32, exit 11, lift 88; line 1, line 102, line 103, line 109, line 119, line 123, line 126, line 131, line 18, line 2, line 20, line 38, line 52, line 71, line 86, line 97, sector 1, sector 16, sector 17, sector 3, sector 7, sector 8 | no verified completion |
| `MAP30` | 325 | viewable | 366 | sector map has no door special 32 | door 32, exit 11, lift 88; line 140, line 48, line 62, line 97, sector 7, sector 8 | no verified completion |
| `MAP31` | 336 | viewable | 2472 | sector map has no door special 32 | door 32, lift 88; line 1, line 31, line 51, sector 1, sector 17, sector 9 | no verified completion |
| `MAP32` | 347 | viewable | 752 | sector map has no door special 32 | door 32, lift 88; line 1, line 109, line 31, sector 9 | no verified completion |

## Quake pak0.pak

SHA-256 `13e7532da066ab19d951f1ca1d2314af94ab75c7e156bd76006d339e12cb52ed` · palette decoded

| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |
|---|---:|---|---:|---|---|---|
| `maps/b_batt0.bsp` | 378 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_batt1.bsp` | 379 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_bh10.bsp` | 380 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_bh100.bsp` | 381 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_bh25.bsp` | 382 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_exbox2.bsp` | 383 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_explob.bsp` | 384 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_nail0.bsp` | 385 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_nail1.bsp` | 386 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_rock0.bsp` | 387 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_rock1.bsp` | 388 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_shell0.bsp` | 389 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/b_shell1.bsp` | 390 | catalogued | 0 | not tested | — | Invalid("leaf visibility offset") |
| `maps/base32b.bsp` | 376 | viewable | 39494 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/death32c.bsp` | 391 | viewable | 30412 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm1.bsp` | 393 | viewable | 6508 | initialized | bounded exit; func_button, func_door_secret, multiple func_door, trigger_changelevel without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm2.bsp` | 395 | viewable | 15410 | initialized | bounded exit; func_button, func_plat, func_train, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm3.bsp` | 397 | viewable | 9552 | initialized | bounded exit; func_plat, trigger_changelevel without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm4.bsp` | 399 | viewable | 5378 | initialized | bounded exit; trigger_changelevel without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm5.bsp` | 401 | viewable | 5810 | initialized | bounded exit; func_button, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm6.bsp` | 403 | viewable | 6670 | initialized | bounded exit; func_door_secret, trigger_changelevel without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm7.bsp` | 405 | viewable | 11010 | initialized | bounded exit; func_plat, trigger_changelevel without explicit bounds, trigger_teleport | no verified completion |
| `maps/dm8.bsp` | 407 | viewable | 5764 | initialized | bounded exit; func_plat, trigger_changelevel without explicit bounds, trigger_push | no verified completion |
| `maps/e1m1.bsp` | 409 | viewable | 17842 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e1m2.bsp` | 411 | viewable | 16548 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e1m3.bsp` | 413 | viewable | 14053 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e1m4.bsp` | 415 | viewable | 18280 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e1m5.bsp` | 417 | viewable | 15546 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e1m6.bsp` | 419 | viewable | 12422 | initialized | bounded exit; func_button, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e1m7.bsp` | 421 | viewable | 4902 | initialized | bounded exit; func_button, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_once, trigger_relay, trigger_teleport | no verified completion |
| `maps/e1m8.bsp` | 423 | viewable | 9734 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m1.bsp` | 424 | viewable | 16937 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m2.bsp` | 426 | viewable | 19878 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m3.bsp` | 428 | viewable | 17192 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m4.bsp` | 430 | viewable | 20417 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m5.bsp` | 432 | viewable | 17702 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m6.bsp` | 434 | viewable | 21498 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e2m7.bsp` | 436 | viewable | 17646 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m1.bsp` | 438 | viewable | 15700 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m2.bsp` | 440 | viewable | 11360 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m3.bsp` | 442 | viewable | 13964 | initialized | bounded exit; func_button, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m4.bsp` | 444 | viewable | 18978 | initialized | bounded exit; func_button, func_door_secret, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_push, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m5.bsp` | 446 | viewable | 18906 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_push, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m6.bsp` | 448 | viewable | 19966 | initialized | bounded exit; func_button, func_illusionary, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e3m7.bsp` | 450 | viewable | 15548 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m1.bsp` | 452 | viewable | 15536 | initialized | bounded exit; func_button, func_door_secret, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m2.bsp` | 454 | viewable | 15382 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m3.bsp` | 456 | viewable | 13328 | initialized | bounded exit; func_button, func_illusionary, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m4.bsp` | 458 | viewable | 17242 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_plat, func_train, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m5.bsp` | 460 | viewable | 15626 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m6.bsp` | 462 | viewable | 11928 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m7.bsp` | 464 | viewable | 17976 | initialized | bounded exit; func_button, func_door_secret, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/e4m8.bsp` | 466 | viewable | 15002 | initialized | bounded exit; func_button, func_door_secret, func_illusionary, func_plat, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_counter, trigger_monsterjump, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/end.bsp` | 468 | viewable | 7512 | initialized | bounded exit; func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_hurt without explicit bounds, trigger_multiple without explicit bounds, trigger_once, trigger_relay, trigger_secret, trigger_teleport | no verified completion |
| `maps/start.bsp` | 470 | viewable | 17111 | initialized | bounded exit; func_bossgate, func_episodegate, func_wall, multiple func_door, trigger_changelevel without explicit bounds, trigger_multiple without explicit bounds, trigger_onlyregistered, trigger_setskill, trigger_teleport | no verified completion |
| `maps/test/mals_combatbox.bsp` | 472 | viewable | 828 | initialized | bounded exit | no verified completion |
| `maps/test/test_aiming.bsp` | 473 | viewable | 124 | initialized | bounded exit | no verified completion |
| `maps/test/test_barrierjump.bsp` | 474 | viewable | 232 | initialized | bounded exit; func_door_secret | no verified completion |
| `maps/test/test_button.bsp` | 475 | viewable | 132 | initialized | bounded exit; func_button, func_door_secret | no verified completion |
| `maps/test/test_characters.bsp` | 476 | viewable | 376 | initialized | bounded exit | no verified completion |
| `maps/test/test_door.bsp` | 477 | viewable | 120 | initialized | bounded exit; func_door_secret | no verified completion |
| `maps/test/test_invis.bsp` | 478 | viewable | 184 | initialized | bounded exit | no verified completion |
| `maps/test/test_laser.bsp` | 479 | viewable | 244 | initialized | bounded exit | no verified completion |
| `maps/test/test_monster_zoo.bsp` | 480 | viewable | 132 | initialized | bounded exit | no verified completion |
| `maps/test/test_nodes.bsp` | 481 | viewable | 98 | initialized | bounded exit | no verified completion |
| `maps/test/test_obstacles.bsp` | 482 | viewable | 1042 | initialized | bounded exit; trigger_push, trigger_teleport | no verified completion |
| `maps/test/test_powerup.bsp` | 483 | viewable | 124 | initialized | bounded exit | no verified completion |
| `maps/test/test_rockets.bsp` | 484 | viewable | 92 | initialized | bounded exit | no verified completion |
| `maps/test/test_shadow.bsp` | 485 | viewable | 964 | initialized | bounded exit; func_wall | no verified completion |
| `maps/test/test_walkoffledge.bsp` | 488 | viewable | 130 | initialized | bounded exit; trigger_teleport | no verified completion |
