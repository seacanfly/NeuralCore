# M07-001 Structural Plasticity — Proposed Reference-Vector Inventory

- Status: DRAFT / NOT FROZEN
- Governing proposal: docs/decisions/ADR-024-structural-plasticity-policy.md
- Task: M07-001

## Naming and mapping

These IDs are candidate names only. Freeze names, fixtures, values and expected outcomes only after Planning Gate review.

| Family | Candidate IDs | Required behavior |
|---|---|---|
| Configuration | SP-001..006 | Validate score ranges, windows, capacities, thresholds, cooldown and incompatible budget settings. |
| Candidate evidence | SP-007..014, SP-131, SP-136 | Reject one-shot co-activation; qualify repeated distinct episodes; deterministic decay, expiry, contradiction and provenance handling. |
| Candidate bounds | SP-015..018, SP-138 | Candidate cap, deterministic eviction/rejection, cooldown and duplicate candidate collapse. |
| Growth budgets | SP-019..026 | Global and per-region fixed-population neuron ceilings, per-neuron in/out degree caps, global/regional synapse quotas (cross-region edge counts in both endpoint regions), projected topology accounting and deterministic competition. |
| Pruning | SP-027..034, SP-129..130, SP-139 | Grace period, hysteresis, protection, rare-use retention, low-value pruning and stable tie-break. |
| Atomic mutation | SP-037..044, SP-140..144 | Stale IDs/endpoints, duplicate/conflicting commands, projected budget rejection, mixed-batch commit and exact rollback. |
| Pending events | SP-045..048, SP-089..090 | Multi-edge cancellation in one scan, unrelated-event preservation, stable cancellation ordering and prepared-plan rollback. |
| ID lifecycle | SP-049..052 | Generation-incremented reuse, stale-handle rejection, generation-overflow retirement and deterministic LIFO multi-slot allocation. |
| Persistence | SP-053..060, SP-133 | Snapshot mid-candidate window, restore replay, optional state, v1/v2/v3 decode, v3→v4 migration and preflight limits. |
| Structural audit | SP-061..066, SP-069..070, SP-132, SP-137 | Typed reason codes, FIFO cap, sequence/drop counters, overflow rollback, event serialization and deterministic audit export/replay. |
| M06 report aggregation / FIFO | SP-067..068 | Current-step potentiation/depression counts come from the complete appended-event batch, independently of unique committed SynapseIds and historical FIFO eviction. |
| Deterministic audit replay | SP-070, SP-078 | 20-run structural-audit replay and 20-run full stress-workload replay; these are distinct scopes. |
| Stress workload / resource invariants | SP-071..072, SP-077, SP-115 | 100,000 committed operations, continuous budget sampling, generation-safe allocator churn and exact 100,000-operation schedule. SP-078 is separately classified as a replay vector. |
| Canonical digest / byte determinism | SP-055, SP-069..070, SP-078, SP-095, SP-114, SP-122, SP-127, SP-135, SP-137 | Independent restore replay, structural-event wire bytes, audit export/replay, deterministic audit trace, store recovery digests, evidence-record/set/retention digests, canonical digest schema and byte-identical cross-platform replay. |

| Fixed-population budgets | SP-079..080 | Global and per-region neuron ceilings, complete region mapping validation, stale/duplicate mapping rejection and topology changes outside the policy boundary. |
| Topology policy | SP-081..082 | Self-loop and directed-cycle allow/reject policy, deterministic bounded cycle traversal and budget exhaustion. |
| M06 reconciliation | SP-083..084, SP-128 | Pruning removes only deleted SynapseId traces; new IDs start with zero trace; historical M06 events remain; slot reuse never aliases trace state. |
| Commit boundary / audit | SP-085..086, SP-140..144 | Active continuation blocks/retries structural commit; M06 potentiation/depression counts are aggregated without duplicate structural audit records. |
| Snapshot resource limits | SP-087..088, SP-132..133 | Candidate/evidence and structural audit preflight ceilings; v3→v4 migration and clean restore at boundary values. |
| Proposal, arithmetic and retention bounds | SP-096..109, SP-118, SP-121, SP-128..130, SP-131 | Proposal requirement, config equations, fixed-point evidence/retention arithmetic, window/cooldown/protection boundaries. |
| Identity, revision and region-map lifecycle | SP-110..112, SP-120, SP-133 | Sparse map completeness, external graph mutation, revision overflow and policy replacement. |
| Snapshot preflight and M06 transaction staging | SP-113..114, SP-117, SP-119, SP-132, SP-140..144 | Byte/array preflight, SnapshotStore recovery, staged M06 reconciliation and report pairing. |
| Canonical stress workload | SP-115 | Exact 100k topology operation schedule: 50,000 growth and 50,000 later prune commits. |
| Labelled classification | SP-073..074, SP-116, SP-134 | G4000-CLASSIFICATION confusion-matrix denominators, labelled positive/negative controls and exact per-pair outcomes. |
| Cycle policy / bounded traversal | SP-075, SP-081..082, SP-099 | Deterministic BFS visit accounting, self-loop/cycle allow/reject policy and fail-closed traversal budget. |
| Snapshot preflight resource limits | SP-076, SP-113 | Independent per-array exact-limit/+1 preflight and payload-byte ordering before typed allocation. |

| Batch cancellation / revision | SP-089..090, SP-132 | Large multi-edge prune scans pending events once, preserves unrelated events and orders cancellations; mutation revision advances once per successful batch and not on failure. |
| STDP restore boundary | SP-091..092 | Enabled initialized trace set reconciles exactly with live synapses after prune/growth; disabled mode clears traces and re-enable/restore remains deterministic. |

| Graph-instance identity | SP-093 | Candidate and region-map state reject a different graph with coincident generation-safe IDs; snapshot restore validates against and rebinds to the restored graph instance. |

| Immediate post-growth snapshot | SP-094 | With enabled/initialized STDP, add an edge and snapshot before the next STDP call; zero trace is present at last_processed_step and restore/replay succeeds. Disabled/uninitialized modes preserve empty trace semantics. |

| Audit trace completeness | SP-095 | All 12 event kinds use the exact ADR-024 §18 kind/reason/Option matrix, required provenance/IDs/digest/cancellation fields, contiguous FIFO suffix and deterministic export/replay. |
| Missing/conflicting proposal | SP-096 | Qualified candidate without a proposal rejects atomically; a conflicting proposal cannot replace the first accepted proposal; identical proposal is idempotent. |
| Pruning config validation | SP-097 | Positive weights must sum to 65,536; prune threshold < keep threshold; grace_windows >= 2; invalid values reject before state seeding. |
| Region-map completeness | SP-098 | RegionMap covers each live neuron exactly once and both quota maps cover exactly the configured live regions; stale/extra/missing entries reject. |
| Cycle visit budget | SP-099 | RejectNewCycles requires nonzero bounded visits; BFS exhaustion fails closed and a detected cycle is denied without mutation. |
| Retention evidence validation | SP-100 | Four normalized Q16.16 signals are in [0,65,536]; last_used_step cannot exceed observed_step; invalid records reject atomically. |
| Sparse provider scale | SP-101 | 1,000-neuron provider submits only its candidate pairs; work/state scale with submitted records and explicit caps, never all-pairs enumeration. |
| Proposal weight/delay bounds | SP-102 | Finite non-negative non-negative-zero f64 weights within inclusive WeightBounds and delay 1..=max_delay_steps; active M06 bounds match bitwise. |

