# Studio Experience · who decides when the lights come up?

In the [concert opening](production.md), a performer steps out of darkness.
The title appears, the vocal comes forward and the stage fills with light.
The same material can support three different promises to the audience:

| Experience | What the author fixes | Who determines the reveal? |
|---|---|---|
| Live concert | Approved cues, relationships and permissible variations | The authorised show operator or armed sequence |
| Movie | The cut, order, framing and timing of the reveal | The approved edit, at eight seconds of program time |
| Game | The rules, available actions and consequences | The player can earn and choose the reveal; the game validates it |

The audio, image, video and lighting workspaces can contribute to all three.
The production names reusable assets and relationships. Each edition declares
which choices remain open, which party owns them and what a presentation must
preserve. Neither the title asset nor the lighting curve carries an output grant.

## S13 · Film: preserve a deliberate surprise

**Start:** the director approves a 25 fps cut of `Opening:4`. The identity of
the singer must remain unknown until frame 200. The mix, captions, audio
description and optional room lighting are reviewed against the same cut.

**Walk:** play the film in a cinema, then on a phone with headphones and
captions. At frame 199 a caption may identify a voice as *Singer*, but must
not name the performer. At frame 200 an authored description can identify
them. The phone omits room lighting. Neither display may automatically crop
away the silhouette or brighten the hidden face to improve visibility.

**Failure:** seek to nine seconds, then back to six. Reconstruct the visual,
audio and caption state for each destination. Do not fire every crossed cue.
A stale caption naming the singer at six seconds breaks the reveal even if
picture and sound are sample-accurate. An assistive track that omits the
identity altogether also fails when that identity matters to the next scene.

**Owner and retest:** the film editor owns the approved cut and disclosure
boundary. The playback host owns synchronisation and selection of compatible
renditions. Compare what a viewer can learn immediately before and after the
reveal in each modality, including after a seek. A viewer may pause or replay;
neither action revises the cut.

## S14 · Game: let the player earn the same moment

**Start:** in a fictional theatre the player restores two virtual circuits,
then chooses whether to light the stage. The singer waits in darkness. A
musical vamp can repeat while the player explores. Eight seconds of elapsed
play alone must never reveal the singer.

| State | Player action | Authoritative consequence |
|---|---|---|
| No circuits restored | Restore either circuit | Record its identity; repeating it cannot count as the other circuit |
| One restored | Try the light control | Explain the missing prerequisite through an available modality; remain dark |
| Both restored | Leave the booth | Remain ready; no timer substitutes for the player's decision |
| Both restored | Activate the light control | Accept once, schedule the reveal on the next musical bar and expose the pending state |
| Reveal pending | Reconnect or press again | Recover the accepted event and its scheduled beat; do not schedule a second reveal |
| Revealed | Move the camera | Change the view; keep the singer revealed |

At 120 BPM in 4/4 with bars starting at zero, acceptance at 9.25 seconds of
music schedules the next bar at 10 seconds. The film's eight-second marker
has no authority here. The same two-second lighting curve can run relative to
either edition's event. Define the game clock and pause policy explicitly:
in this solo study a pause freezes music and simulation together.

**Owner and retest:** the game simulation owns progression and event identity.
Try controller, keyboard and switch access. Each must support both the choice
to wait and the choice to act. Restore a save from just before activation:
the new playthrough may choose differently. A virtual switch must never
address a physical fixture, even in a room equipped with matching lights.

## S15 · Turn a playthrough into a movie

**Start:** record a consented take in which the player accepted at 9.25 s.
Preserve the accepted event at 10 s, asset revisions and time mapping. For a
new camera angle, retain sufficient world state or reproducible simulation
evidence. A recording of the original pixels supports only those views it
actually contains.

**Walk:** open the take in the NLE. Trim two seconds from the start. The
reveal lands at eight seconds in the new film. The source take still says ten.
The director may replace the camera and remix audio where the take supports
it. Preserve credits and access restrictions. Scrubbing this film cannot award
progress, send player input, or reissue a venue cue.

