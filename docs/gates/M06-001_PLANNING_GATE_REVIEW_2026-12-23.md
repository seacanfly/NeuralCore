# M06-001 Planning Gate Review — Deterministic Pair-Based STDP Trace Engine

- Date: 2026-12-23
- Task: M06-001
- Branch: plan/M06-001-stdp-trace-engine
- Task Brief: tasks/M06-001-stdp-trace-engine.md.
- Proposed ADR: docs/decisions/ADR-021-stdp-trace-semantics.md.
- Frozen review vectors: docs/benchmarks/M06-001-stdp-trace-vectors.md STDP-001..022 v0.1.0.
- Benchmark spec: docs/benchmarks/M06-001-stdp-trace-benchmark.md v0.1.0.
- Planning Verifier: docs/gates/M06-001_PLANNING_VERIFIER_REVIEW_2026-12-23.md — PASS WITH EXECUTION-INDEPENDENCE LIMITATION.
- Decision: **PENDING exact-head Documentation CI and final Planning Gate decision.**
- Planning PR: not yet created.

## 1. Dependency Gate

- M03 fixed-topology graph, synapse identity and deterministic event scheduler: ACCEPTED / MERGED.
- M05 Aggregate Gate: ACCEPTED at b02eee08a83837b05a284e48dd337e01cd3fe708.
- M05 post-merge Rust #51132366042, Docs #51132366337 and Backup #51132366210: PASS.
- Required dependencies are satisfied.

## 2. Frozen planning decisions

- Discrete SimStep time; process a complete spike set once per strictly increasing step.
- Host schedules all spikes at graph.current_step(), then applies STDP for that step, then drains the next step.
- Exponential pre/post traces with independent positive time constants.
- Causal potentiation and anti-causal depression use prior decayed traces.
- Current-step trace increments happen after all weight contributions; zero-lag pair is neutral.
- Weight magnitude is clamped to configured finite non-negative bounds; polarity, delay, endpoints and topology remain unchanged.
- Disable clears traces; re-enable begins with no latent learning.
- All graph weight updates are batch-validated and atomic; engine traces commit only after graph success.
- Versioned deterministic trace snapshot DTO; no M05 snapshot wire-byte change.
- Hebbian learning M06-002 and homeostasis/composition/log M06-003 remain separate.

## 3. Planning acceptance checklist

- [x] M03/M05 dependencies accepted.
- [x] Task Brief defines scope, formula, event ordering, bounds, transaction and snapshot semantics.
- [x] ADR-021 records alternatives and selected STDP semantics.
- [x] STDP-001..022 vectors and analytic reference values defined.
- [x] Nine benchmark fixtures independently cross-checked with Python SHA-256 and system sha256sum.
- [x] Deterministic benchmark procedure frozen; no unsupported SLA.
- [x] Read-only Planning Verifier PASS; same-model/no-second-agent limitation disclosed.
- [ ] Exact-head Documentation CI passes on the planning PR head.
- [ ] AI Planning Gate Manager final decision recorded against exact head.

## 4. Known limitations and non-claims

- No source implementation or STDP benchmark timing has run.
- The verifier is not an independent second-agent review; limitation is disclosed.
- f64 exp uses 1e-12 cross-platform reference tolerance; same-platform replay must be exact.
- No biological learning-quality claim, Hebbian rule, homeostasis, structural plasticity or live hot-swap is included.

## 5. Final decision

PENDING. Keep the planning PR Draft until exact-head Documentation CI passes and the Planning Gate is explicitly ACCEPTED. No source implementation may begin before that decision and planning PR merge.
