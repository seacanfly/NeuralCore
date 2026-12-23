# ADR-023 — Activity Homeostasis, Rule Composition and Bounded Learning Events

- Status: PROPOSED — Planning Gate NOT ACCEPTED.
- Date: 2026-12-23.
- Milestone: M06 — Fixed-Topology Synaptic Plasticity.
- Task: M06-003.
- Supersedes: none.

## 1. Context

M06-001 supplies deterministic pair-based STDP. M06-002 supplies deterministic binary Oja-style Hebbian association. The remaining M06 requirement is a homeostatic activity controller, explicit rule composition, a bounded learning-event audit log and ablation modes. The existing graph supports atomic per-rule weight batches and incoming-synapse traversal. The graph API does not enumerate all neuron IDs. M05 SnapshotCodec is schema v2 and does not persist plasticity-engine state; STDP has a separate schema-v2 snapshot DTO, while Hebbian state is currently memoryless except for enabled/step/graph binding.

This ADR is a decision proposal only. It does not authorize production implementation.

## 2. Homeostasis options

### Option A — Multiplicative synaptic scaling (recommended for evaluation)

Measure each member neuron's activity rate over a deterministic window and scale its existing incoming excitatory weights by a bounded factor. This reuses the existing graph atomic-weight-update API and leaves LIF neuron parameters and topology untouched. It requires an explicit fixed population because SparseGraph has no canonical neuron enumeration. It cannot correct a neuron with no incoming excitatory synapses.

Candidate formula, not frozen:

[
r_i = rac{n_i}{W}, quad
f_i = operatorname{clamp}(1+eta_h(r^*-r_i), f_{min}, f_{max}), quad
w'_{ij}=operatorname{clamp}(f_iw_{ij},w_{min},w_{max})
]

Candidate values for analytic vectors: window W=10 steps, target rate r*=0.2 spikes/step, eta_h=0.5, factor bounds [0.5,1.5], weight bounds [0,2] nA. These values are provisional.

### Option B — Intrinsic excitability adaptation

Adjust an LIF threshold or bias parameter based on recent firing rate. This acts directly on the neuron's own activity, including neurons without incoming excitatory edges, but requires a new mutable neuron-parameter contract and explicit M05 snapshot changes. This option may be more semantically appropriate but has a wider compatibility surface.

### Decision required

Planning Verifier must compare A and B against determinism, fixed-topology constraints, snapshot recovery, testability and performance. Do not implement both in M06-003.

## 3. Rule composition order

Proposed order: **STDP → Hebbian → Homeostasis**. STDP and Hebbian process the current step's complete spike set; Homeostasis runs after them only when an activity window closes. When multiple rules update the same synapse, each change must be represented as a distinct ordered event with a chained before/after weight.

Open decision: whole-step composition transaction versus sequential per-rule atomic commits. A sequential model must return explicit partial-commit information and retain audit records for already committed rules; a whole-step transaction likely requires proposal/commit APIs to avoid cloning the entire graph. No silent partial commit is acceptable.

## 4. Bounded learning event log

Candidate record fields: monotonic sequence, SimStep, SynapseId, source/target NeuronId, rule, typed reason, weight_before_na and weight_after_na. Candidate policy: fixed-capacity ring buffer; when full, evict oldest record and increment dropped_event_count. Capacity, sequence-overflow behavior, ordering and persistence must be frozen in the reference vectors.

## 5. Recovery and M05 persistence options

- Option A: companion PlasticityCoordinatorSnapshot stored atomically alongside graph snapshot. The current SnapshotStore is two-slot and stores one SnapshotCodec payload; a separate sidecar file is not automatically crash-consistent.
- Option B: bump SnapshotCodec current schema from v2 to v3 and include an optional plasticity state section, with v2→v3 migration setting the section to absent/default. This requires migration fixtures and explicit M05 compatibility review.
- State to preserve includes homeostasis population/window counters/window start/last step, coordinator rule enablement and ordering, log capacity/records/next sequence/dropped count, and STDP traces. Hebbian has no per-synapse traces but its enabled/last-step state must be represented.
- Restore must bind to the restored graph and validate every referenced neuron/synapse ID and graph step.

## 6. Ablation modes

The required modes are STDP-only, Hebbian-only, Homeostasis-only and Combined. Disabled rules must not mutate graph weights, advance hidden state or append events. The combined mode uses the frozen order and same input stream.

## 7. Planning Gate requirements

Before implementation, freeze:
1. Homeostasis mechanism, rate definition, window/EMA semantics, formula, constants, clamps, target-rate meaning and population contract.
2. Rule order and same-step/window-boundary semantics.
3. Cross-rule transaction/failure semantics.
4. Event-log schema, capacity, eviction, sequence overflow and snapshot behavior.
5. M05 persistence option and migration fixtures (or explicit no-wire-change alternative).
6. HC reference vectors with exact values and tolerances.
7. Deterministic benchmark fixtures and ablation expected outputs.
8. Self-contained verification guide, read-only Planning Verifier and Planning Gate ACCEPTED.

Until then, this ADR remains PROPOSED and production code changes are prohibited.
