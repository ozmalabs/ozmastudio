# Native 3D shooter and classic level interoperability

**Delivery requirements · N00–N15 · first target: Linux desktop, single player.**
See the [feasibility and implementation record](native-shooter-status.md) for
the original slice, import and gameplay tests, editing and persistence through
the [N12 corpus](../native/corpus/README.md). The [native runtime](../native/README.md)
is independent. N13–N15 are incomplete. The task descriptions below retain
their original acceptance conditions; the fixtures do not establish compatibility
with arbitrary maps or release readiness.

Build an original first-person experience in Studio. A player can open a local level, inspect its dependencies, choose a supported rules profile, play it, then return to the same editable Studio scene. An author can build and ship an original level without either legacy format.

## Definition of native

One compiled Rust application owns the simulation, local input, GPU presentation and audio mix. Studio supplies the player and editor views of the same world. Use OS and GPU drivers through native libraries. No browser, remote frames, external game executable, DOS emulator, subprocess mixer or Python/Tk dependency in the shipping player. The player works disconnected, with no Ozagia account, model service or server. The SDK describes interoperable resources and observations. Runtime state stays in process; do not serialize a scene or negotiate capabilities on every frame.

`graph/rift.py` is a disposable gameplay experiment. Retain its useful control and encounter tests where applicable. Its column renderer cannot represent vertically overlapping rooms. `graph/native.py` demonstrates EGL lifecycle and readback; move interactive presentation to a swapchain. Keep readback for tests, captures and requested previews. Preserve the existing graph workspace as an independent consumer.

## Compatibility contract

Offer four distinct results in the import inspector: **catalogued**, **viewable**, **playable under Studio rules**, **verified for a named compatibility profile**. Report the highest proven result per map and enumerate missing dependencies, unsupported triggers and substituted materials. A visible spawn alone cannot pass a playability gate.

| Local input | Required interpretation | Initial acceptance test |
|---|---|---|
| Doom-family IWAD / PWAD | An ordered lump directory. Resolve the base resource set and explicit overlays, preserve duplicate names, namespaces and map boundaries. Detect map dialect from structure. | Open a freely licensed base and an independently authored overlay; select a map, resolve its resources, play through an exit. |
| Classic binary sector map | Preserve sectors, sidedefs, adjacency, flags, tags, things and moving surfaces. Convert fixed geometry to render meshes while retaining collision and trigger semantics. | Walk stairs, interact with a door and lift, cross a trigger, test a blocked route and reach the exit. |
| Quake WAD2 | A resource container. Identify lumps by type and resolve palette dependencies. A texture library by itself has no playable level. | Browse and apply an imported texture to an original Studio level. Clearly explain how to supply a map. |
| Quake PAK / loose BSP29 | PAK is a virtual filesystem. BSP29 provides 3D geometry, entities, visibility, lightmaps, collision hulls and moving submodels. Resolve embedded and external dependencies separately. | Select a BSP from a PAK and as a loose file. Traverse stacked rooms, a ramp, a moving brush and a level change in both. |
| Optional models and sound | Admit supported animated meshes, sprites, palettes and sound with explicit size limits. | Preview animation and positional sound with a declared fallback for missing optional resources. |

**Scope boundary.** A player selects content they own or are authorized to use. Public fixtures use original, redistributable assets with recorded provenance. Do not package commercial games or copy their characters, levels, sounds or artwork. The first release targets format-compatible levels under original rules. Exact campaign behavior, demos, saves, multiplayer protocol compatibility and arbitrary mods require separate qualification. Quake game logic can live in `progs.dat`; geometry does not supply those rules. Do not run imported code. A later separately reviewed compatibility provider can use appropriately supplied source and assets under their licenses. Keep that decision independent of the native player.

Defer Hexen-format maps, UDMF, advanced port extensions, WAD3, BSP2, Quake II/III formats, scripts and mod VMs. Identify them explicitly and refuse unsupported execution. Never mask a missing progression requirement by silently opening a door or inventing a level exit.

## Ownership and SDK decisions

