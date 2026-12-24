# M07-001 Canonical Fixture Definitions — Proposed

- Status: PROPOSED / NOT FROZEN; planning-only.
- Governing API/policy: `docs/decisions/ADR-024-structural-plasticity-policy.md`.
- Vector index: `docs/planning/M07-001-reference-vectors.md` (SP-001..SP-144).
- Stress schedule: `docs/planning/M07-001-benchmark-spec.md`.
- These fixtures pin source IDs, steps, evidence values and expected outcomes. They do not claim implementation or passing tests.

## 1. Shared six-neuron graph fixture (G6)

Create a fresh `SparseGraph::new()` and call `add_neuron()` six times in order:
- N0 = NeuronId(slot=0,generation=1)
- N1 = NeuronId(slot=1,generation=1)
- N2 = NeuronId(slot=2,generation=1)
- N3 = NeuronId(slot=3,generation=1)
- N4 = NeuronId(slot=4,generation=1)
- N5 = NeuronId(slot=5,generation=1)

Create four synapses in this order, each Excitatory, `weight_na=0.5f64`, `delay_steps=10`:
- S0 = SynapseId(slot=0,generation=1): N0 -> N3
- S1 = SynapseId(slot=1,generation=1): N1 -> N4
- S2 = SynapseId(slot=2,generation=1): N2 -> N5
- S3 = SynapseId(slot=3,generation=1): N3 -> N0

Initial graph facts:
- `current_step=0`; `next_event_id=1`; `mutation_revision=10`; proposed `topology_revision=10`.
- Neuron and synapse allocators each have occupied slots with generation 1 and no free slots.
- RegionMap: N0/N1/N2 -> Region A (RegionId 1); N3/N4/N5 -> Region B (RegionId 2).
- Global live-neuron ceiling=6; per-region neuron ceiling=3; global synapse ceiling=8; per-neuron in/out degree caps=2; each region incident-synapse quota=4.
- All four edges cross A/B, so each region has incident count exactly 4. The graph identity is the existing `SparseGraph::identity_token() -> Arc<u8>`; comparisons use `Arc::ptr_eq`.

## 1A. Canonical small-fixture configuration (G6-DEFAULT)

Unless a vector explicitly overrides one field, the G6 family uses:
- StructuralBudgetConfig: max_live_neurons=6; max_neurons_per_region={A:3,B:3}; max_in_degree=2; max_out_degree=2; max_synapses=8; max_incident_synapses_per_region={A:4,B:4}; max_batch_operations=4; max_cycle_visits=0 when cycle policy=Allow (6 when RejectNewCycles); max_delay_steps=1,000.
- WeightBounds: min_na=0.0, max_na=1.0 (f64 nanoamps).
- StructuralEvidenceConfig: min_distinct_episodes=3; min_positive_value_episodes=1; min_confidence_bp=5,000; formation_threshold_q16=65,536; evidence_window_steps=100; decay_window_steps=100; candidate_ttl_steps=500; decay_factor_q16=32,768; max_candidates=4; max_evidence_per_candidate=8; max_total_evidence=32; max_evidence_records_per_step=32.
- StructuralPruningConfig: weight/activity/predictive/negative weights=(16,384,16,384,32,768,32,768); prune_threshold=16,384; keep_threshold=32,768; evaluation_window_steps=50; grace_windows=2; min_age_steps=100; feedback_protection_steps=500; cooldown_steps=100; max_prunes_per_step=2; max_retention_records_per_step=6.
- StructuralAuditConfig.capacity=64. SnapshotLimits use the ADR-024 proposed ceilings and the existing 512 MiB payload cap.
- Cycle policy=Allow and self-loop policy preserves the M03-compatible default. Any test that changes one of these values states the exact override.

## 1B. Vector-family to canonical-fixture mapping

Every vector starts from the listed fixture and changes only the parameter/action named by its SP row; all other values remain the G6-DEFAULT values above unless the row explicitly selects the stress fixture.

| Vector IDs | Canonical fixture | Input basis |
|---|---|---|
| SP-001..006, SP-096..100, SP-128..133, SP-136..139 | G6-DEFAULT / config-only | Exact config values in §1A; each vector applies one invalid/boundary config mutation and asserts typed rejection before state change. |
| SP-007..018, SP-103..106, SP-122, SP-131, SP-136 | G6-CANDIDATE | N0->N5; provider 1; episodes 1,2,3; raw scores 32,768/32,768/65,536; confidence 5,000bp; kinds RepeatedAssociation/RepeatedAssociation/PredictiveImprovement; proposal Excitatory, 0.5f64, delay 10. |
| SP-019..026 | G6-DEFAULT / budget boundaries | Six neurons, four baseline cross-region edges; exact global/region/degree ceilings in §1A; each row changes only the tested cap or candidate pair. |
| SP-027..036, SP-107..109, SP-118, SP-121 | G6-RETENTION | G6 seeded retention state; score vectors and exact evaluation/protection/cooldown steps in §5. |
| SP-037..044 | G6-BATCH | Fresh G6 graph; exact command batches and single-fault rollback cases in §16. |
| SP-045..047, SP-089..090 | G6-PENDING | Exact eight-event schedule and removal set in §2; SP-047 uses a separate two-delay ordering probe in §16. |
| SP-048 | G6-PENDING + staged-state fault fixture | Exact prepared-plan drop and unchanged graph/M07 state in §16. |
| SP-049..052 | G6-ALLOCATOR / G6-BATCH | Generation-safe reuse, stale-handle, retirement and LIFO multi-slot allocation oracles in §16. |
| SP-053..060, SP-087..088, SP-113..114, SP-124, SP-133 | G6-SNAPSHOT | Step-10 mid-window candidate, complete live-synapse retention coverage, cooldown/audit state, v4 migration/preflight and store replay; exact persistence oracles in §17. |
| SP-061..070, SP-095, SP-122, SP-127, SP-137 | G6-AUDIT | Evidence and retention event provenance/digests from §§3 and 5; FIFO capacity=64 unless overridden. |
| SP-071..078, SP-115..116, SP-134..135, SP-137 | G1000-STRESS | Exact initial graph, pair generator, step schedule, budgets, 20 replays and expected counters/digests in benchmark spec. |
| SP-079..082, SP-098..100, SP-110..112, SP-120, SP-123..126, SP-133 | G6-IDENTITY | G6 complete RegionMap; external topology mutation, map replacement, dual revisions, restore and existing Arc token behavior as defined in §§1, 2 and 7. |
| SP-083..086, SP-091..094, SP-117, SP-119 | G6-M06 | G6 with initialized STDP-only coordinator at step 10; exact trace removal/new generation-2 zero trace in §6. |
| SP-101 | G1000-SPARSE | 1,000 neurons; provider supplies only the exact submitted directed candidate pairs; no all-pairs scan. |
| SP-102 | G6-CANDIDATE | WeightBounds and delay boundary values; f64 nanoamp representation. |
| SP-118..121 | G6-RETENTION | Exact cooldown, missing evidence, evaluation cadence and feedback-protection boundary steps in §5. |
| SP-122 | G6-CANDIDATE | Three accepted formation evidence records; per-record digest plus sorted aggregate digest. |
| SP-123..126 | G6-IDENTITY | Both revision counters, snapshot restore rebinding, ordinary topology overflow and existing identity token. |
| SP-127, SP-129..130 | G6-RETENTION | One RetentionEvidence per SynapseId/evaluation boundary, provider 2, unique episode ID, engine-computed digest; RetentionEvidenceAccepted and SynapsePruned events. |
| SP-140 | G6-STEP-BOUNDARY | G6 advanced to step 1; call process_boundary with step 0; exact MismatchedGraphStep result and unchanged graph/M06/M07/audit state in §9. |
| SP-141 | G6-EMPTY-DELTA | G6-M06 at step 10 with a same-step zero-event PlasticityStepReport; two pending evidence records for N0->N5; no topology delta, unchanged graph revisions and STDP trace IDs in §9. |
| SP-142 | G6-CONTINUATION | G6 with one suspended M04 activation continuation and an active RAII lease; empty process_boundary rejects before any M07 mutation in §9. |
| SP-143 | G6-M06-POSTCOMMIT | G6 with STDP pre/post pair committed at step 10; a qualified no-proposal candidate causes M07 MissingSynapseProposal while preserving the already-committed M06 weight/event state in §9. |
| SP-144 | G6-PREPARED-BATCH | G6-M06 initialized at step 10; remove S0/add N0->N5; prepared report predicts generation-2 slot-0 ID; test-only stage failure drops the prepared plan without graph mutation, then success path commits and installs exact M06 trace state in §9. |

## 2. Pending-event cancellation fixture (G6-PENDING)

Starting from G6, execute exactly:
1. `drain_due(1)`, then schedule spikes from N0, N1, N2, N3 in that order.
2. `drain_due(2)`, then schedule spikes from N0, N3 in that order.
3. `drain_due(3)`, then schedule a spike from N3.
4. `drain_due(4)`, then schedule a spike from N3.

With one outgoing edge per source and delay 10, the queue is:
- event 1: S0 at delivery step 11
- event 2: S1 at delivery step 11
- event 3: S2 at delivery step 11
- event 4: S3 at delivery step 11
- event 5: S0 at delivery step 12
- event 6: S3 at delivery step 12
- event 7: S3 at delivery step 13
- event 8: S3 at delivery step 14

At step 4, apply one GraphStructuralBatch with removals [S0,S1,S2], no additions and `expected_topology_revision=10`. Before commit, the graph has `mutation_revision=22`, `topology_revision=10`. Expected successful report:
- removed IDs [S0,S1,S2];
- cancelled event IDs [1,2,3,5], exactly four;
- remaining pending event IDs [4,6,7,8], in deterministic queue order;
- graph has one live synapse (S3), six neurons and four pending events;
- `mutation_revision=23`, `topology_revision=11`;
- both revision increments occur once, not once per removed edge;
- no unrelated pending event is changed.
A rejected/stale/overflow/active-continuation batch leaves graph, allocator, pending queue, both revisions, M06 and M07 state unchanged.

## 3. Candidate formation fixture (G6-CANDIDATE)

