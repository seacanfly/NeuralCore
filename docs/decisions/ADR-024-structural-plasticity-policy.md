# ADR-024 (Proposed) — Bounded Structural Plasticity and Transactional Graph Mutation

- Status: PROPOSED / NOT ACCEPTED
- Date: 2026-12-24
- Scope: M07 / M07-001 planning
- Requirements: FR-006, FTS-003, NFR-001/002/003/005/006/008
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

A qualified candidate must carry or resolve explicit polarity, finite non-negative initial weight and positive integer delay. The policy must not infer semantic truth or causal direction from correlation. Defaults, provenance and validation must be frozen in the planning vectors.

### 4. Budget ownership

Enforce:
- global synapse count cap;
- per-neuron incoming and outgoing degree caps;
- regional synapse quotas.

Because SparseGraph has no region field, the proposed default is an immutable policy-owned NeuronId→RegionId mapping supplied at engine construction. Validate mapping completeness for all participating neurons and reject stale/unknown IDs. Do not add graph-native region metadata unless the architecture review demonstrates it is a graph invariant. Neuron creation remains out of M07 unless a separate requirement decision authorizes it.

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
5. Commit removals, pending-event cancellations, additions, adjacency/index updates and staged allocator as one graph-level operation with no remaining recoverable validation errors.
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
