# M07-001 Structural Plasticity — Proposed Benchmark and Stress Protocol

- Status: DRAFT / NOT FROZEN
- Task: M07-001
- Related proposal: ADR-024 (Proposed), M07-001 reference-vector inventory.

## 1. Goals

Measure deterministic bounded topology change, candidate-processing cost, pruning behavior, memory growth and false-connection control. This is not a hardware-independent throughput SLA.

## 2. Proposed workloads

- Sparse low-churn: mostly rejected candidates, a small stable set of confirmed edges.
- Sparse generation: submit a bounded candidate-pair stream over a large fixed population; instrument candidate visits and prove no O(V²) all-pairs enumeration or dense matrix allocation.
- Growth burst: many qualified candidates competing for global, per-node and regional budgets; cross-region edges consume one quota unit in each distinct endpoint region (same-region once).
- Prune/retain mix: low-value edges, rare-but-useful edges and protected edges evaluated over multiple windows.
- Pending-event churn: structural removals while the graph contains delayed events, proving cancellation remains bounded and deterministic.
- Snapshot continuation: capture/restore candidate windows and structural audit state, then compare subsequent topology and events.
- Snapshot resource boundary: exercise proposed caps of 1m candidates, 1m total evidence, 64 evidence/candidate, 1m structural events, 1m cooldown entries, 10m region entries, 100m retention entries and 4,096 batch operations under the existing 512 MiB payload limit; all arrays preflight before allocation.
- Labelled confusion-matrix fixture: 1,000 positive candidates each have three distinct episodes including one positive PredictiveImprovement; 1,000 negative candidates each have three RepeatedAssociation episodes and no PredictiveImprovement/TaskFeedback. All raw scores=32,768 and confidence=10,000bp, so both classes reach score=98,304; only positive candidates pass the corroboration gate. Configure max_candidates=2,000, max_evidence_per_candidate=3, max_total_evidence=6,000, max_evidence_records_per_step=6,000 and audit capacity=10,000. Emit one EvidenceAccepted per evidence record, one CandidateAccepted and one SynapseCreated per positive, and one CandidateRejected per negative; expected audit events=9,000, next_event_sequence=9,001, dropped_event_count=0. Expected TP=1,000, FN=0, FP=0, TN=1,000; FPR=FP/(FP+TN)=0/1,000 and FDP=FP/(FP+TP)=0/1,000. Record labels and per-candidate outcomes, not only aggregate rates.
- Canonical stress fixture (exactly 100,000 committed topology operations):
  - Initial graph: 1,000 neurons, ten regions of 100 consecutive neuron IDs each, and 100 baseline edges `(s, (s+100) mod 1,000)` for source IDs 0..99.
  - Candidate pair stream: for `i=0..49,999`, `source=i mod 1,000`, `offset=1+floor(i/1,000)`, `target=(source+offset) mod 1,000`. This yields 50,000 unique directed non-self pairs, with exactly 50 candidate out-pairs and 50 candidate in-pairs per neuron; no candidate pair overlaps a baseline edge.
  - Each candidate i receives episode IDs `3*i+1`, `3*i+2`, `3*i+3` from provider 1 at its growth boundary: two RepeatedAssociation records and one positive PredictiveImprovement record; each raw score=32,768, confidence=10,000bp. Thus each candidate score is exactly 98,304 before formation; each provider/episode pair is unique. SynapseProposal is Excitatory, initial_weight_na=0.5f64, delay_steps=1; baseline edges also use 0.5f64 and delay 1. WeightBounds min_na=0.0,max_na=1.0 f64, max_delay_steps=1. Evidence window=3 steps, decay window=3 steps, TTL=3 steps, decay=65,536, minimum distinct episodes=3, minimum positive value episodes=1, formation threshold=65,536. Candidate is removed from the candidate map after successful growth.
  - Schedule pair i at base step `3*i+1`: call `drain_due(step)` (empty queue) before each boundary; at base step commit growth, at base+1 submit its first low-retention evaluation, and at base+2 submit its second low-retention evaluation and commit prune. The graph runs steps 1..150,000, exactly 150,000 drain_due calls. Each RetentionEvidence uses provider 2, episode IDs `100,000,000+2*i+1` and `100,000,000+2*i+2`, whose SHA-256 digest is computed by the engine from the canonical normalized record. Retention signals are all zero; positive weights=(32,768,16,384,16,384), negative penalty weight=65,536, prune threshold=16,384, keep threshold=32,768, evaluation window=1, grace windows=2, minimum observed age=2, feedback protection window=0. The new edge's first_observed_step is its creation step.
  - Budgets: max live neurons=1,000; per-region neurons=100; max in/out degree=64; global synapses=101; each region incident quota=1,000; max batch operations=1; max prunes per step=1; max delay=1; WeightBounds=[0.0,1.0]; cycle policy=Allow; max_cycle_visits=0. Candidate/evidence caps are max_candidates=1, max_evidence_per_candidate=3, max_total_evidence=3 and max_evidence_records_per_step=3; max_retention_records_per_step=1. Structural audit capacity=1,000,000; initial next_event_sequence=1 and dropped_event_count=0. Emit three EvidenceAccepted events, one CandidateAccepted, one SynapseCreated, two RetentionEvidenceAccepted and one SynapsePruned per candidate; expected final event count=400,000, next_event_sequence=400,001 and dropped_event_count=0. Baseline edges have no retention input and therefore are not evaluated/pruned.
  - Expected result: exactly 50,000 successful growth commits and 50,000 successful prune commits (100,000 total); exactly 50,000 candidates accepted; 150,000 formation-evidence records and 100,000 retention-evidence records consumed; final topology equals the initial topology; final candidate state is empty; retention state contains exactly the 100 baseline synapses seeded at step 0 (keep_threshold score, zero grace count, no evidence provenance); cooldown state is empty. peak live synapses=101; max candidate out/in degree=51 including baseline edges; final counters growth=50,000, prune=50,000, candidate_rejection=0, budget_denial=0, potentiation=0, depression=0, cancelled_event=0; The synapse allocator ends with slots 0..99 occupied at generation 1 and slot 100 free at generation 50,001 (LIFO free list [100]); neuron allocator is unchanged. no budget violation, duplicate, stale ID, pending-event leak or audit overflow. Initial graph construction (1,000 neurons + 100 baseline synapses) leaves mutation_revision=1,100 and topology_revision=1,100. The 150,000 empty drain_due calls advance mutation_revision by 150,000; the 100,000 structural batches advance mutation_revision by another 100,000 and topology_revision by exactly 100,000. Final mutation_revision=251,100 and topology_revision=101,100; each batch advances both once. Each replay executes 150,000 simulation steps and ends at current_step=150,000. No spikes are scheduled, so next_event_id remains 1 and the pending queue remains empty.
  - Run the complete fixture 20 times from fresh state. All 20 final topology, allocator, pending-event, candidate, retention, audit and counter digests must match; Ubuntu and Windows digests must match exactly. Wall-clock and RSS are reported, not universal pass/fail thresholds.


