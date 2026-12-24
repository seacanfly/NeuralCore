# ADR-024 (Proposed) — Bounded Structural Plasticity and Transactional Graph Mutation

- Status: PROPOSED / NOT ACCEPTED
- Date: 2026-12-24
- Scope: M07 / M07-001 planning
- Requirements: FR-006, FTS-003, NFR-001/002/003/005/006/007/008
- Depends on: ADR-015, ADR-017, ADR-019, ADR-023

## Context

M03 provides a deterministic sparse directed graph with generation-safe IDs and immediate single-operation add/remove APIs. M05 provides versioned graph persistence and migration. M06 adds fixed-topology weight learning, homeostasis and a bounded weight-change event log. M07 must add evidence-based topology changes without weakening those contracts.

Current implementation facts that constrain this decision:
- SparseGraph has no native region/group metadata.
- add_synapse and remove_synapse mutate topology immediately; there is no atomic mixed structural batch.
- SlotAllocator is cloneable and retires generation-overflow slots.
- Removing an edge cancels pending events; scheduled events capture their emission-time payload.
- The graph tracks mutation revision and active activation-continuation leases.
- SnapshotCodec is v3 after M06.

## Proposed decisions (subject to planning review)

### 1. Evidence boundary

Use a typed, caller-submitted structural-evidence DTO at a deterministic batch boundary. Do not make SparseGraph infer candidate edges by scanning all neuron pairs, and do not couple graph storage to a particular neuron model, encoder or reward provider.

Each evidence record should identify the directed pair, simulation step, episode/provenance identity, evidence kind and validated bounded value. Evidence kinds should distinguish at least repeated temporal association, eligibility-derived evidence, predictive improvement and externally supplied task feedback. Positive and negative evidence must be representable.

A single co-activation record must never create a permanent edge. Qualification must require evidence from multiple distinct episodes and a frozen policy threshold. The negative-control fixture with high co-occurrence but no predictive value must bound false connections. The exact score, required corroboration and decay function remain open until reference-vector analysis.

### 2. Bounded candidate lifecycle

Maintain candidate accumulators in deterministic pair order with explicit maximum candidate count, expiry, cooldown and deterministic eviction/rejection rules. Candidate state must be included in snapshots if it can affect future decisions. Do not allow unbounded queues or hidden background mutation.

### 3. Explicit edge initialization

A qualified candidate must carry or resolve explicit polarity, finite non-negative initial weight and positive integer delay. The policy must not infer semantic truth or causal direction from correlation. Defaults, provenance and validation must be frozen in the planning vectors. M03 permits self-edges and cycles; the M07 policy must explicitly decide whether to preserve these by default and whether opt-in rejection policies are supported. Any cycle-rejection search must itself have a deterministic traversal and bounded work budget.

### 4. Budget ownership

Enforce:
- global live-neuron count ceiling (M07 does not create/delete neurons; the fixed participating population must remain within the configured ceiling);
- per-region neuron-count ceilings;
- per-neuron incoming and outgoing degree caps;
- global live-synapse count cap;
- per-region synapse quotas.

Because SparseGraph has no region field or public canonical neuron iterator, the proposed default is an immutable policy-owned NeuronId→RegionId mapping supplied at engine construction. Completeness can be validated without a dense graph scan by requiring unique live IDs, checking every ID with graph.query_neuron, and requiring mapping length to equal graph.stats().neuron_count. Revalidate count and liveness at each structural boundary; an external neuron add/remove invalidates the mapping until an explicit boundary-safe remap. Do not add graph-native region metadata unless the architecture review demonstrates it is a graph invariant. Neuron creation/deletion remains out of M07 unless a separate requirement decision authorizes it. Cross-region edge quota accounting (source region only vs both endpoint regions) remains an explicit open decision.

Budget checks apply to the complete projected topology after all planned removals and additions, not only to each operation in isolation.

### 5. Multi-signal pruning

Do not prune solely on one inactive interval. Consume typed retention evidence that separates activity/use, predictive utility or externally supplied value, and negative evidence. Require minimum edge age, a grace period across consecutive evaluation windows, hysteresis, and explicit protection support. Deterministic tie-breaks must be stable across platforms. The exact formula and default policy remain open pending labelled rare-use and distractor fixtures.

### 6. Atomic structural batch

