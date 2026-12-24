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

Because SparseGraph has no region field or public canonical neuron iterator, the proposed default is an immutable policy-owned NeuronId→RegionId mapping supplied at engine construction. Completeness can be validated without a dense graph scan by requiring unique live IDs, checking every ID with graph.query_neuron, and requiring mapping length to equal graph.stats().neuron_count. Revalidate count and liveness at each structural boundary; an external neuron add/remove invalidates the mapping until an explicit boundary-safe remap. Do not add graph-native region metadata unless the architecture review demonstrates it is a graph invariant. Neuron creation/deletion remains out of M07 unless a separate requirement decision authorizes it. Proposed cross-region rule is in §17: count once in each distinct endpoint region (same-region edge once); confirm with boundary vectors before freeze.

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

The M07 execution specification explicitly requires neuron and synapse budgets at per-neuron, per-region and global levels. The proposed contract must not reduce this to synapse-only limits. Since M07 does not create neurons, the proposed contract validates global and per-region ceilings over the fixed live population and complete immutable region mapping; confirm the boundary vectors before freeze.

M03 allows self-loops and directed cycles. Freeze explicit M07 policy fields and defaults for self-loop and cycle acceptance; any cycle test must have a deterministic bounded traversal budget.

The roadmap also requires separate growth, potentiation, depression and pruning counts with reason codes. M06 already records weight potentiation/depression. The proposed contract reports current-step M06 counts from PlasticityStepReport.appended_events alongside M07 structural counts, without duplicating or reclassifying historical M06 events. M07's structural event log should remain authoritative only for structural decisions/actions.

### 13. Pending-event cancellation and mutation-revision complexity

Source inspection found that `remove_synapse_inner` scans the entire pending-event queue, collects matching events and sorts the cancellation list for each individual removed edge. Reusing this method in a loop for a large pruning batch can approach (O(R \times P)), where (R) is removed-edge count and (P) is pending-event count. The M07 batch must instead precompute the removed SynapseId set, traverse the pending queue once, preserve unrelated events, and emit cancellation records in stable event-ID order. The cancellation report must remain bounded by the graph's pending-event/resource limits.

The current single-edge removal path also advances graph mutation revision once per edge. A successful structural batch must advance it exactly once so outstanding continuation checks see one atomic topology revision. Failure must leave revision unchanged.

### 14. Graph-instance identity and region-map binding

The M06 engines bind to a graph-instance identity token because generation-safe numeric IDs alone do not prove that state belongs to the same in-memory graph. M07 candidate/evidence state and its immutable region map must follow the same rule: bind the live engine to the graph identity at construction, reject use with another graph even if its slot/generation IDs happen to match, and rebind only through validated snapshot restore against the restored graph. Region-map completeness checks must validate unique live IDs and the exact graph neuron count; a restored or externally changed graph must not silently inherit stale candidate state.

### 15. Snapshot immediately after topology growth

When STDP is enabled and traces are already initialized, `StdpEngine::restore` requires the snapshot trace-ID set to equal the complete live synapse-ID set. If M07 adds an edge and snapshots before the next STDP processing call, relying on lazy zero-trace creation at the next step leaves the snapshot incomplete and restore fails. The M07/M06 reconciliation contract must therefore insert a zero-valued trace for each new SynapseId at the structural commit boundary, with `last_trace_step` equal to the coordinator's current last processed step. When STDP is disabled or not yet initialized, preserve the existing empty/uninitialized trace semantics. Add a dedicated vector for snapshot/restore immediately after growth and before another STDP call.

### 16. Evidence-provider availability

M11 prediction/reward feedback is not implemented yet, and M06 does not expose its private STDP traces as a public evidence feed. The planning contract must distinguish the generic evidence DTO from currently available evidence producers. It must not make M07 depend on an unavailable M11 implementation; define a first implementable producer and preserve a versioned adapter boundary for later eligibility/prediction/feedback sources.

### 17. Proposed resolution set (review recommendations; not yet frozen)

The following choices are recommended to address PV-01..PV-15; the second verifier review PV-16..PV-29 has identified additional items awaiting the third read-only pass. They remain PROPOSED until exact SP vectors, compatibility review and the Planning Gate accept them. This section is a policy summary; §18 is the canonical proposed field inventory.

