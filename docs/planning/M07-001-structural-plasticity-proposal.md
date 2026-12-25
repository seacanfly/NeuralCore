# M07-001 Structural Plasticity — Planning Options and Evidence Inventory

- Status: DRAFT / NOT FROZEN
- Governing roadmap: 19_MILESTONE_EXECUTION_SPEC.md §M07
- Requirements: FR-006, FTS-003, NFR-001/002/003/005/006/007/008
- Depends on M06 ACCEPTED.

## 1. Existing facts

The accepted graph is a directed sparse graph with generation-safe IDs, ordered adjacency, unique ordered source-target pairs, self-edges, explicit polarity, non-negative finite weight, positive integer delay and deterministic delayed-event delivery. Deletion cancels pending events. M05 persists graph and allocator state. M06 changes weights on fixed topology and persists its plasticity state in SnapshotCodec v3.

The current graph API does not expose an atomic mixed structural batch. The graph also has no native region membership. M06's event log records committed weight changes, not candidate-edge evidence or structural mutation.

## 2. Candidate architecture options to evaluate

### A. Candidate evidence input

- Caller-submitted evidence records: keeps Graph independent from neuron models and semantic encoders; requires provenance and validation at the boundary.
- Direct graph spike-pair observer: simpler local integration but risks coupling candidate policy to scheduler internals and can overcount correlated background activity.
- Learning-engine adapter: consumes typed M06 outputs plus separately supplied predictive/feedback evidence; offers reuse but M06 events alone do not identify non-existent candidate edges.

Planning must compare these approaches against determinism, false-positive control, replayability, storage and modularity. The likely design is a typed evidence DTO at a batch boundary, not graph-side inference, but this is only a hypothesis pending review.

### B. Evidence qualification

At minimum distinguish one-shot coincidence from repeated temporally ordered evidence. Define:
- observation window and decay;
- independent/repeated sample counting;
- eligibility and confidence semantics;
- source/provenance diversity;
- optional predictive-value and externally supplied feedback;
- contradictory evidence and candidate expiry;
- deterministic threshold comparison and floating-point policy.

A high co-activation count without predictive value is a mandatory negative control.

### C. Budget ownership

Compare:
1. global synapse budget + per-neuron in/out degree caps;
2. region quotas via caller-owned immutable NeuronId→RegionId mapping;
3. graph-native region membership.

The current graph has no region field. The proposal must not silently pretend otherwise. Prefer a policy-owned immutable mapping unless the architecture review demonstrates that regions are a core graph invariant.

### D. Pruning and retention

Compare:
- inactivity-only decay (likely insufficient);
- multi-signal retention with a grace period and hysteresis;
- explicit protected/critical edges and caller-supplied importance.

The policy should distinguish low use from low value, preserve rare-but-useful fixture edges through one inactive window, and produce deterministic tie-breaks. Define whether structural engine owns per-edge counters or consumes explicit usage/evaluation evidence.

### E. Transactional graph mutation

A structural plan should be built from a stable graph view, sorted deterministically, fully preflighted, then committed as one graph-level transaction. Preflight must cover live endpoints, duplicate/existing edges, conflicting add/remove commands, budget/degree constraints, allocator capacity, and pending-event cancellation consequences. Failure must leave topology, allocators, pending queue and mutation revision unchanged.

Evaluate staged allocator clones versus a private candidate graph-state delta. Do not clone the entire graph per update. Existing SlotAllocator is cloneable; this may allow reserving IDs before commit, but the final strategy must prove no partial mutation.

### F. Persistence and event audit

Assess SnapshotCodec v4 for structural engine state, candidate evidence windows, policy version and bounded structural event log. Preserve v1 writer bytes and v1→v2→v3 migration chain, then add v3→v4. Preflight every new variable-length array before allocation. Decide whether empty structural state can be omitted for backward compatibility.

### G. Commit boundary

Graph mutation revision invalidates outstanding activation continuations when they resume; active continuation leases are tracked. Decide whether structural batches are only legal between simulation steps with zero active continuations, or whether an explicit queued commit boundary is needed. Preserve deterministic event ordering and ADR-015 pending-event cancellation semantics.

## 3. Planning questions / decisions table

| Decision | Options | Required evidence |
|---|---|---|
| Evidence API | caller DTO / graph observer / M06 adapter | module boundaries, replay and negative-control fixture |
| Candidate threshold | fixed count / decayed score / multi-signal rule | analytic vectors, sensitivity and false-connection matrix |
| Candidate storage | bounded in-memory / persisted window | capacity stress, mid-window restore equivalence |
| Initial edge fields | explicit candidate / policy default | API validation, polarity and delay semantics |
| Regional budgets | policy mapping / graph metadata / deferred | traceability and no hidden graph coupling |
| Pruning | inactivity / multi-signal / explicit protection | rare-use retention and noisy-edge pruning fixtures |
| Transaction | staged allocator / state delta | all-or-nothing failure vectors and scale |
| Commit boundary | step-boundary / queued batch | continuation invalidation and pending-event tests |
| Persistence | SnapshotCodec v4 / separate versioned state | full v1→v4 migration and restore replay |
| Structural audit | bounded FIFO / persisted counters | overflow, sequence, reason-code and replay tests |

