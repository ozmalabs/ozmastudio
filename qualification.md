# SDK completeness and integration review

Baseline: [Ozma SDK `ab90466`](https://github.com/ozmalabs/ozma-sdk/tree/ab904667abf524cd904f78c51938d6ec0d480c9b).
This is an initial reading of selected draft profiles. **No scenario is yet
qualified.** Each row asks whether independently implemented participants
could agree on the outcome using the cited contracts. An open question records
an evidence gap; another existing profile may already supply the answer.

| ID | Scenario and existing foundation | Decision still to demonstrate | Failure witness |
|---|---|---|---|
| S1 | Open, crop, undo and export on native, WASM, TUI and CLI. [Application and interaction](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/application-interaction.md), [portable runtime](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/portable-app-runtime.md) | Can the same operation and revision yield equivalent content and history through four hosts? | A host requires an invented operation, GUI automation or implicit mutation to complete the task |
| S2 | [Pressure stroke](session.md). [Interface intent](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/interface-intent.md) describes cadence, modality, feedback and writer count | Can participants bind ordered samples, coordinates, capture, cancellation and commit to one admitted interaction? | A missing sample commits silently, preview is mistaken for confirmation, or undo removes only the last dab |
| S3 | Composite a masked exposure and blur across a tile edge. [Service contracts](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/service-contract.md) describe inputs, effects and recovery | Who declares affected regions, neighbourhood dependencies, precision and cache validity? | A tiled result differs from a full render beyond declared tolerance, or a brush change forces unrelated RAW development |
| S4 | Add an independently authored denoiser. [Media transforms](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/media-format.md) distinguish source facts, capability and plan | How should still raster, ICC profile, alpha convention, channel depth and spatial requirements be expressed? Current track types do not directly describe a layered still | Provider silently converts precision, drops alpha, or needs Studio-specific code |
| S5 | Add an unfamiliar dial to an active adjustment. [Interface intent](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/interface-intent.md) distinguishes relative and absolute controls | Can focus, units, scaling, ambiguity and feedback be resolved from independent descriptions? | A dial changes the wrong parameter, repeats a settled question, or needs device-specific configuration |
| S6 | Edit a document larger than local memory, then lose a remote provider. [Resource leases](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/resource-lease.md) govern admission | Can another admitted provider resume from verified content while fencing stale results and respecting data locality? | Unauthorised transfer, stale write, unbounded allocation or preview used for final output |
| S7 | Hand off between tablet, desktop and Workshop. [World Graph](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/profiles/world-graph.md) distinguishes subject, evidence and representation | Can a second surface identify the same draft and current writer without inheriting authority from proximity? | Moving a control grants access, two writers commit the same draft, or presentation state overwrites document state |

## Independent composition experiment

Freeze the editor specification and one other consumer, such as a scanner
workflow. A separate team sees only published contracts and describes a new
denoiser. Repeat with a relative dial and two applications supporting numeric
adjustment. Record each participant's declarations before revealing its peers.

1. Present compatible and incompatible inputs. Require a plan or a specific
   explanation of which evidence is missing. An always-disabled tool fails the
   compatible case.
2. For a focused brush radius, clockwise motion increases radius within bounds.
   With two equally eligible targets and no focus, require an explicit choice.
   Reuse it while valid. Revoke the grant and repeat: no mutation is allowed.
3. For denoising, preserve the requested image properties and reject unsupported
   precision. Compare the two consumers' plans. Distinct layouts are expected.
4. Inspect changes after introduction. Count required pair-specific changes in
   code, configuration, mappings, documentation instructions and prompts. The
   passing count is **zero**. A shared contract revision starts a new trial.

## Review procedure

For each scenario, trace the happy path and a single changed condition. Check
well-formedness first: exact revisions, typed bindings, units, identity, valid
references and who may act. Then check decision sufficiency: could two situations
that require different user actions produce the same visible evidence? For
example, **saved** and **preview only** may look identical on the canvas. The
artist must be able to tell which state holds before closing the document.

Record the result as **covered by cited contract**, **application responsibility**,
**shared contract gap**, or **unresolved**. Include the smallest counterexample,
affected decision, proposed owner, second domain if shared, and retest condition.
For example, check ordered pen capture against musical performance before
proposing a general stream contract. Keep experimental terminology local until
the SDK accepts it.

The design milestone is complete when every row has a reviewed trace and
disposition, and every unresolved boundary has an owner and a concrete next
question. Record runtime measurements independently. For a future brush trial,
declare hardware, sample cadence, feedback deadline and clock basis before
measuring input-to-preview latency, dropped samples and commit delay. Paper
reasoning cannot pass that trial.