**Failure:** an engine revision changes the outcome of the same input log.
Withhold the claim of faithful reconstruction. Offer verified captured media
where available, or label a new simulation as a different take. To let a
viewer take control, require an explicit branch from a valid checkpoint and
a new session with its own permissions. Never mutate the recorded take.

**Owner and retest:** the recorder owns capture evidence; the editor owns the
cut; the game owns admission of a playable branch. Compare an original take,
two independent cuts and a divergent playthrough. Editing one must leave the
others unchanged.

## S16 · A room the author has never seen

4D cinema seats, synchronised RGB peripherals, ambient TV lighting and haptic
controllers already demonstrate parts of this experience. Test whether an
author can describe the artistic contribution once and reach equipment added
after release. Use the same reveal in the fixed cut and the game.

**Author's direction:** as the singer becomes visible, let a soft amber glow
spread outwards from the screen over two seconds. A separate, optional tactile
accent marks the onset. Never anticipate the reveal. Neither contribution is
needed to understand the scene. Omit the accent if late; do not substitute a
flash, seat motion or another sensory channel. This is design prose, not a
protocol or a prompt for generating device commands.

| Participant | Describes once | Does not decide |
|---|---|---|
| Production | Event-relative timing, spatial reference, envelope, tolerances, acceptable omissions and alternatives | Device addresses, brands or operator grants |
| Playback or game host | Actual event identity, playback epoch, clock mapping, pause, seek and cancellation | Whether the local room permits an effect |
| Equipment provider | Supported effects, geometry, response delay, limits, feedback and stop behaviour | The meaning of a particular film scene or game event |
| Audience environment | Participating spaces, consent, accessibility limits, local overrides and available resources | Changes to the canonical cut or game outcome |

**Independent trial:** freeze both editions. Introduce a cinema with approved
seat transducers, a desk with RGB peripherals, a living room with two lamps,
and a phone with all supplementary effects disabled. Add one previously
unknown light provider after release. Resolve using declarations and local
policy. If a room cannot establish outward direction, use a uniform glow only
if the author separately permits that variation. Otherwise omit it. A desk
without a tactile provider receives no accent. The phone still tells the
complete story. A compatible, authorised room must actually plan the effect.

**Failure cases:** seek halfway into the glow; recover only its current level
where allowed, never the onset accent. Disconnect and reconnect after the
event; discard expired commands. Revoke consent during the fade; stop the
effect and relinquish control without overwriting a newer local adjustment.
Treat sampled screen colours as an optional local interpretation, never proof
of authored intent. Venue motion and environmental effects require their own
approved control and safety systems.

**Owner and retest:** the local effect authority owns admission and termination.
Inspect the cross-product of both editions and all four environments. Log
requested, admitted, dispatched and observed outcomes separately. Count any
required title-by-device driver, scene lookup table, custom configuration or
generated translation prompt as a failed composition. A reusable provider for
an existing hardware protocol is allowed. Repeat after replacing just the
playback host, then just one device. Neither replacement should require
reauthoring the work.

## SDK review questions

Against the [same SDK baseline](qualification.md), trace four boundaries:

1. Can interface intent express both **withhold until** and **make perceptible
   by** across related presentations, including captions and descriptive audio?
2. Can temporal intent distinguish a fixed program marker, a conditionally
   scheduled musical event and an observed historical event after retiming?
3. Can independent tools discover whether an asset supports playback, a new
   camera view, faithful reconstruction or branching, with separate evidence
   for capability and permission?
4. Can effect timing, spatial intent, permitted alternatives and local policy
   compose across cinema and consumer hardware without title-specific bindings?

Keep narrative choices and game rules in the work. Require an independent
player and editor to interpret the same take without a game-specific import
mapping before claiming SDK integration. These are paper tests; no new SDK
contract, game engine or runtime is assumed.
