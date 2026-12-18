# Worked session · the edge of the sky

This is a paper exercise with invented identifiers and expected observations.
It is designed to be checked by hand. It records no test execution.

**Starting state.** Document `D` at revision `17` contains a 6000 × 4000 opaque
photograph with a known linear working space and a −1 EV adjustment through
mask `M`. The artist can edit `M`. Tablet `T` has the draft writer grant.
Monitor `V` may observe. The selected pressure brush adds coverage. For the
centre-pixel example a single dab at pressure 0.5 on an empty mask yields 0.5
coverage. The full brush algorithm is outside this exercise.

| Step | Decision and responsible participant | Expected evidence |
|---|---|---|
| 1. Inspect | `T` selects `M` and shows its overlay. `V` zooms to a leaf. | Same document head, distinct viewports, zero edits |
| 2. Begin | Session owner admits draft `S` against `D:17/M`, records brush and coordinate transform revisions, writer, required sample channels and lease validity. | The tablet can identify the target and cancel immediately. No committed pixels change. |
| 3. Sample | Tablet maps contact to document coordinates and previews locally. Samples carry sequence, timestamp and pressure. | The tablet labels provisional content. Monitor may show it as a draft only. No history entry yet. |
| 4. Finish | Artist lifts pen. Document owner validates complete input, current write authority, lease and expected head, then commits operation `K` once. The reply is lost. | Owner has `D:18` with one entry for `K`; tablet still knows only `D:17` and pending `K`. |
| 5. Reconcile | Tablet queries authoritative outcome for `K`, bound to caller, target and exact edit. | Receipt identifies `D:18`. No second stroke or blind retry. Absent evidence leaves the result unknown. |
| 6. Handoff | Artist transfers editing to the desktop. Session owner fences the old writer before admitting the new one. | Both views show `D:18`; tablet cannot commit late input. Desktop retains its own zoom. |
| 7. Compare | Desktop compares `17` and `18`. Artist undoes `K`, then redoes it. | Heads `19` and `20` respectively restore content of `17` and `18`. The original source is intact. |
| 8. Export | Artist requests a 1500 × 1000 sRGB web derivative from `20`. Exporter validates the transform and destination, writes and checks the result. | Receipt binds revision, transform, dimensions, destination and output digest. A later edit cannot change this export. |

## Hand checks

- **Geometry:** with view coordinates `x = 2u + 40`, `y = 2v + 20`, contact
  `(240,120)` maps to document `(100,50)`. Defer navigation during capture
  for this design. A later viewport change cannot reinterpret recorded samples.
- **Tone:** with source channel `0.8`, coverage `0.5` and exposure `−1`, the
  composite must be `0.6` in linear space before display conversion. A fully
  protected leaf stays `0.8`. The values are independent of monitor zoom.
- **History:** any number of samples produces one committed operation. The
  observed heads are `17 → 18 → 19 → 20`; handoff and export add no edit.

## Change one condition at a time

| Change | Required result |
|---|---|
| Cancel before finish | Discard provisional coverage, release the draft, remain at `17` |
| Missing sample 42 between 41 and 43 | Request recovery or reject the incomplete stroke; predicted pixels cannot silently fill a committed gap |
| Pressure disappears | Suspend this pressure-dependent tool. Offer a separately chosen constant brush for a new stroke |
| Another editor advances the head first | Reject the stale commit, retain the draft for an explicit rebase or discard decision |
| Lease revoked before commit | Stop authoritative work; stale writer cannot publish. Resolve any already submitted operation before retry |
| Same `K`, different target or payload | Reject identity reuse. A request correlation ID alone is insufficient for durable reconciliation |
| Export response lost | Check the destination receipt before retrying. Never overwrite on uncertainty |
| Monitor calibration expires | Withdraw proof status, keep editing available if its own requirements still hold |

**Design finding:** the SDK's interaction rules explain why the tablet must
reconcile. The editor still needs an explicit owner contract for durable edit
identity, retention and outcome lookup. An expired lookup must distinguish
“cannot establish outcome” from “definitely never committed”.
