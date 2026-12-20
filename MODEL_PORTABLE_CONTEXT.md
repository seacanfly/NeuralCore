# NeuralCore — Portable Project Context

As of 2026-12-20, M00 / V0.0 through M03 / V0.3 are ACCEPTED and merged. M04-001 selective sparse activation has a frozen READY planning Gate and is now IN_PROGRESS on its isolated implementation branch. Planning approval is not implementation acceptance.

## Current repository state

- Repository: `seacanfly/NeuralCore` (private).
- Default branch: `main`.
- Live main HEAD at the start of M04 implementation: `d6046cf5dce47a503d79c029f7bcbc266eceb28a`.
- No open pull requests were present at the start of this recovery.
- `feat/M04-001-sparse-activation` existed at the same baseline commit and was available as the isolated implementation branch.
- Latest main Documentation CI: [50541246356](https://github.com/seacanfly/NeuralCore/actions/runs/50541246356), Ubuntu/Windows PASS.
- Latest main Rust CI: [50541246312](https://github.com/seacanfly/NeuralCore/actions/runs/50541246312), Ubuntu/Windows PASS.
- Latest main push backup: [50541246285](https://github.com/seacanfly/NeuralCore/actions/runs/50541246285), PASS.
- Scheduled backup: [50607779068](https://github.com/seacanfly/NeuralCore/actions/runs/50607779068), artifact `17358528023`, source HEAD `d6046cf5dce47a503d79c029f7bcbc266eceb28a`.
- Local owner clone / uncommitted local files cannot be observed through the connected GitHub repository integration.

## Capability status

| Status | Meaning |
|---|---|
| ✅ ACCEPTED | Code, required tests, independent verifier and Gate accepted; merged |
| 🧪 VERIFIED | Technical acceptance evidence passed; Gate not yet accepted |
| 🔄 IN_PROGRESS | Implementation has started; acceptance is incomplete |
| ❌ BLOCKED | A required check/dependency failed or evidence is unavailable |
| ⏳ PLANNED | Not started |

- ✅ M00: project definition, governance, AI operating model, traceability and backup workflow.
- ✅ M01: Rust 1.100.1 workspace, public library/CLI baseline and Windows/Linux CI.
- ✅ M02: replaceable NeuronModel contract, deterministic LIF, batch runner, tests/demo/benchmark.
- ✅ M03: generation-safe graph IDs, sparse directed adjacency, synapses and deterministic delayed event propagation.
- 🔄 M04: active-frontier activation, Top-K per region, threshold inhibition, input gate, budgets, trace, continuation and quality metrics. Planning artifacts are frozen; implementation PR, exact-head CI, fresh-checkout repeat, Verifier and Gate remain to be completed.
- ⏳ M05+: persistence, plasticity, structural growth, knowledge/provenance, concept formation, recall, prediction, replay, multimodal adapters, autonomous behavior and scale work are not implemented.
- Hot-swap runtime remains an architecture requirement, not implemented code.

## Accepted evidence

- M01 PR #7 merged at `e12782434aad2f23e4991b818457162fd6c47c1b`; 9 tests per OS and clean-checkout repeat passed.
- M02 PR #9 merged at `47652a6435f17e32b47500f465ce902c9fbcc3eb`; 41 tests per OS, LIF demo and benchmark passed; Gate ACCEPTED.
- M03 PR #11 merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; 58 tests per OS, fresh-checkout repeat, graph demo and benchmark passed; Gate ACCEPTED. M03 Gate: `docs/gates/M03_GATE_REVIEW_2026-12-20.md`.

## M04 implementation source of truth

- Task brief: `tasks/M04-001-sparse-activation.md`.
- Planning Gate: `docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md` (READY; planning only).
- Accepted design: `docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`.
- Frozen vectors: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0.
- Requirements: FR-004, FR-015 and NFR-001/002/003/005/006/008.
- Must process only active-frontier nodes and M03 outgoing/event APIs; full graph scans are prohibited and the counter must remain zero.
- Must enforce deterministic scoring, inhibition, Top-K, input gate, depth/event/global/per-region/per-call budgets, continuation/resume, full trace and Recall@K plus False Activation Rate.
- A live continuation is in-memory only. The caller must not mutate the graph between suspension and resume. M05 v1.0 snapshots only completed quiescent episodes.
- Frozen commands: fmt check, Clippy with all features and warnings denied, workspace tests, activation Demo and activation benchmark.

## Owner reporting contract

README is the owner-facing index and must show feature state, concrete delivered behavior, tests, evidence and precise manual reproduction commands. The task report and ledger contain detailed implementation/test evidence. Never call a planning Gate ACCEPTED implementation, or claim a test ran unless CI/tool output proves it.
