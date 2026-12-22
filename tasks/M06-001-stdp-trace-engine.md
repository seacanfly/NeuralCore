# M06-001 — Deterministic Pair-Based STDP Trace Engine

- Task ID: M06-001
- Milestone: M06 — Fixed-Topology Synaptic Plasticity
- Risk level: R2
- Implementation status: IMPLEMENTATION GATE ACCEPTED; planning PR #62 merged as 104500b2188c30b5e1b4a10811fedecca4645ecc; implementation PR #63 is Draft pending final exact-head CI and merge.
- Requirements: FR-005 (STDP foundation); NFR-001 deterministic state transitions; NFR-002 numerical validity; NFR-003 bounded work/state; NFR-006 observability.
- Dependencies: M03 graph/synapse/event scheduler ACCEPTED; M05 aggregate persistence/snapshot/recovery/migration Gate ACCEPTED.
- Planning branch: plan/M06-001-stdp-trace-engine.
- Unique checkpoint: workstreams/M06-001.md.
- Normative milestone: 19_MILESTONE_EXECUTION_SPEC.md §M06.
- Current graph contract: src/domain/graph.rs and src/graph/sparse.rs; M03 allows non-negative weight magnitude with independent polarity and positive integer delay steps.

## 1. Problem

M03 provides fixed-topology directed synapses, generation-safe IDs and deterministic delayed spike events. M05 provides accepted durable snapshots/recovery and migration foundations. Neither currently adjusts synapse weights from pre/post spike timing. M06 must add learning rules without changing graph topology or conflating synaptic weight magnitude with polarity.

This first M06 task isolates a deterministic pair-based STDP trace engine. Hebbian association, activity homeostasis, rule composition and durable learning-event audit remain separate M06 tasks.

M03 scheduler order is frozen for the design: while graph.current_step() is t, the host schedules every neuron spike for t using schedule_spike (which captures the current signed synaptic current), then calls STDP process_step for the complete spike set at t, then drains t+1. Weight changes therefore affect future schedule_spike calls only; already queued events retain their captured signed current.

## 2. M06 decomposition

- M06-001: deterministic pair-based STDP trace engine, bounded weight update, enable/disable semantics, per-synapse trace snapshot DTO and exact reference vectors.
- M06-002: independent Hebbian association rule and its own reference/control vectors.
- M06-003: activity homeostasis/rate control, deterministic rule-composition order, bounded learning event log and integration/ablation experiments.

M06-001 must not implement M06-002 or M06-003 implicitly.

## 3. Objective and scope

Implement a deterministic, fixed-topology, pair-based STDP primitive that:
- consumes a complete, unique set of neuron spike IDs for one strictly increasing simulation step;
- maintains independent pre- and post-traces per live synapse;
- decays traces analytically using frozen time constants;
- applies potentiation/depression from prior-step traces only;
- clamps non-negative synapse weight magnitude to configured bounds;
- preserves synapse identity, endpoints, polarity and delay;
- applies a complete step transactionally (no partial graph update or partial trace commit);
- produces a deterministic per-step report;
- can snapshot/restore its internal trace state with strict validation.

Allowed implementation paths after Planning Gate acceptance:
- src/plasticity/mod.rs and src/plasticity/stdp.rs;
- src/lib.rs and relevant module exports;
- src/domain/graph.rs and src/graph/sparse.rs only for a typed, atomic batch weight-update operation needed by the STDP transaction;
- tests/stdp.rs;
- benches/stdp_baseline.rs;
- Cargo.toml only for registering the dedicated benchmark; no new dependency without ADR and Gate review;
- .github/workflows/rust-ci.yml to run the benchmark on Ubuntu 24.04 and Windows 2025;
- this task's ADR, vectors, benchmark, verification, Gate, catalog, matrix, ledger and checkpoint documents.

Explicitly excluded:
- adding/removing/restructuring synapses or neurons;
- changing polarity or delay as a result of learning;
- Hebbian learning, homeostasis, eligibility/reward learning or rule composition;
- runtime module activation/hot-swap;
- changes to M05 snapshot wire bytes or M05 golden fingerprints;
- claims that weight adaptation alone proves semantic learning.

