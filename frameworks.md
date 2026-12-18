# Studio interoperability landscape · 18 December 2026

## Position and evidence

The closest starting points are **ossia score** for live, nested scores,
**MPEG-V** for sensory adaptation and **OpenUSD** for composed scenes. Compare
against them before inventing vocabulary. Studio's proposed contribution is a
testable link from a creative decision to its independently chosen realisations,
including evidence of what was lost, what an operator allowed and what actually
happened. Whether this can work without pair-specific integration remains open.

This desk review uses public specifications, standards-body summaries, project
manuals and vendor documentation. Links are evidence of scope. Product pages
establish examples only. Some links track moving versions. No claim of novelty,
market share, standards certification, licensing clearance or working adapters.
Pin editions, profiles, extensions, implementation builds and rights before
trials. Read normative editions before adopting vocabulary or conformance tests.

## Authoring and interaction

| Source and role | What Studio should reuse or compare | Boundary to test |
|---|---|---|
| W3C [Task Models](https://www.w3.org/TR/task-models/) and [Abstract UI](https://www.w3.org/TR/abstract-ui/) (Working Group Notes) | ConcurTaskTrees operators, decomposition, suspension and logical interaction units for S8 | One task in overlapping groups, interrupted twice while a second activity runs. Preserve identity, return context and pinned controls across two independent hosts |
| [Pointer Events](https://www.w3.org/TR/pointerevents3/) | Pressure, tilt, capture, coalesced and predicted samples for S2 | Browser pointer capture routes events; it cannot certify original hardware sample completeness. Exclude predictions from the committed stream |
| [OpenRaster](https://openraster.org/baseline/layer-stack-spec.html), [OpenEXR](https://openexr.com/en/latest/) | Layer/group interchange; high dynamic range image channels and parts respectively | Neither establishes the original brush behaviour. Compare native editability, compositing and channel interpretation separately |
| [GEGL](https://gegl.org/), [OpenFX](https://openfx.readthedocs.io/en/main/), [OpenColorIO](https://opencolorio.org/) | Processing graph, image effect host/plugin interface, colour transforms | For S3–S4 check filter neighbourhood and host tiling, configuration revision and output. Loading a native plugin requires a separate trust decision |
| [DAWproject](https://github.com/bitwig/dawproject), [CLAP](https://github.com/free-audio/clap) | Exchange music projects; host real-time plugins. Keep opaque device state with its plugin identity | A project that opens may lack the synthesiser or sound library needed for the same bounce. Neither supplies a real-time deadline guarantee |
| [MIDI 2.0 and MIDI-CI](https://midi.org/midi-2-0), [Ableton Link](https://github.com/Ableton/link) | Profiles and Property Exchange for device negotiation; beat, tempo, phase and optional start/stop synchronisation | Test takeover on bank change. Shared phase alone cannot identify a particular chorus, sample offset or permission to record |
| [OpenTimelineIO](https://opentimelineio.readthedocs.io/en/latest/tutorials/otio-timeline-structure.html), [file specification](https://opentimelineio.readthedocs.io/en/latest/tutorials/otio-file-format-specification.html) | Preserve source ranges, timeline placement, tracks, stacks, transitions and media references in S10 | Test a trim, gap and retime separately. Exchange of effect metadata does not guarantee a matching renderer or media availability |
| [OpenAssetIO](https://github.com/OpenAssetIO/OpenAssetIO), [OpenCue](https://github.com/AcademySoftwareFoundation/OpenCue) | Asset management boundary and render scheduling precedents | Resolve an asset reference to a pinned revision before rendering. A farm job ID cannot stand in for output verification or a host lease |

## Modelling, animation, games and virtual production

| Source and role | What to carry | Typical failure to expose in S17–S19 |
|---|---|---|
| Blender [Geometry Nodes](https://docs.blender.org/manual/en/latest/modeling/geometry_nodes/introduction.html) and [USD exchange](https://docs.blender.org/manual/en/latest/files/import_export/usd.html) | Native procedural master and an evaluated derivative | Blender's importer documents limits for USD layers and references. Successfully importing a hierarchy cannot establish composition-preserving round trip |
| [OpenUSD composition](https://openusd.org/release/glossary.html), [stage units](https://openusd.org/release/api/group___usd_geom_linear_units__group.html), [UsdSkel](https://openusd.org/release/api/usd_skel_page_front.html) | Layer opinions, references, variants, instances, stage metrics and skeletal data | A composed result may hide a missing source dependency. Distinguish declared units from fallback, skeleton animation from a source application's control rig |
| [MaterialX](https://materialx.org/), [OpenPBR](https://github.com/AcademySoftwareFoundation/OpenPBR), [OpenColorIO](https://opencolorio.org/) | Shading networks, surface model, colour configuration | Preserve graph and texture references. Baking to a runtime material loses procedures; require an explicit renderer and comparison conditions for appearance claims |
| [Alembic](https://www.alembic.io/), [glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html), [glTF Validator](https://github.com/KhronosGroup/glTF-Validator) | Baked geometry samples versus runtime meshes, scene nodes, skins, morphs, materials and animation | Validate syntax, then compare pivot, pose and appearance. Reject unsupported required extensions. File validity says nothing about authoring history or gameplay authority |
| [MPEG-I Part 14](https://www.mpeg.org/standards/MPEG-I/14/), [OpenXR](https://www.khronos.org/openxr/), [WebXR](https://www.w3.org/TR/webxr/) | Timed immersive scene media and device/runtime interaction spaces | Bind track time and reference spaces explicitly. Tracking loss must invalidate alignment; a headset pose is not venue registration |
| Unreal [Sequencer](https://dev.epicgames.com/documentation/en-us/unreal-engine/sequencer-cinematic-editor-unreal-engine) and [DMX](https://dev.epicgames.com/documentation/en-us/unreal-engine/dmx-in-unreal-engine), [Unity Timeline](https://docs.unity3d.com/Packages/com.unity.timeline@1.8/manual/index.html), [Godot AnimationTree](https://docs.godotengine.org/en/stable/tutorials/animation/animation_tree.html) | Compare cinematic sequencing, physical lighting integration and conditional animation graphs | A playable engine project may already span several Studio domains. Exported tracks alone cannot reconstruct engine behaviour, captured world state or rights to operate equipment |

## Live production, venue and broadcast

| Source and role | What to compare | Boundary to preserve |
|---|---|---|
| [ossia score](https://ossia.io/) and [Scenario](https://ossia.io/score-docs/processes/scenario.html) | Nested scenarios, states, intervals, triggers and conditions. First comparison for a musician extending a solo | Compare a variable interval, operator GO and a conditional join. Test what happens when one participant is unready and an old event arrives after reconnect |
| [QLab OSC dictionary](https://qlab.app/docs/v5/scripting/osc-dictionary-v5/), [OSC 1.0](https://opensoundcontrol.stanford.edu/spec-1_0.html), [OSCQuery proposal](https://github.com/Vidvox/OSCQueryProposal) | Cue operations, timed bundles and discoverable address spaces | A discovered numeric address lacks sufficient evidence for artistic meaning, safe range or idempotence. A binding per title and desk fails S12 |
| [GDTF](https://www.gdtf.eu/gdtf/), [MVR](https://www.gdtf.eu/mvr/) | Fixture descriptions and modes; exchange of entertainment scene geometry, fixture instances and patch information | Preserve type, instance, active mode and patch revisions separately. A venue plan is not an observed inventory or approval to move scenery |
| [sACN](https://github.com/ETCLabs/sACN), [RDMnet](https://github.com/ETCLabs/RDMnet), [Open Lighting Architecture](https://www.openlighting.org/ola/) | Streaming DMX levels, management/discovery and protocol gateways | Packet transmission, device response and measured light are different observations. Start with recorded traffic and simulation only |
| [SMPTE ST 2110](https://www.smpte.org/standards/st2110), AMWA NMOS [IS-04](https://specs.amwa.tv/is-04/latest/), [IS-05](https://specs.amwa.tv/is-05/latest/), [IS-07](https://specs.amwa.tv/is-07/latest/) | Professional timed media transport; resource discovery, connections, events and tally | A registered and connected sender may still carry the wrong feed. Distinguish transport clock, program epoch, named event and observed output |
| [ITU ADM](https://www.itu.int/rec/R-REC-BS.2076/en), [EBU ADM guide](https://adm.ebu.io/), [EAR Production Suite](https://github.com/ebu/ear-production-suite), [IAMF](https://github.com/AOMediaCodec/iamf) | Object and channel descriptions, production tooling, immersive delivery | Check supported profiles and renderer capabilities independently. Do not assume a lossless ADM ↔ IAMF mapping or infer room calibration from a speaker count |

## Audience experience and devices

| Source and role | What to reuse or compare | Boundary to preserve |
|---|---|---|
| MPEG-V [architecture](https://www.mpeg.org/standards/MPEG-V/1/), [control information](https://www.mpeg.org/standards/MPEG-V/2/), [sensory information](https://www.mpeg.org/standards/MPEG-V/3/), [device data](https://www.mpeg.org/standards/MPEG-V/5/), [conformance](https://www.mpeg.org/standards/MPEG-V/7/) | Closest sensory precedent. Compare effect descriptions, capabilities, preferences, commands and observations before defining new terms | The [historical design paper](https://www.mpeg.org/wp-content/uploads/whitepapers/files/MPEG-V/MPEG-V.pdf) discusses adaptation, alternatives and extraction. Verify exact edition semantics; do not infer a particular resolver, permission or current implementation from it |
| [MPEG-I haptics](https://www.mpeg.org/meetings/mpeg-150/), [reference software](https://github.com/MPEGGroup/HapticReferenceSoftware) | ISO/IEC 23090-31:2025 parametric and signal representations; keep encoded payloads external | Pin matching reference software and test bitstreams. Decode success cannot establish suitability for a body location or authority to actuate |
| [SMIL](https://www.w3.org/TR/SMIL3/), [NCL](https://www.itu.int/rec/T-REC-H.761/en), [media timed events note](https://www.w3.org/TR/media-timed-events/), [WebVTT](https://www.w3.org/TR/webvtt1/), [IMSC](https://www.w3.org/TR/ttml-imsc1.2/) | Temporal containers, linked media, event delivery, timed text and accessibility | Check seek, loop, duplicate notifications and disclosure at frame 199 versus 200. A text cue is content, never executable authority |
| [BBC audio orchestration](https://github.com/bbc/audio-orchestration), [W3C WoT Thing Description](https://www.w3.org/TR/wot-thing-description11/) | Multi-device audio and independently described properties, actions, events and protocol forms | A discoverable actuator does not establish its spatial contribution, user consent or measured latency |
| [SteelSeries GameSense](https://github.com/SteelSeries/gamesense-sdk), [Razer Chroma](https://developer.razer.com/works-with-chroma/), [SignalRGB](https://docs.signalrgb.com/), [D-BOX](https://www.d-box.com/), [4DX](https://www.cj4dplex.com/) | Compare event-driven peripherals, lighting ecosystems and venue experiences | Product precedents only. No common public effect schema, redistribution rights, direct control access or equivalence between devices assumed |

## Order of work

1. **Read-only comparison:** use the same S12 reveal in ossia, OTIO and a
   DAWproject timeline. Count lost conditions, authority boundaries and timing
   relationships. Keep residuals visible. A fixed cut may be a valid derivative.
2. **Unfamiliar provider:** inspect MPEG-V examples against S16, then introduce
   one new light declaration for both a film and game. Require a positive plan
   and a justified omission. Reject bespoke title/provider tables.
3. **Geometry:** compare a native arch, composed USD stage, runtime glTF and
   MVR placement using S17–S19. Include one incompatible feature deliberately.
4. **Only after review:** choose implementation experiments and check licences,
   patents, fixtures, credentials and deployment permissions separately. No
   active venue, audience, hardware or publisher access is needed for this study.
