> **Superseded for current status by** [Second Planning Verifier Review — 2026-12-25](M07-001_SECOND_PLANNING_VERIFIER_REVIEW_2026-12-25.md), which adds PV-16..PV-24. This original report remains the historical first-pass record of PV-01..PV-15.

# M07-001 Planning Verifier Review — 2026-12-24

- Task: M07-001 — Structural Plasticity Planning.
- Review mode: read-only source/contract review by the same model/runtime; no independent second-agent execution environment was available. This is explicitly not represented as independent verification.
- Reviewed branch: `plan/M07-structural-plasticity-v2`, PR #73 (DRAFT).
- Reviewed source/contract areas: M07 in `19_MILESTONE_EXECUTION_SPEC.md`; FR-006 / FTS-003 / NFRs in `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`; ADR-015/017/019/023; `src/graph/sparse.rs`, `src/graph/ids.rs`, `src/graph/snapshot.rs`, `src/plasticity/stdp.rs`, `src/plasticity/coordinator.rs`, `src/persistence/snapshot.rs`; M07 Task Brief, ADR-024, proposal, vectors, benchmark and planning audit.
- Verdict: **BLOCKED / NOT READY FOR PLANNING GATE**. ADR-024 §17 now contains a comprehensive recommended resolution set, and SP-001..SP-100 now has provisional fixture constants and expected outcomes. These proposals materially close the ambiguity but are still NOT FROZEN; exact API/config contracts, boundary-vector confirmation, SnapshotLimits and final traceability must pass before the Planning Gate.

## 1. Confirmed upstream facts

1. M03 is a directed sparse graph with generation-safe NeuronId/SynapseId, unique ordered pairs, deterministic adjacency/event ordering, self-edge support and cancellation of pending deliveries when a synapse is removed.
2. `SlotAllocator` increments generation on release and retires a slot at `u32::MAX`; allocator state is part of the graph snapshot.
3. `SparseGraph::add_synapse` and `remove_synapse` are immediate single-edge operations. There is no public atomic mixed structural batch. Each individual removal advances graph mutation revision.
4. `remove_synapse_inner` traverses the entire pending-event queue and sorts cancellation records for each removed edge. Repeating it for a large pruning batch can approach O(R × P), where R is removed edges and P is pending events.
5. Graph continuation leases are counted within the crate; snapshot capture is rejected while a continuation is outstanding. Mutation revision is used to invalidate stale continuations.
6. M06 STDP state is a `BTreeMap<SynapseId, TraceState>`. With STDP enabled, the next step rejects a trace whose synapse is no longer live with `StdpError::StaleTrace`. Initialized STDP snapshot restore requires the trace-ID set to equal the live synapse-ID set. New edges receive a zero-initialized trace on the next processing step when STDP is uninitialized. If STDP is already enabled and initialized, an edge added before the next STDP call is absent from the trace map until that call; a snapshot in this interval fails restore because the initialized trace-ID set must equal the live synapse-ID set. Disabled STDP clears traces when processed.
7. M06 historical learning-event records describe prior weight changes and may refer to a synapse that is later removed; they are not a live topology index.
8. SnapshotCodec current schema is v3 after M06. SnapshotLimits currently bound payload, neurons, synapses, pending events and LIF models; M07 candidate/evidence and structural-audit arrays need explicit preflight ceilings if persisted.
9. SparseGraph has no native region metadata. M07 roadmap requires neuron and synapse budgets at per-neuron, per-region and global levels.
10. M11 predictive/reward feedback is not yet implemented; M06 STDP traces are private implementation state, not a public evidence feed.

## 2. Blocking findings

### PV-01 — M06 STDP trace reconciliation

The Proposed ADR now records the stale-trace failure and restore equality constraint. Planning must still freeze the exact topology-reconciliation contract, including staged coordinator state, pruning cleanup, new-edge zero initialization, disabled/re-enabled behavior, generation reuse and snapshot/restore. A solution that only relies on generation-safe IDs is insufficient.

### PV-02 — Batch pending-event cancellation complexity

A batch that calls the current single-edge removal method repeatedly can rescan the full pending queue for every removed edge. Planning must require one pass over the queue for the complete removed-ID set, stable cancellation ordering, preservation of unrelated events and bounded cancellation-report memory. Mutation revision must advance once per successful batch and not on rejection.

### PV-03 — Complete budget model and region mapping

The roadmap requires neuron and synapse budgets, not synapse-only budgets. The updated proposal adds fixed-population global/per-region neuron ceilings, per-neuron in/out degree caps, global synapse capacity and regional synapse quotas. ADR-024 §17 proposes counting an edge once in each distinct endpoint region (same-region once), while the global count increments once; SP-019..026 must confirm this and region-remap behavior. The mapping must be complete, unique, live, bound to graph identity and validated after restore.

### PV-04 — Graph-instance identity

Generation-safe slot/generation pairs do not identify a graph instance. M07 candidate, evidence and region-map state must bind to a graph identity token, reject coincident IDs from another graph and rebind only after validated restore against the restored graph.

### PV-05 — Evidence producer availability and false-connection controls

The typed evidence DTO is a reasonable modular boundary, but exact accepted evidence kinds, provenance trust, independent-episode deduplication, contradiction handling, decay/window, fixed-point score and threshold remain unresolved. M11 prediction/reward feedback is not available yet. Planning must identify the first implementable evidence producer and prove that high co-occurrence without predictive value does not cause unbounded false connections.

### PV-06 — Self-loop and cycle policy