## 4. Accepted and frozen STDP semantics

The implementation uses discrete simulation steps (SimStep), not wall-clock timestamps. process_step requires step == graph.current_step() and strictly advances the engine's last processed step; the host calls it after all schedule_spike calls for that step and before drain_due(step+1).

For each synapse, maintain:
- pre_trace and post_trace (finite, non-negative f64);
- last_trace_step;
- stable SynapseId identity.

For current step t, with prior trace step t0:
- pre_trace_before = pre_trace × exp(-(t - t0) / tau_pre_steps)
- post_trace_before = post_trace × exp(-(t - t0) / tau_post_steps)

For a presynaptic spike at t:
- depression contribution = -a_minus_na × post_trace_before.

For a postsynaptic spike at t:
- potentiation contribution = +a_plus_na × pre_trace_before.

All contributions for the complete step are calculated from the decayed traces before any current-step trace increments. After calculating the step's weight delta:
- pre_trace_after = pre_trace_before + 1 if the source neuron spiked, otherwise pre_trace_before;
- post_trace_after = post_trace_before + 1 if the target neuron spiked, otherwise post_trace_before.

Consequences:
- pre-before-post produces positive potentiation;
- post-before-pre produces negative depression;
- a same-step pre/post pair contributes zero for that pair (zero-lag convention is neutral), while earlier traces may still contribute to the same step's total delta;
- multiple synapses are processed in stable SynapseId order;
- each neuron may appear at most once in one step's spike set, consistent with the M03 one-spike-per-neuron-per-step contract.

Weight rule:
- new_weight_na = clamp(old_weight_na + total_delta_na, w_min_na, w_max_na);
- a touched synapse's existing weight must already be inside configured bounds; otherwise reject the whole step before mutation.
- bounds are finite, w_min_na >= 0 and w_max_na >= w_min_na;
- a_plus_na and a_minus_na are finite and non-negative;
- tau_pre_steps and tau_post_steps are finite and strictly positive;
- weight magnitude changes only; polarity and delay are preserved for excitatory and inhibitory synapses alike.

Enable/disable semantics:
- disabling plasticity clears all accumulated traces and produces no weight updates;
- while disabled, steps may advance but no traces are accumulated;
- re-enabling starts with empty traces, preventing latent pre-disable spikes from producing post-enable updates.

Transaction contract:
- compute all trace and weight changes in temporary state;
- validate all target SynapseIds and all new weights before mutating the graph;
- apply the batch atomically and increment graph mutation revision once only if one or more weights actually change;
- commit the new trace state only after the graph batch succeeds;
- on any error, both graph weights and STDP trace state remain unchanged.

Trace snapshot DTO contract:
- expose a versioned, deterministic StdpEngineSnapshot DTO containing config identity, enabled state, traces_initialized state, last processed step and sorted per-synapse trace entries;
- strict restore validates every referenced SynapseId against the target graph and rejects duplicate, stale, missing/extra, non-finite or negative trace state; after the first processed step there is exactly one entry per live synapse;
- schema-v2 uses traces_initialized to distinguish an initialized empty graph from a disabled/re-enabled engine that has not yet processed an enabled step; this DTO is a module-state payload candidate, and M06-001 does not alter M05 SnapshotCodec bytes or claim durable host integration.

These semantics were frozen by accepted ADR-021, STDP-001..022 vectors and M06-001 Planning Gate; implementation and tests are required to preserve them.

## 5. Required test vectors

- STDP-001 config validation and finite parameter boundaries.
- STDP-002 causal pre-before-post potentiation.
- STDP-003 anti-causal post-before-pre depression.
- STDP-004 same-step zero-lag pair neutrality.
- STDP-005 analytic pre-trace decay at multiple time deltas.
- STDP-006 analytic post-trace decay at multiple time deltas.
- STDP-007 all contributions in a step use pre-increment traces.
- STDP-008 multiple synapses and deterministic SynapseId ordering.
- STDP-009 weight lower/upper clamp and exact boundary behavior.
- STDP-010 NaN/Infinity/negative values rejected without state mutation.
- STDP-011 synapse polarity and delay preserved.
- STDP-012 topology and generation-safe IDs unchanged.
- STDP-013 duplicate neuron spikes in one step rejected.
- STDP-014 repeated or out-of-order step rejected.
- STDP-015 disabled mode clears traces and cannot create latent learning.
- STDP-016 failed batch update preserves graph and engine state.
- STDP-017 deterministic replay over fixed spike sequences.
- STDP-018 snapshot/restore continuation equivalence.
- STDP-019 stale/deleted synapse trace entries fail closed or are explicitly pruned under the frozen policy.
- STDP-020 empty spike set and no-eligible-synapse behavior.
- STDP-021 simulation-step overflow and extreme time-delta handling.
- STDP-022 fixed-topology invariant under long-running updates.