## Required fixture classes

1. Small hand-calculable graph for exact IDs, edge counts, budgets and event cancellation.
2. Repeated-episode candidate fixture with one-shot and below-threshold controls.
3. High-co-occurrence distractor fixture whose candidate pairs have no predictive value.
4. Rare-but-useful edge fixture that is inactive for one window but must survive.
5. Low-value edge fixture that crosses the frozen grace period and is pruned.
6. Simultaneous candidate competition fixture where budget admission order is deterministic.
7. Atomic failure fixture with a failure after preflight validation but before commit preparation is complete; no live mutation may occur.
8. Pending-event fixture proving exact cancellation and preservation.
9. Mid-window snapshot/restore fixture with candidate accumulators and structural log.
10. 100k update deterministic stress fixture with fixed seeds and hard budget invariants.

## Metrics to freeze

- Candidate acceptance / rejection counts by reason.
- False-discovery proportion (FP / accepted edges) and false-positive rate (FP / labelled-negative proposals), both with explicit denominators.
- Precision/recall on labelled synthetic candidate fixtures (informational unless a justified threshold is frozen).
- Growth, potentiation, depression, pruning and budget-denial counts.
- Maximum global/per-neuron/per-region budget usage.
- Candidate and event-log peak retained lengths.
- Topology hash, canonicalized by ordered NeuronId/SynapseId and edge fields.
- p50/p95 update latency and peak RSS (informational unless planning review justifies a threshold).

## Open vector questions

- Report candidate decisions and committed topology operations separately. Proposed gate: at least 100,000 committed topology operations (growth + pruning combined) across bounded repeated cycles; candidate decisions and acceptance/rejection counts are reported separately.
- Does a replay mean a complete identical evidence stream from a fresh initial snapshot? Proposed: yes, 20 independent runs from the same canonical initial state.
- Report both FDP = FP/(TP+FP) and FPR = FP/(FP+TN); the first denominator is accepted edges, the second is all labelled-negative proposals.
- The 100,000-operation schedule and labelled confusion-matrix fixture are now proposed in the benchmark spec. Exact canonical input/output fixtures for the remaining SP rows and final implementation-generated golden digests remain unfrozen.


## 6. Additional proposed deterministic semantics

- Duplicate evidence within one episode/provenance pair must not increase independent-episode count twice.
- A candidate score should use a frozen bounded numeric representation (fixed-point integer is preferred for cross-platform threshold stability; compare against f64 only if a reproducibility proof is supplied).
- Regional quota accounting proposal: each directed edge consumes one unit in each distinct endpoint region (same-region edge counts once); global synapse count increments once.
- These are planning recommendations only and remain NOT FROZEN.


## Provisional canonical fixture constants (test-only; not production defaults)

All values below are proposed deterministic fixture values. Production configurations must provide explicit capacities, windows, thresholds and budgets; the engine remains disabled unless a validated enabled configuration is supplied.

- Fixed-point scale: Q16.16, where 1.0 = 65,536. Confidence uses basis points 0..10,000. Evidence contribution is `trunc_toward_zero(score_raw * confidence_bp / 10,000)`, with checked i128 intermediate and i64 range check. Canonical raw scores at confidence=5,000bp: RepeatedAssociation=+32,768 -> +16,384; Eligibility=+32,768 -> +16,384; PredictiveImprovement=+65,536 -> +32,768; TaskFeedback=+65,536 -> +32,768; NegativeFeedback=-65,536 -> -32,768.
- Evidence fixture contributions: RepeatedAssociation +16,384; Eligibility +16,384; PredictiveImprovement +32,768; TaskFeedback +32,768; NegativeFeedback -32,768. Minimum distinct episodes = 3; at least one positive PredictiveImprovement or TaskFeedback episode is required; formation score threshold = 65,536.
- Minimum confidence = 5,000 basis points. Evidence qualification window = 100 simulation steps; decay window = 100 simulation steps; candidate TTL = 500 steps; decay factor per completed decay window = 32,768 (0.5 Q16.16); candidate capacity = 4; maximum evidence records per candidate = 8; total candidate evidence cap = 32; maximum evidence records per step = 32; maximum retention records per step = 6; maximum batch operations = 4.
- Candidate score is the checked sum of confidence-adjusted contributions after deterministic decay once per completed `decay_window_steps` using Q16.16 exponentiation by squaring; each multiplication truncates toward zero. Evidence remains stored through candidate TTL; only episodes in the inclusive `evidence_window_steps` window count toward the distinct-episode and positive-value qualification gates. Distinct episodes are keyed by (provider_id, episode_id). Identical duplicate records are idempotent; a conflicting duplicate key is rejected. Eligibility and repeated association can contribute score but cannot satisfy the predictive/task-feedback corroboration gate.
- Pruning fixture: normalized weight/activity/predictive/negative inputs are Q16.16 in [0,65,536]. Retention weights are weight=16,384 (0.25), activity=16,384 (0.25), predictive utility=32,768 (0.5), negative-feedback penalty=32,768 (0.5); positive weights sum to 65,536; score is the checked weighted sum minus penalty, with integer division toward zero. Prune threshold=16,384; keep threshold=32,768; evaluation window=50 steps; prune threshold must be lower than keep threshold; require two consecutive windows below prune threshold; minimum age=100 steps from first_observed_step; positive predictive/task feedback protection window=500 steps (inclusive); post-prune cooldown=100 steps (pair blocked for p <= step < p+100 after prune at p). Equality with the prune threshold is retained.
- Budget fixture: six neurons, three each in regions A and B; global neuron cap=6; per-region neuron cap=3; per-neuron in/out degree cap=2; global synapse cap=8; per-region incident-synapse cap=4. A cross-region edge consumes one regional unit in each endpoint region; same-region edge consumes one; global count consumes one.
- Pending-event fixture: three pruned edges, eight queued events, four matching cancellations; one queue traversal, four ordered cancellation records, four unrelated events preserved.
- Event-log fixture: capacity=4; appending six events retains the last four in FIFO order, sequence reaches 6 and dropped_count=2. Sequence or drop-counter overflow rejects the structural batch without committing it. Maximum cycle visits=6; maximum synapse delay=1,000 steps; WeightBounds=[0.0,1.0] f64 nanoamps; region-map entries=6.
- Snapshot ceilings (proposed): payload=512 MiB; regions=10,000,000; retention entries=100,000,000; structural candidates=1,000,000; total evidence=1,000,000; evidence/candidate=64; structural events=1,000,000; cooldown entries=1,000,000; batch operations=4,096. Each may be lowered, never raised.
- STDP fixture: initialized/enabled at last_processed_step=10 with two live synapses. Prune one and add one (allowing staged allocator slot reuse with generation increment); remove only the old trace and immediately add the new ID's zero trace at step 10. Snapshot/restore before the next STDP call must succeed.
- Stress fixture: at least 100,000 successful committed topology operations (50,000 growth + 50,000 prune) under fixed caps; report attempted/accepted/rejected candidate decisions separately. Repeat the full fixture 20 times from identical initial state and require identical topology, allocator, pending-event, audit and counter digests. Negative high-coactivity/no-predictive-value fixture must accept zero edges; positive controls must demonstrate qualified growth. Peak RSS is recorded and compared across runs; no hardware-independent RSS SLA is imposed. Hard memory bounds come from explicit candidate, evidence, audit and snapshot payload limits.