M03 currently permits self-loops and directed cycles. M07 must freeze explicit defaults and optional rejection behavior. Any cycle search needs deterministic traversal, a hard work budget and stress coverage; otherwise a cycle restriction can undermine sparse bounded work.

### PV-07 — Pruning and anti-oscillation policy

The multi-signal retention direction is appropriate, but score formula, evidence sources, minimum age, grace period, hysteresis, protected-edge semantics, rare-use retention and deterministic tie-break remain open.

### PV-08 — Atomic structural batch and failure semantics

The staged allocator plus compact mutation delta is plausible, but the plan must define command normalization, projected-topology validation, allocation reservation, conflicting remove/add behavior, pending-event cancellation, all recoverable failure points and exactly-once revision change. It must distinguish recoverable validation/capacity failures from process-level allocation failure and avoid cloning the full graph.

### PV-09 — SnapshotCodec v4 and resource preflight

Candidate windows, region policy/version, pruning evidence, structural audit and any deterministic seed/state need a complete persistence inventory. The v3→v4 migration, optional empty state behavior, v1 historical bytes, every new array's pre-allocation limits, SnapshotStore recovery and replay equivalence remain to be frozen.

### PV-10 — Audit semantics and counters

The roadmap requires separate growth, potentiation, depression and pruning counts with reason codes. M06 already owns weight-change events. M07 must define aggregate report attribution without duplicating M06 event records; its own bounded log should represent structural decisions/actions only. Sequence/drop overflow and snapshot semantics remain open.

### PV-11 — Stress and measurement definitions

The roadmap requires at least 100,000 structural updates, 20 deterministic replays and false-connection reporting. ADR-024 §17 and the benchmark spec now define at least 100,000 successful committed topology operations, with candidate decisions reported separately; the canonical 50,000-growth/50,000-prune fixture and 20 replays still require frozen exact setup and hash fields. Planning must prove the stronger gate is feasible under hard budgets, define repeated bounded grow/prune cycles, label negative controls, define FDP/FPR denominators, and freeze canonical topology/audit hashes and memory limits. Timing remains informational unless target hardware is declared.

### PV-12 — Snapshot immediately after growth

When STDP is enabled and initialized, lazy zero-trace creation on the next step is too late for snapshots captured immediately after a structural batch. M07 must stage a zero-valued trace for every new SynapseId at commit time, using the current last_processed_step, or explicitly forbid snapshots until the next STDP call. The former preserves snapshot availability and should be the preferred design. Disabled/uninitialized STDP semantics must remain unchanged.

### PV-13 — NFR-007 trace completeness mapping

The M07 planning documents did not explicitly include NFR-007 in the governing requirements list even though structural audit is central to the milestone. The design must map trace completeness to concrete fields and tests: policy version, evidence provider/source/episode provenance, graph mutation revision, monotonic event sequence, step, affected IDs, reason codes and pending-event cancellation counts. Bounded export and deterministic replay must be verified.

### PV-14 — Sparse candidate generation

M07 must not enumerate every neuron pair or allocate a dense candidate matrix. Candidate providers submit only observed/proposed directed pairs; processing work must be bounded by submitted evidence, configured candidate/evidence capacities and optional cycle-visit budget. Add a large fixed-population sparse-input vector and instrument candidate visits to demonstrate no O(V²) pair enumeration.

### PV-15 — Initial synapse weight and delay bounds

The proposed SynapseProposal uses the existing graph/M06 f32 weight representation and positive delay, constrained by explicit finite nonnegative WeightBounds and max_delay_steps. When M06 is active, bounds match the selected M06 interval by f32 bit pattern (Combined uses [0,w_max]); otherwise the M07 bounds govern. Add inclusive-boundary and mismatch vectors before freezing the API.

## 3. Required corrections before Planning Gate

- [ ] Freeze a complete evidence DTO/provenance/dedup/decay/threshold contract and first available producer.
- [ ] Freeze region-map completeness, graph identity, region reassignment and cross-region quota semantics.
- [ ] Freeze global/per-region neuron ceilings and global/per-region/per-neuron synapse/degree budgets.
- [ ] Freeze self-loop/cycle policy and bounded cycle-detection work.
- [ ] Freeze pruning score, grace/hysteresis/protection and rare-use behavior.
- [ ] Freeze atomic batch algorithm, pending-event one-pass cancellation, allocator staging, mutation revision and failure semantics.
- [ ] Freeze M06 trace reconciliation and coordinator/snapshot behavior.
- [ ] Freeze structural audit/counter ownership and overflow semantics.
- [ ] Validate the proposed SnapshotCodec v4 payload inventory, v3→v4 migration and all proposed preflight ceilings against exact boundary vectors and SnapshotStore recovery.
- [ ] Freeze SP-001..SP-100 exact names/values/fixtures and map every FR-006/FTS-003 acceptance clause.
- [ ] Freeze the 100k-update and 20-replay protocols with deterministic hashes and false-connection thresholds.
- [ ] Prove sparse candidate processing never enumerates all neuron pairs or allocates a dense matrix; instrument candidate visits under a large fixed population.
- [ ] Re-run the read-only verifier after corrections; disclose same-model/no-second-agent limitation.
- [ ] Exact-head Documentation CI and Rust CI pass on Ubuntu and Windows before Planning Gate acceptance.

## 4. Authorization boundary

This review does not accept ADR-024, freeze the SP inventory or authorize production implementation. PR #73 must remain Draft until all blocking findings are resolved or explicitly deferred with traceability, the Planning Verifier passes, the Planning Gate is accepted and exact-head CI is green. No `src/**`, `tests/**`, Cargo or runtime behavior changes are authorized by this review.