Use directed pair N0 -> N5, which is not present in G6. First call `drain_due(1)` through `drain_due(10)` in order (empty event queue); this sets current_step=10 and mutation_revision=20 while topology_revision remains 10. At simulation step 10 submit three records from provider 1:
- episode 1: RepeatedAssociation, raw score +32,768, confidence 5,000bp;
- episode 2: RepeatedAssociation, raw score +32,768, confidence 5,000bp;
- episode 3: PredictiveImprovement, raw score +65,536, confidence 5,000bp, `proposal=Some(SynapseProposal { polarity: Excitatory, initial_weight_na: 0.5f64, delay_steps: 10 })`; episodes 1 and 2 use `proposal=None`.

All records have observed_step=10. For this growth fixture, set per-region incident-synapse quota to 5 for A and B (G6 baseline uses 4); global synapse cap remains 8, in/out degree caps remain 2, max_delay_steps=1,000, WeightBounds=[0.0,1.0] f64, cycle policy=Allow. The proposal is carried only by the positive PredictiveImprovement record; this is the first non-None proposal in canonical evidence order.

Expected confidence-adjusted contributions are +16,384, +16,384 and +32,768; aggregate score=65,536 exactly. With minimum distinct episodes=3, minimum positive value episodes=1 and formation threshold=65,536, the candidate qualifies at the inclusive threshold. Expected:
- three EvidenceAccepted events, one CandidateAccepted and one SynapseCreated;
- CandidateAccepted and SynapseCreated share the SHA-256 digest of the three records sorted by (observed_step,provider_id,episode_id,kind,source,target);
- each EvidenceAccepted has its own engine-computed record digest and provider/episode/source/target;
- new SynapseId is slot 4, generation 1 in the untouched G6 allocator;
- candidate is removed from the candidate map after committed growth;
- both graph revisions advance once after the graph batch; no M06 state changes if M06 is absent.

Negative controls:
- One RepeatedAssociation record cannot form an edge (insufficient distinct episodes).
- Three RepeatedAssociation records with the same raw scores/confidence aggregate to 49,152 and have no positive value corroboration; no edge is created. When score and distinct-episode thresholds are both met but positive-value corroboration is absent, emit one CandidateRejected(MissingValueEvidence) event and remove the candidate; later evidence starts a fresh candidate.
- Three records with the same provider/episode identity do not count as three distinct episodes.
- A conflicting proposal for an already-fixed candidate is rejected deterministically; the first accepted proposal is immutable.
- An exact duplicate evidence record is idempotent; same deduplication key with differing content is a conflict.

## 4. Evidence-window and decay fixture

Use `evidence_window_steps=100`, `decay_window_steps=100`, `candidate_ttl_steps=500`, `decay_factor_q16=32,768`, and formation_threshold=98,304 for this decay-specific fixture. At step 10 submit the three G6-CANDIDATE records (score 65,536, below threshold, candidate remains). Advance graph with drain_due(11)..drain_due(110). At step 110 submit three new qualifying episodes (new score 65,536); old evidence age=100 contributes 32,768 after one decay window, new evidence contributes 65,536, total=98,304, so candidate qualifies exactly at threshold.
- Evidence observed at step 10 is in the active qualification window at step 109 (inclusive lower boundary 10) and outside it at step 110 (lower boundary 11).
- At age 99, decay exponent is 0; at age 100, exponent is 1 and the retained contribution is multiplied by 0.5 Q16.16 (32,768).
- At step 110, submit three new qualifying episodes. The three old contributions remain stored until TTL and are each decayed once; the new active episodes determine the current qualification count. The old evidence does not count toward the active-window episode minimum.
- For TTL=8 at current step 10, last evidence step 2 is still retained; last evidence step 1 expires because age 9 > TTL 8.
- Every Q16.16 multiplication uses checked i128 intermediate and truncation toward zero; aggregate additions use checked i64.

## 5. Retention and pruning fixture

For SP-107 arithmetic:
- positive weights=(32,768,16,384,16,384), signals=(65,536,32,768,65,536);
- negative penalty weight=32,768, negative feedback=32,768;
- expected retention score=40,960.

For pruning boundaries, advance the graph sequentially with drain_due to each evaluation step:
- evaluation_window_steps=50; prune threshold=16,384; keep threshold=32,768; grace_windows=2; min_age_steps=100.
- engine is created at graph step 0 and seeds existing synapses with first_observed_step=0; score 0 at step 200 increments consecutive-low count to 1; score 0 at step 250 increments it to 2 and permits pruning if the edge is old enough and unprotected.
- score exactly equal to prune threshold is in the hysteresis band and does not increment; score exactly equal to keep threshold resets the low-window count.
- Missing RetentionEvidence does not advance/reset the count or change last evidence provenance.
- Feedback at step 100 with protection=500 protects through step 600 inclusive; step 601 is unprotected. The step-100 RetentionEvidence has predictive_utility=65,536 and protected=false; last_positive_feedback_step persists through a later neutral/missing record and is included in snapshot state. SP-121 overrides evaluation_window_steps=1 so both steps 600 and 601 are evaluation boundaries.
- Prune at step 100 with cooldown=100 blocks the pair for steps 100..199 and permits regrowth at step 200.
- Each accepted RetentionEvidence carries provider_id and episode_id; the engine computes its digest. RetentionEvidenceAccepted and SynapsePruned events preserve the provenance/digest.

## 6. M06 STDP topology-reconciliation fixture

Use G6, advance graph by drain_due(1)..drain_due(10), then initialize an STDP-only PlasticityCoordinator with `last_processed_step=10`, and initialized traces for S0..S3.
- Stage one batch that removes S0 and adds N0 -> N5.
- Allocator release of S0 (slot 0, generation 1) makes slot 0 available with generation 2; the addition receives SynapseId(slot=0,generation=2).
- The opaque PlasticityTopologyStage removes the old S0 trace and inserts an exact zero trace for the new generation-2 ID with last_trace_step=10.
- The live coordinator, historical event log and graph remain unchanged during staging.
- Any failure before graph commit discards the staged object and changes nothing.
- After successful graph commit, installing the stage is infallible; Hebbian/Homeostasis state and historical M06 events remain unchanged.
- Snapshot immediately after growth and before the next STDP call must restore the new zero trace against the restored graph's new identity token.

## 7. Snapshot v4 fixture

Create a non-empty structural payload containing:
- graph is at current_step=10 after drain_due(1)..drain_due(10), mutation_revision=20 and topology_revision=10; policy_version=1, StructuralPlasticitySnapshot.schema_version=1, and this snapshot fixture overrides evaluation_window_steps=1 so the step-10 retention record is on a valid boundary;
- one candidate (N0 -> N5) with the first two G6-CANDIDATE RepeatedAssociation records only, proposal=None, aggregate_score=32,768, distinct_episode_count=2, first_evidence_step=last_evidence_step=10;
- four RetentionSnapshot entries, exactly one for each live synapse S0..S3; S0..S2 retain the engine-seeded state (score=32,768, below-count=0, first/last-observed/last-used=0, protected=false, last-positive=None, no provenance); S3 has score=32,768, below-count=0, first_observed_step=0, last_observed_step=last_used_step=10, protected=false, last_positive_feedback_step=9, provider=2, episode=99 and the engine-computed digest of its step-10 RetentionEvidence (weight=0, activity=0, predictive_utility=65,536, negative_feedback=0);
- one cooldown pair with a future expiry;
- two retained structural audit events at sequences 8 and 9, both at step=10 with graph_mutation_revision=20 and graph_topology_revision=10: sequence 8 is EvidenceAccepted for provider 1/episode 2/N0->N5 with its record digest; sequence 9 is RetentionEvidenceAccepted for provider 2/episode 99/S3 with its record digest. `next_event_sequence=10`, `dropped_event_count=7`, capacity=2 (7 prior events evicted, two retained); this fixture overrides the G6 default capacity=64.
- cumulative counters growth=0, prune=0, candidate_rejection=1, budget_denial=0, potentiation=0, depression=0, cancelled_event=0.

Expected:
- v4 encode/decode preserves all structural state and digests; restore requires exactly S0..S3 retention coverage, recomputes the candidate aggregate/episode count and validates `dropped_event_count = next_event_sequence - 1 - audit_events.len()`;
- v3->v4 migration writes structural_plasticity=None;
- v1 historical writer and v1->v2->v3 migration remain byte-for-byte unchanged;
- preflight counts every structural array before typed Vec allocation and rejects over-limit count or payload >512 MiB;
- SnapshotStore write/restart/corrupt-primary fallback/restore uses the same SnapshotCodec limits and restores graph, allocator, M06, then M07 in dependency order;
- restored graph has a fresh existing Arc<u8> identity token and process-local revisions; M07 binds to that graph's current topology_revision; historical audit revisions remain unchanged.

## 8. Stress fixture and digest

The exact 50,000-pair / 100,000-operation schedule, 20 replay requirement, SHA-256 M07-DIGEST-v1 byte serialization, expected counters and event totals are defined in `docs/planning/M07-001-benchmark-spec.md`. That benchmark file is normative for the large fixture; this document defines the small shared fixture IDs and boundary oracles.



## 9. Step, continuation and prepared-transaction boundary fixtures

All cases below are proposed canonical fixtures, not implemented tests. They use the exact G6 IDs and baseline state in §1 unless a step transition is stated.

### SP-140 — G6-STEP-BOUNDARY

1. Construct G6 at `current_step=0`, `mutation_revision=10`, `topology_revision=10`; construct an enabled StructuralPlasticityEngine with the G6-DEFAULT policy.
2. Call `graph.drain_due(SimStep::new(1))` on the empty queue. Expected graph state immediately before M07: `current_step=1`, `mutation_revision=11`, `topology_revision=10`.
3. Call `process_boundary(graph, plasticity=None, step=0, report=None, evidence=[], retention=[])`.
4. Expected: typed `MismatchedGraphStep { graph: 1, requested: 0 }`; graph current step/revisions/topology/allocators/pending queue, engine snapshot/candidates/retention/cooldowns/counters, and audit sequence/events are byte-for-byte or field-for-field unchanged from immediately before step 3. Step mismatch takes precedence over all later validations.

### SP-141 — G6-EMPTY-DELTA