## Provisional expected outcomes by canonical vector ID

| ID | Fixture / action | Expected result |
|---|---|---|
| SP-001 | Corroboration-count constraints: minimum distinct episodes and positive-value episode bounds | Each invalid single-field subcase returns InvalidConfig before graph binding; no state/audit mutation |
| SP-002 | Confidence minimum and positive formation-threshold bounds | Each invalid single-field subcase returns InvalidConfig; signed evidence-score values are not treated as config errors |
| SP-003 | Evidence/decay windows, TTL ordering and Q16.16 decay-factor bounds | Each invalid single-field subcase returns InvalidConfig; decay factors 0 and 65,536 remain valid boundaries |
| SP-004 | Candidate, per-candidate evidence, total evidence and per-step evidence capacities | Each invalid single-field subcase returns InvalidConfig; valid exact upper-bound controls remain admissible subject to aggregate snapshot budget |
| SP-005 | Pruning weight sum, penalty bound, prune/keep ordering, grace/cadence, prune cap and audit capacity | Each invalid single-field subcase returns InvalidConfig before graph binding; no state/audit mutation |
| SP-006 | Fixed-population/global and regional budgets, batch/cycle/delay limits and region-quota map completeness | Each invalid subcase returns InvalidConfig; max_cycle_visits=1 with CyclePolicy::Allow is an explicit valid control |
| SP-007 | One distinct episode only | Candidate retained, no growth |
| SP-008 | Identical evidence key and payload repeated | Idempotent; score/count unchanged |
| SP-009 | Same evidence key with conflicting payload | Typed duplicate-conflict rejection |
| SP-010 | Three repeated-association episodes, no predictive/task feedback | No growth |
| SP-011 | Three repeated episodes plus positive predictive improvement | Candidate qualifies if score threshold met |
| SP-012 | Three repeated episodes plus positive task feedback | Candidate qualifies if score threshold met |
| SP-013 | Eligibility-only evidence | No growth without predictive/task-feedback corroboration |
| SP-014 | Negative feedback offsets positive evidence below threshold | No growth |
| SP-015 | Evidence qualification window versus candidate TTL | Outside the inclusive qualification window stops contributing to qualification but remains stored until candidate age exceeds TTL; expiry is terminal only after TTL |
| SP-016 | Checked fixed-point accumulation overflow | Typed rejection; no partial candidate update |
| SP-017 | Confidence below configured minimum | Evidence rejected |
| SP-018 | Equal-score candidates compete for one slot | Ordered-pair tie-break is deterministic |
| SP-019 | Live neuron count equals global neuron cap | No neuron creation; existing graph remains valid |
| SP-020 | Region mapping exceeds per-region neuron cap | Configuration rejected |
| SP-021 | Candidate exceeds source out-degree cap | Qualified candidate is retained; emit BudgetDenied(OutDegreeBudget), then retry next boundary without resubmitting evidence |
| SP-022 | Candidate exceeds target in-degree cap | Qualified candidate is retained; emit BudgetDenied(InDegreeBudget), then retry next boundary without resubmitting evidence |
| SP-023 | Candidate exceeds global synapse cap | Qualified candidate is retained; emit BudgetDenied(GlobalSynapseBudget), then retry next boundary without resubmitting evidence |
| SP-024 | Same-region edge admission | Regional quota charged once |
| SP-025 | Cross-region edge admission | Both endpoint region quotas charged once |
| SP-026 | Same batch prunes then grows within projected capacity | Accepted only when final projected budgets pass |
| SP-027 | Retention score at or above keep threshold (32,768) | Edge retained |
| SP-028 | First consecutive window below prune threshold | Edge retained during grace |
| SP-029 | Second consecutive low window and minimum age met | Edge pruned |
| SP-030 | Minimum age not met | Edge retained |
| SP-031 | Explicitly protected edge | Edge retained regardless of score |
| SP-032 | Positive predictive/task feedback inside protection window | Edge retained |
| SP-033 | Candidate targets a recently pruned pair inside cooldown | Growth rejected/deferred |
| SP-034 | Multiple edges equally eligible for pruning | Score, last-use step, SynapseId tie-break is deterministic |
| SP-035 | Per-step prune budget exhausted | Remaining edges deferred in deterministic order |
| SP-036 | Inactivity alone, while retention score remains above prune threshold | Edge retained |
| SP-037 | Remove unknown/stale SynapseId | Entire batch rejected |
| SP-038 | Duplicate removal command | Entire batch rejected |
| SP-039 | Duplicate ordered-pair additions in one batch | Entire batch rejected with duplicate-pair error; never create parallel edge |
| SP-040 | Remove and add the same ordered pair in one batch | Batch rejected |
| SP-041 | Addition references stale/missing endpoint | Entire batch rejected |
| SP-042 | Projected global/region/degree budget fails | No topology, allocator, event, revision or M06 state changes |
| SP-043 | Valid mixed remove/add batch | Graph mutation revision increments exactly once |
| SP-044 | Any rejected batch | Graph mutation revision unchanged |
| SP-045 | Batch removes three edges with queued events | All matching events are cancelled and exact cancellation count is reported |
| SP-046 | Pending events for unrelated edges | Preserved byte-for-byte / semantically unchanged |
| SP-047 | Several events cancelled across steps | Cancellation records sorted by stable event ID |
| SP-048 | M07 staging failure after graph prepare | Drop the prepared graph plan; graph, pending events, allocator, candidate/retention state and audit remain unchanged |
| SP-049 | Freed SynapseId slot reused | Generation increments; new ID differs from old ID |
| SP-050 | Use old SynapseId after reuse | Stale ID rejected |
| SP-051 | Slot generation at u32::MAX released | Slot retired permanently |
| SP-052 | Multiple free slots and additions | Allocated IDs follow deterministic allocator order |
| SP-053 | Direct v1/v2/v3 decode and migration to v4 | Exact migration IDs; v1 writer and v1→v2→v3 intermediate bytes preserved; v3→v4 writes structural=None |
| SP-054 | v4 snapshot with structural state None | Explicit null round-trips; no implicit enabled engine or defaults |
| SP-055 | v4 mid-window candidate, four retention entries, empty cooldown map and audit | Exact round-trip; two independent restore copies replay identically |
| SP-056 | Candidate count exceeds SnapshotLimits | M07 candidate-count error before typed allocation |
| SP-057 | Nested per-candidate and total evidence exceed limits | Correct first resource error before typed allocation |
| SP-058 | Structural audit event count exceeds limit | M07 audit-count error before typed allocation |
| SP-059 | Region map and both region-budget maps exceed limit | Exact three M07 region-map resource labels; independent preflight and fixed error precedence |
| SP-060 | SnapshotStore round-trip after SP-026 structural commit | v4 state restores; failed inactive-slot replace preserves prior generation |
| SP-061 | Cross-kind audit event order | Formation records, retention records, candidate decisions, prunes, then creates in exact sequence |
| SP-062 | Stable numeric reason/event codes | All reason codes1..46 and event-kind codes0..11 round-trip; unknown codes reject |
| SP-063 | Audit FIFO eviction and whole-batch capacity preflight | Evict oldest only after batch-capacity preflight; oversized batch is atomic rejection |
| SP-064 | Event sequence at u64::MAX | SequenceOverflow before any audit or topology mutation |
| SP-065 | Drop-counter overflow reachability | Prove unreachable for valid audit state; SequenceOverflow occurs first |
| SP-066 | M06 current-step event aggregation | Potentiation/depression counts use appended_events only; no duplicate M07 audit entries |
| SP-067 | M06 PlasticityStepReport contains potentiation/depression | G6-M06-COMBINED §6A: six rule events across four unique committed SynapseIds; counts copied from appended_events, no duplicate M07 events |
| SP-068 | M06 bounded FIFO evicts old events; five event drafts touch four unique synapses, so `committed_weight_updates=4` | M07 counts all five current-step events (3 potentiation/2 depression), not the three retained FIFO records |
| SP-069 | Structural event serialization | Exact event-kind/reason/Option matrix, field widths/order, prune-only cancellation count, contiguous audit suffix and deterministic serde/wire round-trip |
| SP-070 | Export and replay structural audit | Stable event ordering and digest |
| SP-071 | 100,000 committed topology operations under fixed budgets | All operations complete; caps never exceeded |
| SP-072 | Continuous bounded-invariant sampling | Every observed state remains within all configured hard limits |
| SP-073 | Labelled positive/negative classification | Exact TP/FN/FP/TN counts and FPR/FDP denominators for G4000-CLASSIFICATION |
| SP-074 | High-coactivity-only negative control | All repeated-association-only candidates reject; zero false connections |
| SP-075 | Deterministic cycle-search work cap | Five-node N0..N4 graph, exact N4→N0 formation records/proposal and A=5/B=4 regional quotas; BFS budget4 returns CycleVisitBudgetExceeded, budget5 returns CycleDetected |
| SP-076 | Independent snapshot-array preflight boundaries | Exact-L entries pass; L+1 rejects before typed collection allocation |
| SP-077 | Repeated allocator churn and generation safety | Each reuse increments generation; previous handles become stale; baseline IDs remain unchanged |
| SP-078 | Twenty-run full stress replay and platform equality | All family bytes/digests match across 20 runs and Ubuntu/Windows; timing/RSS remain informational |
| SP-079 | Fixed-population budget equality and invalid boundaries | Exact G6 equality limits; degree-under-limit control adds N0→N1 so N0 out-degree2 exceeds configured cap1 while all other budgets pass |
| SP-080 | External topology mutation invalidates the bound RegionMap | Old engine returns GraphTopologyRevisionMismatch; no in-place RegionMap replacement/remap; recover only with a fresh engine and complete current map or a matching snapshot |
| SP-081 | Self-loop under default policy and explicit rejection | Exact N0→N0 formation records; A quota raised from4 to5 so default-allowed self-loop commits, while `allow_self_loops=false` emits SelfLoopDenied(SelfLoopPolicy) atomically |
| SP-082 | Directed cycle under default policy and RejectNewCycles | Exact five-node cycle-forming N4→N0 records/proposal and regional budget; Allow commits, RejectNewCycles denies at BFS visit5 |
| SP-083 | Initialized STDP trace prune, slot reuse and preservation | Prune S1 and add N0→N5; both cross-region, slot1 generation2 reused; deleted generation1 trace is absent, new generation2 trace is zero at step10, and S0/S2/S3 traces are preserved |
| SP-084 | Disabled and uninitialized STDP reconciliation | Disabled/uninitialized paths preserve empty traces across prune/slot reuse; re-enabled uninitialized STDP initializes only current live IDs at step11; historical M06 event-log state remains unchanged |
| SP-085 | Active activation continuation during structural boundary | Typed retryable rejection; no mutation |
| SP-086 | M06 weight aggregation is separate from M07 structural audit | G6-M06-COMBINED §6A: exact Combined report/FIFO state; eight M07 audit events in ADR cross-kind order; topology reconcile preserves non-STDP state |
| SP-087 | v4 payload exceeds any candidate/evidence/per-candidate/retention/cooldown/region/event ceiling | Preflight rejects before typed allocation; 512 MiB payload cap remains authoritative |
| SP-088 | v3→v4 migration followed by clean restore | Migration chain and graph state preserved |
| SP-089 | Multi-edge prune with pending events | One pending-queue traversal for the complete removed-ID set |
| SP-090 | Successful and rejected structural batches | Both mutation_revision and topology_revision increment once on success and zero on failure |
| SP-091 | Enabled initialized STDP after prune and growth | Trace-ID set equals live synapse-ID set |
| SP-092 | Disabled then re-enabled STDP around topology changes | Empty/uninitialized semantics and deterministic initialization preserved |
| SP-093 | Candidate state replayed against another graph with coincident IDs | Graph identity mismatch rejected |
| SP-094 | Immediate post-growth snapshot with initialized STDP | N0→N5 growth-only snapshot with explicit A/B incident quotas5/5; slot4 generation1 and five matching traces |
| SP-095 | Full NFR-007 structural audit trace | All provenance/revision/sequence/step/ID/reason/cancellation fields complete and deterministic |
| SP-096 | Qualified candidate without SynapseProposal, or conflicting proposal for same pair | Exact three-record MissingSynapseProposal case plus one-record pending proposal seed, conflicting Some(Q) rejection and identical Some(P) continuation control |
| SP-097 | Pruning weights do not sum to 65,536, prune threshold >= keep threshold, or grace_windows < 2 | Configuration rejected |
| SP-098 | Region map omits a live neuron or quota map omits a mapped region | Configuration rejected |
| SP-099 | RejectNewCycles with max_cycle_visits=0, or traversal exhausts configured budget | Exact N3→N4→N5→N1 chain and N1→N3 evidence; zero rejects config, budget2 exhausts, budget4 detects cycle |
| SP-100 | Retention signal outside [0,65,536] or last_used_step > observed_step | Retention evidence rejected
| SP-101 | Sparse candidate provider on a large fixed population | Exact 1,000-neuron ring with 3,000 specified evidence records, 1,000 growths/5,000 audit events; 10-pair control; no all-pairs enumeration |
| SP-102 | SynapseProposal at weight/delay boundaries and outside bounds | Finite inclusive f64 nanoamp weight bounds and delay 1..=max_delay_steps accepted; negative/negative-zero/non-finite/out-of-range weight, delay 0/over max or M06 f64-bitwise-bound mismatch rejected before mutation |
| SP-103 | Confidence adjustment uses signed truncation toward zero | score=32,768/confidence=5,000bp yields +16,384; score=-32,769/confidence=5,000bp yields -16,384; checked i128 intermediate |
| SP-104 | Q16.16 decay uses exponentiation by squaring | decay=32,768, decay_window_steps=1, age=3, input=32,768 yields 4,096 exactly; same result on Windows/Linux |
| SP-105 | Evidence window and TTL boundaries | At step10, three exact formation records observed at6 qualify with decay_factor=65,536; changing one to5 leaves two active episodes; TTL age8 retained/age9 expired |
| SP-106 | Episode identity is provider-scoped | (provider A, episode 7) and (provider B, episode 7) count as two distinct episodes; duplicate key within same provider remains idempotent/conflicting as specified |
| SP-107 | Exact retention weighted score and penalty | weights=(32768,16384,16384), signals=(65536,32768,65536), negative_penalty=32768, negative_feedback=32768 yields score=40960 |
| SP-108 | Partial, missing and duplicate retention evidence | Partial batches are valid; omitted live synapse leaves its counters/provenance/digest unchanged; duplicate SynapseId rejects the whole submitted batch; new-engine seed/restore still require complete live coverage |
| SP-109 | Retention evaluation cadence and hysteresis | evaluation_window_steps=4: step 7 does not update; step 8 updates once; below-prune increments, middle band preserves, at/above-keep resets |
| SP-110 | Sparse complete region-map validation | Exact live-key coverage plus exact quota-map region keys; missing live ID, same-size stale ID or missing/extra region key rejects before mutation |
| SP-111 | External topology mutation after engine binding | External add/remove neuron or synapse advances topology_revision and makes the existing engine return GraphTopologyRevisionMismatch; no in-place rebind is implied. Recovery is new-engine construction with a complete current RegionMap (fresh retention, empty candidates/cooldowns/audit), or snapshot restore only against a graph matching that snapshot. Non-topology changes to mutation_revision alone do not invalidate binding |
| SP-112 | Structural batch revision overflow | Independent test-only probes set only mutation_revision=u128::MAX or only topology_revision=u128::MAX for the same valid remove-S0/add-N0→N5 batch; prepare returns MutationRevisionOverflow or TopologyRevisionOverflow respectively before mutation. Graph, allocator/free-list, pending events, both revisions, process_boundary-entry M06 state and all M07 state/audit remain unchanged |
| SP-113 | Snapshot byte and array preflight ordering | Header rejects payload >512 MiB before JSON parsing; streaming IgnoredAny preflight rejects each M07 array over its own cap before typed Vec allocation; a payload below byte cap with all arrays within limits proceeds to semantic validation |
| SP-114 | SnapshotStore recovery with structural payload | A bounded non-empty v4 structural snapshot survives two-slot store write, restart, corrupt-primary fallback/recovery and restore with identical graph/allocator/candidate/retention/cooldown/audit/counter digests |
| SP-115 | Canonical 100,000 committed-operation workload | 1,000 fixed neurons, 100 baseline edges, 50,000 unique directed candidate pairs; each pair commits one growth and one later prune (50,000 each), peak live edges <=101; exactly 100,000 successful topology operations |
| SP-116 | Labelled false-connection confusion matrix | 1,000 qualified positive candidates and 1,000 repeated-association-only negatives; expected TP=1,000, FN=0, FP=0, TN=1,000; FPR=0/1,000 and FDP=0/1,000 |
| SP-117 | Staged M06 reconciliation failure boundary | Failure before graph commit discards staged trace map; success installs removed/new zero traces after one graph commit; historical M06 event log and Hebbian/Homeostasis state remain byte/semantically unchanged |
| SP-118 | Post-prune cooldown exact expiry boundary | Step50/100 low-retention records prune S0 at100; cooldown blocks N0→N3 through199, CandidateRejected(CooldownActive), then fresh evidence regrows at200 with slot0 generation2; supplemental expiry20/21 cleanup-before-processing control is in canonical-fixtures §29 |
| SP-119 | M06 coordinator and step report are an inseparable pair | Exact N0→N5 formation records with A/B quotas5/5; tests None/None, Some/Some, missing/unexpected report and metadata precedence |
| SP-120 | RegionMap replacement is an explicit atomic policy transition | Version7 map swaps N2/N3 into A={N0,N1,N3}, B={N2,N4,N5}; preserves configured 3/3 region ceilings |
| SP-121 | Positive-feedback protection expiry boundary | evaluation_window=1; predictive utility at100 protects through600 inclusive; consecutive low windows at600/601 prune only at601 |
| SP-122 | Per-episode evidence provenance audit | Three canonical accepted records (provider/episode 1/7,1/8,2/7) each emit EvidenceAccepted with its own M07-EVIDENCE-v1 digest; CandidateAccepted and SynapseCreated carry the same M07-EVIDENCE-SET-v1 digest over the complete sorted records. Permuted input is byte-identical; malformed/later-stage failure emits no partial audit or sequence advance |
| SP-123 | Topology and mutation revision separation | One mixed structural batch advances mutation_revision and topology_revision exactly once each; ordinary weight/parameter/scheduling/delivery changes advance mutation_revision only; each ordinary neuron/synapse add/remove advances topology_revision once; no-op M07 boundary advances neither. External topology change invalidates bound engine; non-topology change does not |
| SP-124 | Restored graph revision rebinding | Restore graph+allocator, M06 then M07; restored graph has a fresh identity and reset process-local revisions, restored engine binds to that token/current topology revision, old engine rejects restored graph, and historical audit revisions/IDs/sequences remain unchanged. Invalid graph/region/retention references reject before partial engine exposure |
| SP-125 | Ordinary topology revision overflow | Independently test ordinary neuron add/remove and synapse add/remove at topology_revision=u128::MAX; each returns GraphError::TopologyRevisionOverflow before graph, allocator/free-list, pending-event cancellation, mutation_revision or topology_revision changes; no ID/generation consumed |
| SP-126 | Existing graph identity token reuse | Repeated identity_token() getter clones are Arc::ptr_eq; M06/M07 share the graph's existing token; an ID-identical second graph has a distinct token and cross-graph use rejects; restore creates one fresh token reused by restored M06/M07. Source audit confirms no duplicate token/field |
| SP-127 | Retention evidence provenance audit | evaluation_window=4; exact zero-score S0 records at12/16 meet grace/min-age and prune at16 using provider3/episode42 step16 RetentionRecordDigest |
| SP-128 | Homeostasis-only M06 weight bounds | Homeostasis-only bounds: exact f64::to_bits equality with the selected active M06 weight-changing interval is accepted; one-ULP endpoint mismatch rejects pre-mutation; inclusive endpoint proposals pass; no M06 config type dependency from M07 |
| SP-129 | Positive-feedback protection persistence | Snapshot preserves timestamp100; neutral step101/missing step102 do not clear it; eval-window1 low records at600/601 prune only at601 |
| SP-130 | Retention evidence freshness and monotonic use time | With evaluation_window=4, non-empty retention records are accepted only at steps8/12 with observed_step=current; older last_used_step is clamped by max and never regresses; off-boundary/stale/future/duplicate/stale-ID batches reject atomically; missing/empty inputs do not advance state |
| SP-131 | Optional SynapseProposal selection | Proposal selection uses first Some in canonical evidence order (observed_step,provider,episode,kind,source,target), independent of caller permutation; None is neutral, identical Some accepted, conflicting Some rejects atomically, and qualified candidate without Some rejects MissingSynapseProposal |
| SP-132 | Audit batch capacity preflight | SP-122 five-event batch with audit capacity4 rejects wholly with no FIFO eviction or state/sequence change; capacity5 with existing sequences1..5 retains new sequences6..10, dropped=5,next=11; current-batch events are never evicted |
| SP-133 | Snapshot retention-state coverage | G6 snapshot with live S0..S3 requires exact generation-safe retention ID set; missing S3, duplicate S0, stale-generation replacement or extra stale ID rejects before partial restore; exact four-entry control restores provenance and timestamps |
| SP-134 | Fully specified labelled confusion-matrix fixture | Reuse benchmark-spec §2 G4000-CLASSIFICATION unchanged: 4,000 neurons/20 regions/2,000 disjoint pairs/6,000 records; exact TP=1,000,FN=0,FP=0,TN=1,000,9,000 events,next sequence9,001,dropped0,1,000 growths and 1,000 terminal negative rejections |
| SP-135 | Canonical digest byte schema | Canonical byte contract: compare exact bytes and digests for all nine M07-DIGEST-v1 families/final envelope, record/set/retention digest domains, little-endian widths, Options, enum wire codes, f64 bits, sorted collections, non-empty structural-audit event bytes across all 12 StructuralEventKind variants across representative reason codes, Options/u128 revisions/cancellation counts and EvidenceSetDigest, and topology, allocator, empty and non-empty pending-events, policy-config, seven-u64 counters families, M06 absent/present snapshots (including uninitialized/initialized STDP trace states and exact live-synapse trace coverage, HebbianOnly processed-state and committed-event snapshots, Homeostasis partial-window and FIFO retained-suffix states), and the consistent G6 initial-state nine-family/final-envelope digest vector; caller/map permutations (including retention/cooldown digest projection) and Ubuntu/Windows outputs are byte-identical; process-local identity/revisions excluded; snapshot restore requires strictly ascending unique retention SynapseIds and cooldown directed pairs; reversed/duplicate DTO arrays reject |
| SP-136 | Terminal rejection of value-free candidates | Independent G6 input using provider/episode keys 1/7, 1/8, 2/7: all RepeatedAssociation, raw scores +32,768/+32,768/+65,536, confidence 5,000bp, proposal=None; adjusted total=65,536 with zero positive-value episodes. Emit CandidateRejected(MissingValueEvidence), remove candidate/evidence, rejection counter +1, no allocation/topology change. Three +32,768 records total only 49,152 and remain pending; canonical audit serialization for the three-record MissingValueEvidence rejection and a separate below-confidence EvidenceRejected record is in canonical-fixtures §32. |
| SP-137 | Evidence-record and candidate-decision digest completeness | EvidenceAccepted/EvidenceRejected use individual record digest; candidate decisions and SynapseCreated use complete sorted EvidenceSetDigest; RetentionEvidenceAccepted and SynapsePruned use complete latest RetentionRecordDigest; field mutation changes appropriate digest and permutations do not |
| SP-138 | Candidate capacity eviction and evidence caps are deterministic and atomic | Exact three-candidate score10/10/20 eviction, per-candidate cap3 overflow and total-cap3 overflow controls; all evidence overflow is atomic |
| SP-139 | Candidate-cooldown hard capacity | Exact 1,000,000 live generated pair keys, absent prune pair, 1,000,001 rejects; 999,999→1,000,000 succeeds; cooldown0 allocates nothing |
| SP-140 | Graph-step boundary pairing | Reuse §9 G6-STEP-BOUNDARY: graph current_step1/request0 returns MismatchedGraphStep before later validation, preserving graph/allocator/pending/M06/M07/audit exactly |
| SP-141 | Empty structural boundary is a no-op for graph/M06 topology | Reuse §9 G6-EMPTY-DELTA: accepted below-threshold evidence commits candidate/audit state but skips GraphStructuralBatch and M06 topology staging; graph revisions/allocator/queue and M06 traces unchanged |
| SP-142 | Active continuation blocks every structural boundary | Reuse §9 G6-CONTINUATION: active continuation rejects engine construction, snapshot restore and every process_boundary (even empty/no-op) with ActiveContinuation before state changes; dropping lease restores zero active count |
| SP-143 | M07 transaction scope starts after M06 weight/event commit | If M07 boundary validation or topology batch fails, previously committed same-step M06 weight updates/events remain; only staged M06 trace reconciliation and M07 state are rolled back; successful topology batch installs staged traces afterward |
| SP-144 | Prepared graph batch exposes exact SynapseIds before commit | prepare_structural_batch returns an exclusive-borrow prepared plan/report with exact allocated IDs; M06 trace and M07 retention/audit stages consume those IDs before infallible commit; dropping plan on stage failure leaves graph unchanged |