## 4. Proposed vector families (not frozen)

- Candidate evidence: one-shot rejection, repeated confirmation, decay, expiry, provenance, contradictory feedback, high-coactivity distractor.
- Budget: global cap, per-neuron in/out caps, region quotas, simultaneous candidate competition, deterministic admission order.
- Pruning: grace period, hysteresis, protected edges, rare-use retention, low-value removal and deterministic tie-break.
- Atomicity: stale endpoint, duplicate pair, conflicting add/remove, exhausted ID space, budget overflow, injected failure and exact rollback.
- Pending events: remove-edge cancellation, unaffected edge retention, captured event payload unchanged by unrelated weight update.
- Persistence: mid-window snapshot, bounded preflight, v1/v2/v3 compatibility, v3→v4 migration and deterministic continuation.
- Determinism/stress: 20 fixed-seed replay hashes, 100,000 updates, bounded candidate and audit memory.
- Measurement: false-connection rate, edge precision/recall on labelled synthetic fixtures, topology churn and degree distribution.

## 5. Important cautions

- Proposed interpretation in ADR-024 §17: at least 100,000 successful committed topology operations (growth + pruning combined), with attempted candidate decisions reported separately; 20 full replays from identical initial state; canonical topology/allocator/event/audit digests.
- The false-connection rate requires labelled positive/negative candidate fixtures and a declared denominator.
- Proposed regional contract: immutable complete graph-bound mapping; cross-region edge consumes one quota in each distinct endpoint region, same-region edge once. Confirm with SP-019..026 boundary vectors.
- Structural state should not silently migrate into the M06 event log.
- A new edge is a computational hypothesis, not proof of a semantic or causal relationship.


## 6. Adversarial source-review findings

- `remove_synapse_inner` currently scans all pending events and sorts cancellation records for each removed edge. A batch loop over many removals can become (O(R \times P)); plan one queue pass over the complete removed-ID set and one stable sort.
- Each current single-edge removal advances graph mutation revision. A structural batch must advance the revision exactly once on success and not at all on rejection.
- Enabled STDP snapshot restore requires its initialized trace-ID set to exactly match the live synapse-ID set; disabled STDP clears traces on processing. Tests must cover both modes and restore.
 (2026-12-24)

The following are implementation facts, not frozen design decisions:

- `StdpEngine` keeps per-synapse traces keyed by generation-safe `SynapseId`. On its next processing call it rejects a trace whose ID is no longer live with `StdpError::StaleTrace`. A structural prune therefore requires explicit staged M06 trace reconciliation; simply relying on generation changes is insufficient.
- Newly created synapses receive a zero-initialized STDP trace on the next step only when the engine is not yet initialized. If STDP is enabled and already initialized, M07 must insert the new trace immediately at commit using last_processed_step; otherwise a snapshot before the next STDP call cannot be restored.
- M06 learning-event records are historical weight-change audit entries. They may continue to refer to a now-removed SynapseId; they must not be deleted or reinterpreted as live topology state.
- SparseGraph exposes active continuation lease count within the crate and blocks snapshot capture while leases exist. A structural mutation boundary must reject/retry while a continuation is active.
- The M07 roadmap requires neuron and synapse budgets at per-neuron, per-region and global levels. Current proposal only made synapse budgets explicit; add bounded live-neuron and regional-neuron ceilings over the fixed population. M07 does not create neurons.
- M03 explicitly allows self-loops and directed cycles. M07 must freeze explicit policy defaults and optional rejection behavior; cycle detection must have a bounded deterministic traversal.
- M11 predictive/reward feedback is not yet implemented, and STDP eligibility traces are private to M06. Define a generic evidence DTO separately from concrete producers and identify the first producer that can be implemented without M11.
- The M07 report must expose growth, potentiation, depression and pruning counts. Avoid duplicate weight-change records: M06 remains the source for M06 rule events; M07 reports aggregate counts with source attribution and owns only structural decision/action events.

These findings were added to the Proposed ADR and remain open until the Planning Gate resolves them.

## 7. Metric definitions to carry into vector review

- False-discovery proportion (FDP): false accepted edges divided by all accepted edges (TP + FP).
- False-positive rate (FPR): false accepted edges divided by all labelled-negative candidate proposals (FP + TN).
- Report both, plus precision/recall, so a low acceptance rate cannot disguise a high false-positive rate.
- For the 100,000-update requirement, report attempted candidate decisions and committed topology operations separately. Planning recommendation: require at least 100,000 committed structural operations (growth + pruning combined) across bounded repeated cycles; report candidate decisions separately. Budget invariants must hold after every operation.
- A replay is one complete evidence stream applied to a fresh graph/engine restored from the same canonical initial state. Run 20 independent replays and compare canonical topology hash, audit sequence and all counters.
- For regional quotas, count each directed edge once globally and once in each distinct endpoint region; a same-region edge consumes one regional unit. This is the governing contract in ADR-024 §§4/17 and the canonical SP-019..SP-026 fixtures; per-neuron incoming-degree caps are an additional independent constraint, not a substitute for target-region quota accounting. Region assignment must be explicit and versioned.
