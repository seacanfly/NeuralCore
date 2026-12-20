# ADR-016: Sparse activation frontier, deterministic scoring and competition

- Status: Accepted for M04-001 planning
- Date: 2026-12-20
- Decision owner: AI Technical Lead
- Related milestone / tasks: M04 / V0.4, M04-001; depends on accepted M03-001

## Context

M03 supplies generation-safe graph identities, directed sparse adjacency and a deterministic delayed event queue. M04 must add selective activation without scanning all neurons, while keeping activation policy and input gating replaceable and making every decision auditable.

## Decision drivers

- Work must scale with the reachable active subgraph, not total graph size.
- Reuse M03 event IDs, delay semantics and event ordering; do not introduce a second synaptic event scheduler.
- Make inhibition, Top-K and budgets deterministic and testable.
- Preserve graph/model separation; activation does not own or step concrete neuron models.
- Keep episode-local state ephemeral so M05 can checkpoint only at quiescent boundaries.

## Decision

1. Implement a stateless-per-episode `ActivationEngine` over `&mut SparseGraph`. It may query only outgoing synapses for accepted active-frontier neurons and consume M03 due-event records; no all-neuron iterator or full-graph scan is permitted. Reject duplicate seed IDs and validate all inputs/configuration before the first graph mutation.
2. Use a local active frontier and a visited set. Each neuron activates at most once per episode. Seeds have depth 0; a target's depth is the minimum source depth plus one among the events that reach it in the same due step.
3. Aggregate target score by left-to-right f64 summation of `signed_current_na` in M03 delivery order. A non-finite or non-positive score is inhibited. Inhibitory currents therefore reduce the candidate score.
4. The primary activation path is the lexicographically smallest `(depth, source_id, synapse_id, event_id)`; all triggering event IDs are retained in M03 order for traceability.
5. Introduce `RegionId` and an external region assignment map. Missing assignments resolve to `RegionId::DEFAULT`; the engine only looks up regions for seeds/candidates it actually touches.
6. Introduce replaceable `ActivationPolicy` and `InputGate` contracts. Policy output must be a unique subset of the input candidates. Built-in policies are:
   - `TopKPerRegionPolicy`: descending score, ascending `NeuronId` tie-break, subject to K and engine budgets.
   - `ThresholdInhibitionPolicy`: admit only scores strictly greater than a finite non-negative threshold.
   - `AllowAllGate`: deterministic default gate; custom gates may reject with an explicit reason code.
7. Freeze budgets: maximum propagation depth, events processed per step, total activations, activations per region and step advances per run/resume call. Due events beyond the per-step budget are explicitly truncated after the M03 drain and are not re-enqueued. If the per-call step budget ends while events remain, return an explicit `ActivationContinuation` containing visited/depth/region state, trace and counters; the caller can resume with the same graph, region map, policy, gate and episode budgets; only the per-call step-advance allowance may be increased. No external graph mutation is allowed between suspension and resume.
8. The engine schedules accepted neurons through M03 `schedule_spike` in ascending `NeuronId` order and advances only through sequential M03 `drain_due` calls. Episode precondition: graph pending-event count is zero and no seed has already emitted at the current graph step.
9. Trace every seed/candidate decision, including trigger event IDs, source/synapse/target, depth, score, primary path, activation/inhibition/gate/budget/depth reason. Counters include visited active nodes, processed edges/events, activated, inhibited, gate rejected, budget truncated, maximum frontier and `full_graph_scan_count` (always zero by interface).
10. M04 activation state is episode-local and resumable in memory through `ActivationContinuation`; the continuation is bound to its original graph instance. Input/configuration failures are rejected before mutation; runtime failures use sequential partial-progress semantics, with the failing M03 operation transactional and later operations skipped. M05 v1.0 snapshots are supported only after an activation episode completes; M05 does not serialize a live continuation/frontier.

## Consequences

### Positive
- Sparse processing is enforced by the API shape and measurable node/edge visit counters.
- Policy and gate implementations can be replaced without changing graph storage.
- Event delay and ordering remain owned by M03.

### Negative / trade-offs
- One neuron cannot reactivate within the same episode; recurrent settling and temporal reactivation are deferred.
- A per-step event budget truncates the tail of the already-drained ordered event list; this is explicit and traceable.
- Activation scores are a bounded baseline signal, not semantic truth or a general intelligence algorithm.

### Risks and mitigations
- Score overflow: non-finite aggregate scores are inhibited and traced; they never enter active state.
- Budget bias: due-event ordering is frozen by M03 and truncation is recorded; benchmark reports recall and false activation alongside sparsity.
- Missing region assignment: use an explicit default region, never infer region from neuron ID.

## Evidence

- M04 task brief: `tasks/M04-001-sparse-activation.md`
- M04 reference vectors: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0
- M03 event semantics: ADR-015 and M03 reference vectors v1.0.0

## Revisit conditions

Revisit only if frozen tests show that one-activation-per-episode, left-to-right score aggregation or event-budget truncation prevents the required Recall@K / False Activation Rate behavior. Any change requires a versioned proposal and new reference vectors before implementation.


## Implementation clarification — continuation integrity (CP-M04-001-002)

The accepted rule in Decision 7 that forbids external graph or region-map mutation between suspension and resume is enforced as follows:

- `SparseGraph` maintains an internal O(1) mutation revision. Successful graph topology, synapse-parameter, spike-scheduling and step-drain mutations advance it; failed operations do not.
- `ActivationContinuation` captures the expected graph revision after every engine-owned graph mutation. Resume rejects if the same graph instance has since changed.
- Region assignments use the immutable, cloneable `RegionAssignments` handle backed by `Arc<BTreeMap<NeuronId, RegionId>>`. The continuation retains the same shared allocation; resume requires pointer identity. Safe Rust cannot mutate the shared map in place, and constructing a changed map produces a different handle that cannot resume the old episode.
- This enforces the no-change contract in O(1) without scanning or cloning the full map. It does not change activation scoring, candidate selection, event ordering, budgets, trace results or persistence scope.
- Graph mutation enforcement: `docs/changes/CP-M04-001-002-continuation-integrity.md`; immutable region-map enforcement: `docs/changes/CP-M04-001-003-immutable-region-assignments.md`.