## Exact growth-budget oracle status — SP-019..SP-026

Canonical inputs and state oracles are in `M07-001-canonical-fixtures.md` §14: fixed-population neuron ceilings (SP-019/020), temporary degree/global-synapse denials with retained qualified candidates (SP-021..023), same-/cross-region incident accounting (SP-024/025), and atomic final-projection prune-plus-grow with generation-safe slot reuse (SP-026). All remain PROPOSED; not executable tests and do not close PV-45.


## Exact retention/pruning oracle status — SP-027..SP-036

Canonical exact steps, signals and state oracles are specified in `M07-001-canonical-fixtures.md` §15. They cover keep-threshold reset, first/second low windows, minimum age, explicit and positive-feedback protection, pair cooldown/expiry, deterministic SynapseId tie-break, per-step prune cap and inactivity without evidence. All remain PROPOSED and do not close PV-45.


## Exact atomic-batch, pending-event and allocator oracle status — SP-037..SP-052

Canonical inputs and state oracles are in `M07-001-canonical-fixtures.md` §16. SP-037..SP-044 cover stale removal generations, duplicate removals/additions, remove-add conflict, stale endpoints, projected global/region/degree budgets, successful mixed mutation and stale topology revision. SP-045..SP-047 pin multi-edge event cancellation, unrelated-event preservation and event-ID ordering independent of delivery order. SP-048 pins rollback when M07 staging fails after graph prepare. SP-049..SP-052 cover generation-incremented slot reuse, stale old handles, max-generation retirement and LIFO allocation order for multiple freed slots. These remain proposed documentary oracles, not executable tests, and do not close PV-45.


