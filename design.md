# Studio image workspace · draft 2

## The artist's job

An artist wants to darken the sky around a fine tree canopy without losing
detail in the leaves. They paint a mask on a tablet, inspect the edge on a
calibrated monitor, compare two exposures and export a smaller web image.
They must be able to recover the original photograph and explain which edits
went into the export.

On opening the document, put the image first. Fit it to the available space,
preserve its aspect ratio and identify the active target. A mask thumbnail and
the words **Editing sky mask** distinguish it from the photograph. A chosen
overlay can reveal coverage, with a monochrome view for fine edges. The artist
can hide the panels without losing target, preview status or access to cancel.

Before first contact show the brush footprint at document scale. During contact
show the emerging edge. While a commit is uncertain keep the preview visually
distinct and say **Checking whether the stroke was saved**. Avoid repeated
notifications for individual samples. A proofing limitation belongs beside the
affected comparison or export choice.

## Document and ownership

| State | Examples | Change authority and lifetime |
|---|---|---|
| Application | Immutable source references, layer tree, masks, adjustment graph, working colour interpretation, history and head revision | Document owner validates and atomically publishes revisions; survives session exit |
| Shared interaction | Active target, tool, brush settings, draft identity, pending operation and writer | Session participants within explicit sharing scope; one writer per draft; private selections stay private unless deliberately shared |
| Presentation | Viewport, zoom, rotation, overlay style, panels, cursor prediction, display transform | Each host independently; discardable without changing the document |

Persisting a selection as a mask is a document operation. Changing overlay
opacity is local. Adjusting the mask's actual coverage changes the document.
The same distinction applies to rotating a view versus rotating image content.

The layer tree defines grouping and stacking order. The separate acyclic
computation graph defines dependencies. For this photograph the source feeds
both the unchanged and exposure-adjusted branches. The mask mixes them in the
declared linear working space. Display proof and web export consume the
composite independently. Reject cycles and unresolved required inputs before
publishing a revision.

For an opaque linear pixel `C`, exposure `e` in stops and coverage `m` in
`[0,1]`, the reference mix is `(1-m) C + m (2^e C)`. Keep working precision
through the mix. Output conversion belongs to the selected destination.
Translucent layers require an explicit alpha convention; this opaque example
cannot qualify them.

## Operations the application must describe

Names below are Studio design notation. They carry no SDK registration or wire
compatibility claim. Each operation needs a revisioned contract, typed inputs,
outputs, preconditions, effects, denial behaviour and recovery evidence.

| Intent | Inputs and preconditions | Observable outcome |
|---|---|---|
| Open | Document identity, revision selector, read grant | Pinned revision, metadata and available representations, or explicit missing/denied state |
| Crop | Base head, integer pixel rectangle in oriented source coordinates, write grant | Non-empty in-bounds half-open extent becomes a reversible output window; no source, layer or mask resampling |
| Prepare adjustment | Source, chosen region, exposure in stops, base revision | Reversible draft for comparison; explicit acceptance publishes an adjustment and mask reference |
| Paint mask | Writable mask, base revision, brush revision, ordered sample stream | One atomic edit with changed region and history entry, cancellation, rejection or unresolved outcome |
| Compare | Two explicit revisions or draft IDs and a common view transform | Aligned comparison identifying any preview or proofing limitations; no mutation |
| Undo / redo | Current head, specific history entry, write grant | New revision restoring prior or subsequent content; conflicting head requires a new decision |
| Export | Explicit revision, dimensions, format, colour target, quality, destination grant and overwrite policy | Verified output receipt, failure or unresolved write; source unchanged |

## From inspection to delivery

1. **Orient.** Open at fit with a persistent document name, revision, zoom and
   status. Offer 1:1 (one image pixel per output pixel where known), pan and
   return to fit. Show missing tiles as pending, with coordinates and progress
   available on demand. A proxy carries its scale. Withhold edge approval on
   a proxy. Unknown source interpretation blocks colour-dependent work until
   the artist assigns a documented interpretation in a new revision.
2. **Frame.** Drag handles or enter left, top, width and height in pixels.
   Dim excluded area; keep the previous frame visible on request. Show the
   resulting dimensions before Apply. An invalid rectangle keeps focus on
   the offending field. Cancel restores the previous window. The viewport
   transform includes the crop offset; paint still addresses the original grid.
3. **Isolate.** Select the mask thumbnail by stable identity. Distinguish lock,
   visibility, selection and write access. Name Add or Remove and show radius
   in document pixels and strength in percent. A temporary pan ends on release
   and returns to that tool. Ignore palm contacts during pen capture. A lost
   capture cancels unsubmitted input; a deliberate pen lift ends the stroke.
   See [stroke and recovery](session.md). Never apply the brush to a newly
   selected layer as a fallback.
4. **Judge.** Name A and B by revision or draft. Link pan, zoom, output profile,
   rendering intent and proof transform for split view or instant toggle. Show
   the same leaf at the same scale. Offer mask-only, clipping indicators with
   patterns and numerical channel readout with space and units. Scrubbing EV
   changes one draft; Apply creates one entry and Cancel restores baseline.
   If proof evidence expires, label both views approximate and disable proof
   sign-off. Inspection can continue. Keep edit history separate from A/B.