| Owner | Responsibilities | First integration proof |
|---|---|---|
| **Ozma Studio** | Native application, content browser, import adapters, editable world, gameplay, physics, AI, play mode, inspector, replay and packaging. | Player and editor open the same pinned world; exiting play discards runtime changes without losing edits. |
| **Ozma runtime** | Audit the actual `ozma-desktop`, `ozma-input`, `ozma-hid`, `ozma-audio`, `ozma-media`, `ozma-display-ir` and `ozma-sync` crates. Reuse viable local providers behind small adapters. | Trace a relative mouse delta to a submitted frame and a simulation event to a mixed sound. Document platform dependencies and any required native provider additions. |
| **Ozma SDK** | Portable definitions, validators, capability negotiation, conformance vectors and compatibility reports. | A second consumer reads a cooked scene manifest, resolves its assets and projects the same camera without linking shooter code. |
| **Ozagia** | Optional development orchestration and offline qualification evidence only. | Disconnect Ozagia and networking; run the complete player test successfully. |

Audit existing contracts before proposing new ones. `org.ozma.world-view/1` is a presentation camera/environment profile; `org.ozma.authored-world/1` carries landmarks, conditions and cuts. Neither describes a collision world. Preserve both formats. Provide explicit conversion with a loss report for unsupported projection, camera and lighting parameters. Avoid encoding physics as graph workload fields.

Propose SDK changes only where two independent consumers need the same meaning:

1. **Resource manifest and import report:** stable source IDs, content digests, mount order, dependency roles, limits, provenance and per-feature diagnostics. Keep private file paths out of exports.
2. **Spatial scene:** units, basis and handedness, parent transforms, mesh ranges, normals, UV sets, materials, lightmaps, bounds, camera projection and stable entity references. Keep binary vertex and texture buffers separate from descriptive records.
3. **Input and timing:** relative motion, button transitions, action maps, focus epochs, tick indices and clock conversion. Clear held keys and release pointer capture on focus loss.
4. **Audio and presentation:** listener pose, emitter identity, sample frame, gain, bus, frame time and presentation feedback. Permit mute and headless hosts without changing world state.
5. **Replay envelope:** source and build digests, seed, rules revision, ordered inputs, checkpoint hashes and mismatch diagnostics. Keep shooter-specific state private to the profile.

