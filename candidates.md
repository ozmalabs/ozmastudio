# Candidate contracts for review

**Local experiments only.** All names and values below are design notation,
with no SDK registration or claim of wire compatibility. The [schema review](qualification.md#reading-the-evidence)
identifies the existing envelopes. Prefer a reusable required companion over
changing their meaning. If a shared binding already supplies the same evidence,
adopt it and retire the overlapping proposal.

For a service, pin the companion through the existing operation `profiles`
array. This example is a **profile reference fragment**; its artifact is this
design note, insufficient for deployment until a dialect and validators exist.

```json
{"language":"trial.still-regions/1","artifact":"candidates.md#still-regions","required":true}
```

For local controls require a profile-aware resolver and an exact vocabulary
revision. Reference provider evidence from the host snapshot; record the
binding generation and realized feedback in the resolution. Unsupported
mandatory semantics withhold the affected interaction. Never infer support
from an extension surviving a round trip.

Examples below are typed **fragments**. IDs are nonempty strings resolved
within the authenticated session and pinned revision. Integers use exact
values, bounded to signed 32 bits unless stated; times are nonnegative integer
microseconds below 2⁵³. Require every shown field for its variant, reject
duplicates, unknown variants, overflow and dangling references. The examples
omit the enclosing service, grants, provenance and admission evidence.

## Ordered input

**Question for input maintainers (S2).** A pen controller and a musician's
pressure pad each send two values of 500 with a release. Did the producer
omit a middle value, or was the gesture complete? A reliable byte stream
cannot detect loss before enqueue. The recorder needs the original envelope
to replay dynamics. Studio needs reproducible coverage. Neither needs the
other's interpretation of pressure.

Propose a finite capture binding `trial.capture/1` around existing events.
Bind a unique capture to one source incarnation, writer generation, target,
clock origin, exact channel types/units and coordinate frame revision at begin.
Sequences start at zero at acquisition, before coalescing. Use existing
`PointerEvent.pressure_ppt` when present. A raw `InputPen.pressure` needs
explicit calibration and evidence of presence. Never assume zero means absent.

```json
{"capture":"S","generation":4,"source":"pen7","target":"D:17/M","clock":"T.monotonic:9","frame":"T.view:2","channels":["x_px","y_px","pressure_ppt"],"limit":4096}
```

```json
[{"capture":"S","generation":4,"seq":0,"us":8000,"values":[240,120,500]},
 {"capture":"S","generation":4,"seq":1,"us":12000,"values":[242,120,250]},
 {"capture":"S","generation":4,"end":"complete","count":2}]
```

Here `values` is an ordered integer tuple matching channels, pressure in
0–1000, display coordinates in local pixels. A pad uses `channels` equal to
`["pressure_ppt"]` and the explicit nonspatial frame `none`. The clock is
monotonic within the source incarnation; order equal timestamps by sequence.
Only one end, `complete` or `cancel`; count covers acquired samples. Require
`1 ≤ count ≤ limit` for success. For this fixture require an end within 30 s
of begin and allow 100 ms after end for recovery on the receiver's monotonic
clock. Cancel on source overflow, loss of required
channels or unobservable acquisition loss. Bound buffering by admitted limit;
on gaps request missing data once within a declared recovery window, else
abort. Keep predicted events outside the stream. A complete stream makes the
draft eligible for validation; it grants no right to publish.

| Vector | Required observation for both recipients |
|---|---|
| C1 · example, then pad projection | Exactly two ordered samples, first pressure 0.5; no inferred edit or recorded take until separately accepted |
| C2 · repeat seq 1 identically before end, then vary its pressure in a separate run | Ignore identical duplicate; abort conflicting repeat |
| C3 · remove seq 1, keep count 2 | Recover exactly seq 1 or abort; no partial acceptance |
| C4 · change generation, drop end, or send cancel in separate runs | Reject stale traffic; on timeout or cancel release capture without commit |
| C5 · zero pressure versus absent | Preserve zero as a value; missing required channel prevents success |

## Relative steps

**Question for input maintainers (S5).** A wheel reports +120. It could mean
one detent or 120. The same mistake changes brush size and audio gain by
different amounts. Reuse intent bounds, units, precision and feedback. Add
only a normalized relative-step convention with independently declared device
and target behaviour (`trial.steps/1`).

```json
{"axis":"knob1","positive":"clockwise","countsPerStep":120,"generation":8}
```

```json
[{"argument":"radius","unit":"px","increment":2,"minimum":1,"maximum":200,"precision":1},
 {"argument":"gain","unit":"dB","increment":0.5,"minimum":-60,"maximum":0,"precision":0.5}]
```

`positive` names the physical direction of positive counts as viewed by the
operator (`clockwise` or `counterclockwise`). Normalize clockwise to positive.
Require a positive integer count scale; the adapter can emit one normalized
count per detent. Increment is a positive exact multiple of target precision;
use exact decimal units and saturate at aligned bounds. Accumulate signed
counts per live binding, take whole steps toward zero and retain only the
remainder. Drop remainder on remap or revocation. Process events once in
source order under the binding; refuse unreliable duplication or order.
No acceleration, implicit target selection or automatic conversion of
absolute controls. The target owns any subsequent effect and confirmation.

| Vector | Required observation |
|---|---|
| D1 · +60, +60, focus radius 18 | 18 then 20 px; no discovery between events |
| D2 · same device, fresh binding, gain −3 | +120 gives −2.5 dB; reversing the declared polarity gives −3.5 dB instead |
| D3 · +60, remap, +60 | No step across generations; no carried consent |
| D4 · missing scale, ambiguous target or stale feedback | Withhold affected binding, identify missing evidence or ask once for the unresolved target; no guessed delta |

## Still regions

**Question for media maintainers (S3–S4).** A scanner and editor both need
denoising on decoded still pixels. Identical RGBA bytes can represent
different colours under different profiles or alpha associations. Treating
these as interchangeable can corrupt edges in either application.

Try `trial.still-regions/1` as a required service profile before revising
media schemas. Restrict the trial to one oriented, top-left, y-down packed
RGBA plane, unsigned normalized 16-bit big-endian channels, no row padding,
one exact ICC SHA-256 and unchanged geometry. Alpha is straight or associated;
this provider accepts straight only. Use the media fact rules for each source
property (known with current provenance, unknown or conflict). Shown below
is a **resolved known projection**, followed by a provider requirement and
guarantee. The digest is synthetic. Bytes travel via separately authorized
immutable references. The provider receives only authorized support pixels.

```json
{"revision":"scan:17","size":[1024,512],"region":[256,0,512,256],"layout":"RGBA16BE","alpha":"straight","icc":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
```

```json
{"operation":"denoise","revision":"1","layout":"RGBA16BE","alpha":"straight","icc":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","haloPx":2,"border":"clamp","changes":["rgb"],"preserves":["layout","alpha","alphaSamples","icc","grid"]}
```

`size` is positive width and height; `region` is a nonempty in-bounds
half-open `[left,top,right,bottom]` integer box. Require exact known equality
for named input facts. Expand all sides by nonnegative `haloPx`, clip to size,
clamp at true image borders only. Provider returns the requested region and
reasserts its output facts. Bind verification to source, region, operation,
implementation revision and result digest. Exact alpha samples and grid are
testable. Require tiled RGB to equal the same pinned provider's full-frame
result on that region for this subset. Noise reduction quality needs its own
evidence; identity output alone cannot qualify a denoiser. No layer model,
filter algorithm, new resource dimension or permission is proposed.

| Vector | Required observation for both consumers |
|---|---|
| R1 · example | Fetch `[254,0,514,258)` and return 256 × 256; check frame comparison and unchanged alpha samples including 0, 32768 and 65535 |
| R2 · change one of depth, association, ICC digest or freshness | No matching plan before transfer; name the incompatible or unknown fact |
| R3 · provider receives only requested region | Refuse incomplete support; no clamping at an internal seam |
| R4 · provider silently zeroes alpha or supplies a proxy | Reject result, quarantine derivative and keep source intact |

## Compatibility gates

For each trial run old → new → old with an ordinary legacy pointer, discrete
control or existing video plan. Preserve original semantics and effect count.
Run new → old → new with each required companion: an unaware endpoint must
refuse execution or be excluded by packaging. An opaque forwarder must retain
the original record or report loss. Check against the pinned package digest
so a stripped reference is detectable. Change the revision or make the
artifact unavailable: no equivalent admission. Re-run positives
with a different endpoint on each side and the [frozen declarations](qualification.md#independent-composition-experiment).
If later promoted into Media Format, version format, capability and plan
together, including embedded step validation. Do not reinterpret v1 enums.