5. **Recover.** Show entries by operation, target and revision; preview an old
   state without moving the head. Name the entry Undo will reverse. A fresh
   edit after undo clears forward redo eligibility; retain pinned revisions.
   A close with an unsubmitted draft offers resume later only with authorized
   durable draft storage; otherwise stay or explicitly discard. With an
   uncertain write offer Check status and retain its identity before exit.
6. **Deliver.** Summarize pinned head, flattened dimensions, format, colour
   conversion, metadata policy (strip location by default), destination and
   collision policy. Default to create-only. Replace requires a distinct
   confirmation against the observed destination revision; changed destination
   invalidates it. Show rendering, writing, checking and verified separately.
   Cancellation after submission can request a stop; report what actually
   reached the destination. Offer the verified receipt alongside the source.

## Host acceptance walks

Use the same [crop fixture](qualification.md#s1-portable-edit) wherever numeric
editing is claimed. Test with hints removed, a renamed layer and reordered rows.
An operator must still identify the target, distinguish provisional from saved,
correct an error and leave safely before any irreversible choice.

| Surface | Walk and observable acceptance |
|---|---|
| Native desktop | Tab through layer tree, canvas, inspector and history with visible focus. Arrow keys navigate; Enter activates the named choice. Escape cancels the active draft before closing panels. Restore focus to the invoking control after a dialog. |
| Browser WASM | Repeat with keyboard only and enlarged text. Reflow the inspector without losing values or duplicating Apply. On pointer capture loss abandon provisional marks. A revoked destination picker grant leaves the pinned export available for a new destination. |
| Tablet | Keep target, status and Cancel clear of the drawing hand; allow left/right docking. Test pen and palm together, then rotation during capture. Suspend on invalid geometry; require lift and fresh contact. |
| Phone | Toggle aligned A/B at a remembered point; show one inspector at a time with signed EV, step buttons, Apply and Cancel. Losing room for required feedback suspends adjustment, preserving the draft. |
| TUI | Keep target and pending state in a text line, expose labelled numeric fields and a history list. Resize mid-entry; retain text and focus. If too small, leave cancel available and request more space before Apply. |
| CLI | Use structured named arguments for rectangles. Success returns a typed receipt; usage, denial, unavailable and uncertain use exits 2, 3, 4 and 5 respectively. Diagnostics go to stderr; no interactive retry. |
| Workshop | Keep detailed values on a trusted surface; mirror only authorized comparison content. Disconnect the wall during adjustment. If the private controls still satisfy feedback, keep working without remapping the dial. |

Expose target, role, units, current value, limits, validation and pending status
to assistive technology. Announce mode changes and terminal outcomes once;
offer progress on demand. Provide text and shape cues independent of hue,
reduced motion and non-drag numeric alternatives. A numeric inspection cannot
certify a visual judgment. Withhold only the dependent claim or action.

## Interaction and execution

One prospective Rust application core owns editing semantics across native,
WASM, TUI and CLI hosts. Application operations and interaction transitions
precede Widget IR. Hosts choose controls from intent and optional hints. A
specialised canvas renderer may draw tiles directly; it cannot edit by drawing.

| Host | Admissible experience | Boundary |
|---|---|---|
| Desktop | Canvas, layers, comparison and proof beside one another | An uncharacterised display cannot claim colour proof |
| Tablet | Canvas first, stylus contact, touch navigation, local preview | Navigation cannot silently redirect a captured stroke |
| Phone | Inspect, compare and adjust a selected exposure | Withhold precision painting if required input or feedback is unavailable |
| Terminal | Layers, numeric controls, history and optional inline imagery | A text-only session can export a named revision; it cannot attest to visual edge quality |
| CLI | Typed batch operations, explicit revision and destination, structured receipts | Missing required choices produce a diagnostic; no simulated GUI gestures |
| Workshop | Canvas on a wall, detail on a tablet, physical adjustment control | Location, animation and proximity confer no editing grant |

During painting the target and preview status must remain perceptible together;
cancel must require zero navigation. One active writer may feed the draft.
During proof comparison both alternatives must use the same viewing conditions.
A preferred panel layout may change. If a mandatory condition becomes unknown,
suspend the affected action and explain how to recover. Retain valid drafts.

Obtain host leases for accounted resources and separate admission for other
dependencies such as transport and accelerators (see [S6](qualification.md#s6-provider-loss)).
Resolve tool, target, transform, permissions and execution placement at the
start of an interaction. Reuse that decision while its evidence remains valid.
Observe revocation and changes to relevant revisions. A sample is data within
the admitted interaction; it need not trigger service discovery or a new RPC.

Request visible tiles first. Cache by dependency content, operation and
implementation revision, region, scale, precision and colour interpretation.
Include neighbour pixels required by filters. Invalidate dependants of changed
regions, respecting whole-image operations. A viewport change can reuse an
unchanged source. A low-resolution preview can never satisfy a final export.
