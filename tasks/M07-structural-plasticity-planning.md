# M07-Planning — Structural Plasticity Design and Acceptance Planning

- Task ID: M07-Planning
- Owner: NeuralCore Owner (routine execution delegated to AI under GOV-AUTONOMY-001)
- Assigned AI/tool: AI Technical Lead / Researcher / Planner / Verifier / Gate Manager
- Created / Updated: 2026-12-24
- Milestone: M07 / V0.7 — Structural Plasticity
- Risk level: R2 (graph topology, generation-safe identity, pending-event cancellation, persistence compatibility and resource bounds)
- Status: PLANNING IN PROGRESS — no M07 production implementation is authorized.
- Baseline: live `main` observed at `5f44e1b68ef651188bcf3da5c49b98db6e22f622` before PR #74; re-fetch live main before creating the dedicated M07 planning branch.
- Current documentation handoff: PR #74, which reconciles M06-003 closeout and establishes this planning checkpoint.
- Unique durable workstream checkpoint: `workstreams/M07-Planning.md`.

## 1. Problem

M03 provides a deterministic sparse directed graph with generation-safe NeuronId/SynapseId allocation, unique ordered edges, graph mutation APIs, deterministic event delivery and cancellation when a synapse or neuron is removed. M06 adds fixed-topology STDP, Hebbian learning, homeostasis, transactional rule composition and a bounded learning-event log.

The accepted M06 scope deliberately does not create or delete synapses. FR-006 requires the network to form and prune connections automatically while preserving deterministic identity, duplicate-edge safety, resource budgets and sparse topology. No accepted structural-plasticity contract currently defines what evidence creates a candidate, when it becomes a live edge, when an existing edge is eligible for pruning, how growth and pruning interact with M06 state, or how topology changes remain bounded and recoverable.

## 2. Objective

Produce an implementation-ready, independently verifiable M07 design for structural plasticity. Planning must define the contracts, invariants, failure semantics, persistence impact, deterministic reference vectors, benchmark workloads, operation guide and acceptance gate before production code is started.

M07 is not allowed to weaken the M03 graph/ID/event contracts or silently change the frozen M06 STDP, Hebbian, homeostasis or composition semantics. Any required cross-milestone contract change must be explicit, versioned and justified.

## 3. Scope

### In scope for planning

- Evidence model and deterministic candidate generation for new directed synapses.
- Formation thresholds, candidate de-duplication, eligibility windows, delay/polarity/initial-weight policy and deterministic tie-breaking.
- Pruning eligibility, protection rules, grace periods, hysteresis and protection against repeated grow/prune oscillation.
- Global and per-neuron in-degree/out-degree limits, total synapse capacity, per-step operation budgets, candidate queue limits and overflow behavior.
- Atomicity and ordering of a structural update batch; deterministic interaction with M06 plasticity and the simulation step boundary.
- SynapseId generation/reuse/retirement, duplicate edge rejection, pending event cancellation and stale M06 trace/event references.
- SnapshotCodec/SnapshotStore compatibility, allocator snapshots and crash/restore behavior when topology changes.
- Audit records, counters, bounded queues and observable reasons for formation/rejection/pruning.
- Complexity and memory model, deterministic cross-platform fixtures and realistic stress benchmarks.
- API compatibility, migration strategy, feature flags/ablation and safe disable behavior.

### Explicitly out of scope during this task

- Any production source-code change or automatic topology mutation.
- Changes to neuron dynamics, STDP/Hebbian/homeostasis equations or M06 composition order without a separate accepted decision.
- Semantic interpretation of concepts, truth/causality claims or claims of biological equivalence.
- Distributed graph mutation, parallel nondeterministic candidate selection, GPU acceleration or unmeasured scale claims.
- Enabling M07 in production before its Planning Gate and subsequent Implementation Gate are accepted.

## 4. Baseline contracts and dependencies

- FR-006 in `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`: automatic synapse formation/pruning with budget, duplicate and ID safety.
- M03 graph contract: `docs/decisions/ADR-015-sparse-graph-and-event-semantics.md`.
- M03 graph implementation: `src/graph/sparse.rs`, `src/graph/ids.rs`, `src/graph/snapshot.rs`; public graph domain types in `src/domain/graph.rs`.
- M03 verification: `tasks/M03-001-sparse-graph-and-event-propagation.md`, `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md`.
- M05 snapshot codec/store and migration contracts must be inspected before choosing any topology/evidence persistence format.
- M06 accepted fixed-topology plasticity: `docs/decisions/ADR-023-activity-homeostasis-and-plasticity-composition.md` (confirm exact path from live tree before relying on it), `src/plasticity/**`, `tests/plasticity_coordinator.rs`, `tests/snapshot_plasticity.rs`.
- M06 implementation is COMPLETE / ACCEPTED / MERGED. Its known boundary is fixed topology; M07 owns structural growth/pruning.
- The graph's current public add/remove APIs already mutate topology; planning must decide whether M07 orchestrates these APIs transactionally or requires a new graph batch primitive. Do not assume that existing single-edge APIs provide all-or-nothing multi-edge batches.

## 5. Mandatory design investigations

