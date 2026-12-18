# Ozma Studio

**Stretch goal · Design study · No implementation scheduled**

Ozma Studio exists primarily to **test the completeness and integration of the
Ozma SDK and its intermediate representations (IRs)**. A professional image
editor in the tradition of Photoshop, GIMP and Krita gives us demanding, familiar
workflows against which to test our claims. The project can succeed without
shipping an editor.

The central question: **Can an artist start a precise edit on one device,
continue on another, use a tool neither device knew about at release, and
trust the exported result?** Every boundary crossed should be explainable from
independently authored contracts. A required private agreement between two
participants is an SDK finding, even if the picture looks right.

## Start here

1. [Studio design](design.md) — the artist's workflow, editing model, hosts,
   interaction rules and failure behaviour.
2. [Worked session](session.md) — follow a pressure-sensitive mask stroke from
   first contact through uncertain commit, handoff, undo and export.
3. [SDK qualification](qualification.md) — seven paper traces, schema limits,
   decision tests and an independent composition experiment.
4. [Candidate contracts](candidates.md) — experimental input and still-image
   semantics, second consumers and rejection vectors for SDK review.

## Scope and decision gate

Study one artist, one revision authority and one active draft writer. Start
with a decoded, oriented photograph and an identified working profile. Support
non-destructive crop, one masked exposure, a bounded blur, a provider-supplied
denoise step, inspection, history, handoff and a single verified derivative.
Exercise transparency at the provider boundary only. Large sources may require
bounded, distributed work. The monitor and wall can be observers throughout.

Defer RAW development, arbitrary layer editing, external project interchange,
print production, concurrent merge, offline publication, marketplace and
third-party executable loading. A new provider offers a contracted operation.
No assumption of feature parity with a commercial editor enters acceptance.

Accept the **paper scope** when each scenario has a reproducible starting
state, expected decision and effect, a failing variation, an owner and a test
that could overturn its disposition. Return it for revision if an artist must
guess whether work is safe, a weaker host changes semantics, or a required
pair mapping is left implicit. A demonstrated SDK limitation counts as a
finding. Advance a proposal only after checking the second consumer and
existing alternatives; require independent trials before claiming integration.

## What counts as progress

- A complete design trace names the responsible participant, the evidence it
  consumes, the state it can change and what happens on failure at each step.
- A counterexample is a useful result. Record the smallest failing case, which
  user decision or outcome it affects, and where a correction belongs.
- Prefer the existing SDK vocabulary. Keep brush algorithms, blend operations and
  document policy in the application domain. Propose a shared contract change
  only when the gap survives review against another application.
- Keep the integration cost independent of the number of pairings. Custom
  layouts, shortcuts and preferences are welcome. Required pair-specific code,
  mappings, configuration or generated prompts fail the exercise.

The present deliverable is a reviewable specification. No rendering engine,
plugin runtime, file format, product roadmap, SDK fork or dependency on Studio
for other projects is implied. A future prototype requires a separate decision
and should answer a specific question the paper design cannot settle.

Completeness is scoped to the published scenarios and SDK revision. A design
review cannot establish latency, colour accuracy, usability or interoperability
in a running system. Those claims remain open until measured.
