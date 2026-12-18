# Studio design · draft 1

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
| Prepare adjustment | Source, chosen region, exposure in stops, base revision | Reversible draft for comparison; explicit acceptance publishes an adjustment and mask reference |
| Paint mask | Writable mask, base revision, brush revision, ordered sample stream | One atomic edit with changed region and history entry, cancellation, rejection or unresolved outcome |
| Compare | Two explicit revisions or draft IDs and a common view transform | Aligned comparison identifying any preview or proofing limitations; no mutation |
| Undo / redo | Current head, specific history entry, write grant | New revision restoring prior or subsequent content; conflicting head requires a new decision |
| Export | Explicit revision, dimensions, format, colour target, quality, destination grant and overwrite policy | Verified output receipt, failure or unresolved write; source unchanged |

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

Admit storage, memory, compute and transport through host lease authority.
Resolve tool, target, transform, permissions and execution placement at the
start of an interaction. Reuse that decision while its evidence remains valid.
Observe revocation and changes to relevant revisions. A sample is data within
the admitted interaction; it need not trigger service discovery or a new RPC.

Request visible tiles first. Cache by dependency content, operation and
implementation revision, region, scale, precision and colour interpretation.
Include neighbour pixels required by filters. Invalidate dependants of changed
regions, respecting whole-image operations. A viewport change can reuse an
unchanged source. A low-resolution preview can never satisfy a final export.