## Exact persistence oracle status — SP-053..SP-060 and SP-133

The canonical input/state/action oracles are in M07-001-canonical-fixtures.md §17. SP-053 pins direct legacy decode, all migration paths and preservation of the v1 writer plus v1→v2→v3 intermediate bytes. SP-054 pins explicit absent structural state. SP-055 pins complete v4 mid-window candidate/retention/cooldown/audit round-trip and deterministic continuation from two independent restores. SP-056..SP-059 pin M07 candidate, nested evidence, audit and region-map preflight limits. SP-060 pins SnapshotStore v4 round-trip and two-slot rollback. SP-133 pins exactly one retention record per live SynapseId. All remain proposed, not executable tests; SNP-ALLOC-001..010 cover aggregate working-set admission and the complete collection-limit family.


## Exact structural audit oracle status — SP-061..SP-066

Canonical inputs and state oracles are in M07-001-canonical-fixtures.md §18. SP-061 pins cross-kind event sequence; SP-062 pins all explicit numeric reason/event codes; SP-063 pins FIFO eviction only after whole-batch capacity admission and atomic rejection when the batch exceeds capacity; SP-064 pins sequence overflow; SP-065 proves dropped-counter overflow unreachable under the valid snapshot invariant; SP-066 pins M06 report aggregation from current-step appended events only. These remain proposed, not executable tests.