1. Start from G6, call `drain_due(1)..drain_due(9)`, and construct an STDP-only coordinator bound to G6. Process an empty-spike STDP step at step 9 to initialize traces for exactly S0..S3; call `drain_due(10)`.
2. At step 10, process an empty-spike M06 step and retain its same-step `PlasticityStepReport` (mode STDP-only, zero appended learning events, trace IDs exactly S0..S3). Do not drain step 11 before M07.
3. Submit two records for N0->N5: provider 1, episodes 1 and 2, observed_step=10, kind=RepeatedAssociation, raw score=32,768, confidence=5,000bp, proposal=None. Use the G6-DEFAULT thresholds. Submit no retention records.
4. Call `process_boundary` at step 10 with the coordinator and exact report from step 2.
5. Expected: both records are accepted and audited; the candidate remains pending with aggregate score 32,768 and two distinct episodes, below the three-episode/65,536 formation thresholds; no topology operation is prepared or committed. Graph mutation_revision/topology_revision, allocator state, pending events and live synapses are unchanged. M06 trace IDs remain exactly S0..S3 and all trace values/last steps remain those produced by the step-10 M06 call. M07 candidate/audit state commits according to the two accepted records. This proves an evidence-only boundary does not invoke an empty graph batch or M06 topology staging.

### SP-142 — G6-CONTINUATION

1. Start from G6 at step 0 with no pending events. Build immutable RegionAssignments mapping N0..N2 to Region A and N3..N5 to Region B. Use `TopKPerRegionPolicy::new(1)`, `AllowAllGate`, seed [N0], and ActivationBudget { max_depth: 2, max_events_per_step: 4, max_total_activations: 6, max_activations_per_region: 6, max_step_advances_per_call: 0 }.
2. Call `ActivationEngine::run`. Expected outcome is Suspended with one pending graph event and one active continuation lease; the continuation remains owned by the fixture.
3. Construct/retain an enabled M07 engine and capture its complete pre-call state. Call `process_boundary` at graph.current_step() with no M06 coordinator/report, empty evidence and empty retention.
4. Expected: typed `ActiveContinuation` before any candidate/retention/audit mutation, even though the topology delta would be empty. Graph revision/current step/pending event/allocator and M07 state are unchanged. Drop the continuation; the RAII lease count returns to zero. A companion assertion verifies snapshot capture and structural-engine restore are also rejected while the lease is active.

### SP-143 — G6-M06-POSTCOMMIT

1. Start from G6; advance the empty graph queue to step 9. Construct an STDP-only PlasticityCoordinator using StdpConfig { a_plus_na: 0.1, a_minus_na: 0.12, tau_pre_steps: 20.0, tau_post_steps: 25.0, w_min_na: 0.0, w_max_na: 2.0 } and an empty LearningEventLog.
2. Process M06 step 9 with spikes [N0], then call `drain_due(10)`. Process M06 step 10 with spikes [N3] and retain the resulting same-step PlasticityStepReport; do not drain step 11. For S0 (N0->N3, initial weight 0.5), expected STDP potentiation is delta = 0.1 * exp(-1/20), new weight = 0.5 + delta (approximately 0.5951229424500714); exactly one S0 STDP learning event is appended by the step-10 report.
3. Submit the three G6-CANDIDATE formation records for N0->N5 at step 10 (provider 1, episodes 1/2/3, raw scores 32,768/32,768/65,536, confidence 5,000bp, kinds RepeatedAssociation/RepeatedAssociation/PredictiveImprovement), but set proposal=None on all three records.
4. Call M07 process_boundary at step 10 with the coordinator and step-10 report.
5. Expected: typed `MissingSynapseProposal`; process_boundary-entry M06 state is preserved exactly: S0 remains at the step-10 potentiated weight, the one appended M06 learning event remains in the M06 event log, and the step-10 STDP trace state remains installed. Graph topology/allocator/pending events/revisions and M07 candidates/retention/counters/audit remain unchanged from immediately before process_boundary. This fixture explicitly scopes M07 atomic rollback to its own staged changes and topology transaction; it cannot roll back the already-committed M06 step.

### SP-144 — G6-PREPARED-BATCH

1. Start from G6 at step 10 with an STDP-only coordinator whose traces are initialized for exactly S0..S3 and whose last processed step is 10. Capture graph, allocator, pending-event, M06 trace/event-log and M07 state snapshots.
2. Prepare GraphStructuralBatch { expected_topology_revision: 10, removals: [S0], additions: [(N0,N5,Excitatory,0.5f64,delay=10)] }. Because removals release S0's slot before additions are allocated, the immutable prepared report must predict exactly one addition N0->N5 with SynapseId(slot=0,generation=2), one removal S0, one mutation_revision increment and one topology_revision increment. The live graph remains unchanged while the prepared object holds its exclusive borrow.
3. Pass the prepared report's exact removed/added IDs to M06 `stage_topology_reconciliation`; expected staged traces remove S0 and add the generation-2 ID with zero pre/post trace and last_trace_step=10, preserving S1..S3 and historical M06 events.
4. Exercise a test-only failpoint after the prepared report exists and during M06 or M07 staging. The error must drop the prepared object; assert graph topology, both revisions, allocators, pending events, live M06 traces/event log and M07 state are exactly unchanged. The failpoint is test-only and must not add a production runtime branch or alter serialized bytes.
5. Repeat without the failpoint. The prepared commit is infallible; install the staged M06 trace and M07 retention/audit state by infallible moves. Expected live synapse IDs are generation-2 slot 0 plus S1,S2,S3; STDP trace IDs match exactly those four IDs, the new trace is zero at step 10, and both graph revisions advance exactly once. A snapshot immediately after commit and before another STDP step must restore successfully against the restored graph identity.

## 10. Snapshot aggregate-allocation preflight fixtures (proposed)

These fixtures validate the PV-47/PV-50 resource contract in ADR-024 §19. They are schema-level preflight fixtures, not source tests and not proof that the implementation currently enforces the budget.

Use the exact charge formula and table from ADR-024 §19. Unless a case says otherwise, use the 1 GiB working-set hard limit, the 512 MiB payload hard limit, valid checksums, valid schema-v4 field shapes and all per-array limits at their defaults.

| Fixture | Input shape / operation | Expected result |
|---|---|---|
| SNP-ALLOC-001 | Pure charge-helper unit fixture: N=2 neurons, S=1 synapse, P=0 pending events, neuron allocator slots=2, synapse allocator slots=1; every other count and string byte/count is zero; payload_bytes=0 | Exact decode charge = 65,536 + 2×512 + 1×512 + 1×128 live-synapse restore scratch + (2+1)×128 allocator slots = 67,584 B |
| SNP-ALLOC-002 | Pure charge-helper unit fixture: N=2, S=1, P=0, neuron/synapse allocator slots=2/1, region-map entries=2, each of the two region-budget maps=2, candidates=1, nested/total evidence=3, retention=1, cooldown=1, audit=1; all M06/LIF counts and string bytes/count=0; payload_bytes=17 | Exact decode charge = 71,697 B; set configured budget to 71,697 B and expect acceptance |
| SNP-ALLOC-003 | Same count vector as 002 but total evidence=4 (still within candidate and global count caps), with configured budget held at 71,697 B | Exact decode charge = 71,953 B; reject with "snapshot working-set budget" before typed DTO allocation |
| SNP-ALLOC-004 | Independently set each graph/M05/M06/M07 array or map to its own hard ceiling + 1, including nested evidence and both region-budget maps | Reject with that collection's per-array resource error before aggregate-budget evaluation |
| SNP-ALLOC-005 | Keep every individual collection within its hard ceiling; set live synapses=1,100,000, retention entries=1,100,000 and synapse allocator slots=1,100,000 (other counts may be zero for the arithmetic helper) | The four charged terms (live synapses, STDP restore scratch, retention entries and allocator slots) total 1,408,000,000 B, above 1 GiB; reject with "snapshot working-set budget" despite every individual count being below its hard ceiling |
| SNP-ALLOC-006 | Candidate array within cap but one candidate's nested evidence exceeds 64, or total nested evidence exceeds 1m | Reject with the specific per-candidate or total-evidence resource error; no candidate/evidence Vec is materialized |
| SNP-ALLOC-007 | Isolated map-count helper variants: region map, max-neurons-per-region map and max-incident-synapses-per-region map each tested at 10m and 10m+1 entries | The per-array counter accepts exactly 10m and reports the corresponding map resource error at 10m+1; a complete snapshot at 10m still separately fails the 1 GiB aggregate budget because its aggregate charge is too large |
| SNP-ALLOC-008 | Reorder JSON object keys while preserving the same multiple over-limit collections | Same first reported per-array error according to the fixed schema precedence, independent of JSON key order |
| SNP-ALLOC-009 | Feed the same over-budget valid envelope through direct decode, v1/v2/v3 migration validation and SnapshotStore recovery with identical limits | All paths reject with the same resource classification before typed restore; no weaker recovery path |
| SNP-ALLOC-010 | Encode a live graph/M06/M07 state whose preflight charge plus reserved maximum output payload exceeds the configured working-set limit | Reject before graph/allocator/M06/M07 snapshot DTO cloning |

The fixture harness must expose a test-only allocation sentinel around typed DTO construction and assert it remains untouched for SNP-ALLOC-003..010 rejection cases. It must also record the computed count vector and aggregate charge for each fixture so Linux and Windows compare identical integer results. No wall-clock or allocator-specific RSS assertion is used as a substitute for the deterministic charge oracle.

## 11. Exact configuration validation vectors SP-001..SP-006 (proposed)

Every case starts from a fresh G6 graph at step 0, G6-DEFAULT from §1A, no M06 coordinator, empty candidate/retention/cooldown/audit state, and an unbound engine. Call StructuralPlasticityEngine::new with enabled=true and the listed single-field override. Each subcase is a separate test input. Expected result for every subcase is StructuralPlasticityError::InvalidConfig; graph identity/revisions/allocators/pending events and all M07 state remain unchanged; no audit event is emitted.