Build a deterministic plan from a stable graph view. Preflight every endpoint, ordered-pair uniqueness, conflicting commands, degree/global/region budgets, ID allocation, pending-event consequences and policy limits before mutating the live graph.

Proposed implementation strategy:
1. Sort and normalize commands by stable entity/pair keys.
2. Clone only the synapse SlotAllocator and reserve/release IDs in the staged allocator.
3. Build a compact mutation delta; do not clone the full SparseGraph.
4. Validate the complete projected topology and all counters.
5. Commit removals, pending-event cancellations, additions, adjacency/index updates and staged allocator as one graph-level operation with no remaining recoverable validation errors. Collect the full removed-ID set and filter the pending-event queue once per batch (not once per removed edge), then sort cancellation reports once; preserve unrelated events. Advance graph mutation revision once per successful batch.
6. On any preflight error, topology, allocator, pending events, mutation revision and structural event log remain unchanged.

Reject conflicting remove-and-add of the same ordered pair in one batch unless a later reviewed vector explicitly defines replacement identity semantics.

### 7. Safe commit boundary

Permit structural commit only at a defined simulation-step boundary with zero outstanding activation-continuation leases. Otherwise return a typed retryable error without mutation. This is preferred over changing adjacency during active traversal or silently invalidating an in-flight continuation.

### 8. Pending-event compatibility

Preserve ADR-015 exactly:
- deleting a synapse cancels all pending events referencing it and reports deterministic cancellation records;
- unrelated pending events remain unchanged;
- already scheduled event payloads are immutable snapshots and are not rewritten by later edge changes.

### 9. Structural audit

Add a separate typed bounded structural event log; do not overload M06's weight-change log. Events and counters must distinguish growth, potentiation, depression, pruning, candidate rejection, expiry and budget denial with reason codes, step, pair/ID and before/after fields as applicable. Capacity, FIFO behavior, sequence overflow and snapshot semantics must be frozen.

### 10. Persistence

Assess SnapshotCodec v4 for structural engine configuration, candidate accumulators, retention state, bounded structural event log and policy version. Preserve historical v1 writer bytes and v1→v2→v3 migration behavior; add an explicit v3→v4 migration. Preflight every new variable-length array before typed allocation. Empty optional structural state should remain omittable if this can preserve old snapshots without ambiguity.

### 11. M06 state and graph-lifecycle reconciliation (mandatory before acceptance)

Read-only source inspection found a concrete compatibility constraint: `StdpEngine` stores traces in `BTreeMap<SynapseId, TraceState>`. During the next STDP step it enumerates live synapses and returns `StdpError::StaleTrace` if any stored trace references a removed synapse. New synapses receive a zero-initialized trace on their next step when the engine has not yet initialized traces. If STDP is enabled and already initialized, the structural commit must insert the new SynapseId's zero trace immediately, with last_trace_step equal to the coordinator's last processed step, so a snapshot taken before the next STDP step remains restorable. Therefore, removing an edge without reconciling M06 state makes the next STDP step fail; generation-safe ID reuse prevents aliasing but does not remove the stale trace.

The planning decision must define a topology-reconciliation operation that:
- removes traces for every pruned SynapseId before the next enabled M06 STDP step;
- preserves traces for unaffected IDs, removes pruned IDs, and immediately inserts zero-valued traces for new IDs whenever STDP is enabled and traces are initialized; the new trace uses the last processed step so snapshot restore is valid before the next STDP call;
- stages coordinator state so a rejected structural batch cannot partially change M06 state;
- keeps historical M06 learning-event records immutable even when their referenced synapse is later removed;
- validates snapshot/restore after topology changes and after slot reuse. When STDP is enabled and traces are initialized, restore requires the snapshot trace-ID set to equal the live synapse-ID set. When disabled, STDP clears traces on processing; the transition/re-enable boundary must be covered explicitly.

The graph currently exposes active continuation lease count only within the crate and rejects snapshot capture while any lease is active. A structural commit must use a documented step boundary and reject/retry while continuations remain outstanding; it must not mutate adjacency during traversal.

The graph has no public atomic mixed structural batch. `SlotAllocator` is cloneable, so a staged allocator is a plausible reservation mechanism, but the implementation must prove that all recoverable validation failures occur before the first live mutation and that commit applies one compact delta without cloning the full graph. A batch advances the graph mutation revision once.

### 12. Budget, topology-policy and audit completeness