SP-067..SP-070 now have exact proposed fixture/action/result/state coverage in canonical-fixtures.md §19; SP-067's Combined report now has a distinct source-grounded G6-M06-COMBINED fixture, and SP-086's report/audit pairing uses the same exact state. SP-069's event-kind/reason/Option matrix and contiguous retained-audit suffix are aligned across ADR-024, canonical fixtures and benchmark import validation. M06 FIFO behavior is source-grounded; M07 event wire/serde and audit export/replay remain proposed until implementation.


## Exact G1000 stress, classification, cycle and snapshot oracle status — SP-071..SP-078

Canonical inputs and state oracles are in M07-001-canonical-fixtures.md §20. SP-071 pins the 100,000 committed topology-operation G1000-STRESS run; SP-072 samples all configured invariants after every drain and boundary; SP-073 pins the G4000 labelled positive/negative confusion matrix; SP-074 isolates the high-coactivity-only negative control; SP-075 pins deterministic bounded BFS visit accounting and fail-closed cycle rejection; SP-076 checks independent snapshot-array preflight boundaries; SP-077 checks 50,000 generation-safe allocator reuse cycles; SP-078 requires 20 full stress replays with Ubuntu/Windows byte and digest equality. These are distinct test responsibilities even though some reuse the same canonical stress/labelled fixtures. All remain proposed and unexecuted; literal golden digests remain open under PV-45.