For each accepted gap: record a use case, alternatives and owner; publish a draft, positive and negative fixtures, Python/TypeScript validation and a Rust consumer test. Reject unknown mandatory capabilities. Use the existing registry checks unchanged. No global Game IR or reserved simulation identifiers: follow the [joint Bigville decision process](../implementation-plan.md#deferred-joint-track--simulation-ir) before generalizing simulation. The local shooter can progress independently.

## Runtime design

Suggested Studio workspace under `native/`: `app`, `world`, `render`, `audio`, `input`, `play`, `import-wad`, `import-bsp`, `cook` and `qualification`. Start as modules; split crates only at stable ownership or dependency boundaries. Prefer a native GPU abstraction such as wgpu with Vulkan on Linux after testing interoperability with the existing display provider. Do not introduce a second device owner if the host already owns the surface.

**Import path:** local read-only mount → bounded directory parser → format-specific level representation → dependency and feature report → deterministic cooking → versioned local cache → scene instance. Preserve source indices on every derivative for inspection. A cache key includes source order, resource digests, importer version and options. Store edits as an overlay; do not rewrite the source archive.

**Runtime path:** timestamped input → fixed tick → movement, collision, triggers and actor updates → immutable render/audio observations → interpolated GPU frame and sample-clocked audio. Start with 60 Hz for original rules. Keep timing and numeric conventions selectable per profile. Clamp catch-up work, surface dropped time, and never silently discard actions. Test deterministic replay within one pinned build before promising cross-platform determinism.

**Two geometry backends, one presentation layer.** Sector maps need ordered contours, holes, two-sided portals, floor and ceiling heights, texture offsets and dynamic sector changes. BSP maps need face reconstruction, bounds, visibility leaves, hull queries, inline submodel transforms and lightmap coordinates. Keep source-native collision queries behind a common sweep/trace interface. Use a true perspective depth buffer, batched immutable geometry, instanced actors, material passes, frustum and source visibility culling. Compare visibility against a reference with culling disabled. Use a consistent conversion for world scale, winding, gravity, listener orientation and editor picking.

**Gameplay:** original player movement, vertical look, step/slide collision, jumping where enabled, weapons, line traces, projectiles, enemy perception, pickups, damage, death, restart, doors, lifts, switches, checkpoints and level transitions. Resolve imported entity classes through a data-only mapping table. Distinguish decorative substitutions from progression-critical unsupported behavior. Provide practice mode and inspectable trigger state. Keep game time separate from editor time.

**Content safety:** no archive extraction into the host filesystem. Limit counts, decompressed bytes, per-resource size, recursion, dimensions and total GPU allocations. Validate offset arithmetic, indices, graph cycles and virtual paths before use. Never fetch dependencies automatically. Reject malformed content with a useful map/lump diagnostic. Run parser property tests over generated fixtures and track peak memory. Saves and caches stay under application-owned directories.

## Dependency-ordered delivery

| ID | Needs | Owner and proof required |
|---|---|---|
| N00 | — | **Feasibility and rights.** Inventory native crates and SDK gaps, select a hardware target, publish the support matrix and license manifest. Build an original test room and two portable format fixtures. |
| N01 | N00 | **Native shell.** Build a Rust desktop binary with direct swapchain presentation, relative mouse, keyboard, resize, focus loss, pause and clean teardown. Run disconnected. |
| N02 | N00 | **Content layer.** Implement read-only WAD/IWAD/PWAD, WAD2 and PAK catalogues and virtual mount precedence. Pass duplicate-name, missing base, malformed directory and size-limit fixtures. |
| N03 | N01 | **First 3D room.** Render an original two-storey scene with spatial audio and a controllable camera. Walk over and under the same bridge. Capture CPU/GPU timing. |
| N04 | N03 | **Playable vertical slice.** Finish an original encounter with pickup, enemy, switch, lift, exit, death and restart. Replay recorded inputs headlessly and compare checkpoint hashes. |
| N05 | N02, N03 | **Sector importer.** Cook classic geometry, palettes, composite textures, sprites and sound. Inspect source IDs, openings and collision shapes. Test moving sector updates. |
| N06 | N02, N03 | **BSP importer.** Load loose and packaged BSP29, WAD2 resources, lightmaps, visibility and hulls. Verify stacked geometry and moving brushes. |
| N07 | N04, N05 | **Sector gameplay.** Resolve supported things, keys, triggers, doors, lifts and exits. Complete the licensed sector test map from spawn with recorded input. |
| N08 | N04, N06 | **BSP gameplay.** Resolve supported entities and target chains, movement, platforms, hazards and exits. Complete the licensed BSP test map from spawn with recorded input. |
| N09 | N03, N05, N06 | **SDK interoperability.** Review gaps, publish only justified draft extensions, validate shared vectors and compare an independent preview against the player. |
| N10 | N07, N08, N09 | **Studio authoring.** Add mount inspector, 3D viewport, entity hierarchy, collision and visibility overlays, material replacement, trigger editor and Play/Stop. Original files remain byte-identical. |
| N11 | N07, N08 | **Persistence.** Bind saves to content and rules digests. Reject mismatched saves, resume a checkpoint, replay a full level and verify identical gameplay state after a renderer restart. |
| N12 | N10, N11 | **Compatibility corpus.** Publish a map-by-map result table for authorized content, including unsupported cases. Require tested completion for each map labelled playable. |
| N13 | N10, N11 | **Performance and recovery.** Measure interaction, frame pacing, load, memory, audio underruns, device loss and a two-hour repeated play/reload loop. |
| N14 | N12, N13 | **Release.** Produce a native player, Studio editor integration, original demo, licenses, reproducible build and offline installation test. No game data required for the demo. |
| N15 | N12 | **Optional compatibility decision.** Assess gaps against specific user-supplied content and authorized source, document licensing and isolation requirements, and decide which additional behavior profiles warrant development. |

Original ordering: N01 and N02 were independent, followed by N05 and N06 alongside N04. **Initial milestone: N00–N04.** Accept the native bridge-room encounter before expanding into a broad compatibility catalogue. **Second milestone: N05–N08.** One verified playable map per family matters more than a large count of parsed archives.

## Qualification and release evidence

Provisional targets, to be confirmed at N00: 1080p on the existing GTX 1660 SUPER class host, 60 Hz presentation, p95 frame interval ≤ 18 ms, p99 ≤ 33 ms, p95 input-to-present ≤ 50 ms, no audio underruns in a ten-minute controlled run. Measure warm and cold startup separately. Record hardware, driver, backend, resolution, content hashes and build IDs. Distinguish presentation feedback from CPU submission and physical scanout. Report software rendering separately.

Run the same input trace at 30, 60 and 144 Hz render pacing. Check spawn, collision, damage, collected items, switched state and exit. Include malformed archives, missing textures, interrupted imports, focus changes, save corruption and forced device recreation. The two-hour loop must traverse both level families, restart after death, change levels, reload saves and record memory after warm-up. Existing graph endurance measurements do not qualify shooter performance.

Every gate produces a reproducible command, fixture provenance, expected result, measured result and known limitations. Release only the features the corpus demonstrates. Label unsupported maps before entering play mode.
