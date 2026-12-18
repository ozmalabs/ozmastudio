# One production, five workspaces · design draft 2

An operator can open Studio to mix a band without creating a video timeline,
or run a cue list without loading an audio engine. Workspaces select useful
views of a production. Opening another view neither duplicates the production
nor changes who controls it.

| Workspace | Principal work | Keep perceptible while working |
|---|---|---|
| Image editor | Paint, mask and composite a title plate | Target, brush footprint, draft versus committed content |
| [3D modelling and animation](modelling.md) | Shape the stage, instance scenery, rig and animate the reveal | Selection mode, local versus world axes, instance scope, units, evaluated versus editable geometry |
| Digital audio workstation | Record takes, route tracks to buses, mix, automate and bounce | Armed inputs, monitor path, meters, transport, automation read/write state |
| Non-linear video editor | Select source ranges, assemble tracks, trim, composite and deliver | Source versus program, playhead, affected range, track locks and sync status |
| Lighting control board | Patch fixtures, select groups, build looks, rehearse fades and run cues | Preview versus live, current and next cue, active overrides, output ownership and feedback freshness |

Each role can use a dedicated surface. A single operator can instead compose
a workspace with a program monitor, selected audio buses and a cue stack.
A pinned live control keeps its position and target across focus changes.
Changing the visible workspace never arms recording, enables automation write,
routes sound to an audience or grants control of fixtures.

## S8 · Nested intent and relational grouping

**Starting point:** a director wants the title to resolve on the downbeat.
The editor trims the reveal, the mixer checks a vocal phrase and the lighting
operator prepares a fade. All refer to the same named marker `reveal`.

| Relationship | Example | Consequence |
|---|---|---|
| Contributes to | Trim, mix and fade contribute to the reveal | Each can progress separately; readiness of one says nothing about the others |
| Refers to | Video cut and lighting cue refer to the same marker | One marker identity; references declare whether they follow changes or pin a revision |
| Belongs to | Vocal gain belongs to the vocal strip, selected-track inspector and sound-check group | Several controls can observe one parameter; membership cannot multiply writes |
| Temporarily suspends | Editor holds a key to audition a source during a trim | Release restores the trim at its prior revision, or shows a conflict if its target changed |
| Depends on | Lighting rehearsal needs a patch revision and a clock mapping | Unknown evidence blocks the dependent action only |
| Alternative to | Dial, keyboard and touch can each adjust a focused parameter | Resolve by capability and explicit focus; preserve a pinned binding |

Use typed references for shared objects. Containment is acyclic. Cross-links
such as references and observation are traversed by identity with cycle guards.
Keep the graph of possible tasks distinct from their running instances. Two
auditions of one source have independent owners, positions and return contexts.

**Paper test:** project the same gain into three groups, suspend a trim twice
(audition, then temporarily zoom), and release in reverse order while a bounce
continues. One dial step produces one gain change. Resume only valid contexts;
deleting the source during audition must never redirect the trim to a neighbour.
The bounce keeps its pinned inputs. The lighting operator's GO control stays put.

**Scale trial for later:** use 1,000 tasks, 5,000 parameters and 100,000 typed
relationships. Change one gain binding. Compare incremental resolution against a
clean evaluation of the same revision. Record visited dependencies, newly
requested evidence, moved controls and resulting permissions. A different
decision, an unrelated rescan of all devices or movement of a pinned control
fails the trial. These are proposed loads, not benchmark results.

**Owner and retest:** SDK interface-intent reviewers should check whether the
existing overlapping groups, phases and writer constraints can also express
return context and stable placement under invalidation. Retest with two hosts
that choose different layouts. No new graph IR is assumed.

## S9–S12 · Rehearse a 16-second opening

Use an invented production `Opening:4` with a 48,000 Hz audio clock, constant
120 quarter-note beats per minute, 25 fps video and a simulated lighting rig.
All indices start at zero. The marker `reveal:1` is eight seconds from the
origin: sample **384,000**, frame **200**, beat index **16**. Ranges exclude
their end. A title plate references the image study's committed output. A
production manifest pins the asset, mix, sequence, patch and cue revisions.

These numbers establish correspondence for this example only. Every real
mapping needs a clock identity, origin, rate, revision, uncertainty and rounding
policy. Tempo maps, drift and fractional frame rates preclude a universal tick
or a permanent samples-per-beat assumption. Record alignment tolerance per
consumer. Withhold a synchronisation claim if uncertainty exceeds it.