## Exact fixed-population, topology-policy, M06-reconciliation and continuation oracle status — SP-079..SP-086

Canonical inputs and state oracles are in M07-001-canonical-fixtures.md §21. SP-079 pins exact-equality and below-boundary fixed-population budgets plus missing/stale/duplicate region-map rejection; SP-080 pins invalidation after external neuron/synapse topology changes, forbids in-place remap on the stale engine, and requires fresh-engine reconstruction or a matching snapshot; SP-081/082 pin self-loop and directed-cycle allow/reject behavior; SP-083/084 pin initialized versus disabled/uninitialized STDP trace lifecycle across prune and generation-safe slot reuse; SP-085 pins retryable active-continuation rejection and no-mutation retry; SP-086 pins separate M06 current-step potentiation/depression aggregation and M07 structural growth/prune audit. All remain proposed and unexecuted; PV-45 remains open.

## Exact snapshot, cancellation, revision, STDP and graph-identity oracle status — SP-087..SP-094

Canonical inputs and state oracles are in M07-001-canonical-fixtures.md §22:
- SP-087: independent over-limit and exact-at-limit probes for candidate, per-candidate/total evidence, retention, cooldown, region map, both region-budget maps and audit arrays; preflight must precede typed allocation.
- SP-088: v3→v4 migration, clean graph/allocator/LIF restore, null M07 state and byte-identical canonical v4 re-encode; v1/v2 historical migration controls remain unchanged.
- SP-089: one pending-event queue traversal for removal set [S0,S1,S2], cancellations [1,2,3,5], unrelated events [4,6,7,8] preserved.
- SP-090: one increment each for mutation/topology revisions on successful non-empty batch, zero increments on no-op/rejection/overflow.
- SP-091/092: initialized STDP exact trace-ID reconciliation and disabled/re-enabled uninitialized lifecycle across generation-safe slot reuse.
- SP-093: same numeric IDs on distinct graph instances still reject; M07 snapshot restore binds to the restored graph's fresh identity token.
- SP-094: immediate post-growth snapshot before the next STDP call contains the new zero trace at last_processed_step and restores successfully.

All eight are proposed documentary oracles, not executed tests; PV-45 remains open.

## Exact PV-45 M06-present/absent serialization coverage

Canonical-fixtures.md §38 is the consistent G6 initial-state M06-absent control (one-byte `00` family payload); §39 is the matching M06-present control (one-byte `01` tag plus a 372-byte compact STDP-only coordinator JSON snapshot). The §39 state is restore-valid against G6 at step 0, with STDP present but uninitialized, no Hebbian/Homeostasis engines and an empty valid event log. The provisional M06 family hash is `e08a3b76ce0f072a8bc6be5ec82355198101c73d4d75c143542299f82dee9af5`; the corresponding nine-family final digest is `dd17c111e8fbd6c32338da49d248af480ef5dbeed9757204fcf382721bb4a17a`. Both vectors are reviewer-computed only: §39's compact JSON bytes and digest still require an executable check using the pinned serde_json 1.0.157 serializer, a successful restore, and the accepted implementation. PV-45 remains OPEN; neither vector is a frozen Golden.