| Vector | Single-field overrides (one per subcase) | Exact oracle |
|---|---|---|
| SP-001 — corroboration counts | min_distinct_episodes=2; min_positive_value_episodes=0; min_positive_value_episodes=4 while min_distinct_episodes=3; min_distinct_episodes=9 while max_evidence_per_candidate=8 | Each independently returns InvalidConfig before graph binding |
| SP-002 — confidence and formation threshold | min_confidence_bp=10,001; formation_threshold_q16.raw=0; formation_threshold_q16.raw=-1 | Each independently returns InvalidConfig; signed evidence scores remain valid and are not part of this config rejection |
| SP-003 — windows and decay | evidence_window_steps=0; decay_window_steps=0; candidate_ttl_steps=0; candidate_ttl_steps=99 while evidence_window_steps=100; decay_factor_q16.raw=-1; decay_factor_q16.raw=65,537 | Each independently returns InvalidConfig; boundaries at decay_factor 0 and 65,536 are valid |
| SP-004 — candidate/evidence capacities | max_candidates=0; max_candidates=1,000,001; max_evidence_per_candidate=65; max_total_evidence=0; max_total_evidence=7 while max_evidence_per_candidate=8; max_evidence_records_per_step=0; max_evidence_records_per_step=33 while max_total_evidence=32 | Each independently returns InvalidConfig; exact upper bounds 1,000,000 / 64 / 1,000,000 are accepted subject to aggregate snapshot budget |
| SP-005 — pruning equations and hysteresis | weight_weight_q16.raw=16,383 (sum becomes 65,535); negative_penalty_weight_q16.raw=65,537; prune_threshold_q16.raw=32,768 while keep_threshold_q16.raw=32,768; grace_windows=1; evaluation_window_steps=0; max_prunes_per_step=5 while max_batch_operations=4; audit capacity=0 | Each independently returns InvalidConfig; exact pruning weight sum and strict prune<keep are required |
| SP-006 — topology/budget bounds | max_live_neurons=5 with six live neurons; max_batch_operations=4,097; max_cycle_visits=7 with RejectNewCycles and max_live_neurons=6; max_cycle_visits=1 with CyclePolicy::Allow is valid; max_delay_steps=0; audit capacity=1,000,001; remove Region B from either regional quota map | Each invalid subcase returns InvalidConfig; the explicit valid max_cycle_visits=1/Allow control succeeds |

For SP-006, the final valid control uses otherwise unchanged G6-DEFAULT and proves that a nonzero cycle-visit budget is permitted under Allow; it does not run cycle traversal. Invalid-config checks must not depend on map insertion order.

## 12. Exact candidate evidence vectors SP-007..SP-014 (proposed)

Each case starts from a fresh G6 graph advanced by drain_due(1)..drain_due(10), with current_step=10, mutation_revision=20, topology_revision=10; use G6-DEFAULT except the G6-CANDIDATE growth quota override (A=5,B=5) for SP-011 and SP-012. Candidate pair is N0->N5, provider_id=1, observed_step=10. Unless stated, confidence_bp=5,000, proposal=None, and every raw score is Q16.16 i64. Process the complete input slice once at boundary step 10. The score oracle uses trunc_toward_zero(raw×5,000/10,000), then sorted checked i64 sum. A candidate's stored evidence is sorted by (observed_step,provider_id,episode_id,kind,source,target).

| Vector | Exact ordered input records | Exact result and state oracle |
|---|---|---|
| SP-007 | (episode 1, RepeatedAssociation, raw +32,768) | One EvidenceAccepted; candidate remains with evidence_count=1, distinct_episode_count=1, aggregate_score=16,384, first/last step=10, proposal=None; no growth; graph revisions remain 20/10. |
| SP-008 | Submit the exact SP-007 record twice in the same input slice | Idempotent duplicate: exactly one stored evidence record and one EvidenceAccepted; score=16,384, distinct episodes=1; no error, no second audit event and no growth. |
| SP-009 | Submit (episode 1, RepeatedAssociation, raw +32,768), then same dedup key with raw +32,769 | DuplicateEvidence; whole boundary rejected; candidate/evidence/retention/cooldown/audit state remains empty and graph revisions remain 20/10. No EvidenceAccepted event is committed. |
| SP-010 | (episode 1, RepeatedAssociation, raw +65,536), (episode 2, RepeatedAssociation, raw +65,536), (episode 3, RepeatedAssociation, raw +65,536) | Contributions +32,768 each; aggregate=98,304; distinct episodes=3; positive-value episodes=0. Emit three EvidenceAccepted then one CandidateRejected(MissingValueEvidence); remove candidate; no CandidateAccepted/SynapseCreated and no graph revision change. |
| SP-011 | Standard G6-CANDIDATE records: episode 1 RepeatedAssociation raw +32,768; episode 2 RepeatedAssociation raw +32,768; episode 3 PredictiveImprovement raw +65,536 with proposal Some(Excitatory, weight 0.5 f64, delay 10) | Contributions +16,384/+16,384/+32,768; aggregate=65,536; distinct=3; positive-value=1. Commit one edge N0->N5 with SynapseId(slot=4,generation=1); emit three EvidenceAccepted, one CandidateAccepted and one SynapseCreated; candidate removed; both graph revisions increment exactly once. |
| SP-012 | Same as SP-011 except episode 3 kind=TaskFeedback | Exact same score, qualification, proposal selection, SynapseId and event counts as SP-011; positive-value corroboration is satisfied by TaskFeedback. |
| SP-013 | (episode 1, Eligibility, raw +65,536), (episode 2, Eligibility, raw +65,536), (episode 3, Eligibility, raw +65,536) | Contributions +32,768 each; aggregate=98,304; distinct=3; positive-value=0. Emit three EvidenceAccepted then CandidateRejected(MissingValueEvidence); remove candidate; no growth or graph revision change. |
| SP-014 | (episode 1, RepeatedAssociation, raw +32,768), (episode 2, RepeatedAssociation, raw +32,768), (episode 3, PredictiveImprovement, raw +65,536 with proposal Some(Excitatory, 0.5 f64, delay 10)), (episode 4, NegativeFeedback, raw -32,768) | Contributions +16,384/+16,384/+32,768/-16,384; aggregate=49,152; distinct=4; positive-value=1. Candidate remains with all four records and proposal fixed; no growth, no terminal CandidateRejected because formation score is below 65,536; graph revisions remain 20/10. |

For SP-010 and SP-013, the terminal value-evidence rejection is distinct from a below-threshold candidate: the score and episode criteria are met, but no positive predictive/task-feedback episode exists. For SP-014, sign matches evidence kind and the positive-value criterion is met, but aggregate score remains below formation threshold, so the candidate is retained pending more evidence or TTL expiry.

Audit record digests and complete evidence-set digests must use the canonical byte schema in SP-135; this section fixes event counts and digest inputs/order but does not yet pin literal SHA-256 outputs. That remaining digest-byte/output work is part of PV-45 and is not claimed complete.

## 13. Exact candidate lifecycle/bounds vectors SP-015..SP-018 (proposed)

Unless a subcase states otherwise, use G6-DEFAULT, pair N0->N5, provider 1, confidence 5,000bp, raw RepeatedAssociation score +32,768 (adjusted +16,384), proposal=None, and the same graph-step preparation as §12. Each subcase starts with a fresh engine unless it explicitly spans multiple boundaries.

| Vector | Exact setup and ordered actions | Exact result and state oracle |
|---|---|---|
| SP-015 — evidence window and TTL | Subcase A: accept one episode at step 10; call drain_due(11)..drain_due(109) in order and evaluate at step 109, then call drain_due(110) and evaluate at step 110 with no new evidence. Subcase B: accept one episode at step 10; call drain_due(11)..drain_due(510) in order and evaluate at step 510, then call drain_due(511) and evaluate at step 511 with no new evidence. | A: at step 109, age=99 and the record is inside the inclusive 100-step evidence window; at step 110, age=100 and it is outside qualification because the lower bound is current_step-(window-1)=11. The record remains persisted until TTL; it is not deleted merely for leaving the qualification window. B: at step 510, age=500 and candidate remains; at step 511, age=501, emit CandidateExpired with the full evidence-set digest and remove candidate before processing new inputs. No topology change in any subcase. |
| SP-016 — checked fixed-point accumulation overflow | Step 10: accept provider 1 / episode 1 / RepeatedAssociation / score_raw=i64::MAX / confidence=10,000. Call drain_due(11), then submit provider 1 / episode 2 / same kind / score_raw=i64::MAX / confidence=10,000 for the same pair. | First boundary stores one record with aggregate_score.raw=i64::MAX. Second boundary returns StructuralPlasticityError::ArithmeticOverflow; the first candidate/evidence/digest, graph, retention, cooldown and audit state remain exactly as after step 10; no second EvidenceAccepted is committed. |
| SP-017 — confidence below minimum | At step 10 submit one PredictiveImprovement record, episode 1, score_raw=65,536, confidence_bp=4,999, proposal Some(Excitatory,0.5f64,delay10); configured minimum remains 5,000bp. | Structurally valid low-confidence input is rejected as EvidenceRejected(ScoreBelowThreshold); exactly one EvidenceRejected audit record with canonical record digest; no candidate/evidence is stored, no CandidateAccepted/SynapseCreated, graph revisions unchanged. |
| SP-018 — deterministic candidate-capacity eviction | Override max_candidates=1. At step 10 submit one record for N0->N5 (episode 1, RepeatedAssociation, adjusted score 16,384), then one record for N1->N4 with identical score/step/provider/episode/kind. | Both candidates are considered in canonical pair order. Equal score and equal last_evidence_step tie-break on (source,target) ascending; N0->N5 is the minimum and is evicted, N1->N4 remains as the sole candidate with one evidence record and score 16,384. Emit two EvidenceAccepted and one CandidateEvicted for N0->N5 with its complete evidence-set digest; no growth and no graph revision change. |

SP-015 distinguishes the inclusive evidence qualification window from candidate TTL retention. SP-016 uses two individually valid signed Q16.16 contributions whose checked sum cannot fit i64. SP-018 makes the incoming candidate participate in the same deterministic ranking as existing candidates; it is not automatically protected from eviction.


## 14. Exact growth-budget vectors SP-019..SP-026 (proposed)

