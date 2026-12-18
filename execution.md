# Execute the Studio plan through Ozagia

## Canonical source and authority

`plans/studio.md` is the single imported delivery plan. The Studio repository
is the member root. All local IDs become `ozmastudio:delivery:<ID>`. Import
only that file. `implementation-plan.md` is a roadmap; importing it as tasks
would create a second, conflicting set of gates. At Ozagia `4f3c1fa7`,
`depends_on` resolves within a plan; cross-plan `impacts` is informational.
Keeping the parallel DAGs in one namespace enforces the joins. SDK references
are pinned inputs. If an external capability is missing, stop its dependent
task and record the missing proof. Never turn an impact into a satisfied gate.

One initial candidate: **R00, contract inventory only**. No implementation,
live dispatch, external spend, physical output, release, pin change or merge is
authorised by this repository. Stop after ST0 for the separate decision to
start a prototype. Simulation IR and S21b are absent from the task graph;
the [Bigville decision](implementation-plan.md#deferred-joint-track--simulation-ir)
must occur first. Do not encode deferred work as an unblocked `deferred` row:
Ozagia's queue can treat nonterminal labels as candidates.

## Generate a snapshot

Run from the Studio checkout with a trusted Ozagia Python installation and a
matching Rust `ozagia-portfolio` binary. Example for the sibling checkouts:

```bash
export PYTHONPATH="$(realpath ../ozagia/src)"
export OZAGIA_CLIENT="$(realpath ../.worker-recovery/check-rust/debug/ozagia-portfolio)"
export TMPDIR="$(realpath ../.worker-recovery)"
../ozagia/.venv/bin/python -B tools/test_portfolio.py -v
../ozagia/.venv/bin/python -B tools/portfolio.py "$TMPDIR/studio-$(git rev-parse --short HEAD)" --client "$OZAGIA_CLIENT" --task R00
```

If the binary is absent, use Ozagia's `rust/noncore/portfolio-client` locked
offline build under the applicable host lease, with one build job and targets
on the data volume. Use a **new** output path per export. Keep generated paths
and receipts outside Git. Accept output only after exit zero and `summary.json`.
The exporter pins the current clean Git HEAD into the **external** v1 manifest
so a commit never has to contain its own hash. The local CLI reads explicitly
named files; use only a checkout you are authorised to inspect. Multi-user
hosts must additionally enforce their own access registry and scoped export.

| File | Use |
|---|---|
| `portfolio.json` | Explicit member root, plan and revision, plus supplied CI rows. Input to `python -m ozagia.portfolio_cli graph --manifest PATH` |
| `graph.json` | Exact graph bytes for subsequent Rust commands. Reformatting changes the byte digest |
| `brief.json` | Requested task, owner, work and acceptance, blockers, source and consumers. A blocked task may be inspected |
| `queue.json` | Rust candidate, blocked, unknown, verified and ambiguous partitions |
| `critical-path.json` | Longest dependency path in tasks; no time estimate or resource scheduling implied |
| `summary.json` | HEAD, semantic snapshot digest, exact graph SHA-256 and counts |

To inspect more work from the **same** snapshot use
`"$OZAGIA_CLIENT" brief ozmastudio:delivery:R01 < graph.json` or
`"$OZAGIA_CLIENT" impact ozmastudio:delivery:R00 < graph.json` in the export
directory. Re-exporting can change exact bytes (for example receipt ages).
Never mix two exports in one claim.

`--schedule INPUTS.json` optionally passes a caller-supplied
`ozagia.portfolio-schedule-input.v1` object to the Rust schedule preview. Supply
`snapshot_digest`, `capacity`, `budget_remaining`, `budget_unit` and `task_costs`
keyed by qualified candidate ID. Unknown budget or capacity means no reservation;
use null when unknown. Results in `schedule.json` are a preview only. The test
suite uses synthetic costs exclusively in a temporary repository.

## Worker packet and change control

Each assignment comprises the selected brief, [architecture](architecture.md),
the corresponding scenario below, approved input and output paths, current
source pins, verification command and evidence boundary. Resolve the actual
file set with the owner before claim. Directory names below are review limits,
not broad grants. Code package paths in the task table are relative to `rust/`;
`docs/`, `tests/`, `fixtures/` and `evidence/` are relative to the repository.

| Lane | Read alongside the brief | Evidence and owner boundary |
|---|---|---|
| R, ST0 | Architecture §3, SDK WW0/PW1 and [IR review](interop.md) | Only synthetic room data, contract inventory and oracle. Run `python3 -B tests/room_oracle.py` once R03 supplies it |
| C, ST1 | Architecture §§1–3 and [worked session](session.md) | Native owner, model and CLI. Replay clean and interrupted journal copies. C00 owns scaffolding and lockfile |
| H, ST2 | [S21a](implementation-plan.md#s21--one-world-multiple-experiences) and [host walks](design.md) | Host-local changes and traces. Session contract changes go through H01/H03 owner |
| F, ST3 | [S8](production.md), [S20](aperture.md), [comparative trials](foveation.md) | Compare authorised reference, focus-only and incremental results; log misses and total cost |
| P, ST4 | [Frameworks](frameworks.md), [candidates](candidates.md), [IR review](interop.md) | P04 freezes the shared surface. Independently verify all five workspace fixtures at ST4 |
| I, A, V, L, M | [Image S1–S7](qualification.md), [S9–S11](production.md), [S17–S19](modelling.md) | One workspace and its tests per assignment. Never write peers. Independent evidence for each role |
| J, ST5 | [S12](production.md), [timing example](examples/reveal.json) | Coordinator uses only public capabilities and inert outputs. Check actual participant ledger against the approved manifest |
| E, ST6 | [S13–S16](experience.md) | No world simulation, live inputs or physical actuation. Compare what each participant can know at the boundary |
| Q, ST7 | All accepted stage records | Independent substitutions and retests, no edits to producer code to rescue a failed pairing |

From C00 onwards require a workspace test entrypoint with a per-ID selector
`python3 -B tests/check.py ID` plus a complete offline mode. Each package adds
its own focused test and negative case. If a tool or prerequisite is absent,
record unavailable and stop. Keep large traces in scoped storage. Record a
small, sanitised `evidence/<ID>.md` (or the explicit lane report named in the
row) with input revisions, command, resource conditions, expected/observed
result, residuals, affected consumers, artefact digest and rollback. Use the
actual checked revision in external receipts, never a self-referential pin.

## Advancing the graph

1. **Inspect.** Review `brief.json` against `queue.json`. At this Ozagia
   revision Python may report `unknown` for a planned root with no CI. Rust
   may still present it for review if current, unblocked and unclaimed. Neither
   is CI success. Cost and capacity must come from authorised sources.
2. **Admit.** Bind operator and independent G2 approval to the exact task,
   source vector, snapshot, graph bytes, owner, workspace paths, generation and
   expiry. Use the trusted B2 journal and host resource lease. Stop if those
   bindings are absent. A plan owner label does not assert a worker identity.
3. **Work.** One claim per task, disjoint paths for parallel work. Keep the
   clean coordinating checkout stable during an attempt. Use the host's isolated
   working area. Never write task status mid-claim to simulate ownership.
   Reconcile lost outcomes by journal identity before retry or reassignment.
4. **Accept.** An independent reviewer checks the evidence and changed paths.
   The integrator advances accepted rows from `planned` to `done` together with
   the accepted change. `active` is a deliberate hold only. Do not use `done`
   for blocked work. Keep failed work unaccepted and investigate before retry.
5. **Refresh.** Run CI on the resulting clean revision for every completed
   prerequisite, including ancestors. Supply `--ci FILE` with reviewed JSON
   array rows: `task` (qualified), `revision`, `observed_revision` (both the
   full checked HEAD), `state` (`passed` or `failed`), `observed_at` (timezone
   included), `max_age_seconds` (positive integer). Keep issuer verification
   in the trusted host. The loader checks metadata, not signatures. Never
   rewrite old receipts to a new head. Missing or stale completion evidence
   stops this export. On failure re-open affected rows and descendants after
   review. Re-export and reapprove against the new snapshot before new claims.

Parallel lanes describe logical independence. If the host cannot safely hold
concurrent claims across a source change, serialise or integrate one reviewed
wave before refreshing. Always recheck authority at the effect boundary.
