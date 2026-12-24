# M07-001 Canonical Fixture Definitions — Proposed

- Status: PROPOSED / NOT FROZEN; planning-only.
- Governing API/policy: `docs/decisions/ADR-024-structural-plasticity-policy.md`.
- Vector index: `docs/planning/M07-001-reference-vectors.md` (SP-001..SP-127).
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
- episode 3: PredictiveImprovement, raw score +65,536, confidence 5,000bp.

All records have observed_step=10. For this growth fixture, set per-region incident-synapse quota to 5 for A and B (G6 baseline uses 4); global synapse cap remains 8, in/out degree caps remain 2, max_delay_steps=1,000, WeightBounds=[0.0,1.0] f64, cycle policy=Allow. Proposal:
- polarity=Excitatory;
- initial_weight_na=0.5f64;
- delay_steps=10.

Expected confidence-adjusted contributions are +16,384, +16,384 and +32,768; aggregate score=65,536 exactly. With minimum distinct episodes=3, minimum positive value episodes=1 and formation threshold=65,536, the candidate qualifies at the inclusive threshold. Expected:
- three EvidenceAccepted events, one CandidateAccepted and one SynapseCreated;
- CandidateAccepted and SynapseCreated share the SHA-256 digest of the three records sorted by (observed_step,provider_id,episode_id,kind);
- each EvidenceAccepted has its own engine-computed record digest and provider/episode/source/target;
- new SynapseId is slot 4, generation 1 in the untouched G6 allocator;
- candidate is removed from the candidate map after committed growth;
- both graph revisions advance once after the graph batch; no M06 state changes if M06 is absent.

Negative controls:
- One RepeatedAssociation record cannot form an edge (insufficient distinct episodes).
- Three RepeatedAssociation records with the same raw scores/confidence aggregate to 49,152 and have no positive value corroboration; no edge is created.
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
- Feedback at step 100 with protection=500 protects through step 600 inclusive; step 601 is unprotected.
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
- one candidate (N0 -> N5) with the three G6-CANDIDATE evidence records;
- one RetentionSnapshot for S3 with a non-empty provider/episode/digest;
- one cooldown pair with a future expiry;
- two structural audit events with distinct sequence numbers and both graph revision fields;
- nonzero cumulative counters and the next event sequence.

Expected:
- v4 encode/decode preserves all structural state and digests;
- v3->v4 migration writes structural_plasticity=None;
- v1 historical writer and v1->v2->v3 migration remain byte-for-byte unchanged;
- preflight counts every structural array before typed Vec allocation and rejects over-limit count or payload >512 MiB;
- SnapshotStore write/restart/corrupt-primary fallback/restore uses the same SnapshotCodec limits and restores graph, allocator, M06, then M07 in dependency order;
- restored graph has a fresh existing Arc<u8> identity token and process-local revisions; M07 binds to that graph's current topology_revision; historical audit revisions remain unchanged.

## 8. Stress fixture and digest

The exact 50,000-pair / 100,000-operation schedule, 20 replay requirement, SHA-256 M07-DIGEST-v1 byte serialization, expected counters and event totals are defined in `docs/planning/M07-001-benchmark-spec.md`. That benchmark file is normative for the large fixture; this document defines the small shared fixture IDs and boundary oracles.