Unless stated otherwise, use G6 and the exact IDs from §1, a simulation-step boundary with no active continuation, no M06 coordinator, empty pending-event queue, G6-DEFAULT evidence/pruning/audit settings, and the canonical three-record formation evidence from §3 (provider 1, episodes 1/2/3, adjusted contributions +16,384/+16,384/+32,768, proposal only on PredictiveImprovement). Digests are engine-computed under M07-EVIDENCE-v1; literal SHA-256 outputs remain deferred under PV-45.

| Vector | Exact override / action | Exact result and state oracle |
|---|---|---|
| SP-019 — fixed population at global cap | Use G6-DEFAULT: six live neurons, `max_live_neurons=6`, `max_neurons_per_region={A:3,B:3}`. Submit canonical N0→N5 records at step 10; use G6-CANDIDATE regional synapse quotas A=5,B=5. | Engine construction is valid at exact global and regional neuron ceilings. One synapse is created as SynapseId(slot=4,generation=1); live neuron count remains 6 and sorted IDs remain N0..N5. No neuron is created, removed or renumbered; neuron allocator and region map are unchanged. Synapse graph revisions each advance once. |
| SP-020 — invalid overfull region mapping | Keep neuron ceilings A=3,B=3, but provide a complete unique RegionMap assigning N0,N1,N2,N3 to A and N4,N5 to B. Construct enabled engine against G6. | Return `InvalidConfig` before graph binding because Region A has 4 live neurons against ceiling 3. Graph identity/revisions/allocators/pending events and M07 state remain unchanged; no audit event. Control mapping A={N0,N1,N2}, B={N3,N4,N5} is valid. |
| SP-021 — source out-degree denial | Set `max_out_degree=1`; keep `max_in_degree=2`, `max_synapses=8`, regional quotas A=5,B=5. Submit canonical N0→N5 records at step 10. S0 already leaves N0, so projected source out-degree is 2. | Three EvidenceAccepted and one CandidateAccepted, then one BudgetDenied(OutDegreeBudget). Candidate and evidence remain stored with aggregate 65,536 and immutable proposal; no SynapseCreated. `budget_denial_count=1`, `candidate_rejection_count=0`; graph, allocator and revisions remain unchanged at mutation/topology 20/10. |
| SP-022 — target in-degree denial | Set `max_in_degree=1`; keep `max_out_degree=2`, `max_synapses=8`, regional quotas A=5,B=5. Submit canonical N0→N5 records at step 10. S2 already enters N5, so projected target in-degree is 2. | Three EvidenceAccepted and one CandidateAccepted, then one BudgetDenied(InDegreeBudget). Candidate/evidence/proposal remain pending; no SynapseCreated. `budget_denial_count=1`, `candidate_rejection_count=0`; graph and revisions remain unchanged at 20/10. |
| SP-023 — global synapse ceiling denial | Set `max_synapses=4`, exactly the four live G6 synapses; keep degree caps=2 and regional quotas A=5,B=5. Submit canonical N0→N5 records at step 10. | Config is valid because existing graph is exactly at the cap. Three EvidenceAccepted and one CandidateAccepted, then BudgetDenied(GlobalSynapseBudget). Candidate/evidence/proposal remain pending; no allocation or topology mutation; `budget_denial_count=1`, `candidate_rejection_count=0`, revisions remain 20/10. |
| SP-024 — same-region quota charged once | Submit three formation records for N0→N1 at step 10, proposal on PredictiveImprovement. Set regional quotas A=5,B=4; other G6-DEFAULT budgets unchanged. | N0→N1 is absent and both endpoints are in A. Admit one edge, SynapseId(slot=4,generation=1). Region A incident count becomes 5; Region B remains 4. Global synapse count becomes 5; N0 out-degree and N1 in-degree become 2; both graph revisions increment once. |
| SP-025 — cross-region quota charged at both endpoints | Submit canonical N0→N5 records at step 10 with regional quotas A=5,B=5; other G6-DEFAULT budgets unchanged. | Admit one edge, SynapseId(slot=4,generation=1). Region A and B incident counts each become 5 (one unit to each distinct endpoint region). Global synapse count becomes 5; N0 out-degree and N5 in-degree become 2; both graph revisions increment once. |
| SP-026 — prune then grow under final projected capacity | Start G6 at step 0 with `max_synapses=4`, regional quotas A=4,B=4, degree caps=2, `evaluation_window_steps=1`, `grace_windows=2`, `min_age_steps=0`, `cooldown_steps=100`, `max_prunes_per_step=2`; other evidence settings G6-DEFAULT. At step 1 after `drain_due(1)`, submit RetentionEvidence for S0 (provider 2, episode 1, all four score signals 0). At step 2 after `drain_due(2)`, submit a second zero-signal RetentionEvidence for S0 (provider 2, episode 2) and canonical N0→N5 formation records (provider 1, episodes 1/2/3, observed_step=2). | Step 1 records first low window; S0 remains and revisions are 11/10. At step 2 the second consecutive low window makes S0 eligible; one atomic projected batch removes S0 and adds N0→N5. Final synapse count=4 (4−1+1), A/B incident counts=4 each, N0 out-degree=1, N3 in-degree=0, N5 in-degree=2; all caps pass. Freed slot reused as SynapseId(slot=0,generation=2). mutation_revision advances once 12→13 and topology_revision once 10→11. S0 events are cancelled by normal batch semantics; unrelated events unchanged. Audit includes two RetentionEvidenceAccepted across the boundaries, three EvidenceAccepted, one CandidateAccepted, one SynapsePruned and one SynapseCreated; no BudgetDenied. Validate final projected topology, never a transient add-before-remove state. |

SP-021..SP-023 retain and retry a qualified candidate at the next boundary under ADR-024 §17.1; later budget release may permit growth without resubmitting evidence. SP-024/025 pin regional accounting: same-region edges charge one region once; cross-region edges charge each distinct endpoint region once.


## 15. Exact retention/pruning vectors SP-027..SP-036 (proposed)

All vectors start from fresh G6-RETENTION: G6 graph and RegionMap from §1, engine constructed at step 0 (all four live synapses seeded with score=keep_threshold=32,768, consecutive-low count=0, first_observed_step=last_observed_step=last_used_step=0), G6-DEFAULT pruning config from §1A, no M06 coordinator, no pending events, and empty audit log. Advance only by sequential `drain_due(1)..drain_due(step)`. Unless a row says otherwise, submit one RetentionEvidence per named live SynapseId at each evaluation boundary, provider_id=2, episode_id unique per edge and boundary, observed_step=current step, protected=false. Retention score uses the exact ADR formula with checked i128 intermediates and truncation toward zero. To create score 0 use all four signals=0; to create exactly 32,768 use weight=65,536, activity=65,536, predictive_utility=0, negative_feedback=0 under G6 weights (16,384,16,384,32,768,32,768). A positive-feedback record is explicitly identified below. RetentionEvidenceAccepted records preserve provider/episode and engine-computed record digest. Each boundary is atomic; only successful topology batches advance graph mutation/topology revisions.

| Vector | Exact steps / overrides | Exact result and state oracle |
|---|---|---|
| SP-027 — keep-threshold hysteresis reset | For S0, submit score=0 at step 200, then exactly 32,768 at step 250 using the signal tuple above. | Step 200 sets consecutive-low count=1. Step 250 score equal to keep_threshold resets it to 0; S0 remains. No SynapsePruned, no cooldown, no topology or allocator change. The step-250 accepted evidence becomes latest provenance/digest. |
| SP-028 — first low window grace | For S0 only, submit score=0 at step 200. | S0 score=0, consecutive-low count=1, age=200, no prune and no cooldown. Graph topology/allocator unchanged. Exactly one RetentionEvidenceAccepted; no SynapsePruned. |
| SP-029 — second low window prunes | For S0 only, submit score=0 at steps 200 and 250. | At step 250 count becomes 2; age=250>=100; no protection. S0 is pruned exactly once. One SynapsePruned with S0 and step-250 provider/episode/digest; cooldown expiry=350. Graph mutation and topology revisions each advance once for the single-edge batch; S1..S3 and their retention state remain unchanged. |
| SP-030 — minimum age blocks otherwise eligible prune | Override only `min_age_steps=251`. For S0, submit score=0 at steps 200 and 250. | At step 250 S0 has count=2 but age=250<251. S0 remains with count=2 and score=0; no SynapsePruned/cooldown; graph, allocator and revisions unchanged. A control at step 300 with a third zero record has age=300 and prunes S0. |
| SP-031 — explicit protection overrides low score | For S0, submit score=0/protected=false at step 200, then score=0/protected=true at step 250. | At step 250 count=2 but explicit protected=true blocks pruning regardless of age/score. S0 remains and snapshot state records protected=true. No SynapsePruned/cooldown; topology/allocator/revisions unchanged. Missing evidence later preserves protected=true; only a later accepted record with protected=false clears it. |
| SP-032 — positive feedback protection window | For S0, at step 100 submit RetentionEvidence with predictive_utility=65,536 and all other signals=0, protected=false. At steps 200 and 250 submit all-zero records, protected=false. | Positive feedback timestamp remains 100 through later neutral records. At step 250 score=0 and count=2, but age is sufficient and step−last_positive=150<=500, so S0 remains protected. No SynapsePruned/cooldown; topology/allocator/revisions unchanged. Construct this vector with `evaluation_window_steps=1` (the sole config override), so steps 100, 200, 250 and 601 are valid evaluation boundaries. At step 601, absent new positive feedback, the inclusive protection interval has ended (601−100=501); submit one zero-score record. The low-window count advances from 2 to 3 and S0 is pruned exactly once, with the step-601 provider/episode/digest as the pruning provenance. One cooldown entry is created with expiry=701; topology and mutation revisions each advance once. |
| SP-033 — post-prune cooldown blocks pair | First prune S0=N0→N3 at step 250 using score=0 at steps 200 and 250. Then submit canonical three-record formation evidence for N0→N3 at step 300 (provider 1, episodes 1/2/3, contributions +16,384/+16,384/+32,768; proposal on PredictiveImprovement). | Prune stores pair cooldown expiry=350. At step 300 candidate qualifies but emits CandidateRejected(CooldownActive), increments candidate_rejection_count once and removes candidate/evidence; no SynapseCreated, ID allocation or topology/revision change. Step 349 remains blocked. A fresh candidate with new episodes 4/5/6 at step 350 is allowed and creates SynapseId(slot=0,generation=2), proving admission at step >= expiry. |
| SP-034 — deterministic prune tie-break | For all S0..S3, submit score=0 at steps 200 and 250; keep default `max_prunes_per_step=2`. All four seeded last_used_step values remain 0. | All four are eligible with equal score and last-use step. Prune exactly S0 then S1 by ascending SynapseId; S2/S3 remain with count=2. Audit prune order is S0,S1; no dependence on map/hash iteration or insertion scheduling. |
| SP-035 — per-step prune cap and deterministic deferral | Override only `max_prunes_per_step=1`. Submit score=0 for all S0..S3 at steps 200 and 250; then submit score=0 for remaining S1..S3 at step 300. | Step 250 prunes only S0 (lowest SynapseId); S1..S3 remain eligible with count=2 and are deferred, not reset or rejected. Step 300 prunes only S1; S2/S3 remain. Each boundary emits one SynapsePruned, graph revisions advance once per successful boundary, and no boundary exceeds one prune. |
| SP-036 — inactivity without low retention evidence | Submit no RetentionEvidence at steps 50,100,150,200,250,300,350,400,450,500. | Missing records do not update scores, last_observed_step, provenance or consecutive-low counts. All four seeded scores remain 32,768 with count=0; elapsed time/inactivity alone cannot prune any edge. No RetentionEvidenceAccepted, SynapsePruned, cooldown, topology or allocator change. |