The M07 execution specification explicitly requires neuron and synapse budgets at per-neuron, per-region and global levels. The proposed contract must not reduce this to synapse-only limits. Since M07 does not create neurons, define neuron ceilings as validated bounds over the fixed live population and region mapping, or submit a separately justified requirement-change proposal.

M03 allows self-loops and directed cycles. Freeze explicit M07 policy fields and defaults for self-loop and cycle acceptance; any cycle test must have a deterministic bounded traversal budget.

The roadmap also requires separate growth, potentiation, depression and pruning counts with reason codes. M06 already records weight potentiation/depression. Decide whether M07 reports aggregate M06 counts alongside its own structural audit, without duplicating or reclassifying historical M06 events. M07's structural event log should remain authoritative only for structural decisions/actions.

### 13. Pending-event cancellation and mutation-revision complexity

Source inspection found that `remove_synapse_inner` scans the entire pending-event queue, collects matching events and sorts the cancellation list for each individual removed edge. Reusing this method in a loop for a large pruning batch can approach (O(R \times P)), where (R) is removed-edge count and (P) is pending-event count. The M07 batch must instead precompute the removed SynapseId set, traverse the pending queue once, preserve unrelated events, and emit cancellation records in stable event-ID order. The cancellation report must remain bounded by the graph's pending-event/resource limits.

The current single-edge removal path also advances graph mutation revision once per edge. A successful structural batch must advance it exactly once so outstanding continuation checks see one atomic topology revision. Failure must leave revision unchanged.

### 14. Graph-instance identity and region-map binding

The M06 engines bind to a graph-instance identity token because generation-safe numeric IDs alone do not prove that state belongs to the same in-memory graph. M07 candidate/evidence state and its immutable region map must follow the same rule: bind the live engine to the graph identity at construction, reject use with another graph even if its slot/generation IDs happen to match, and rebind only through validated snapshot restore against the restored graph. Region-map completeness checks must validate unique live IDs and the exact graph neuron count; a restored or externally changed graph must not silently inherit stale candidate state.

### 15. Snapshot immediately after topology growth

When STDP is enabled and traces are already initialized, `StdpEngine::restore` requires the snapshot trace-ID set to equal the complete live synapse-ID set. If M07 adds an edge and snapshots before the next STDP processing call, relying on lazy zero-trace creation at the next step leaves the snapshot incomplete and restore fails. The M07/M06 reconciliation contract must therefore insert a zero-valued trace for each new SynapseId at the structural commit boundary, with `last_trace_step` equal to the coordinator's current last processed step. When STDP is disabled or not yet initialized, preserve the existing empty/uninitialized trace semantics. Add a dedicated vector for snapshot/restore immediately after growth and before another STDP call.

### 16. Evidence-provider availability

M11 prediction/reward feedback is not implemented yet, and M06 does not expose its private STDP traces as a public evidence feed. The planning contract must distinguish the generic evidence DTO from currently available evidence producers. It must not make M07 depend on an unavailable M11 implementation; define a first implementable producer and preserve a versioned adapter boundary for later eligibility/prediction/feedback sources.

## Alternatives considered

- Graph-side spike-pair observation: rejected as the default because it couples storage to runtime observation and can turn background co-activity into unbounded candidates.
- M06 learning-event-log reuse: rejected because M06 records weight changes on existing edges and cannot alone represent evidence for a nonexistent edge.
- Inactivity-only pruning: rejected because rare but useful connections may be inactive for long periods.
- Full graph clone for transaction staging: rejected because M06 explicitly removed full graph clones from hot-path composition and M07 must preserve sparse bounded memory behavior.
- Graph-native region metadata: deferred; current graph has no region invariant and policy-owned immutable mapping is less coupled.

## Open decisions before acceptance

1. Exact evidence score and independent-episode/corroboration thresholds.
2. Evidence decay/window and candidate expiry/cooldown.
3. Regional membership completeness and behavior when region mappings change.
4. Retention score, grace period, hysteresis and protected-edge contract.
5. Structural event capacity and overflow semantics.
6. Exact batch conflict rules and whether edge replacement is ever allowed.
7. Whether v4 structural payload is mandatory or optional.
8. Operational definitions for 100,000 updates, 20 replay runs and false-connection denominator.

## Consequences if accepted

M07 will add structural plasticity as a separate bounded policy/engine and a graph-level transactional mutation primitive. It will not claim semantic understanding, truth, causality or biological equivalence. No implementation is authorized by this Proposed ADR.
