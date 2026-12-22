# M06-001 Planning Verifier Review — Deterministic Pair-Based STDP Trace Engine

- Date: 2026-12-23
- Task: M06-001
- Reviewed branch: plan/M06-001-stdp-trace-engine
- Review mode: fresh read-only specification review; no source implementation files changed.
- Independence limitation: a separate second-model/agent runtime is not available in this session. This is a read-only review by the same model/runtime and is not represented as independent second-agent verification.
- Verdict: **PASS WITH EXPLICIT EXECUTION-INDEPENDENCE LIMITATION**, subject to exact-head Documentation CI and Planning Gate decision.

## 1. Inputs inspected

- tasks/M06-001-stdp-trace-engine.md.
- docs/decisions/ADR-021-stdp-trace-semantics.md.
- docs/benchmarks/M06-001-stdp-trace-vectors.md STDP-001..022.
- docs/benchmarks/M06-001-stdp-trace-benchmark.md v0.1.0.
- 19_MILESTONE_EXECUTION_SPEC.md §§M05/M06.
- 23_REQUIREMENTS_TRACEABILITY_MATRIX.md FR-005 and M06 references.
- src/domain/graph.rs.
- src/graph/sparse.rs and tests/sparse_graph.rs.
- M05 Aggregate Gate, M05-004 Task Brief, ADR-020 and implementation verification evidence.
- M03/M05 accepted baseline and CI/backup evidence.

## 2. Findings

1. **Dependencies are satisfied.** M03 fixed-topology graph/synapse/scheduler and M05 persistence/snapshot/recovery/migration are accepted and merged. The task does not depend on unaccepted capability.
2. **M03 scheduler order is correctly modeled.** schedule_spike requires emitted_at_step == graph.current_step and captures signed current at scheduling time. drain_due advances exactly to the next step. The frozen order schedules all spikes at t, processes the complete STDP spike set at t, then drains t+1. Thus a weight update affects future scheduling only; queued events retain their captured current.
3. **The learning rule is mathematically explicit.** Causal potentiation and anti-causal depression have distinct formulas, independent time constants and amplitudes, and the trace increments happen after all same-step contributions.
4. **Zero-lag ambiguity is removed.** Same-step pre/post events use traces from t-minus and therefore contribute zero as a same-step pair. Prior traces can still contribute to a step containing both events. Self-loop behavior is explicit.
5. **Numerical failure behavior is fail-closed.** Config, trace, weight, delta and bounds must be finite; taus are positive; amplitudes non-negative; non-finite intermediate values fail before mutation; old touched weights must already satisfy configured bounds.
6. **Graph invariants are protected.** STDP changes only weight magnitude; polarity, delay, endpoints, generation-safe IDs and topology remain unchanged. A new atomic graph batch update is explicitly required so no partial multi-synapse mutation can occur.
7. **Transaction ordering is sound.** Candidate trace state and weight updates are computed in temporary memory; graph validates the entire batch before applying; engine trace state commits only after graph batch success. Empty/no-op batches do not mutate graph revision.
8. **Disable semantics are explicit.** Disabling clears traces and disabled steps do not accumulate traces, preventing latent pre-disable activity from causing post-enable learning.
9. **Snapshot/restore boundary is appropriate.** The deterministic StdpEngineSnapshot DTO validates sorted unique generation-safe IDs and finite trace state. It is a candidate module-state payload using M05-004; no M05 snapshot wire bytes are changed.
10. **Test vectors are actionable.** STDP-001..022 cover analytic causal/anti-causal values, zero lag, trace decay, same-step batching, bounds, invalid numbers, polarity/delay/topology preservation, duplicate/out-of-order steps, disable, atomic failure, deterministic replay, snapshot continuation, stale IDs, empty input, overflow and long-run invariants.
11. **Benchmark fixtures are independently cross-checked.** All nine canonical fixture hashes (3 graph sizes × 3 event densities) match Python SHA-256 and system sha256sum. The 105-step fixture includes 5 warm-ups and 100 measured steps. No timing SLA is invented.
12. **Task decomposition is controlled.** Hebbian learning is M06-002; homeostasis, rule composition and bounded learning event log are M06-003. M06-001 does not silently absorb those tasks.

## 3. Frozen analytic references

Using a_plus=0.1, a_minus=0.12, tau_pre=20 steps and tau_post=25 steps:

- causal delta at Δt=5: +0.07788007830714050; final weight 1.0778800783071405.
- anti-causal delta at Δt=5: -0.09824769036935782; final weight 0.9017523096306421.
- zero-lag first pair: 0 delta.
- Cross-platform reference comparison tolerance: absolute 1e-12.

These values match the frozen vector table.

## 4. Non-blocking limitations

- The verifier is same-model/read-only because a separate agent runtime is unavailable; this is explicitly disclosed.
- Rust cannot prove arbitrary host callback purity, but M06-001 uses deterministic built-in numeric operations and no dynamic plugin loader.
- f64 exp may differ at final bits across OS/libm; frozen analytic vectors use 1e-12 tolerance and same-platform replay checks exact deterministic state.
- Benchmark fixtures are synthetic fixed-topology workloads, not proof of biological learning quality.

## 5. Final assessment

No blocking planning omission was found. The task is a bounded, testable STDP foundation aligned with M03 scheduler semantics and M05 accepted state persistence. It explicitly excludes Hebbian/homeostasis and does not change topology or persistence wire bytes.

**Planning Verifier: PASS WITH EXECUTION-INDEPENDENCE LIMITATION.** This authorizes the M06-001 Planning Gate review only after exact-head Documentation CI passes. It does not authorize source implementation or M06 milestone completion.
