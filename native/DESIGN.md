# RIFT STATION

**Visual direction · Native 3D shooter**

An orbital laboratory built to measure tiny shifts in the distance between two suspended probes has gone dark. The probes now hang several metres out of alignment. Through the observation slit, the pale limb of a planet cuts across the black. Inside, unattended survey machines still sweep the galleries.

The station's mark is a pair of square brackets with the right half displaced one step down. Repeat it at three scales: the two enormous probe housings over the atrium, the illuminated lift jambs, and the brackets around the HUD cell count. In the title, set `STATION` one bitmap row below `RIFT`. Keep the geometry precise; show abandonment through missing panels, exposed mounting ribs and interrupted runs of light. Use original forms and lettering throughout.

## Materials and light

RGB values are 8-bit display colours for `CubeInstance::new`, which already converts them to linear tints. Emission is the separate 0–2 scalar. Use the first five materials for most of the frame.

| Surface or signal | RGB | Emission | Placement |
| --- | --- | ---: | --- |
| Recess | 14, 21, 32 | 0 | Voids between plates, window frames, machine joints |
| Pressure hull | 38, 54, 69 | 0 | Walls and overhead beams |
| Deck | 66, 83, 94 | 0 | Walkable horizontal faces |
| Brushed alloy | 111, 133, 140 | 0 | Stair noses, rail caps, exposed ribs |
| Ceramic | 184, 198, 191 | 0 | Probe shells, survey machine armour |
| Cold work light | 187, 223, 246 | 0.75 | Recessed ceiling bars, planetary limb |
| Guide cyan | 64, 222, 230 | 0.85 | Lift brackets, route ticks, cell core |
| Service amber | 255, 181, 66 | 0.8 | Ammunition and inactive lift indicator |
| Medical mint | 102, 241, 160 | 0.85 | Health kit plus sign |
| Alarm vermilion | 255, 76, 55 | 1.1 | Hostile sensor slit, damage feedback |
| Arc white | 235, 249, 247 | 1.25 | Small cell tips and momentary impact sparks |

Aim for a cool wash from high left and a faint blue fill beneath the galleries. Start with 25% ambient plus 70% diffuse on faces toward the key. Keep top faces brighter than vertical faces and undersides darkest. Place a lighter wall panel behind a dark encounter silhouette. An emissive bar can suggest spill with a wider, dimmer backing plate; no dynamic lights or bloom required.

Blend toward blue-black fog **RGB 19, 32, 47** in linear space. Leave the first 8 m clear, reach about 35% fog at 24 m and cap at 70% by 45 m. Apply half the fog weight to signal lights. The far lift should remain identifiable from spawn, with the upper trusses receding behind it. Keep the HUD clear of fog and scene lighting.

## The measuring hall

Suggested proportions: **26 m wide × 36 m deep × 16 m high**, Y up. Enter at deck level looking along +Z. Frame the hall with a low, dark entry lintel. The first view should show all three elevations, the ascent on the left, and the lift across the room.

- **Deck, 0 m:** Leave a clear central sightline to the lift. Offset two banks of waist-high sample lockers to form alternating cover. Give the first kit a quiet patch of floor away from the guide lights.
- **Service gallery, +4 m:** A broad left stair rises to a 3 m wide U-shaped catwalk along the side walls and far end. Use thin top rails and widely spaced posts so machines remain visible through them. Break the right-hand run of work lights above a secondary stair.
- **Observation bridge, +8 m:** Cross the rear third of the room with a narrow bridge. A tall slit behind it reveals a stepped band of planetary light. Leave the middle third of the ceiling open for the offset probe housings, suspended above the player's line of fire. Keep the near side free of overhead walkways.
- **Far wall:** Recess the lift between oversized bracket jambs. Show a single amber dash while inactive; light both cyan brackets when `lift_active` is true. Repeat short paired cyan ticks at stair landings. Reserve the complete bracket shape for the destination.

## Readable cube silhouettes

Build each object from a few stretched boxes. Give every pickup a dark base, bright inset and distinct outline. Check shapes at 12 m in greyscale. Keep decorative lights off the floor around pickups.

| Object | Construction and recognition cue |
| --- | --- |
| Health | Low, wide ceramic case with a raised mint plus made from two bars on the front and lid. |
| Ammo | Squat dark tray with three upright amber cartridges separated by deep gaps. |
| Cell | Tall cyan spindle between two separated white end caps, held in an open offset bracket. Leave air visible on both sides of the core. |
| Survey machine | Broad ceramic shoulder blocks over a narrow black waist, two short feet, one continuous vermilion eye recessed under a heavy brow. Keep the eye facing the player when attacking, where facing data permits. |
| Smaller airborne variant, if present | Flat dark crossbeam, two hanging ceramic fins, central red eye and a clear gap underneath. Avoid the upright proportions of a cell. |

## Visor HUD

Draw on a **320 × 180** reference grid, origin top left. Scale by the largest whole number that fits, centre the grid and extend only the edge anchors on wider screens. Keep an 8 px safe inset. Use an original uppercase **5 × 7** bitmap alphabet, 1 px tracking and a 9 px line step. Slash the zero, give `1` a foot and leave `C` open. Draw glyphs as solid pixel rectangles with nearest sampling. Use arc white over a 1 px recess shadow; add a dark translucent backing only where text crosses bright scenery.

| Element | Reference placement and behaviour |
| --- | --- |
| Objective | Top centre, y=8. Show `objective` in white, up to 32 characters per line, two lines maximum. Example: `RESTORE THE LIFT`. |
| Cells | Top right, right edge x=312, y=8. Cyan offset brackets around `CELLS 02`. Display the actual count; omit a denominator unless a target is supplied. |
| Health | Bottom left, x=8. Mint `HEALTH` at y=145, white 2× digits at y=156. At 25 or below, use vermilion digits and a `!` beside the label. |
| Ammo | Bottom right, right edge x=312. Amber `AMMO` and white digits on the same baselines as health. At zero show `EMPTY` and retain the zero. |
| Message | Centre at y=121. Show one short white line while `message` is populated, e.g. `CELL RECOVERED`. Clear it without moving the objective. |
| Aim and hit | Centre at (160, 90). Four white 3 px ticks with a 2 px clear centre radius and dark outline. Add four short diagonal white strokes at radius 6–9 px, fading with `hit_marker`. Keep the aim point clear. |
| Hurt | Fade vermilion inward from the screen edges over 14 px, peak opacity 55% scaled by `player_hurt`. Draw beneath text. Avoid full-screen flashes. |

### Overlays

Dim the world with 65% recess black. Hide the reticle, damage effects and live HUD. Centre a 2× heading at y=70 with a single 1× line at y=99. Use the actual bound action names for any additional prompt at y=116; omit unavailable actions.

| State | Heading | Detail |
| --- | --- | --- |
| Won | Cyan `TRANSIT COMPLETE` | `CELLS RECOVERED 02` using the final count |
| Dead | Vermilion `SIGNAL LOST` | `RIFT STATION` |
| Paused | White `PAUSED` | Current objective |

Pause belongs to the host UI while playing. The native `Phase` supplies only playing, won and dead; terminal states take precedence.

## Renderer checklist

Instance one flat-shaded unit cube using metre-based centres and half-extents. Use shallow inset boxes for seams, with a small depth offset to avoid flicker. Batch opaque geometry first, then draw the depth-independent bitmap HUD. Construct the planet strip, station mark, glyphs and icons from rectangles; no imported meshes, fonts or textures are needed. Check the spawn view at native scale: the ascent, lift state, nearest threat and pickup type should each be readable before movement.