SP-027..SP-036 are exact proposed oracles, not executable tests. SP-030 uses the G6 default 50-step cadence; SP-032 sets `evaluation_window_steps=1` at engine construction so every listed evidence step is a valid boundary. All other SP-032 config values remain G6-DEFAULT. SP-033's cooldown rule is governed by ADR-024 §17.2. Literal event digests remain deferred under PV-45 until the canonical serializer is implemented and independently checked.


## 16. Exact atomic-batch, pending-event and allocator vectors SP-037..SP-052 (proposed)

### Shared rules and fixture baselines

- G6-BATCH is fresh G6 from §1/§1A at step 0 with four live edges S0..S3, no pending events, mutation_revision=10 and proposed topology_revision=10. All batch cases set expected_topology_revision=10 unless stated otherwise. M06 is absent (plasticity=None, plasticity_report=None) except where explicitly noted. Each error case changes only the named command or budget condition from this baseline.
- The proposed GraphStructuralBatch sorts removals by ascending SynapseId and additions by (source,target). It validates the full batch and final projected topology before any live mutation; removals are released in a staged clone of the current SlotAllocator, then additions allocate in sorted order. The prepare phase preflights both revision counters with checked addition. A successful non-empty commit advances mutation_revision and topology_revision exactly once, regardless of operation count. A rejected prepare leaves the graph, allocators, pending queue and both revisions unchanged. These are M07 proposals; the current main-branch graph still exposes only individual add/remove methods.
- Typed errors below use the proposed GraphStructuralBatchError variants from ADR-024 §18. Each rejection fixture contains one fault only, so it does not assume a global error-precedence order.

| Vector | Exact input / setup | Exact result and unchanged-state oracle |
|---|---|---|
| SP-037 — stale generation removal | Start G6-BATCH. First remove S0 through the existing single-edge API; this produces live S1..S3, mutation_revision=11, proposed topology_revision=11, and free slot0 at generation2. Then prepare a batch with expected_topology_revision=11 and removals [S0(slot0,generation1)]. | Return StaleSynapse. No second removal, allocator pop/release, pending-event change or revision increment. State remains exactly the post-setup graph: three synapses, free slot0 generation2, revisions 11/11. |
| SP-038 — duplicate removal command | Start G6-BATCH; prepare removals [S0,S0], no additions. | Return DuplicateRemoval. Graph remains four edges; allocator free list remains empty; pending queue remains empty; revisions remain 10/10. |
| SP-039 — duplicate ordered-pair additions | Start G6-BATCH; prepare two otherwise identical additions N0→N5, Excitatory, weight=0.5f64, delay=10 for the same ordered pair. | Return DuplicateAddition before allocation. No edge or SynapseId is created; allocator's next ID remains slot4 generation1; revisions remain 10/10. |
| SP-040 — remove/add same ordered pair | Start G6-BATCH; removals [S0]; additions [N0→N3, Excitatory, 0.5f64, delay=10]. | Return RemoveAddConflict. The batch does not treat a same-pair replacement as a legal way to evade duplicate-edge rules; S0 remains live and all state/revisions remain unchanged. |
| SP-041 — stale addition endpoint | Start G6-BATCH; add N6(slot6,generation1)→N5 with otherwise valid proposal fields. | Return StaleEndpoint. No allocator reservation or graph mutation; four original edges remain; revisions remain 10/10. |
| SP-042 — projected budget rejection | Run three independent G6-BATCH subcases, each adding only N0→N5: (a) max_synapses=4 with other caps non-binding; (b) max_synapses=8 but both region incident quotas remain A=4/B=4; (c) max_out_degree=1 with other caps non-binding. | (a) returns BudgetExceeded(GlobalSynapseBudget); (b) returns BudgetExceeded(RegionSynapseBudget); (c) returns BudgetExceeded(OutDegreeBudget). Every subcase rejects against the complete projected topology before allocator reservation. The original four edges, empty pending queue, allocator and revisions 10/10 are unchanged. |
| SP-043 — successful mixed remove/add | Start G6-BATCH; removals [S0]; additions [N0→N5, Excitatory, 0.5f64, delay=10]. | Prepare succeeds and predicted report names S0 removed and N0→N5 added as SynapseId(slot0,generation2). Commit leaves S1..S3 plus the new edge (four total); mutation_revision=11 and topology_revision=11 (one increment each, not per operation); allocator slot0 is occupied at generation2; pending queue remains empty. |
| SP-044 — stale topology revision | Start G6-BATCH; prepare removals [S0] with expected_topology_revision=9 while graph topology_revision=10. | Return TopologyRevisionMismatch. No allocator, topology, pending-event, M06 or M07 mutation; four edges remain; mutation_revision/topology_revision remain 10/10. |
| SP-045 — cancel events for all removed edges | Use G6-PENDING from §2 at step4: mutation_revision=22, topology_revision=10, pending event IDs 1..8. Prepare removals [S0,S1,S2], no additions. | Commit removes exactly S0/S1/S2 and returns cancelled event IDs [1,2,3,5] (four total). One successful batch advances mutation_revision to23 and topology_revision to11. S3 remains live; four pending events remain. |
| SP-046 — preserve unrelated pending events | Same SP-045 batch. | Pending events [4,6,7,8] remain unchanged in every field: all reference S3=N3→N0, Excitatory captured signed current +0.5 nA, with emitted steps 1/2/3/4 and delivery steps 11/12/13/14 respectively. No unrelated event is rewritten, renumbered or cancelled. |
| SP-047 — cancellation output uses event-ID order | Start G6 with S0 delay overridden to20 and S1 delay overridden to1 (S2/S3 remain10). Drain step1, schedule N0 at step1 (event1 due21); drain step2, schedule N1 at step2 (event2 due3). At step2 prepare removals [S0,S1]. | The pending map's delivery order is event2 then event1, but the batch's cancelled_events report is sorted by ascending event ID [1,2]. Both are cancelled once; no pending events remain; the successful batch increments mutation/topology revisions once each (pre-batch revisions14/10, post-batch15/11). |
| SP-048 — staged-state failure drops prepared batch | Use the G6-PENDING schedule through step4, producing pending event IDs 1..8 and graph revisions 22/10. M07 config overrides G6-DEFAULT with max_synapses=4, evaluation_window_steps=1 and min_age_steps=0; M06 is absent. At step3 submit the three canonical N0→N5 formation records (provider1, episodes1/2/3, observed_step=3, confidence=5,000bp, adjusted contributions +16,384/+16,384/+32,768; proposal on PredictiveImprovement) plus zero-score RetentionEvidence for S0 (provider2, episode1, observed_step=3, last_used_step=0, protected=false). The candidate qualifies but is retained with BudgetDenied(GlobalSynapseBudget); S0 low-window count becomes1. The step3 audit contains exactly EvidenceAccepted×3, RetentionEvidenceAccepted(S0), CandidateAccepted and BudgetDenied, sequences1..6, next_event_sequence=7, dropped_event_count=0; record-event order is formation evidence, retention evidence, then candidate decisions. At step4 submit zero-score RetentionEvidence for S0 (provider2, episode2, observed_step=4, last_used_step=0, protected=false). Count becomes2 and age4 satisfies min_age_steps=0; retry of the retained candidate plus prune yields the projected mixed batch (remove S0, add N0→N5). Inject a test-only failure while constructing the staged M07 candidate/retention/audit replacement after graph prepare but before prepared-plan commit. | The prepared graph plan is dropped. Return the injected staging error; S0 and all other original synapses remain; pending events 1..8 remain unchanged; no SynapseId slot is allocated/released; graph revisions remain 22/10; the candidate, retention count/provenance, audit sequence/drop counter and cumulative counters equal their exact pre-boundary snapshots. This is a test-only failure seam, not a production API. M06 staging rollback is additionally covered by SP-143. |
| SP-049 — freed ID slot reused with next generation | Use the successful SP-043 setup and batch. | The removed S0 (slot0,generation1) is never reused as the same ID; the added N0→N5 receives (slot0,generation2). The old and new SynapseIds compare unequal; allocator slot count remains4. |
| SP-050 — old handle remains stale after reuse | Continue from SP-043 committed graph. Query old S0 (slot0,generation1) and new N0→N5 (slot0,generation2). | Old handle returns StaleSynapseId(S0); new handle resolves to the exact N0→N5 synapse. Neither query mutates graph or revisions (11/11). |
| SP-051 — generation overflow retires slot | Isolated SlotAllocator test fixture: allocate slot0 generation1; use the existing #[cfg(test)] set_generation_for_test seam to set the occupied slot generation to u32::MAX; release (slot0,u32::MAX), then allocate once. | Release succeeds and permanently retires slot0; next allocation is (slot1,generation1), never a wrapped generation or reused slot0. This pins the existing allocator's no-generation-wrap behavior without mutating production graph state. |
| SP-052 — multiple freed slots allocate in deterministic LIFO order | Start G6-BATCH; removals [S0(slot0),S1(slot1)]; additions sorted as [N0→N5, N1→N3]. | Staged releases push free slots in removal order, producing free stack [0,1]; allocator pop gives slot1 generation2 to first addition N0→N5, then slot0 generation2 to N1→N3. Final graph has four synapses, no duplicate pairs, and both revisions advance once from10 to11. |