### S9 · DAW: capture and mix

Arm one input explicitly, monitor it privately and record a take. Route the
take through a vocal bus. Write one gain envelope from beat 16 to beat 18 and
bounce the 16-second range. Expect **768,000 sample frames** per channel after
declared latency compensation, with the envelope spanning samples
`[384000,432000)`. Monitoring and playback alone create no automation points.

**Failure:** remove an input block. Mark the take incomplete with its missing
range. A smooth monitor or interpolated meter cannot certify a complete take.
Avoid discovery, allocation and blocking service calls on the audio callback.
Loss of an admitted route follows its declared stop policy; never substitute a
public output for headphones.

**Owner and retest:** audio engine owns routing, delay compensation and take
integrity. Compare a known impulse through two paths with different declared
latencies. Test ordered input evidence separately from real-time scheduling;
the [input proposal](candidates.md) alone guarantees no callback deadline.

### S10 · NLE: trim the reveal

Place the title at frame 200. Ripple-trim 12 frames before it on a linked edit
group. The editor must preview the affected tracks and whether the named marker
follows the cut. With a following marker and linked sound, the proposed onset
is frame **188**, sample **360,960**, offset **−480 ms**. A beat-pinned cue
remains at eight seconds and must be shown as out of alignment.

**Failure:** lock the linked audio track. Reject an atomic linked trim or ask
for an explicit change of scope. Never move only the picture silently. A
low-resolution proxy cannot replace the final source without accepted fidelity.

**Owner and retest:** sequence editor owns trim semantics and source-to-program
mapping. Repeat with a locked track, a fixed marker and an offline original.
Compare source ranges, program ranges and output provenance independently.

### S11 · Lighting board: program and run a cue

In a simulator, patch two dimmers, group them as `front`, and preview cue 12
from 0% to 80% over two seconds with a linear intensity curve. At one second
the requested intensity is **40%**. Keep requested, transmitted and observed
values separate. Without readback, physical intensity remains unknown.

**Failure:** scrub, loop, undo or reconnect across the cue boundary. Expect
zero live triggers. Only an explicitly armed, authorised playback instance or
operator GO can initiate an output transition. Reject stale writer generations
and duplicate trigger identities. Do not replay missed cues on reconnection.
Operator blackout must remain reachable independently of editing focus. Its
release requires explicit action. A simulated blackout cannot certify physical
safety. Real output requires a separately reviewed venue loss-of-control policy.

**Owner and retest:** the output authority owns patch validation, arbitration,
overrides and fencing. Repeat with an expired grant, changed patch, lost clock
and a late acknowledgement. Verify simulated output history and operator status.

### S12 · Combined production: change the downbeat

Start with the original eight-second reveal. Save the S10 trim as a new draft
while the original rehearsal continues. Show the 480 ms discrepancy. The
director can restore the original edit or approve a new alignment; each domain
owner separately validates the proposed revision. A time reference carries no
permission to write another participant's state.

**Expected:** rehearsal remains on `Opening:4` until an explicit coordinated
switch. With one owner unready, keep that revision and identify the blocker.
Once all required owners acknowledge the same manifest and clock mapping,
admit the new rehearsal at an agreed boundary. A partial start or missing
acknowledgement is uncertain; reconcile actual participant outcomes before
another start. An undo cannot recall sound or light already emitted.

**Independent composition test:** introduce an unfamiliar fader using only
its declaration. Offer it separately for brush opacity, audio gain, video mix
and fixture intensity. Each target declares its own unit, range, curve, pickup
behaviour and authority. Switching banks with the fader at 90% must not jump a
10% target. Require pickup or another explicitly supported safe takeover.
An ambiguous target requires a choice. No per-device application mapping,
generated prompt or hidden adapter is allowed.

**Owner and retest:** production coordinator owns manifest agreement. SDK
reviewers should compare temporal intent, media timing, interface intent and
resource leases against this trace. Repeat with a tempo change, a stale clock
and an independent fader provider. Distinguish schedule intent from measured
synchronisation and actual effects. Clock mapping, takeover and trigger
deduplication remain open review questions. No runtime qualification is claimed.

Next: [Studio Experience](experience.md) follows the reveal beyond the venue.