## 6. Benchmark proposal

Dedicated benchmark: benches/stdp_baseline.rs.
- deterministic synthetic graph sizes: 1,000 / 10,000 / 100,000 synapses;
- event density: 1% / 10% / 50% of graph neurons per step;
- fixed seed and exact input/topology hashes;
- 5 warm-up iterations and 100 measured iterations per case;
- p50/p95 latency and throughput, CPU/RAM/OS/Rust toolchain;
- verify topology hash and IDs unchanged, weights remain bounded, trace state finite, and report deterministic;
- informational only; no unsupported absolute latency SLA.

## 7. Acceptance criteria

- Every STDP-001..022 vector has an explicit executable test mapping.
- Analytic trace and weight reference values are independently recomputed and frozen before implementation.
- Same-step, repeated-step, out-of-order and duplicate spike semantics are unambiguous.
- Graph batch updates and trace-state commit are all-or-nothing.
- All synapse identity, endpoints, polarity, delay and topology remain unchanged.
- Snapshot/restore continuation is byte/deterministically equivalent for the STDP DTO.
- Dedicated benchmark passes on Ubuntu 24.04 and Windows 2025 and records exact fixture hashes and environment metadata.
- Existing M03 graph/scheduler and M05 snapshot golden tests remain unchanged.
- Read-only Implementation Verifier PASS and Implementation Gate ACCEPTED before merge.

## 8. Gate and sequencing policy

- No source implementation before M06-001 Planning Gate ACCEPTED and the planning PR is merged.
- Planning PR remains Draft until exact-head Documentation CI passes and the Planning Gate is recorded.
- Implementation PR remains Draft until exact-head Rust/Documentation CI, benchmark, Implementation Verifier and Implementation Gate pass.
- Do not merge without exact-head checks and post-merge Rust/Docs/Backup verification.
- M06-001 acceptance covers only the STDP foundation; M06 overall remains IN_PROGRESS until M06-002 and M06-003 are accepted.

## 9. Planning evidence

- ADR-021: docs/decisions/ADR-021-stdp-trace-semantics.md (ACCEPTED).
- Reference vectors: docs/benchmarks/M06-001-stdp-trace-vectors.md STDP-001..022 (FROZEN; all 22 mapped to tests/stdp.rs).
- Benchmark specification: docs/benchmarks/M06-001-stdp-trace-benchmark.md v0.1.0 (FROZEN; benches/stdp_baseline.rs registered in CI).
- Planning Verifier: docs/gates/M06-001_PLANNING_VERIFIER_REVIEW_2026-12-23.md — PASS WITH EXECUTION-INDEPENDENCE LIMITATION.
- Implementation Verifier: docs/gates/M06-001_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-23.md — PASS WITH DISCLOSED SAME-MODEL LIMITATION.
- Implementation Gate: docs/gates/M06-001_IMPLEMENTATION_GATE_REVIEW_2026-12-23.md — ACCEPTED; PR #63 remains Draft until final exact-head Rust/Docs CI.
- Planning Gate record: docs/gates/M06-001_PLANNING_GATE_REVIEW_2026-12-23.md — ACCEPTED.
- Planning Gate ACCEPTED; planning PR #62 merged as 104500b2188c30b5e1b4a10811fedecca4645ecc.
- Implementation Gate ACCEPTED on reviewed code head 65aee78c4b0dfe0afb271be79abea0de9481c243; Rust CI #51159590480 and Docs CI #51159590356 PASS; final Gate/checkpoint exact-head CI remains required before PR #63 merge.
