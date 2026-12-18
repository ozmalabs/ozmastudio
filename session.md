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

## Owner contract for this trial

Studio design choices, independent of transport. Allocate a unique operation
key under the authenticated principal and owner before submission. Journal
that key and the immutable request reference durably before sending; refuse
submission if recovery cannot be supported. Use fresh interaction request IDs
for each call. Bind `K` to exact retained request bytes (including contract
revision, base, target, writer generation, brush, transform and complete input).
Reject changed bytes under that key. Check lookup and disclosure grants even
for duplicates. Never let a client-supplied name assert a principal.

Serialize head comparison, writer validation, publication, history and the
terminal receipt at the document authority. A current writer can submit once;
an identical duplicate cannot publish again. A lookup by key and request
digest returns the following **Studio** alternatives:

| Owner evidence | What the artist can do before leaving |
|---|---|
| `committed(head, entry, digest)` | Show Saved at that revision; refresh current head separately. Undo only against an eligible head. |
| `rejected(reason)` with a durable fence against later acceptance | Show No change. Correct the cause and submit a new decision under a new key. |
| `pending` | Keep Checking visible. Subscribe to completion or offer explicit status lookup. Block dependent edits. |
| `unknown` including missing or expired evidence | Keep the pending reference, warn that the edit may exist and seek owner history. No automatic retry. Denied lookup reveals no history. |

For the trial retain terminal lookup for at least 24 hours after resolution,
show the actual expiry, keep pending records until settlement and permanently
retire used keys within the owner namespace. With exhausted ledger capacity
refuse new work before effects. On sign-out clear local caller state; resume
only through authorized recovery storage. At hour 25 with a pruned receipt,
a late original packet cannot create another entry. These are requirements
on a future owner, including crash recovery, not properties of request IDs.

For export use the destination owner's own key, conditional publish and
recoverable receipt. Pin `D:20`, the rendering recipe and destination condition;
verify the published version by reading its digest and decoded dimensions and
profile against the prepared derivative. A transport acknowledgement alone
leaves verification open. Refuse destinations lacking required publication or
recovery semantics. The editor cannot transact across both owners by assumption.