SP-037..SP-052 are proposed documentary oracles, not executable tests. SP-045/046 reuse the exact eight-event G6-PENDING schedule in §2; SP-047 deliberately reverses event-ID versus delivery-step order; SP-051 follows the existing SlotAllocator generation-retirement contract in src/graph/ids.rs. The current main source has no GraphStructuralBatch or topology_revision API; these are future M07 contracts, not implemented behavior. Literal event digests remain deferred under PV-45 until the canonical serializer is implemented and independently checked.


## 17. Exact snapshot persistence and v4 migration vectors SP-053..SP-060, SP-133 (proposed)

### Shared G6-SNAPSHOT baseline and v4 contract

- G6-SNAPSHOT is G6 from §1/§1A advanced by drain_due(1)..drain_due(10): current_step=10, six live neurons N0..N5, four live synapses S0..S3, mutation_revision=20, proposed topology_revision=10, no pending events, no LIF model records, and no M06 coordinator unless a subcase explicitly supplies one. Core instance name is m07-snapshot; generation is1 unless stated otherwise.
- v4 payload shape is the v3 shape plus structural_plasticity: Option<StructuralPlasticitySnapshot>. The v3→v4 migration writes None; a v4 payload with no M07 state serializes the field as null. RestoredNetwork returns an optional restored M07 engine after graph/allocator and M06 restore. The engine binds a new graph identity token and restored graph topology revision; identity tokens and process-local revisions are never serialized.
- The existing v1 writer and v1→v2 / v2→v3 intermediate bytes remain byte-for-byte compatible. The v2→v3 migration uses a dedicated v3 writer after v4 becomes current. All envelopes below have valid magic, format/schema headers, declared lengths and SHA-256 checksums.

| Vector | Exact input / setup | Exact result and state oracle |
|---|---|---|
| SP-053 — legacy decode and v3→v4 migration | Build semantically identical G6-SNAPSHOT envelopes in schema v1 using the public legacy encode() writer, schema v2 using the internal frozen v2 fixture writer, and schema v3 using the frozen v3 writer. Directly decode each with default limits; then call migrate_to_current on each source. Also decode an already-v4 control. | Direct v1/v2/v3 decode remains supported and yields generation1, step10, six neurons, four synapses, no pending events and no M07 engine. Migration targets schema4 with structural state None. Applied migration IDs are: v1 = [m05-003-v1-to-v2, m06-003-v2-to-v3, m07-001-v3-to-v4]; v2 = [m06-003-v2-to-v3, m07-001-v3-to-v4]; v3 = [m07-001-v3-to-v4]. v4 is returned unchanged with an empty migration list. The legacy v1 bytes and the v1→v2 and v2→v3 intermediate outputs match their pre-M07 golden fixtures byte-for-byte; v2→v3 must not accidentally call the new v4 current writer. |
| SP-054 — v4 absent structural state | Encode G6-SNAPSHOT as v4 with no M06 and structural_plasticity=None; the v4 JSON field is explicit null. Decode, then encode the restored state again at the same generation. | Decode returns structural_plasticity=None; no enabled engine, implicit thresholds, candidate map or retention defaults are created. Graph, allocator and LIF state round-trip exactly; the canonical v4 payload bytes are stable on re-encode. |
| SP-055 — v4 mid-window candidate, retention and audit round-trip | Start from G6-SNAPSHOT. Construct the M07 engine at graph step0 with region map N0/N1/N2→A and N3/N4/N5→B. Seed exactly four RetentionSnapshots S0..S3, each score=keep_threshold=32,768, below-count=0, first/last-observed/last-used=0, protected=false and no positive-feedback/provenance. At step10 submit two N0→N5 records from provider1: episodes1 and2, both RepeatedAssociation, raw score+32,768, confidence5,000bp, no proposal. Candidate state is evidence_count=2, distinct_episode_count=2, aggregate_score=32,768, first/last step10, proposal=None. Cooldown map is empty. Audit has exactly EvidenceAccepted sequences1/2 at step10, pre-batch graph revisions20/10, policy_version=1, provider1, episodes1/2, sourceN0,targetN5, reason AcceptedEvidence, cancelled_event_count=0; next_event_sequence=3, dropped_event_count=0; all cumulative counters are0. | v4 encode/decode preserves the full structural DTO exactly, including all four retention entries, sorted evidence and audit; cooldown map remains empty. Two independent decodes/restores bind distinct fresh graph identity tokens but each engine binds its own restored graph. Advance both restored graphs with drain_due(11), then submit the same third N0→N5 PredictiveImprovement record (provider1, episode3, raw+65,536, confidence5,000bp, Excitatory proposal weight0.5, delay10). Both copies recompute aggregate score65,536 and three distinct episodes with one positive-value episode, create N0→N5 as SynapseId(slot4,generation1), and produce identical graph snapshots, allocator state, M07 snapshot and audit digest. Each restored graph starts process-local revisions0/0; after drain and one topology commit the expected revisions are mutation2/topology1. |
| SP-056 — candidate array preflight | Use a valid-checksum v4 envelope with two candidate DTO entries. Lower only max_structural_candidates to1; all other limits remain default and the payload is below max_payload_bytes. | Return ResourceLimitExceeded("M07 candidate count") during streaming preflight, before typed SnapshotPayloadV4/candidate Vec construction. The test-only typed-allocation sentinel remains untouched. |
| SP-057 — nested and total evidence preflight | Subcase A: one candidate has two nested evidence records; lower max_evidence_per_candidate to1. Subcase B: two candidates each have two records (four total); leave per-candidate limit64 and lower max_total_structural_evidence to3. | A returns ResourceLimitExceeded("M07 per-candidate evidence count"); B returns ResourceLimitExceeded("M07 total evidence count"). Both reject before typed candidate/evidence Vec allocation; the other subcase's limit is not the reported cause. |
| SP-058 — structural audit preflight | Use a valid-checksum v4 envelope with two structural audit events and lower max_structural_events to1. | Return ResourceLimitExceeded("M07 structural event count") before typed audit Vec allocation; allocation sentinel remains untouched. |
| SP-059 — region and region-budget map preflight | Three independent v4 payload probes with max_region_entries=5: (a) six region-map entries; (b) six max-neurons-per-region map entries; (c) six max-incident-synapses-per-region map entries. Keep all earlier-precedence array counts within limits in each probe. | (a) returns ResourceLimitExceeded("M07 region-map entry count"); (b) returns ResourceLimitExceeded("M07 max-neurons-per-region entry count"); (c) returns ResourceLimitExceeded("M07 max-incident-synapses-per-region entry count"), each before typed map allocation. The three counters are independently checked against the same hard ceiling; map/object key order cannot change the reported first failure. SNP-ALLOC-007/008 additionally pin exact-at-limit acceptance and key-order-independent precedence. |
| SP-060 — SnapshotStore round-trip after structural commit | Start from the exact successful SP-026 post-commit state at step2: four synapses S1/S2/S3 plus N0→N5 SynapseId(slot0,generation2); mutation_revision=13, topology_revision=11, no pending events; cooldown N0→N3 expires102; no candidates; retention entries exactly S1/S2/S3/new edge; audit sequences1..8, next_event_sequence=9, dropped=0; exact event order is seq1 step1 RetentionEvidenceAccepted(S0), seq2..4 step2 EvidenceAccepted(episodes1/2/3), seq5 step2 RetentionEvidenceAccepted(S0), seq6 CandidateAccepted, seq7 SynapsePruned(S0), seq8 SynapseCreated(N0→N5); cumulative growth=1, prune=1 and all other counters=0. Save through the proposed M07-aware SnapshotStore v4 path in a fresh temporary directory. | First save commits generation1 to slotA. Load selects slotA and restores graph/allocator plus exact M07 policy, region map, retention, cooldown, audit and counters; the M07 engine binds the restored graph's fresh identity and topology revision0 while historical audit revisions remain unchanged. A second save with the existing test-only before_replace failpoint returns an I/O error; slotA remains the only valid generation and a subsequent load returns generation1 with identical structural state. SnapshotStore load/recovery uses the same SnapshotCodec preflight and configured limits as direct decode. |
| SP-133 — exact retention-state coverage | Start from G6-SNAPSHOT with exactly one RetentionSnapshot for each live S0..S3. Test three independently malformed snapshots: omit S3; duplicate S2; replace S3 with stale SynapseId(slot4,generation1). | Exact coverage succeeds only for the baseline. Missing, duplicate or stale retention references reject M07 restore after typed decode; no engine is returned or bound to the graph. Historical SynapseIds inside audit records are not subject to this live-retention rule. |

SP-053..SP-060 and SP-133 are proposed documentary oracles, not executable tests. SNP-ALLOC-001..010 in §10 separately pin aggregate charge arithmetic, every persisted collection ceiling, fixed error precedence, direct decode/migration/Store equivalence and encode preflight before DTO cloning. The current main branch remains schema v3 and has no M07 snapshot DTO/restore path; these vectors describe the proposed v4 contract only.


## 18. Exact structural audit vectors SP-061..SP-066 (proposed)

### Shared audit fixture rules

- Use StructuralAuditSnapshot with positive capacity, strictly increasing event sequences, next_event_sequence greater than every retained sequence, and dropped_event_count = next_event_sequence - 1 - events.len(). Empty log state is next_event_sequence=1 and dropped_event_count=0.
- Event order within one boundary is: formation EvidenceAccepted/EvidenceRejected in canonical evidence order; RetentionEvidenceAccepted in ascending SynapseId; candidate decisions in ordered-pair order; SynapsePruned in ascending SynapseId; SynapseCreated in ordered-pair order.
- All vectors below are documentary oracles. The stable StructuralReasonCode numeric table is the one in ADR-024 §18; code43 DropCounterOverflow is defensive/unreachable for valid state as pinned by SP-065.

