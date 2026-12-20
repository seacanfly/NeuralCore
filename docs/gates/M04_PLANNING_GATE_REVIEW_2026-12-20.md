# M04 Planning Gate Review — Selective sparse activation

- Milestone: M04 / V0.4
- Task: M04-001
- Planning decision: READY
- Review date: 2026-12-20
- PR: #13 — `docs: freeze M04 sparse activation contract and reference vectors`
- Planning branch: `planning/M04-001-sparse-activation` (merged via PR #13).
- Main merge commit: `d6046cf5dce47a503d79c029f7bcbc266eceb28a`.
- Planning PR head tested: `e05c9e6aa203369cfae89337d128067daea23bf9`
- Dependency: M03-001 ACCEPTED and merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`
- Frozen ADR: ADR-016
- Frozen vectors: M04-001 v1.0.0

## 1. Planning decision

**READY FOR IMPLEMENTATION.** PR #13 is merged; final PR-head CI and main push CI passed.

This is a planning gate, not M04 implementation acceptance. No M04 source code is included in PR #13.

## 2. Frozen planning artifacts

- Task brief: `tasks/M04-001-sparse-activation.md`
- Architecture decision: `docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`
- Reference vectors and benchmark: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0

## 3. Dependency verification

M03-001 is ACCEPTED and merged. The M03 graph provides generation-safe IDs, sparse directed adjacency, synapse polarity/weight/delay, deterministic delayed event delivery, event snapshots and cancellation. M04 reuses this scheduler and does not introduce a second synaptic event queue.

## 4. Frozen contract summary

- Model-agnostic activation episode over `&mut SparseGraph`; no concrete neuron model ownership or stepping.
- Only accepted seeds and event-reached active-frontier nodes are processed; no all-neuron iterator or graph-wide scan.
- Deterministic signed-current aggregation in M03 delivery order; inhibitory input reduces score.
- Replaceable `ActivationPolicy` and `InputGate`; built-in Top-K-per-region and threshold-inhibition policies.
- Explicit depth, per-step event, global activation, per-region activation and per-call step-advance budgets.
- Deterministic primary path, complete triggering event references, activation/inhibition/gate/budget trace and sparse-work counters.
- Explicit in-memory continuation for step-budget suspension; resume is bound to the same graph/region map/policy/gate/episode budgets. M05 v1.0 snapshots only completed quiescent episodes.
- Frozen tests include 100k/1M node sparse scaling, Top-K tie-break, inhibition, gate rejection, budget truncation, Recall@K, False Activation Rate, continuation/resume and 100-run determinism.

## 5. Planning CI and verifier

- Documentation CI: [50540784802](https://github.com/seacanfly/NeuralCore/actions/runs/50540784802), Ubuntu/Windows PASS.
- Rust CI: [50540784786](https://github.com/seacanfly/NeuralCore/actions/runs/50540784786), Ubuntu/Windows PASS.
- AI Verifier planning review: PASS, PR comment `7874875287`; final planning Gate confirmation: PASS, PR comment `7874899883`.

The final PR head including this planning review and READY status `5f1449b84992939272f99e999039598e2b371bfc` passed Documentation CI `50540963376` and Rust CI `50540963303` on Ubuntu 24.04 and Windows 2025. The final task/Gate documentation head `063b58534fcd9e656c62f46f70c0469ca2a2b8a1` also passed exact-head Documentation CI `50541120645` and Rust CI `50541120650` on Ubuntu/Windows. PR #13 merged to main at `d6046cf5dce47a503d79c029f7bcbc266eceb28a`; main push Documentation CI `50541246356` and Rust CI `50541246312` passed.

## 6. Scope guard

No M04 implementation code, third-party dependency, plasticity, learning, knowledge, memory, persistence implementation, distributed scheduling or hot-swap runtime is included. M05 persistence remains a separate planning task; M05 snapshots must reject a live M04 continuation in v1.0.

## 7. Next step

M04-001 is READY for implementation on `feat/M04-001-sparse-activation`. The branch must be based on current main `d6046cf5dce47a503d79c029f7bcbc266eceb28a`. Implementation must follow the frozen task/ADR/vectors; no scope expansion without a versioned change proposal. M04 implementation is not yet present on main.
