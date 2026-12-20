# NeuralCore — Portable Project Context

As of 2026-12-20, **M00 / V0.0 through M03 / V0.3 are ACCEPTED and merged**. M04-001 selective sparse activation planning is READY and merged by PR #13 at `d6046cf5dce47a503d79c029f7bcbc266eceb28a`; its task brief, ADR-016 and reference vectors v1.0.0 are frozen and final Windows/Linux planning CI plus AI Verifier passed. M04 implementation has not started. M05 persistence remains PLANNED without an accepted task brief/ADR/reference-vector set.

## Current repository state

- Repository: `seacanfly/NeuralCore` (private).
- Main HEAD after M04 planning PR #13 merge: `d6046cf5dce47a503d79c029f7bcbc266eceb28a`.
- Latest main Documentation CI: run `50541246356`, Ubuntu／Windows PASS.
- Latest main Rust CI: run `50541246312`, Ubuntu／Windows PASS; 58 tests per OS.
- Latest main Repository Backup: run `50607779068`, artifact `17358528023`, restored to the exact main HEAD above; bundle SHA-256 `f38c4f4b5ae88cae4d5d673099f3d1d4e84baa705e28edbdbf499fc240c1df71`.
- M01 accepted merge: PR #7, commit `e12782434aad2f23e4991b818457162fd6c47c1b`.
- M02 accepted implementation: PR #9, branch `feat/M02-001-lif-neuron-dynamics`.
- M02 tested implementation head: `84652b6b6fd9338a7ccc16ac1373f8345d5ad206`.
- M02 exact-head Rust CI: run `50534950415`, Windows 2025 and Ubuntu 24.04 PASS.
- M02 exact-head Documentation CI: run `50534950527`, Windows and Ubuntu PASS.
- M02 Gate Review: `docs/gates/M02_GATE_REVIEW_2026-12-20.md`; AI Verifier PASS, Gate ACCEPTED.
- Final PR #9 head includes the Gate Review and synchronized status docs after the tested implementation head; run exact-head CI again before merge.

## Accepted capabilities

### M00 / V0.0 — project and governance baseline

Accepted. Repository purpose, requirements, traceability, safety boundaries, adaptive roadmap and AI operating model established.

### M01 / V0.1 — Rust engineering quality baseline

Accepted and merged. Rust 1.100.1 / Edition 2024, library and CLI workspace, frozen Windows/Linux CI, documentation validation, repository backup and clean-clone restore workflow.

### M02 / V0.2 — single-neuron LIF dynamics

Accepted by Gate Review and merged in PR #9; post-merge CI and backup passed.

- f64 exact exponential integration for piecewise-constant input current.
- Explicit units: ms, mV, nA, MΩ.
- Replaceable `NeuronModel` contract and generic single-step/batch sequence runner.
- Step-end threshold evaluation and spike timestamps; at most one spike per step.
- Reset and absolute-deadline refractory behavior, including partial-step expiry.
- Transactional individual-step errors; sequential batch runner reports completed steps and the zero-based failing index.
- Analytic, boundary, overflow, determinism, fake-model and batch tests.
- Deterministic example and dependency-free informational benchmark.
- Exact-head Windows/Linux CI: 30 unit + 3 CLI + 6 neuron/batch + 2 public API tests per OS; all passed.
- Benchmark: 1,000,000 steps × 5 repetitions; median throughput is informational only and no performance threshold is claimed.

## Current accepted capabilities and next work

M03-001 sparse graph implementation is ACCEPTED and merged by PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`. M04-001 is READY for implementation after its planning PR #13 merge. The frozen contract requires active-frontier-only processing, deterministic score aggregation using M03 event order, replaceable Top-K/threshold policy and input gate, budgets, complete path trace, resumable in-memory continuation, Recall@K and False Activation Rate measurement. No M04 source code/tests/demo/benchmark exist on main yet.

M05 persistence remains PLANNED and must receive its own task brief, ADR, reference vectors and planning Gate before implementation. M05 v1.0 is specified to snapshot only completed quiescent M04 episodes, not live continuations.
## AI delegation and owner boundaries

The owner waived GitHub platform branch protection (GOV-EXC-001) and delegated routine Git/GitHub operations, technical decisions within the approved goals, implementation, testing, PR creation, exact-head CI verification, independent Verifier, Gate review, merge, changelog, ledger and backup/restore to AI (GOV-AUTONOMY-001 / ADR-012).

The owner does not need to review source code, approve routine merges or execute Git commands. Owner reports should focus on:
- progress and implemented capabilities;
- exact test content, method, commands/environment and results;
- links/evidence for CI, Gate and backup;
- practical manual testing only when it genuinely requires owner interaction.

Owner-reserved decisions remain final-goal changes, account/access/secrets, billing, legal/licensing, public release/publication, sensitive-data disclosure, irreversible deletion or data loss, destruction of unique backups, history rewrite/force-push and external deployment with real-world side effects.

## Key operating documents

- `00_START_HERE.md`
- `01_PROJECT_STATUS.md`
- `06_ROADMAP_AND_ACCEPTANCE.md`
- `17_REPOSITORY_GOVERNANCE.md`
- `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`
- `PROJECT_LEDGER.md`
- `docs/gates/M01_GATE_REVIEW_2026-12-20.md`
- `docs/gates/M02_GATE_REVIEW_2026-12-20.md`

Use the live GitHub PR head and workflow results as the source of truth. Do not treat a branch status or a previous run as proof that a newer commit passed.