## Exact PV-45 Combined M06 all-engine serialization coverage

Canonical-fixtures.md §40 adds a G6 initial-state M06-present vector with `PlasticityMode::Combined` and all three M06 engines present: uninitialized STDP, fresh Hebbian state, and a zero-call Homeostasis window over [N4,N5]. The snapshot is restore-valid against the G6 graph at step 0 and pins 823 compact JSON bytes plus the one-byte present tag. Provisional M06 family SHA-256: `5e02b790ff3d1ee52e225c4e5e0517d355877aef081796dc49bb8cc0b9e33e85`; nine-family final SHA-256: `ff8f1fe5fbba3f1e4a3257d301e9ff92d0be7765116e8a1c89d15847afbde532`. This is reviewer-computed only; serializer-byte equality and successful coordinator restore remain unexecuted. Together, §§38–40 now provide absent, STDP-only present, and Combined all-engine present controls; PV-45 remains OPEN and none is a frozen Golden.

## Exact PV-45 M06 Homeostasis active-window micro-oracle

Canonical-fixtures.md §41 adds a step-9 HomeostasisOnly snapshot with a nine-of-ten-call partial window, per-neuron spike counts, and one retained Homeostasis learning event. The compact JSON is 706 bytes; the tagged M06 family payload is 707 bytes. Provisional M06 family SHA-256: `0a1c4b0a2809c4f92bb4127873cadfb218fc468c37ebe2460a0b50be1ef30366`. This is a standalone M06-family micro-oracle, not a composite final digest; the serializer bytes and restore remain unexecuted. PV-45 remains OPEN.


## Exact PV-45 initialized STDP trace serialization coverage

Canonical-fixtures.md §42 adds a G6 step-0 STDP-only snapshot after all six neurons spike. It contains four sorted trace records, exactly covering S0..S3, each with pre/post trace 1.0 and last_trace_step=0. The compact JSON is 743 bytes; the tagged M06 family payload is 744 bytes. Provisional M06 family SHA-256: `87559875201c04a496bc7b8007127fed24743d3fe1f0dcd33ebc67cabff3ac82`. This is a reviewer-computed family oracle only; serializer-byte equality and successful restore remain unexecuted. It complements §39's uninitialized STDP case and does not close PV-45.


## Exact PV-45 M06 event-log retained-suffix serialization coverage

Canonical-fixtures.md §43 reuses the step-9 HomeostasisOnly partial-window state but changes the event log to capacity1 with dropped_count=1, next_sequence=3 and only retained sequence2. It pins the nonzero-drop contiguous-suffix restore invariant and the historical-event reason/weight checks. The compact JSON is 706 bytes; tagged family payload is 707 bytes. Provisional M06 family SHA-256: `51f88c6da0bd9db50135c53035283948a15c1c5d1cde14033f43cd65fb2d441c`. Reviewer-computed only; serializer output, FIFO eviction and restore remain unexecuted. PV-45 remains OPEN.


## Exact PV-45 HebbianOnly processed-state and event snapshot coverage

Canonical-fixtures.md §44 adds a G6 step-1 HebbianOnly coordinator call with spikes [N0,N3]. It commits co-activity potentiation on S0 and S3 (0.5→0.61), records two ordered Hebbian events, and snapshots last_processed_step=1 with no other engines. The compact JSON is 558 bytes; tagged M06 family payload is 559 bytes. Provisional M06 family SHA-256: `da99d069b142a5a153708616d61f14ed42d5447d4c73227ae984d2c720dc084c`. Reviewer-computed only; rule execution, serializer output and restore remain unexecuted. PV-45 remains OPEN.


## Exact PV-45 HomeostasisOnly completed-window reset and depression coverage

Canonical-fixtures.md §45 adds a ten-call G6 HomeostasisOnly execution: N4 spikes twice and N5 four times, producing one step-10 S2 depression (0.5→0.4), no S1 update, and a completed-window reset to zero calls/counts while last_processed_step remains 10. The compact coordinator JSON is 706 bytes; the tagged M06 family payload is 707 bytes. Provisional M06 family SHA-256: `64526902d02e48a71f0fb17c9a7b102eca9c283a4de4c22a031b3f705bf84808`. Reviewer-computed only; ten-step execution, serializer output and restore remain unexecuted. PV-45 remains OPEN.

## Exact PV-45 HebbianOnly post-only depression snapshot coverage

Canonical-fixtures.md §46 adds a G6 step-1 HebbianOnly call with spike set [N3]. S0 (N0→N3) is visited as an incoming edge to the active target while its source remains inactive, so it is depressed from 0.5 to 0.45 with reason HebbianPostOnlyDepression; S1/S2/S3 remain 0.5. The compact coordinator JSON is 392 bytes; the tagged M06 family payload is 393 bytes. Provisional M06 family SHA-256: `b052d13d508ac4f9bd15953e04eec86a8d5b03046282aabf38b0c26caa5f6b7d`. Reviewer-computed only; rule execution, serializer output and restore remain unexecuted. PV-45 remains OPEN.

## Exact PV-45 Combined all-engine first-step snapshot coverage

Canonical-fixtures.md §47 exercises all three enabled engines in Combined mode at G6 step1 with spike set [N0,N3]. STDP initializes four traces but emits no weight changes (both amplitudes are zero); Hebbian commits S0/S3 co-activity updates from 0.5 to 0.61 and two ordered events; Homeostasis records one partial-window call with zero N4/N5 counts. The compact coordinator JSON is 1,507 bytes; the tagged M06 family payload is 1,508 bytes. Provisional M06 family SHA-256: `e35009229acb3634e2ba39b2c2e67821aeef5987380772d6a9f86ee356ce515b`. Reviewer-computed only; runtime execution, serializer output and restore remain unexecuted. PV-45 remains OPEN.


## Exact PV-45 Combined step-10 cross-engine overlay sequencing coverage

Canonical-fixtures.md §48 adds a ten-call Combined execution in which the final [N0,N4] spike set completes the Homeostasis window. Hebbian first changes S0 0.5→0.61 and S1 0.5→0.45; Homeostasis then consumes those overlay values and changes them to 0.671 and 0.49500000000000005, while also potentiating S2/S3 to 0.6. The six-event batch is ordered Hebbian S0/S1, then Homeostasis S0..S3. The completed window resets counts/calls to zero at last_processed_step=10. The compact JSON is 2,216 bytes; tagged M06 family payload is 2,217 bytes; provisional M06 family SHA-256 is `5255aa387f4fb8355c220a547ea47dfb17396bf9aaed3a32ebf4fe4d272d858e`. Reviewer-computed only; runtime execution, serializer output and restore remain unexecuted. PV-45 remains OPEN.