## 3. Determinism

Run the same canonical initial graph and evidence stream 20 times from fresh state. Compare topology hash, candidate outcomes, counters, structural events, pending-event state and final budget usage. Cross-platform runs must produce identical canonical digests. Hash serialization uses SHA-256 over the versioned `M07-DIGEST-v1` canonical byte stream; no HashMap iteration order or debug-string serialization.
- Fixed-width values are little-endian: NeuronId/SynapseId = slot u32 then generation u32; RegionId/policy_version u32; Snapshot/schema version and u16 fields use u16; SimStep/EvidenceProviderId/EvidenceEpisodeId/counters/sequence u64; Q16_16 i64; mutation/topology revisions u128; lengths u64; bool is one byte (0/1); f64 values are serialized as `to_bits().to_le_bytes()`.
- Enum variants use the explicitly assigned stable u8/u16 discriminants frozen in ADR-024; Option uses tag 0=None / 1=Some followed by payload; each Vec is prefixed with u64 element count.
- Ordered collections serialize in BTreeMap/BTreeSet order; synapses sort by SynapseId; pending events sort by (delivery_step,event_id); structural events sort by sequence; candidates/cooldowns sort by ordered pair; retention sorts by SynapseId.
- Required digest families in fixed order: topology (neuron IDs + complete synapse records + graph current_step), allocator (slot generations/occupied/retired/free lists), pending events (including next_event_id), policy/config (policy_version + complete config + sorted RegionMap), candidate/evidence, retention/cooldown, structural audit, counters, and M06 plasticity state when present. Final-state digest is SHA-256 over the ordered family tags and family digests; absent M06 state uses an explicit None tag.
- The stress fixture's exact expected counts/state are normative. Golden SHA-256 values are generated by the first accepted implementation and committed as read-only test fixtures; all 20 replays and both OS targets must match those pinned values thereafter.

## 4. Measurements

Record OS, CPU, architecture, Rust/Cargo versions, fixture sizes, candidate count, accepted/rejected operations, growth/prune counts, false-connection rate, p50/p95 latency, throughput and peak RSS. Report maximum observed global, regional and per-neuron degree usage. All counters and digests must be emitted by the benchmark harness, not copied manually.

## 5. Additional review workloads

- Fixed-population budget boundary: validate global and per-region neuron ceilings, complete region mapping and stale mapping rejection without a dense graph scan.
- Topology policy: compare self-loop/cycle allowed and rejected modes; report visited-node/edge counts and enforce a deterministic cycle-search work cap.
- STDP trace reconciliation: prune and recreate a slot with a new generation, then run M06 and snapshot/restore; no stale trace may remain and unaffected traces must be identical.
- Continuation boundary: attempt structural commit with an outstanding activation continuation and verify typed retryable rejection with no mutation.
- Audit aggregation: report M06 potentiation/depression separately from M07 growth/prune events, proving no duplicate counts or log records.

- Batch cancellation complexity: compare batched removal against a fixture with many pending events and many removed synapses; assert one queue traversal, exact cancellation count/order, unchanged unrelated events and bounded report memory.
- Graph revision semantics: assert exactly one mutation-revision increment for a successful multi-edge batch and zero for every rejected batch.
- STDP restore boundary: snapshot after edge prune/growth and restore enabled/disabled STDP coordinator states; compare exact trace IDs and replay digests.

- Graph-instance binding: replay a candidate state against a different graph with coincident slot/generation IDs and verify rejection; restore the snapshot against its restored graph and verify deterministic continuation.
- Immediate post-growth persistence: after adding an edge with initialized STDP, encode/decode before another STDP call; compare exact trace IDs, zero trace values, last_processed_step and subsequent replay digest.
- Audit trace completeness: emit and hash policy version, evidence source/episode IDs, graph revision, event sequence, step, affected IDs, reason codes and cancellation counts; verify export is bounded and deterministic.
## 6. Threshold policy

Hard correctness gates: budgets never exceeded, no duplicate/dangling/stale ID, atomic rollback, bounded candidate/evidence/audit/snapshot payloads and deterministic digest equality. Throughput and peak RSS remain informational until representative target hardware and scale goals are declared. Exact workload sizes and tolerances are not yet frozen.
