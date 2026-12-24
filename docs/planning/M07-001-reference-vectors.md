# M07-001 Structural Plasticity — Proposed Reference-Vector Inventory

- Status: DRAFT / NOT FROZEN
- Governing proposal: docs/decisions/ADR-024-structural-plasticity-policy.md
- Task: M07-001

## Naming and mapping

These IDs are candidate names only. Freeze names, fixtures, values and expected outcomes only after Planning Gate review.

| Family | Candidate IDs | Required behavior |
|---|---|---|
| Configuration | SP-001..006 | Validate score ranges, windows, capacities, thresholds, cooldown and incompatible budget settings. |
| Candidate evidence | SP-007..014 | Reject one-shot co-activation; qualify repeated distinct episodes; deterministic decay, expiry, contradiction and provenance handling. |
| Candidate bounds | SP-015..018 | Candidate cap, deterministic eviction/rejection, cooldown and duplicate candidate collapse. |
| Growth budgets | SP-019..026 | Global synapse cap, per-neuron in/out caps, region quotas, projected topology accounting and deterministic competition. |
| Pruning | SP-027..034 | Grace period, hysteresis, protection, rare-use retention, low-value pruning and stable tie-break. |
| Atomic mutation | SP-035..044 | Stale endpoints, duplicate pair, conflicting commands, allocator exhaustion, injected preflight failure and exact rollback. |
| Pending events | SP-045..048 | Remove-edge cancellation, unrelated-event preservation and immutable captured payload. |
| ID lifecycle | SP-049..052 | Slot reuse, stale handle rejection, generation overflow retirement and no alias. |
| Persistence | SP-053..060 | Snapshot mid-candidate window, restore replay, optional state, v1/v2/v3 decode, v3→v4 migration and preflight limits. |
| Structural audit | SP-061..066 | Typed reason codes, FIFO cap, sequence/drop counters, overflow rollback and deterministic event order. |
| Determinism | SP-067..070 | 20 fixed-seed replays, canonical topology hash, statistics equality and cross-platform digest equality. |
| Stress / negative controls | SP-071..078 | 100,000 updates, continuous budget invariants, high-coactivity/no-predictive-value distractors and false-connection measurement. |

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

- Report candidate decisions and committed topology operations separately. Proposed strict gate: at least 100,000 candidate decisions and at least 100,000 committed topology operations (growth + pruning combined) across bounded repeated cycles.
- Does a replay mean a complete identical evidence stream from a fresh initial snapshot? Proposed: yes, 20 independent runs from the same canonical initial state.
- Report both FDP = FP/(TP+FP) and FPR = FP/(FP+TN); the first denominator is accepted edges, the second is all labelled-negative proposals.
- Exact fixture sizes, score thresholds, decay constants, and acceptable false-positive rate remain unfrozen.


## 6. Additional proposed deterministic semantics

- Duplicate evidence within one episode/provenance pair must not increase independent-episode count twice.
- A candidate score should use a frozen bounded numeric representation (fixed-point integer is preferred for cross-platform threshold stability; compare against f64 only if a reproducibility proof is supplied).
- Regional quota accounting proposal: each directed edge consumes one unit from its source region; the target's incoming-degree cap independently constrains fan-in.
- These are planning recommendations only and remain NOT FROZEN.
