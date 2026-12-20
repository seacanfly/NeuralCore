# M04-001 Sparse Activation Reference Vectors

- Version: 1.1.0
- Status: FROZEN v1.1.0 after CP-M04-001-001 Verifier PASS (see `docs/gates/M04_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-20.md`)
- Task: M04-001
- ADR: ADR-016
- Units: signed synaptic contribution in nA; depth and budgets are integer counts
- Determinism: fixed IDs, event order, seeds, policy and gate; no random selection

## 1. Canonical policy rules

- Seeds have depth 0 and are processed in ascending NeuronId order.
- M03 delivered events are consumed in `(target, source, synapse, event_id)` order.
- Target score is left-to-right f64 sum of signed current contributions in that order.
- Non-finite or non-positive score is inhibited.
- Target depth is the minimum `source_depth + 1` among the events in the current due-step batch.
- Primary path is the smallest `(depth, source_id, synapse_id, event_id)`; all event IDs remain in delivery order.
- Top-K ranks descending score then ascending NeuronId; threshold policy requires score strictly greater than threshold.
- A neuron activates at most once per episode.
- Missing region assignment maps to `RegionId::DEFAULT`.
- The active queue is episode-local; a per-call step-budget suspension returns an in-memory continuation; M05 snapshots only after the episode completes.

## 2. Top-K and tie-break fixture

One seed is admitted first and counts toward the episode-wide global activation budget. The fixture uses one region, K=2, and global budget 3; all four event-reached candidates pass the input gate:

| Item | NeuronId | Score (nA) | Expected |
|---|---:|---:|---|
| Seed | slot 0 / gen 1 | — | Activated at depth 0; consumes 1 global activation |
| A | slot 3 / gen 1 | 0.90 | Activated, rank 1 |
| B | slot 1 / gen 1 | 0.70 | Activated, rank 2 |
| C | slot 2 / gen 1 | 0.70 | PolicyRejected, rank 3 by ID tie-break |
| D | slot 4 / gen 1 | 0.20 | PolicyRejected, below the Top-K cutoff |

Top-K ranking order is A then B; equal score 0.70 selects slot 1 before slot 2. After selection, the engine schedules accepted candidates in ascending NeuronId order (B then A), as required by ADR-016. The global budget of 3 is sufficient for the seed plus both selected candidates; C and D are rejected by Top-K selection, not by the global budget. Global-budget truncation is covered separately in section 6.

## 3. Inhibition and input gate fixture

- Target X receives +0.60 nA excitatory and -0.80 nA inhibitory in the same due-step batch: score -0.20 nA, decision `InhibitedNonPositive`.
- Target Y receives +0.60 nA and -0.10 nA: score +0.50 nA.
- Threshold 0.25 nA admits Y; threshold 0.50 nA rejects Y because comparison is strict greater-than.
- A custom gate rejecting Y must produce `GateRejected` with its stable reason code, independent of policy order.

## 4. Depth, delay and path fixture

- Seed A at depth 0 emits through A→B (delay 2, +0.5 nA) and A→C (delay 1, +0.25 nA).
- A→C is delivered first and C activates at depth 1; C→D (delay 2, +0.5 nA) is scheduled.
- A→B is delivered later; B activates at depth 1; B→D (delay 1, +0.75 nA) is scheduled.
- At the shared due step, D receives both events in M03 order; D's score is +1.25 nA, depth 2, primary path is B→D because the source ID tie-break is lower.
- With max depth 1, D is traced as `DepthLimit` and is not activated.

## 5. Input validation and partial-progress fixtures

- Duplicate seed IDs are rejected before any call to M03 graph mutation; graph step, pending-event count and source spike markers remain unchanged.
- A policy result containing a duplicate ID or an ID not present in its input candidate set is rejected before scheduling any selected candidate from that step.
- If scheduling a later accepted source fails (for example, M03 event-ID overflow), earlier successful source schedules remain committed, the failing source schedule is transactional, later sources are skipped, and the returned failure includes the partial report/continuation.

## 6. Budget fixtures

- Per-step event budget 1 with two due events: process the first M03-ordered event, trace the second as `BudgetTruncated`, and do not re-enqueue it.
- Per-region activation budget 2 with three eligible candidates in one region: exactly two activate; the third is `BudgetTruncated`.
- Global activation budget includes seeds. If exhausted, no additional target is scheduled.
- Per-call step-advance budget exhaustion returns an explicit continuation; resuming it with the same graph/policy/gate must produce the same final report as an uninterrupted run. M05 v1.0 snapshot attempts while a continuation exists are rejected.

## 7. Sparse scaling fixture

Build a deterministic directed chain of exactly 100 reachable neurons, starting from one seed, with exactly 99 chain edges and no outgoing edges from the final node.

| Fixture | Total neurons | Reachable nodes | Unrelated isolated nodes | Expected visited nodes | Expected processed edges |
|---|---:|---:|---:|---:|---:|
| Base | 100,000 | 100 | 99,900 | 100 | 99 |
| Noise ×10 | 1,000,000 | 100 | 999,900 | 100 | 99 |

The full-graph-scan counter is exactly zero in both fixtures. Node-visit increase is 0%, below the 1% maximum.

## 8. Recall and false-activation metrics

- Relevant target set is the 100 reachable chain neurons excluding the seed.
- Recall@K = number of relevant activated targets / 99.
- False Activation Rate = number of activated non-seed nodes outside the relevant set / number of unrelated isolated nodes.
- Report both metrics with activated count and node visits; a lower activation count alone is not a pass.
- Canonical chain fixture with budget sufficient for all 99 targets: Recall@K = 1.0, False Activation Rate = 0.0.

## 9. Determinism fixture

Run the same small branching/fan-in graph, seeds, region map, Top-K policy, gate and budgets 100 times using a freshly constructed graph each run. The ordered activated IDs, trace records, counters, final graph current step and pending-event count must be identical.

## 10. Continuation fixture

Run a graph with a delayed event whose due step exceeds the first call's step-advance budget. The first call must return a continuation with the graph's pending event intact. Resume with the same graph, region map, policy, gate and episode budgets using a sufficient additional per-call step budget; the final active IDs, trace, counters, graph step and pending-event count must equal an uninterrupted run. A snapshot attempt while suspended is rejected.

## 11. Trace fixture

Every candidate trace must include:
- candidate NeuronId and RegionId;
- ordered triggering event IDs;
- source NeuronId and SynapseId for each trigger;
- depth, score and deterministic primary path;
- decision enum includes `Activated`, `InhibitedNonPositive`, `InhibitedThreshold`, `GateRejected`, `DepthLimit`, `AlreadyActivated`, `BudgetTruncated`, `InvalidScore` and `PolicyRejected`.
- Stable `reason_code` strings distinguish the decision cause (for example `activated`, `non_positive_score`, `threshold`, `gate_rejected`, `maximum_depth`, `already_activated`, `activation_budget`, `policy_rejected`, `invalid_score`).

## 12. Benchmark procedure

- Build the Base and Noise ×10 fixtures from the same deterministic node/edge insertion sequence.
- Run five repetitions per fixture.
- Record OS, CPU model, architecture, Rust/Cargo version, node/edge counts, visited nodes, processed edges/events, activated/inhibited/truncated counts, Recall@K, False Activation Rate, elapsed time and process peak working set where available.
- Report medians and all per-run results; no absolute throughput threshold is claimed.
- The benchmark must fail if full-graph-scan count is non-zero, visit/edge bounds are exceeded, or the two fixtures differ in relevant activation results.