1. **Evidence source:** determine whether formation/pruning evidence comes from spike co-activity, M06 learning reports, a dedicated bounded structural-evidence accumulator, or another explicit signal. Do not use the bounded M06 event log as authoritative evidence without proving that FIFO eviction/drop semantics cannot silently bias decisions.
2. **Candidate search:** define how potential source/target pairs are proposed without an unbounded dense (V^2) scan or hidden quadratic memory. Include self-edge policy and directed/reverse-edge semantics.
3. **Formation:** define eligibility, threshold/window, duplicate handling, initial weight/polarity/delay, deterministic ordering and behavior at all capacity limits.
4. **Pruning:** define minimum evidence/weight/activity, age/grace, protected edges, minimum connectivity policy if any, tie-breaking and how pruning avoids oscillation with growth.
5. **Scheduling:** decide the exact simulation boundary/order relative to spike delivery, M06 rule processing, weight commit and snapshot capture. Define whether a newly formed edge can participate in the same step or only a later step.
6. **Atomicity:** define whole-batch preflight, ID allocation, failure rollback, cancellation reporting and mutation revision semantics. A partially applied structural batch is not acceptable unless explicitly specified as resumable with durable progress.
7. **M06 coexistence:** inspect STDP trace maps and coordinator snapshots for removed/reused SynapseIds; specify deterministic cleanup or stale-state rejection. Decide what happens when topology changes between coordinator calls.
8. **Persistence:** decide which structural evidence/candidate state is durable, versioning and migration behavior; preserve historical M05/M06 golden bytes and schema compatibility unless a versioned migration is explicitly accepted.
9. **Resource governance:** define global/per-node edge caps, operation and candidate budgets, bounded queues, overflow/backpressure behavior and memory ceilings. Every budget must have deterministic semantics.
10. **Determinism:** define total ordering for candidate ranking, batch operations, ID allocation and pruning. If randomness is essential, require explicit persisted seed/state and prove replay equivalence; deterministic non-random selection is preferred.
11. **Auditability:** define typed formation/prune/reject events, bounded retention and monotonic counters without treating lossy audit logs as the source of truth.
12. **Performance:** derive expected complexity in terms of live edges (E), candidate count (C), active neurons (A) and operation budget (B); benchmark realistic sparse workloads and adversarial high-degree cases.

## 6. Planning deliverables

- One or more ADRs covering the accepted structural evidence, formation/pruning policy, transaction boundary and persistence contract.
- Frozen reference vectors with canonical IDs (provisional prefix `SP-`), expected topology/allocator/event state, failure rollback and restore behavior.
- Frozen benchmark specification with deterministic fixture generation, warm-up/measurement protocol, cross-platform digest families, counters, peak-memory/complexity observations and no unsupported universal timing SLA.
- Requirement-to-test traceability mapping for every FR-006 acceptance clause.
- Explicit API/data-format impact and M03/M05/M06 compatibility analysis.
- Self-contained M07 planning verification guide and a single M07 workstream checkpoint.
- Read-only Planning Verifier report and a separate Planning Gate review.
- Exact-head Documentation CI and Rust CI PASS on Ubuntu and Windows before Planning Gate acceptance; post-merge checks and backup verification after merge.

## 7. Planning acceptance criteria

The M07 Planning Gate cannot be ACCEPTED until all of the following are true:

- [ ] Evidence source and candidate-generation complexity are explicit and bounded.
- [ ] Formation and pruning rules, thresholds, hysteresis, grace/protection and deterministic tie-breaks are frozen.
- [ ] Global/per-neuron capacities, per-step budgets, candidate/event queue limits and every overflow/failure behavior are frozen.
- [ ] Structural batch atomicity, ID allocator behavior, duplicate safety and pending-event cancellation are specified.
- [ ] M06 trace/coordinator compatibility and topology-change boundary are tested by design.
- [ ] SnapshotCodec/SnapshotStore versioning, migration and crash/restore behavior are specified without accidental legacy format changes.
- [ ] Canonical SP reference vectors cover normal behavior, boundary values, duplicate/stale IDs, budget exhaustion, overflow, rollback, replay and restore.
- [ ] Benchmarks cover sparse scaling and adversarial graph shapes; metrics and complexity claims are evidence-based.
- [ ] Every FR-006 clause maps to a frozen vector/test and implementation verification guide.
- [ ] Verifier findings are resolved or explicitly accepted with limitations; no Critical/High issue remains.
- [ ] Exact-head Documentation CI and Rust CI pass on both supported platforms.
- [ ] Planning Gate review authorizes only the frozen M07 scope; it does not authorize unrelated changes.

## 8. Recovery and next safe action

- Re-fetch live `main`, PR #74 and its exact-head CI before any new branch or design commit.
- After PR #74 is merged, create a dedicated M07 planning branch from the new live `main`; keep all work on that branch and submit a documentation-only planning PR.
- Inspect the complete M03/M05/M06 source and accepted ADRs, including the actual STDP trace cleanup behavior and snapshot resource limits.
- Resolve design questions with small executable prototypes only if needed; prototypes must remain outside production paths and must not be represented as implementation.
- Do not create an M07 implementation branch or modify `src/**` until the M07 Planning Gate is ACCEPTED.
- Owner local clone/worktree state remains UNKNOWN; never infer it.
