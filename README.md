# Ozma Studio

**Studio design study · [Executable graph experience pilot](graph/README.md) · [Graph delivery DAG](plans/graph-experience.md)**

[Native 3D shooter and classic level interoperability plan](plans/native-shooter.md) — proposed runtime, SDK extensions, import profiles and verification gates. The first original native slice lives in [`native/`](native/README.md); [audit and verified scope](plans/native-shooter-status.md) record what remains open.

Try the standalone **Graph workspace** with Node 20+ and npm: `npm --prefix graph ci --ignore-scripts`, then `npm --prefix graph run studio`. Open the printed loopback URL. The workspace starts with the labeled Observatory example and can open local snapshots, recordings and JSONL captures.

Ozma Studio exists primarily to **test the completeness and integration of the
Ozma SDK and its intermediate representations (IRs)**. Studio is designed to
serve as a professional image editor, 3D modelling and animation environment,
digital audio workstation (DAW), non-linear video editor (NLE) or lighting
control board. Each must be useful independently. A single production can combine all five, with different
operators working at the same time. Studio Experience studies what happens
when that work reaches an audience as a concert, a film or a playable game.
The study can succeed without shipping an application.

The central question: **Can an independently authored tool, control surface or
host participate in a production while preserving the operator's intent,
timing and authority?** Every boundary crossed should be explainable from
independently authored contracts. A required private agreement between two
participants is an SDK finding, even if the show looks and sounds right.

## Choose a task

[Graph dependencies](plans/graph-experience.json) and the [native portfolio](plans/native-portfolio.json) are machine-readable planning inputs. Read each task with its corresponding evidence.

- **Inspect a graph** with the [standalone workspace](graph/README.md). Try the synthetic overlay before using any authorized local snapshot. A workspace can include private landmark identifiers and source bindings. Review it before sharing. Collaborators need a separately authorized source.
- **Evaluate the original native prototype** with the [native status record](plans/native-shooter-status.md). Read the fixture and import limits before choosing a corpus.
- **Plan a production workflow** with the [Studio DAG](plans/studio.md). The design study and the runnable pilots have separate acceptance criteria. Do not count a pilot as completion of a production stage.

## Start here

**[Implementation plan](implementation-plan.md)** · Build one shared world
through independent hosts, qualify five creative workspaces and compose their
outputs. **Simulation IR is deferred for joint development with Bigville.**
Games are one consumer of simulation alongside other experiences.

**[Architecture](architecture.md) · [Ozagia delivery DAG](plans/studio.md) ·
[Execution and review](execution.md)** — one revision-pinned plan with 62
work packages. Start at `ozmastudio:delivery:R00`. Queue preview is read-only.

1. [Production design](production.md) — four workspaces, nested intent and a
   worked production spanning audio, picture and live lighting (S8–S12).
2. [Image workspace](design.md) — the artist's workflow, editing model, hosts,
   interaction rules and failure behaviour.
3. [Worked session](session.md) — follow a pressure-sensitive mask stroke from
   first contact through uncertain commit, handoff, undo and export.
4. [SDK qualification](qualification.md) — seven image-led traces, schema limits,
   decision tests and an independent composition experiment.
5. [Candidate contracts](candidates.md) — experimental input and still-image
   semantics, second consumers and rejection vectors for SDK review.
6. [Studio Experience](experience.md) — the same reveal as a movie and a game,
   including player agency, replay and optional room effects (S13–S16).
7. [3D modelling and animation](modelling.md) — edit a stage, animate it and
   qualify different projections for film, games and a venue (S17–S19).
8. [Framework research](frameworks.md) — positioning, interoperability limits
   and the first independent comparisons to run.
9. [IR design review](interop.md) — proposed SDK extensions and rejection
   cases, including a [worked data example](examples/reveal.json).
10. [Aperture as level of detail](aperture.md) — how one production supports
    different decisions, resolutions and costs without widening authority (S20).
11. [Foveation across a system](foveation.md) — Ocelot results, external
    precedents and comparative trials for Studio, the SDK and Ozagia.

## Scope and decision gate

For the first image study, use one artist, one revision authority and one
active writer per draft. Start
with a decoded, oriented photograph and an identified working profile. Support
non-destructive crop, one masked exposure, a bounded blur, a provider-supplied
denoise step, inspection, history, handoff and a single verified derivative.
Exercise transparency at the provider boundary only. Large sources may require
bounded, distributed work. The monitor and wall can be observers throughout.

For the production study, exercise one short performance with independently
owned assets, concurrent roles, revisioned timing and simulated outputs.
Defer live deployment, hardware certification, RAW development, arbitrary layer editing, external project interchange,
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

The present deliverable is a reviewable specification and a conditional
implementation plan. A future prototype requires a separate decision and
should answer a specific question the paper design cannot settle. Other
projects acquire no dependency on Studio.

Completeness is scoped to the published scenarios and SDK revision. A design
review cannot establish latency, colour accuracy, usability or interoperability
in a running system. Those claims remain open until measured.
