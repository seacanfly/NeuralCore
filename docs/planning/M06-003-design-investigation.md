# M06-003 Design Investigation — Homeostasis, Composition and Bounded Audit

Status: PLANNING ONLY. No formula, API, benchmark value or acceptance threshold in this note is frozen.

## 1. Roadmap requirement

M06-003 must add activity homeostasis/rate control, keep STDP and Hebbian as separately identifiable rules, make composition order explicit and reproducible, provide a bounded learning-event log with before/after weight, rule, reason and time, and provide STDP-only, Hebbian-only, homeostasis-only and combined ablations.

## 2. Verified current foundation

- M06-001 STDP and M06-002 Hebbian are independently implemented and merged.
- Both rules operate on the fixed-topology SparseGraph and use atomic per-rule weight updates.
- Hebbian traverses incoming excitatory edges of active targets and stores no per-synapse trace.
- STDP maintains pre/post trace state and exposes its own snapshot/restore contract.
- The graph API exposes generation-safe neuron/synapse IDs, incoming-synapse traversal and atomic weight batches.
- `SparseGraph` exposes `current_step`, `query_neuron`, `incoming_synapses`, `outgoing_synapses` and `stats`, but no canonical `neuron_ids()` enumeration. A homeostasis population must therefore be caller-supplied and immutable, or a narrowly scoped enumeration API must be justified.
- M05 `SnapshotCodec` currently uses schema v2 and persists the graph snapshot plus LIF model state. It does not embed STDP or Hebbian engine state. `StdpEngineSnapshot` is a separate public DTO/API; `HebbianEngine` has no snapshot API because it stores only config, enabled state, graph-instance binding and last processed step.
- No generic PlasticityCoordinator or LearningEventLog exists.
- The M06-002 benchmark provides deterministic activity-generation patterns that may be reused as an input source, but M06-003 needs its own frozen benchmark specification.

## 3. Candidate homeostasis approaches

### A. Multiplicative synaptic scaling (candidate)

Measure each member neuron's recent firing rate and scale its incoming excitatory weights by a bounded multiplicative factor. This reuses the existing atomic weight batch and preserves topology. It directly affects synaptic strengths and composes naturally after STDP/Hebbian. Risks: it may not correct activity for neurons with no incoming excitatory synapses; window length/gain can cause oscillation.

### B. Intrinsic excitability adaptation (candidate)

Adapt an LIF threshold or bias current based on recent firing rate. This targets the neuron's own activity without changing incoming synapses, but requires a new mutable neuron-parameter contract, snapshot semantics and careful interaction with LIF stepping.

Decision required: choose A or B, or justify a third method with analytic controls. Do not implement both in M06-003.

## 4. Candidate composition order

Proposed order: STDP → Hebbian → Homeostasis. Homeostasis applies after the STDP and Hebbian updates for the current step, only when the configured activity window closes. This creates a deterministic, auditable sequence when several rules touch the same synapse. The Planning Gate must decide whether the whole chain is atomic or whether each rule commits atomically in order with explicit partial-commit error reporting.

## 5. Candidate bounded event log

A typed event should minimally include monotonic sequence, SimStep, SynapseId, rule, reason, weight_before and weight_after. A fixed-capacity ring buffer is the simplest bounded design; when full it evicts the oldest record and increments a dropped-event counter. Sequence overflow behavior and whether log state is persisted/snapshotted remain open decisions.

## 6. Recovery and M05 compatibility

Homeostasis needs activity-window counters to resume deterministically mid-window. The log needs retained records, next sequence and dropped count to resume audit continuity. M06-003 has now inspected the M05 GraphSnapshot/SnapshotCodec and STDP snapshot contracts. The graph snapshot codec is currently schema v2 and does not include plasticity state; STDP state is a separate schema-v2 DTO and Hebbian engine state is not snapshotted. A separate sidecar would not be atomically committed by the existing two-slot SnapshotStore. Options: (A) add a companion coordinator snapshot that callers must commit atomically with the graph snapshot (requires a new atomic bundle contract), or (B) extend SnapshotCodec to schema v3 with an optional plasticity section and v2→v3 migration fixtures. The Planning Gate must select one. No M05 wire bytes may change without an explicit ADR and migration fixtures.

## 7. Planning Gate questions

1. Homeostasis signal: firing rate per fixed window or EMA?
2. Control target and formula: exact analytic values, gain, scale bounds and weight clamps?
3. Population: caller-supplied immutable NeuronId set or graph enumeration API?
4. Order: STDP → Hebbian → Homeostasis or another order, with same-step semantics?
5. Failure semantics: whole-composition atomicity or ordered per-rule atomic commits with explicit partial results?
6. Event log: capacity, eviction, sequence, dropped count, reasons, snapshot and restore?
7. Persistence: companion state DTO or M05 bundle migration?
8. Ablation API and test controls?
9. Nine or more deterministic benchmark fixtures, including sparse/dense activity and overlapping rule updates?

## 8. Design recommendation and immediate next action

The evidence favors multiplicative synaptic scaling over intrinsic adaptation for M06-003: SparseGraph owns synapses but not neuron models, LifNeuron parameters are immutable through the public API, and no graph/model registry exists. Use an explicit immutable population. The preferred cross-rule design is a pure proposal/commit pipeline with one final atomic graph batch; sequential calls to today's independent APIs can partially commit. For crash consistency, prefer an optional plasticity DTO inside SnapshotCodec schema v3 rather than a non-atomic sidecar.

ADR-023 records these as proposed decisions. HC-001..039 analytic/integration vectors and MB-001..009 deterministic workload specifications are drafted. They remain UNFROZEN until read-only Planning Verifier review. No production code changes until Planning Gate ACCEPTED.


## 9. 2026-12-24 verifier reconciliation

The detailed proposal now defines exact benchmark activity counts/step sequences and records the following required invariants: ten-call windows beginning at the first processed graph step; factor bounds containing 1; a common Combined interval of [0,w_max] because Hebbian has no positive lower bound; per-step population liveness validation; the zero-weight multiplicative-scaling limitation; v1/v2/v3 SnapshotCodec compatibility and migration; and streaming preflight for plasticity DTO arrays. HC inventory is HC-001..039 and MB inventory is MB-001..009. These remain proposed until exact-head CI, read-only verifier and Planning Gate are complete.