1. **Evidence contract.** Accept a versioned caller-supplied `StructuralEvidenceRecord` containing source/target NeuronId, provider ID, episode ID, observed step, evidence kind, signed Q16.16 score and confidence in basis points. Deduplicate by (source, target, provider, episode, kind); identical repeats are idempotent and conflicting repeats reject. Require at least three distinct episodes and at least one positive PredictiveImprovement or TaskFeedback episode before formation. RepeatedAssociation and Eligibility may contribute score but cannot independently qualify an edge. This makes the high-coactivity/no-predictive-value negative control produce zero growth. The first producer is the caller-supplied typed evidence adapter; M11 can later implement a provider without changing the DTO. No internal causal/semantic inference is added.
2. **Synapse parameters.** Require an explicit validated SynapseProposal (polarity, initial weight and positive delay) from the caller-supplied provider proposal; no implicit or policy-default proposal is allowed. Never infer polarity or delay from correlation. Structural plasticity is disabled unless the caller explicitly supplies a validated enabled configuration.
3. **Bounded candidates.** Store candidates in an ordered map keyed by directed pair. Require explicit evidence-window, TTL, decay, maximum candidate count, maximum evidence-per-candidate and total evidence limits. Use checked fixed-point arithmetic; overflow rejects the evidence/batch with a typed reason. Expire by simulation step. If capacity is reached, deterministic eviction is lowest score, oldest last-evidence step, then ordered pair. A cooldown prevents immediate regrowth after pruning; if pruned at step p with cooldown_steps=c, the pair is blocked for p <= step < p+c and is eligible again at p+c.
4. **Budgets and regions.** M07 does not create or delete neurons. Enforce global and per-region live-neuron ceilings over the fixed population, per-neuron in/out degree caps, global synapse cap and per-region synapse quotas. Count a synapse once globally and once in each distinct endpoint region (same-region edge counts once); this prevents a region being flooded by cross-region incoming edges. Validate the immutable region map by graph identity, unique live IDs and exact count equality with graph.stats().neuron_count. Region reassignment requires constructing a new policy version at a safe boundary and resetting candidate evidence; it is not an implicit mutable map update.
5. **Self-loops and cycles.** Preserve M03 compatibility by allowing self-loops and directed cycles by default. Expose explicit opt-in RejectSelfLoops and RejectNewCycles policies. For cycle rejection, search deterministically from target to source over sorted adjacency, count visited nodes/edges against a required hard work budget and fail closed (reject the candidate) when the budget is exhausted.
6. **Pruning.** Consume explicit bounded per-synapse RetentionEvidence from the caller plus the current M06 step report; never derive authoritative pruning evidence from the lossy M06 FIFO log. Use a configurable Q16.16 retention score. Prune only when below the configured threshold for at least two consecutive structural windows, older than the configured minimum age, not protected and without positive predictive/task-feedback evidence inside the configured protection window. Apply a post-prune cooldown. Deterministic prune order is ascending retention score, oldest last-use step, then SynapseId. M06 continues to own potentiation/depression; M07 only reports those counts from the current PlasticityStepReport.appended_events.
7. **Scheduling.** Run structural evaluation after the current step's spike/event scheduling and M06 plasticity processing, at a quiescent step boundary before snapshot capture. New edges become eligible for spike scheduling from the next simulation step; pruned edges cancel already-pending deliveries immediately.
8. **Atomic graph batch.** Sort removals by SynapseId and additions by ordered pair. Reject duplicate removal IDs and duplicate ordered-pair additions (never create parallel edges). Validate the full projected topology and all budgets before mutation. Stage a cloned allocator; release removals in the staged allocator, then allocate additions in sorted order (generation increments make same-batch slot reuse safe). Reject add/remove of the same ordered pair in one batch. Precompute all adjacency/index deltas and cancellation output. Scan pending events once for the full removed-ID set and sort cancellation records once. Commit one compact delta, assign staged allocator and advance graph mutation revision exactly once. No full graph clone. All recoverable validation/capacity errors leave graph, allocator, events, revision, M06 state and structural state unchanged; process-level OOM is outside recoverable rollback and is constrained by hard resource caps.
9. **M06 reconciliation.** Stage coordinator state with the structural plan. Remove traces for deleted IDs. If STDP is enabled and initialized, insert zero traces for new IDs immediately at the current last_processed_step; if disabled/uninitialized, preserve empty trace semantics. Commit the staged M06 coordinator only after graph commit succeeds. Keep historical M06 learning events unchanged.
10. **Audit.** M07's bounded FIFO log owns candidate/structural decisions and topology actions only. Each record includes monotonic sequence, simulation step, graph mutation revision, policy version, provider/episode provenance, affected IDs, reason code and cancellation count. Checked sequence/drop counters and overflow behavior are explicit. A StructuralStepReport exposes growth/prune counts and potentiation/depression counts derived from the current M06 PlasticityStepReport, without duplicate weight-event records.
11. **Persistence.** SnapshotCodec v4 adds optional structural state; v3→v4 migration writes None for absent structural state. Persist config/policy version, region map, bounded candidate/evidence state, retention/cooldown state and structural audit/counters. Do not serialize in-memory graph identity tokens; restore in dependency order (graph/allocator, M06 PlasticityCoordinator, then M07 StructuralPlasticityEngine), validates all live candidate/retention/region IDs against the restored graph, preserves historical audit IDs without requiring them to be live, and binds a new graph identity token. Add SnapshotLimits ceilings: max_region_entries=10,000,000 (existing neuron ceiling); max_retention_entries=100,000,000 (existing synapse ceiling); max_structural_candidates=1,000,000; max_total_structural_evidence=1,000,000; max_evidence_per_candidate=64; max_structural_events=1,000,000 (matching M06's MAX_LEARNING_EVENT_LOG_CAPACITY); max_candidate_cooldowns=1,000,000; preserve the existing 512 MiB payload cap. Runtime `max_batch_operations` is a StructuralBudgetConfig cap, not a SnapshotLimits field, and is limited to 4,096. Callers may configure lower limits but never raise these ceilings. Preflight every new array before typed allocation. Preserve the v1 writer and v1→v2→v3 chain byte-for-byte.
12. **Stress acceptance.** Define 100,000 successful committed topology operations (growth + prune) under fixed budgets, using bounded repeated grow/prune workloads; separately report candidate decisions and rejected candidates. Run 20 full replays and require identical topology/allocator/pending-event/audit/counter digests. On the labelled high-coactivity/no-predictive-value negative fixture, require zero accepted edges (FPR 0 for that fixture); positive controls must demonstrate at least one qualified growth. Report FDP/FPR denominators explicitly. Timing is informational; enforce deterministic operation/memory budgets, not an ungrounded universal latency SLA.

### 18. Proposed public/internal API and data contract (names for planning freeze)

The following API shape is recommended so the implementation and SP vectors have one explicit contract. Names may be adjusted only before Planning Gate acceptance; semantics and boundedness must remain.

- `RegionId(u32)`, `EvidenceProviderId(u64)`, `EvidenceEpisodeId(u64)`, and `Q16_16(i64)` newtypes.
- `WeightBounds { min_na: f64, max_na: f64 }`; both values finite/nonnegative and min <= max. The configured M06 interval is compared by `to_bits()` when an M06 weight-changing rule is active.
- `StructuralEvidenceKind`: `RepeatedAssociation`, `Eligibility`, `PredictiveImprovement`, `TaskFeedback`, `NegativeFeedback`.
- `SynapseProposal`: `polarity: SynapsePolarity`, `initial_weight_na: f64`, `delay_steps: u32`. Weight must be finite, nonnegative, not negative zero and within explicit `WeightBounds { min_na: f64, max_na: f64 }`; delay must be in 1..=StructuralBudgetConfig.max_delay_steps. f64 is used because SparseGraph and M06 store f64 nanoamp weights; evidence and retention scores remain Q16.16. A candidate's first accepted proposal is immutable; a conflicting later proposal is rejected.
- Candidate providers submit only observed/proposed directed pairs; M07 must never enumerate all neuron pairs or allocate a dense adjacency/candidate matrix. Work is bounded by submitted evidence, candidate/evidence capacities and the explicit cycle-visit budget.
- `StructuralEvidenceRecord`: `source: NeuronId`, `target: NeuronId`, `provider_id: EvidenceProviderId`, `episode_id: EvidenceEpisodeId`, `observed_step: SimStep`, `kind: StructuralEvidenceKind`, `score: Q16_16`, `confidence_bp: u16`, `proposal: Option<SynapseProposal>`.
- `RetentionEvidence`: `synapse_id: SynapseId`, `provider_id: EvidenceProviderId`, `episode_id: EvidenceEpisodeId`, `observed_step: SimStep`, normalized `weight/activity/predictive_utility/negative_feedback: Q16_16`, `last_used_step: SimStep`, `protected: bool`. Exactly one record per live SynapseId is accepted per evaluation boundary; provider/episode identify the aggregate source. The engine computes SHA-256 over the complete normalized record; callers do not supply or control its digest. All normalized signals are validated in [0, 65,536].
- `StructuralEvidenceConfig`: minimum distinct episodes, minimum positive predictive/task-feedback episodes, minimum confidence, formation threshold, evidence window, candidate TTL, decay factor, candidate/evidence capacities and per-boundary evidence batch cap. Post-prune pair cooldown belongs only to StructuralPruningConfig.
- `StructuralBudgetConfig`: global/per-region neuron ceilings, per-neuron in/out degree caps, global synapse cap, per-region incident-synapse caps, maximum batch operations, maximum cycle visits and maximum synapse delay.
- `StructuralPruningConfig`: four Q16.16 weights, prune/keep thresholds, evaluation window, grace windows, minimum observed age, positive-feedback protection window, post-prune pair cooldown and maximum prunes per step.
- `StructuralTopologyPolicy`: `allow_self_loops` and `CyclePolicy::{Allow, RejectNewCycles}`; the hard traversal ceiling is `StructuralBudgetConfig.max_cycle_visits`.
- `StructuralAuditConfig`: bounded FIFO capacity. `StructuralEvent` fields: sequence, step, graph mutation and topology revisions, policy version, event kind, provider/episode provenance, source/target IDs, SynapseId where applicable, reason code and cancelled-event count.
- `StructuralPlasticityConfig`: disabled by default; enabling requires explicit validated evidence, budget, pruning, topology and audit configurations. No hidden thresholds or unbounded defaults.
- `StructuralPlasticityEngine`: owns graph identity token, immutable region map/version, candidate map, retention/cooldown state and bounded audit log. Restore binds a fresh identity token to the restored graph after full validation.
- `StructuralPlasticityCoordinator::process_boundary`: consumes the current `PlasticityStepReport`, caller-supplied evidence/retention batches and graph at the quiescent step boundary; stages M06 reconciliation and M07 state around one `SparseGraph::apply_structural_batch` call.
- `PlasticityCoordinator::stage_topology_reconciliation`: crate-internal staging operation that removes pruned traces and inserts zero traces for added IDs when STDP is enabled/initialized, using last_processed_step.
- `SparseGraph::apply_structural_batch`: crate-internal compact delta commit; no public per-edge loop, no full graph clone, one pending-event traversal and one mutation revision.
- `StructuralPlasticitySnapshot`: versioned DTO with `config`, `policy_version`, `region_map`, bounded `candidates`, `retention_state`, `cooldowns`, `audit_events`, `next_event_sequence`, `dropped_event_count` and cumulative structural counters. It is stored in optional SnapshotCodec v4 field `structural_plasticity`; it excludes pointer identity and includes all bounded deterministic policy state.

**Exact proposed config fields:**

- `StructuralEvidenceConfig`: `min_distinct_episodes: u16` (must be >=3), `min_positive_value_episodes: u16` (>=1), `min_confidence_bp: u16` (<=10,000), `formation_threshold_q16: Q16_16`, `evidence_window_steps: u64`, `decay_window_steps: u64`, `candidate_ttl_steps: u64`, `decay_factor_q16: Q16_16`, `max_candidates: usize`, `max_evidence_per_candidate: usize`, `max_total_evidence: usize`, `max_evidence_records_per_step: usize`.
- `StructuralBudgetConfig`: `max_live_neurons: usize`, `max_neurons_per_region: BTreeMap<RegionId, usize>`, `max_in_degree: usize`, `max_out_degree: usize`, `max_synapses: usize`, `max_incident_synapses_per_region: BTreeMap<RegionId, usize>`, `max_batch_operations: usize`, `max_cycle_visits: usize`, `max_delay_steps: u32`.
- `StructuralPruningConfig`: `weight_weight_q16`, `activity_weight_q16`, `predictive_weight_q16`, `negative_penalty_weight_q16`, `prune_threshold_q16`, `keep_threshold_q16`, `evaluation_window_steps: u64`, `grace_windows: u16`, `min_age_steps: u64`, `feedback_protection_steps: u64`, `cooldown_steps: u64` (post-prune pair cooldown), `max_prunes_per_step: usize`, `max_retention_records_per_step: usize`.
- `StructuralAuditConfig`: `capacity: usize`; capacity is >0 and <=1,000,000.
- `SnapshotLimits` additions: `max_region_entries=10,000,000`, `max_retention_entries=100,000,000`, `max_structural_candidates=1,000,000`, `max_total_structural_evidence=1,000,000`, `max_evidence_per_candidate=64`, `max_structural_events=1,000,000`, `max_candidate_cooldowns=1,000,000`; `max_batch_operations` is a runtime StructuralBudgetConfig cap, not a persisted SnapshotLimits field, and is limited to 4,096. Existing `max_payload_bytes=512 MiB` remains unchanged. The 512 MiB encoded payload cap is authoritative across all arrays; per-array ceilings are independent maxima, not a promise that all maxima fit simultaneously. Before typed DTO deserialization, a streaming `serde_json::Deserializer` preflight pass counts every graph, allocator, M06 and M07 array through `IgnoredAny` and rejects over-limit counts without allocating the typed Vecs. The existing bounded payload writer enforces the byte cap on encode. SnapshotStore recovery must use the same SnapshotCodec preflight path and configured limits.
- Canonical fixture values are in the reference-vector document; they are not implicit production defaults. `StructuralPlasticityConfig::default()` is disabled. Enabled config requires all nested policy values explicitly supplied and validated.

**Complete proposed field/type inventory:**

- `type RegionMap = BTreeMap<NeuronId, RegionId>`.
- `StructuralEvidenceConfig`: `min_distinct_episodes: u16`; `min_positive_value_episodes: u16`; `min_confidence_bp: u16`; `formation_threshold_q16: Q16_16`; `evidence_window_steps: u64`; `decay_window_steps: u64`; `candidate_ttl_steps: u64`; `decay_factor_q16: Q16_16`; `max_candidates: usize`; `max_evidence_per_candidate: usize`; `max_total_evidence: usize`; `max_evidence_records_per_step: usize`.
- `StructuralBudgetConfig`: `max_live_neurons: usize`; `max_neurons_per_region: BTreeMap<RegionId, usize>`; `max_in_degree: usize`; `max_out_degree: usize`; `max_synapses: usize`; `max_incident_synapses_per_region: BTreeMap<RegionId, usize>`; `max_batch_operations: usize`; `max_cycle_visits: usize`; `max_delay_steps: u32`.
- `StructuralPruningConfig`: `weight_weight_q16: Q16_16`; `activity_weight_q16: Q16_16`; `predictive_weight_q16: Q16_16`; `negative_penalty_weight_q16: Q16_16`; `prune_threshold_q16: Q16_16`; `keep_threshold_q16: Q16_16`; `evaluation_window_steps: u64`; `grace_windows: u16`; `min_age_steps: u64`; `feedback_protection_steps: u64`; `cooldown_steps: u64`; `max_prunes_per_step: usize`; `max_retention_records_per_step: usize`.
- `StructuralPlasticityConfig`: `enabled: bool`, `weight_bounds: WeightBounds`, `evidence: StructuralEvidenceConfig`, `budgets: StructuralBudgetConfig`, `pruning: StructuralPruningConfig`, `topology: StructuralTopologyPolicy`, `audit: StructuralAuditConfig`.
- `StructuralStepReport`: `growth_count: usize`, `prune_count: usize`, `candidate_rejection_count: usize`, `budget_denial_count: usize`, `potentiation_count: usize`, `depression_count: usize`, `cancelled_event_count: usize`; cumulative persisted counters are `u64` with checked updates.
- `StructuralEvidenceConfig` also owns `max_evidence_records_per_step: usize`; `StructuralPruningConfig` owns `evaluation_window_steps: u64` and `max_retention_records_per_step: usize`. Both per-boundary input caps must be >0 and <= their corresponding persisted/global ceilings. There is exactly one cooldown field: `StructuralPruningConfig.cooldown_steps`, meaning post-prune pair regrowth cooldown.
- `StructuralPlasticityError` variants: `Disabled`, `GraphIdentityMismatch`, `GraphTopologyRevisionMismatch`, `ActiveContinuation`, `InvalidConfig`, `InvalidEvidence`, `EvidenceBatchLimitExceeded`, `RetentionBatchLimitExceeded`, `DuplicateEvidence`, `ConflictingProposal`, `MissingSynapseProposal`, `StaleNeuronId`, `StaleSynapseId`, `MissingPlasticityReport`, `MismatchedPlasticityStep`, `MismatchedPlasticityMode`, `RegionMapVersionMismatch`, `BudgetExceeded`, `SelfLoopRejected`, `CycleRejected`, `CycleVisitBudgetExceeded`, `SequenceOverflow`, `DropCounterOverflow`, `SnapshotLimitExceeded`, plus wrapped `GraphStructuralBatchError` and `PlasticityCoordinatorError`.
- `StructuralPlasticitySnapshot`: `schema_version: u16`, `config: StructuralPlasticityConfig`, `policy_version: u32`, `region_map: RegionMap`, `candidates: Vec<CandidateSnapshot>`, `retention_state: Vec<RetentionSnapshot>`, `cooldowns: Vec<CooldownSnapshot>`, `audit_events: Vec<StructuralEvent>`, `next_event_sequence: u64`, `dropped_event_count: u64`, `cumulative_counts: StructuralCounters`.
- `CandidateSnapshot`: `source: NeuronId`, `target: NeuronId`, `proposal: Option<SynapseProposal>`, `evidence: Vec<StructuralEvidenceRecord>`, `aggregate_score: Q16_16`, `distinct_episode_count: u16`, `first_evidence_step: SimStep`, `last_evidence_step: SimStep`. `RetentionSnapshot`: `synapse_id: SynapseId`, `retention_score: Q16_16`, `consecutive_below_threshold_windows: u16`, `first_observed_step: SimStep`, `last_observed_step: SimStep`, `last_used_step: SimStep`, `protected: bool`, `last_provider_id: Option<EvidenceProviderId>`, `last_episode_id: Option<EvidenceEpisodeId>`, `last_evidence_digest: Option<[u8; 32]>`. `CooldownSnapshot`: `source: NeuronId`, `target: NeuronId`, `expires_at_step: SimStep`. `StructuralCounters`: checked u64 growth, prune, candidate-rejection, budget-denial, potentiation, depression and cancelled-event totals.
- `PendingSynapseAddition`: `source: NeuronId`, `target: NeuronId`, `polarity: SynapsePolarity`, `initial_weight_na: f64`, `delay_steps: u32`. `GraphStructuralBatch`: `expected_topology_revision: u128`, `removals: Vec<SynapseId>` sorted ascending and unique, `additions: Vec<PendingSynapseAddition>` sorted by `(source,target)` and unique. `GraphStructuralBatchReport`: `added: Vec<(NeuronId, NeuronId, SynapseId)>`, `removed: Vec<SynapseId>`, `cancelled_events: Vec<CancelledSynapticEvent>`, `before_mutation_revision: u128`, `after_mutation_revision: u128`, `before_topology_revision: u128`, `after_topology_revision: u128`.
- `StructuralPlasticityCoordinator::process_boundary(&mut self, graph: &mut SparseGraph, plasticity: Option<&mut PlasticityCoordinator>, step: SimStep, plasticity_report: Option<&PlasticityStepReport>, evidence: &[StructuralEvidenceRecord], retention: &[RetentionEvidence]) -> Result<StructuralStepReport, StructuralPlasticityError>`. `plasticity_report` is required whenever `plasticity` is Some and must identify the same step/mode; both are None when M06 is absent. Per-boundary slices are checked against their configured caps before any state change.
- `SparseGraph::apply_structural_batch(&mut self, batch: GraphStructuralBatch) -> Result<GraphStructuralBatchReport, GraphStructuralBatchError>` and `PlasticityCoordinator::stage_topology_reconciliation(&self, removed_ids, added_ids) -> Result<PlasticityTopologyStage, PlasticityCoordinatorError>` and `commit_topology_reconciliation(&mut self, stage: PlasticityTopologyStage)` are crate-internal. The stage object is opaque and carries only staged trace state; it does not clone the coordinator. All fallible validation and staged state preparation precede graph commit; post-commit coordinator/engine state installation is infallible move/assignment.
- `PlasticityCoordinator::selected_weight_bounds() -> Option<WeightBounds>` is an additive read-only query; it returns the active weight-changing rule interval: STDP-only uses [w_min_na,w_max_na]; Hebbian-only uses [0,w_max_na]; Combined returns [0,w_max_na] after existing compatibility validation; Homeostasis-only returns None. It does not change M06 processing or snapshot bytes.
- `PlasticityCoordinator::stage_topology_reconciliation(&self, removed_ids, added_ids) -> Result<PlasticityTopologyStage, PlasticityCoordinatorError>` creates an opaque staged delta. It clones/stages only the STDP trace map when initialized, removes pruned IDs and inserts zero traces for new IDs at last_processed_step; it does not clone or mutate the live coordinator, Hebbian/Homeostasis state or historical event log. `commit_topology_reconciliation(&mut self, stage: PlasticityTopologyStage)` is infallible and installs the staged trace state after graph commit. When STDP is disabled/uninitialized the stage preserves the empty/uninitialized state. This is an additive internal API with no behavior change unless M07 invokes it.
- `GraphStructuralBatchError` variants: `ActiveContinuation`, `TopologyRevisionMismatch`, `MutationRevisionOverflow`, `TopologyRevisionOverflow`, `DuplicateRemoval`, `DuplicateAddition`, `RemoveAddConflict`, `StaleSynapse`, `StaleEndpoint`, `ExistingOrderedPair`, `BudgetExceeded`, `AllocatorExhausted`, `InvalidBatch`. The batch checks `expected_topology_revision`, preflights checked_add(1) for both mutation_revision and topology_revision, and rejects before mutation on overflow or mismatch. A successful batch increments each revision exactly once. Ordinary successful neuron/synapse add/remove operations advance topology_revision once; non-topology graph state changes advance only mutation_revision.
- `SparseGraph` adds `topology_revision: u128`, initialized to zero and reset to zero on snapshot restore. Every ordinary neuron/synapse add/remove preflights `checked_add(1)` and returns typed `GraphError::TopologyRevisionOverflow` before mutation if exhausted; a successful operation increments topology_revision once. Existing mutation_revision semantics remain separate and continue to track general state changes.
- `SparseGraph` already owns a non-serialized `Arc<u8>` graph-instance identity token created by `new`; its existing crate-private `identity_token() -> Arc<u8>` getter returns a clone for `Arc::ptr_eq` checks. Snapshot restore already creates a fresh `Arc::new(0)` token; reuse this existing mechanism rather than adding a second identity field. No token is serialized. Structural engine stores the token and last observed topology revision. Process-local mutation/topology revisions are not serialized; restore binds a fresh identity token and captures the restored graph's current topology_revision, while historical revision values inside audit records remain unchanged. A different token or unexpected topology_revision rejects processing. SparseGraph retains its existing mutation_revision for every graph state change (including weight updates and event scheduling/delivery) and adds a separate topology_revision that advances only on neuron/synapse add/remove and structural batches. M06 weight updates, synapse parameter updates, spike scheduling and event delivery do not advance topology_revision and therefore do not invalidate M07's topology binding. Explicit region-map replacement requires a safe boundary, complete live-ID validation, a strictly increasing policy_version, clears candidates/cooldowns and re-seeds retention state for all live synapses at the replacement step; successful M07 batches update the stored expected revision.
- Complete region-map validation is sparse: the BTreeMap guarantees unique NeuronId keys; validate every supplied key with graph lookup and require map length == graph.stats().neuron_count. Because every key is live and the unique count equals live population, no live neuron can be omitted.

**Proposed deterministic evidence and retention arithmetic (requires SP vectors before freeze):**

- Evidence is sorted by `(observed_step, provider_id, episode_id, kind)`. Its deduplication key is `(source, target, provider_id, episode_id, kind)`; distinct episodes for qualification are distinct `(provider_id, episode_id)` pairs.
- Confidence adjustment is `trunc_toward_zero(score_raw * confidence_bp / 10_000)`, computed in checked i128 and range-checked to i64.
- Q16.16 multiplication is `trunc_toward_zero(a_raw * b_raw / 65_536)`, with checked i128 intermediate. Decay for age `d` is `mul_q16(confidence_adjusted_score, pow_q16(decay_factor_q16, floor(d / decay_window_steps)))`; `pow_q16` uses deterministic exponentiation by squaring. Evidence is retained through candidate TTL; evidence_window_steps controls the inclusive episode-qualification window, while decay_window_steps independently controls score decay. Contributions are summed in sorted order with checked i64 addition.
- Evidence with observed_step > current step is rejected. The active qualification window is inclusive: `observed_step >= current_step.saturating_sub(evidence_window_steps - 1)`. A candidate expires when `current_step - last_evidence_step > candidate_ttl_steps`. The candidate qualifies only when the recomputed score reaches formation_threshold, distinct episode count in the active evidence window reaches min_distinct_episodes and at least min_positive_value_episodes distinct episodes contain positive PredictiveImprovement or TaskFeedback evidence at/above min_confidence_bp.
- Retention score is `clamp(trunc(sum(positive_weight_i * signal_i) / 65_536) - trunc(negative_penalty_weight * negative_feedback / 65_536), 0, 65_536)`, with checked i128 products/sums and truncation toward zero. Positive weights sum exactly 65,536. `negative_feedback` is a nonnegative normalized magnitude.
- Retention is evaluated only at `step % evaluation_window_steps == 0`. At most one record per live SynapseId is accepted per evaluation boundary; duplicate or stale records reject the retention batch. Missing records do not advance or reset a synapse's below-threshold window count and cannot trigger pruning. On engine construction, seed one retention entry for each live synapse with retention_score=keep_threshold, consecutive count=0, first_observed_step=last_observed_step=last_used_step=current step, protected=false and empty provenance. A newly created edge is seeded at its creation step. Region-map replacement re-seeds all live synapses at the replacement step. This engine-ownership timestamp is used because SparseGraph does not persist synapse creation time; missing RetentionEvidence leaves the seeded/current state unchanged.
- At an evaluation boundary, score < prune_threshold increments the consecutive-low-window counter; score >= keep_threshold resets it to zero; score in [prune_threshold, keep_threshold) preserves the existing counter. Pruning requires counter >= grace_windows, observed age >= min_age_steps, no explicit protection, and no positive value evidence inside the inclusive feedback protection window. The lower score sorts first, then oldest last-use step, then SynapseId.
- Per-call evidence and retention slices are capped by `max_evidence_records_per_step` and `max_retention_records_per_step` before processing. All rejected inputs leave candidate/retention state unchanged.

**Proposed validation invariants:**

- `StructuralPlasticityConfig { enabled, evidence, budgets, pruning, topology, audit }`; default is disabled. When enabled, every nested configuration is explicit and validated.
- `RegionMap = BTreeMap<NeuronId, RegionId>`; it contains every live neuron exactly once and no non-live IDs. It is immutable for one policy version; changing it creates a new version and clears pending candidates.
- Evidence window >0; decay window >0; candidate TTL >= evidence window; decay factor is in [0,65,536]; min confidence <=10,000; episode thresholds meet the minimums (`min_positive_value_episodes <= min_distinct_episodes`); capacities are positive and do not exceed SnapshotLimits.
- Evidence sign must match kind: NegativeFeedback is non-positive; RepeatedAssociation, Eligibility, PredictiveImprovement and TaskFeedback are non-negative. Confidence-adjusted contribution uses checked integer arithmetic and division toward zero.
- A candidate without a SynapseProposal cannot form. The first accepted proposal is stored; any conflicting proposal for the same directed pair is rejected. The proposed weight is validated against configured graph bounds and delay_steps >0.
- `WeightBounds.min_na` and `.max_na` must be finite, nonnegative, not negative zero and ordered; when an M06 weight-changing rule is present, M07 bounds must match the selected M06 rule interval by f64 to_bits() pattern (Combined requires [0,w_max]); otherwise explicit M07 bounds govern. Proposal weight must be finite, nonnegative, not negative zero and within the inclusive interval, and delay must not exceed max_delay_steps.
- `max_live_neurons` and per-region neuron ceilings must be >= current graph population; `max_synapses` and regional incident quotas must be >= current projected population. Per-neuron in/out caps are checked against current and projected degrees.
- Regional quota map must cover every region in RegionMap. Each cross-region edge consumes one quota in both endpoint regions; a same-region edge consumes one.
- `max_batch_operations` is in 1..=4,096. `max_cycle_visits` is >0 and <= max_live_neurons when RejectNewCycles is enabled; it may be zero only when cycle policy is Allow. `max_delay_steps` must be >0.
- Pruning weights (weight + activity + predictive utility) sum exactly to 65,536; negative-feedback penalty is separately bounded in [0,65,536]. Require prune_threshold < keep_threshold and grace_windows >=2.
- `max_prunes_per_step`, audit capacity and every candidate/evidence/event capacity are positive and bounded. All counters use checked arithmetic; overflow is a typed pre-commit error.

**Exact proposed report/event fields:**

- `StructuralEventKind` variants: `EvidenceAccepted`, `RetentionEvidenceAccepted`, `CandidateAccepted`, `CandidateRejected`, `CandidateExpired`, `CandidateEvicted`, `SynapseCreated`, `SynapsePruned`, `BudgetDenied`, `SelfLoopDenied`, `CycleDenied`, `EvidenceRejected`.
- `StructuralReasonCode` stable variants: `AcceptedEvidence`, `AcceptedRetentionEvidence`, `FormationCriteriaMet`, `GrowthCommitted`, `PruneCommitted`, `InsufficientEpisodes`, `MissingValueEvidence`, `ScoreBelowThreshold`, `DuplicateEvidence`, `ConflictingEvidence`, `ConflictingProposal`, `MissingSynapseProposal`, `EvidenceExpired`, `CandidateCapacity`, `EvidenceBatchLimitExceeded`, `RetentionBatchLimitExceeded`, `GlobalNeuronBudget`, `RegionNeuronBudget`, `GlobalSynapseBudget`, `RegionSynapseBudget`, `InDegreeBudget`, `OutDegreeBudget`, `SelfLoopPolicy`, `CycleDetected`, `CycleVisitBudgetExceeded`, `PruneThreshold`, `PruneGraceWindow`, `ProtectedSynapse`, `FeedbackProtection`, `CooldownActive`, `StaleNeuronId`, `StaleSynapseId`, `GraphIdentityMismatch`, `GraphTopologyRevisionMismatch`, `RegionMapVersionMismatch`, `ActiveContinuation`, `MissingPlasticityReport`, `MismatchedPlasticityStep`, `MismatchedPlasticityMode`, `RevisionOverflow`, `AllocatorExhausted`, `SequenceOverflow`, `DropCounterOverflow`.
- Canonical digest enum codes (never rely on Rust compiler enum layout): StructuralEvidenceKind = 0 RepeatedAssociation, 1 Eligibility, 2 PredictiveImprovement, 3 TaskFeedback, 4 NegativeFeedback; StructuralEventKind = 0 EvidenceAccepted, 1 RetentionEvidenceAccepted, 2 CandidateAccepted, 3 CandidateRejected, 4 CandidateExpired, 5 CandidateEvicted, 6 SynapseCreated, 7 SynapsePruned, 8 BudgetDenied, 9 SelfLoopDenied, 10 CycleDenied, 11 EvidenceRejected; SynapsePolarity = 0 Excitatory, 1 Inhibitory; CyclePolicy = 0 Allow, 1 RejectNewCycles; StructuralReasonCode uses the stable 1..=43 numeric mapping in the exact variant order listed above.
- `StructuralEvent`: `sequence: u64`, `step: SimStep`, `graph_mutation_revision: u128`, `graph_topology_revision: u128`, `policy_version: u32`, `kind: StructuralEventKind`, `provider_id: Option<EvidenceProviderId>`, `episode_id: Option<EvidenceEpisodeId>`, `source: Option<NeuronId>`, `target: Option<NeuronId>`, `synapse_id: Option<SynapseId>`, `evidence_digest: Option<[u8; 32]>`, `reason: StructuralReasonCode`, `cancelled_event_count: u32`. Emit one EvidenceAccepted event per accepted formation-evidence record (carrying its provider/episode/source/target and the engine-computed SHA-256 digest of that record); one RetentionEvidenceAccepted event per accepted retention record (carrying its provider/episode/synapse and engine-computed digest); CandidateAccepted and SynapseCreated carry the SHA-256 digest of the complete sorted formation-evidence set; SynapsePruned carries the last accepted retention-record digest. This preserves bounded per-record provenance without embedding an unbounded evidence vector in one audit event.
- `StructuralStepReport`: `growth_count`, `prune_count`, `candidate_rejection_count`, `budget_denial_count`, `potentiation_count`, `depression_count`, `cancelled_event_count`; M06 counts come only from current-step `PlasticityStepReport.appended_events`.
- Sequence starts at 1 (`next_event_sequence=1` for an empty log); sequence and drop counters use checked arithmetic. If a required audit append cannot be represented, reject the structural batch before graph commit.

The first provider contract is caller-supplied typed evidence; M07 does not pretend to calculate prediction improvement internally. A deterministic synthetic provider supplies test evidence; a later M11 adapter can implement the same interface.

## Alternatives considered

- Graph-side spike-pair observation: rejected as the default because it couples storage to runtime observation and can turn background co-activity into unbounded candidates.
- M06 learning-event-log reuse: rejected because M06 records weight changes on existing edges and cannot alone represent evidence for a nonexistent edge.
- Inactivity-only pruning: rejected because rare but useful connections may be inactive for long periods.
- Full graph clone for transaction staging: rejected because M06 explicitly removed full graph clones from hot-path composition and M07 must preserve sparse bounded memory behavior.
- Graph-native region metadata: deferred; current graph has no region invariant and policy-owned immutable mapping is less coupled.

## Remaining decisions before acceptance

The following items remain PROPOSED and require a third read-only verifier pass; this list is synchronized with `docs/gates/M07-001_SECOND_PLANNING_VERIFIER_REVIEW_2026-12-25.md`:

1. PV-16..PV-17: verify evidence/retention equations, rounding, decay windows, missing-evidence and boundary vectors against the canonical fixture constants.
2. PV-18: verify one complete, internally consistent API/config inventory, including per-call evidence/retention caps and all typed errors/reasons.
3. PV-19, PV-27 and PV-28: verify graph identity, separate mutation/topology revisions, external topology mutation handling, overflow, snapshot restore rebinding and reuse of the existing Arc<u8> identity_token().
4. PV-20: verify opaque staged M06 trace reconciliation and the all-fallible-before-commit boundary.
5. PV-21: verify streaming SnapshotCodec preflight, 512 MiB aggregate byte cap, all M07 array limits and SnapshotStore recovery using the same configured limits.
6. PV-22: verify the exact 100,000-operation schedule, 20-replay SHA-256 digest contract and labelled confusion matrix.
7. PV-23: verify every FR-006/FTS-003/applicable NFR clause maps to at least one vector and every SP vector has a requirement/test owner.
8. PV-24: verify every ADR decision is consistently PROPOSED, FROZEN, DEFERRED or OUT OF SCOPE; no item is simultaneously decided and unresolved.
9. PV-25: verify all M07 synapse weights use f64 nanoamp units matching `Synapse.weight_na`, STDP and Hebbian configuration; no stale f32 contract remains.
10. PV-26: verify per-evidence provenance audit records and aggregate evidence digests remain bounded and complete.
11. PV-27: verify both graph revision counters and graph-instance identity semantics, including non-topology M06/event mutations.
12. PV-28: verify the existing SparseGraph Arc<u8> identity_token() is reused without adding a duplicate identity field.
13. PV-29: verify RetentionEvidence provider/episode/digest provenance is emitted, snapshotted and retained in bounded audit.
14. Complete SP-001..SP-127 with canonical input fixtures and exact expected state/counter outputs; implementation-generated golden digest values are pinned when the first accepted implementation is merged.
15. The Planning Audit Guide remains unchecked until each criterion has concrete documentary/test evidence. The same-model/no-second-agent limitation must remain disclosed.

No source implementation or Planning Gate acceptance is authorized while any item above remains unverified.

## Consequences if accepted

M07 will add structural plasticity as a separate bounded policy/engine and a graph-level transactional mutation primitive. It will not claim semantic understanding, truth, causality or biological equivalence. No implementation is authorized by this Proposed ADR.
