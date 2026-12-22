# Rift Station · playable fixture designs

These two original layouts and their fixture data are dedicated under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). Generate all art from the colours and shapes below. Use format identifiers only; include no commercial map, artwork, sound, script or game data. Keep the catalogue seeds in `fixtures/PROVENANCE.md` unchanged.

Coordinates are source units: east +X, north +Y, up +Z, yaw 0° east, 90° north. Rectangles give `x range × y range`. Routes specify player feet; test with radius 16, height 56, step limit 18, jumping disabled. Gameplay values below define the fixture's original rules.

## N05/N07 · Relay Lock — `relay_lock.pwad`, `MAP01`

Top down, follow the eastbound centreline y=96, then turn north in the relay bay. Each row is one rectangular sector in index order. Light 176 throughout, sector special and tag zero unless specified.

| ID | Space | X × Y | Floor / ceiling |
|---|---|---|---|
| 0 | Intake | 0..256 × 0..192 | 0 / 160 |
| 1 | Tread | 256..320 × 32..160 | 16 / 160 |
| 2 | Tread | 320..384 × 32..160 | 32 / 160 |
| 3 | Key landing | 384..512 × 32..160 | 48 / 160 |
| 4 | Blue shutter | 512..544 × 32..160 | 48 / 48 closed, 156 open |
| 5 | Relay bay | 544..800 × 0..256 | 48 / 256 |
| 6 | Lift, tag 7 | 608..736 × 256..384 | 144 raised, 48 lowered / 256 |
| 7 | Dispatch | 544..800 × 384..576 | 144 / 256 |

Split edges at every neighbour endpoint and at special-line endpoints. Emit one shared two-sided line (flag 4, middle `-`, upper `OZAHULL`, lower `OZATRIM`) per common interval. All other edges are one-sided blocking walls (flag 1, interior on right, middle `OZAHULL`). Use `OZADECK` floors and `OZACEIL` ceilings. Recompute the opening from the higher floor and lower ceiling at each moving boundary; clip or hide closed spans. Zero all unspecified line specials/tags.

| Directed line | Special / tag | Action from right side |
|---|---|---|
| (512,160) → (512,32) | 32 / 0 | D1 blue key, raise back sector 4 ceiling to lowest adjacent ceiling minus 4; stay open. Mark front upper `OZAGUIDE`. Failed use preserves trigger. |
| (608,224) → (736,224) | 88 / 7 | WR lower, wait, raise. Internal two-sided line, both sides sector 5; no wall or polygon split required for rendering. Cross north to call lift. |
| (640,576) → (704,576) | 11 / 0 | S1 normal exit, `OZAGUIDE` middle. Use within 64 units to complete. |

Move shutter at 70 units/s and lift at 140 units/s. Hold low for 3 s, carry rider up, ignore calls while busy; allow another crossing after return. The 96-unit rise blocks walking onto the idle lift.

`THINGS` order below; flags 7, floor placement, yaw 0 unless given. IDs select original actors; never require external sprites. Start at 75/100 HP, 12/60 cells. Collect on contact, clamp to cap, consume once when effective.

| Type | XY | Fixture mapping |
|---|---|---|
| 1 | 64,96 | Player 1 |
| 2011 | 128,96 | Stimpack → mint kit, +10 HP |
| 2007 | 192,96 | Clip → amber pack, +10 cells |
| 5 | 432,64 | Blue keycard → relay credential, retained |
| 3004 | 688,96 | Zombieman → survey sentry, yaw 180°, 30 HP |
| 9 | 672,496 | ShotgunGuy → pulse guard, yaw 270°, 40 HP |

**`level_game` trace:** walk east through both pickups (85 HP, 22 cells before firing), climb to (464,112) avoiding the key. Use east; verify refusal and blocked crossing. Detour to key, return, use, wait for full clearance. Clear sentry, turn north at (672,96), cross y=224, board at (672,320) when low. Ride to 144, clear guard, use north at (672,544). Assert one exit event. Separately miss a cycle and recross to verify recall.

## N06/N08 · Parallax Atrium — `maps/parallax.bsp`

Generate identical little-endian BSP29 bytes loose and inside `parallax.pak`. Interior 768 × 640 × 384, from (0,0,0) to (768,640,384). Seal with 16-unit exterior solids. Looking north, a west ramp climbs to a transverse gallery; a vertical shuttle connects its east end to the high return deck.

| Solid | X × Y | Z bounds |
|---|---|---|
| Ramp | 32..160 × 128..512 | 0 to `(y−128)/3` |
| Gallery | 32..544 × 512..640 | 112..128 |
| Shuttle `*1` at rest | 544..672 × 512..640 | 112..128; rises 128 |
| Return deck | 544..672 × 192..512 | 240..256 |

World faces: inward floor, ceiling and four walls; exposed ramp slope and triangular cheeks; deck tops, undersides and exposed edge strips. Remove buried faces, split at intersections/BSP cuts, wind toward air. Shuttle has six outward quads in its own model, excluded from static solids. Keep air beneath decks navigable. Supply valid signed surfedge loops, planes, texture axes, embedded 64² mip textures, style-0 grayscale lightmaps (160 tops, 112 sides, 80 undersides), nodes, non-solid leaves with conservative all-visible PVS, solid leaf 0 and clip hulls. Test downward traces at (320,576) from z=200 and 80: hit 128 and 0 respectively.

Entity lump: `worldspawn` first. Point origins below use the player hull convention (feet 24 below origin for spawn). Trigger boxes are non-rendered brush models in map coordinates with zero translation.

| Class | Origin or bounds | Keys / original behavior |
|---|---|---|
| `info_player_start` | 96 48 24 | `angle=90` |
| `item_health` | 96 96 16 | Mint kit, +10 HP |
| `item_shells` | 256 576 144 | Amber pack, +10 cells |
| `func_door` | `model=*1` | Vertical shuttle: `targetname=rise`, `angle=-1`, `lip=-112` (16 − lip = 128 travel), `speed=64`, `wait=3`; carry rider, then return. |
| `trigger_multiple` | `*2` 592..624 × 560..592 × 128..176 | `target=rise`, `wait=8`; on entry activate idle shuttle. |
| `trigger_hurt` | `*3` 288..416 × 224..352 × 0..16 | `dmg=5` on contact, once per second while touching; mark floor vermilion. |
| `trigger_changelevel` | `*4` 544..672 × 208..256 × 256..336 | `map=parallax`; emit one transition request, stop trace before reload. |

**`level_game` trace:** walk north to (96,576), verify kit and continuous ramp ascent to 128. Go east through ammo to (608,576), wait 2 s after activation for top stop at 256. Walk south to (608,232) for exit. Passing directly below the exit at z=0 must do nothing. In a separate run touch hazard for one tick and assert −5 HP. Compare loose and packaged checkpoint states, including model translation and transition destination.

## Shared procedural materials

Reserve palette indices 1–8 in order (sRGB hex): `OZAHULL` **263645**, `OZADECK` **42535E**, `OZACEIL` **0E1520**, `OZATRIM` **6F858C**, `OZAGUIDE` **40DEE6**, `OZAAMMO` **FFB542**, `OZAMED` **66F1A0**, `OZAHOT` **FF4C37**. Use 4-pixel alloy seams on 64-unit plates, paired cyan brackets at destinations, amber bars for ammo and mint crosses for kits. Store the same palette in PWAD `PLAYPAL` and a BSP companion `gfx/palette.lmp` for both mount modes.