| Vector | Exact input / setup | Exact result and state oracle |
|---|---|---|
| SP-061 — cross-kind audit event order | Use the exact SP-026 two-boundary fixture. Step1 emits RetentionEvidenceAccepted(S0). At step2 submit the canonical N0→N5 formation records (episodes1/2/3) and the second zero-score RetentionEvidence for S0; the projected batch prunes S0 and creates N0→N5. | Audit order is exactly: seq1 step1 RetentionEvidenceAccepted(S0); seq2..4 step2 EvidenceAccepted episodes1/2/3 in canonical evidence order; seq5 step2 RetentionEvidenceAccepted(S0); seq6 CandidateAccepted(N0→N5); seq7 SynapsePruned(S0); seq8 SynapseCreated(N0→N5). Evidence/retention/candidate events carry pre-batch graph revisions12/10; prune/create events carry post-batch revisions13/11. No event-kind interleaving depends on map iteration. |
| SP-062 — stable numeric reason/event codes | Serialize and deserialize every StructuralReasonCode variant using the stable explicit 1..=46 table in ADR-024 §18, and every StructuralEventKind using explicit codes0..=11. Include reason code43 DropCounterOverflow as reserved defensive code. | Every variant round-trips to its exact specified numeric code independent of Rust enum layout or declaration repr. Unknown reason codes0 and47 and unknown event-kind codes12 and255 reject as invalid audit data; no transmutation or compiler discriminant is used. |
| SP-063 — audit FIFO eviction and whole-batch capacity preflight | Case A: capacity=3, retained audit sequences1/2/3, next_event_sequence=4, dropped=0. At step10 submit one valid below-confidence formation record (provider1, episode4, N0→N5, raw+65,536, confidence4,999bp) and one valid keep-score RetentionEvidence for S0 (provider2, episode4, score32,768). Case B: capacity=1, one retained event seq1, next=2, dropped=0; submit the same two-record boundary. | A emits EvidenceRejected then RetentionEvidenceAccepted, assigns seq4/5, evicts only old seq1/2 after capacity preflight, retains [3,4,5], sets next_event_sequence=6 and dropped_event_count=2. B returns AuditBatchExceedsCapacity because batch count2 exceeds capacity1; no old event is evicted, no new event is appended, and graph/M07/retention/audit/counters remain exactly unchanged. |
| SP-064 — event sequence overflow | Valid audit state: capacity=64, events=[], next_event_sequence=u64::MAX, dropped_event_count=u64::MAX−1. At step10 submit one valid below-confidence N0→N5 record that would emit one EvidenceRejected event. | Return SequenceOverflow before any audit FIFO eviction or graph/M07 commit. The empty audit, next sequence and dropped count remain unchanged; no sequence wraps to0. |
| SP-065 — dropped-counter overflow is unreachable for valid state | Valid near-boundary state: capacity=1, retained event seq=u64::MAX−2, next_event_sequence=u64::MAX−1, dropped_event_count=u64::MAX−3. Submit one boundary that emits one EvidenceRejected event, then a second boundary that would emit another. Also attempt to restore a forged snapshot with next_event_sequence=2, one event and dropped_event_count=u64::MAX. | First boundary evicts the old event, appends seq=u64::MAX−1, advances next_event_sequence to u64::MAX and dropped_event_count to u64::MAX−2 without overflow. Second boundary returns SequenceOverflow before eviction; dropped count remains u64::MAX−2. The forged snapshot rejects because it violates dropped_event_count = next_event_sequence−1−events.len(). Therefore DropCounterOverflow cannot occur from a valid restored/runtime state; code43 remains defensive only for impossible internal corruption. |
| SP-066 — M06 current-step event aggregation | At step10 supply a valid PlasticityStepReport: mode=StdpOnly, stdp=Some(step10, enabled=true, spike_count=2, trace_count=4, weight_updates=[S0 0.5→0.6 delta+0.1, S1 0.5→0.4 delta−0.1]), hebbian=None, homeostasis=None, committed_weight_updates=2. appended_events contains exactly LearningEvent(seq9,step10,Stdp,S0,0.5→0.6,StdpPotentiation) and LearningEvent(seq10,step10,Stdp,S1,0.5→0.4,StdpDepression). The coordinator's historical event log also contains sequences1..8, which are not in appended_events. | StructuralStepReport reports potentiation_count=1 and depression_count=1 from appended_events only, not the historical M06 log. M07 does not append duplicate StructuralEvents for the two M06 LearningEvents; M06 event history remains owned by the M06 coordinator. |



## 19. Exact M06 report and structural-audit replay vectors SP-067..SP-070 (proposed)

### Shared report/audit fixture rules

- M06 LearningEventLog uses the source-defined fixed-capacity FIFO. PlasticityStepReport.appended_events is the complete newly committed batch returned by append_batch, even when the bounded historical FIFO evicts older entries or earlier entries from that same batch.
- Potentiation reasons are StdpPotentiation, HebbianCoActivityPotentiation, and HomeostasisBelowTargetPotentiation. Depression reasons are StdpDepression, HebbianPostOnlyDepression, and HomeostasisAboveTargetDepression. Count each event by its typed reason, not by rule name, weight delta recomputation, historical log contents, or the optional per-rule report vectors.
- Structural audit export/import uses the exact structural-audit family byte format in M07-001-benchmark-spec.md §3 and the event validation contract in that section. Literal SHA-256 golden values remain deferred until the first accepted implementation.

| Vector | Exact input / setup | Exact result and state oracle |
|---|---|---|
| SP-067 — combined M06 rule aggregation | At step10 supply a Combined-mode PlasticityStepReport with committed_weight_updates=6; each of stdp/hebbian/homeostasis reports contains exactly two actual weight updates. appended_events is exactly six events, all at step10, in M06 canonical (rule,SynapseId) order: seq11 Stdp/S0 0.5→0.6 StdpPotentiation; seq12 Stdp/S1 0.5→0.4 StdpDepression; seq13 Hebbian/S2 0.5→0.6 HebbianCoActivityPotentiation; seq14 Hebbian/S3 0.5→0.4 HebbianPostOnlyDepression; seq15 Homeostasis/S4 0.5→0.6 HomeostasisBelowTargetPotentiation; seq16 Homeostasis/S5 0.5→0.4 HomeostasisAboveTargetDepression. The historical M06 log contains only earlier sequences1..10. | StructuralStepReport has potentiation_count=3 and depression_count=3. It does not count historical sequences1..10, does not infer counts from graph weight deltas, and does not append duplicate M07 structural events for any of the six M06 weight changes. |
| SP-068 — M06 FIFO loss does not lose current-step counts | M06 event-log capacity=3; before step20 it contains sequences1/2, next_sequence=3, dropped_count=0. Append five valid weight-change drafts at step20; canonical sort yields seq3 Stdp/S0 potentiation, seq4 Stdp/S1 depression, seq5 Hebbian/S2 potentiation, seq6 Hebbian/S3 depression, seq7 Homeostasis/S4 potentiation. | PlasticityStepReport.appended_events contains all five events seq3..7. Historical FIFO retains only seq5..7, next_sequence=8, dropped_count=4. M07 counts potentiation_count=3 and depression_count=2 from the full appended batch, not the three retained FIFO events; historical evictions do not affect M07 counters or structural audit. |
| SP-069 — StructuralEvent wire/serde field preservation | Build one StructuralEvent for each of the 12 event-kind codes0..11, sequence1..12, step100..111, mutation revision500..511, topology revision200..211, policy_version7, with event-specific reason/Option shapes exactly as ADR-024 §18 specifies: kind0 reason1; kind1 reason2; kind2 reason3; kind3 reason7; kind4 reason13; kind5 reason14; kind6 reason4; kind7 reason5; kind8 reason19; kind9 reason23; kind10 reason24; kind11 reason8. Set cancelled_event_count=0 for every kind except SynapsePruned (kind7), where use 3. Populate provider/episode only for kinds0,1,7,11; source/target for every kind except kind1; synapse_id only for kinds1,6,7; evidence_digest=Some([0xA5;32]) for every current kind. Serialize each event to JSON and deserialize it; separately encode it with the canonical wire format. Include both Some and None for provider_id, episode_id, source, target and synapse_id across the 12-event set. Do not require a None evidence_digest case: all 12 currently defined event kinds require Some, and the Option wrapper is reserved for future schema evolution. | Every JSON round-trip preserves every field exactly. Canonical bytes match ADR declaration order and fixed widths: kind u8, reason u16, revisions u128, IDs as slot/generation u32 pairs, digests 32 bytes, cancellation count u32, and explicit one-byte Option tags. The exact reason and Option matrix above is accepted; changing kind3 to reason13, using a nonzero cancellation count on a non-prune event, omitting a required provenance/ID/digest field, or supplying a forbidden field rejects. Unknown kind codes12/255 and reason codes0/47 reject. Retained-log import also rejects gaps, duplicates, reordered sequences and a suffix inconsistent with dropped_event_count/next_event_sequence. |
| SP-070 — deterministic audit export/import and replay | Use the exact eight-event SP-061 G6-AUDIT result (capacity64, events seq1..8, next_event_sequence=9, dropped_event_count=0). From 20 fresh independently constructed G6 graphs/engines, execute the same two-boundary input stream, export the structural-audit family bytes, import into a fresh audit snapshot, then continue each restored engine with the same next valid boundary. | All 20 exports are byte-identical; all 20 structural-audit family SHA-256 digests match; import preserves all eight event records and counters; continuation produces identical event sequences, graph/candidate/retention state and final M07-DIGEST-v1 digest. Reordered events, one changed reason code, one truncated event and unknown enum codes reject import. Ubuntu and Windows runs must produce identical bytes/digests. No literal golden digest is claimed before an accepted implementation. |

SP-067..SP-070 are proposed documentary oracles, not executable tests. SP-067/068 are grounded in src/plasticity/event_log.rs and src/plasticity/coordinator.rs; SP-069/070 specify future M07 behavior only. Current main has no M07 StructuralEvent type or audit export/import implementation.
