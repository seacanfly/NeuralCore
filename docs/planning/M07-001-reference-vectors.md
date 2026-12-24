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
| Growth budgets | SP-019..026 | Global and per-region fixed-population neuron ceilings, per-neuron in/out degree caps, global/regional synapse quotas (cross-region edge counts in both endpoint regions), projected topology accounting and deterministic competition. |
| Pruning | SP-027..034 | Grace period, hysteresis, protection, rare-use retention, low-value pruning and stable tie-break. |
| Atomic mutation | SP-035..044 | Stale endpoints, duplicate pair, conflicting commands, allocator exhaustion, injected preflight failure and exact rollback. |
| Pending events | SP-045..048 | Remove-edge cancellation, unrelated-event preservation and immutable captured payload. |
| ID lifecycle | SP-049..052 | Slot reuse, stale handle rejection, generation overflow retirement and no alias. |
| Persistence | SP-053..060 | Snapshot mid-candidate window, restore replay, optional state, v1/v2/v3 decode, v3→v4 migration and preflight limits. |
| Structural audit | SP-061..066 | Typed reason codes, FIFO cap, sequence/drop counters, overflow rollback and deterministic event order. |
| Determinism | SP-067..070 | 20 fixed-seed replays, canonical topology hash, statistics equality and cross-platform digest equality. |
| Stress / negative controls | SP-071..078 | 100,000 updates, continuous budget invariants, high-coactivity/no-predictive-value distractors and false-connection measurement. |

| Fixed-population budgets | SP-079..080 | Global and per-region neuron ceilings, complete region mapping validation, stale/duplicate mapping rejection and topology changes outside the policy boundary. |
| Topology policy | SP-081..082 | Self-loop and directed-cycle allow/reject policy, deterministic bounded cycle traversal and budget exhaustion. |
| M06 reconciliation | SP-083..084 | Pruning removes only deleted SynapseId traces; new IDs start with zero trace; historical M06 events remain; slot reuse never aliases trace state. |
| Commit boundary / audit | SP-085..086 | Active continuation blocks/retries structural commit; M06 potentiation/depression counts are aggregated without duplicate structural audit records. |
| Snapshot resource limits | SP-087..088 | Candidate/evidence and structural audit preflight ceilings; v3→v4 migration and clean restore at boundary values. |

| Batch cancellation / revision | SP-089..090 | Large multi-edge prune scans pending events once, preserves unrelated events and orders cancellations; mutation revision advances once per successful batch and not on failure. |
| STDP restore boundary | SP-091..092 | Enabled initialized trace set reconciles exactly with live synapses after prune/growth; disabled mode clears traces and re-enable/restore remains deterministic. |

| Graph-instance identity | SP-093 | Candidate and region-map state reject a different graph with coincident generation-safe IDs; snapshot restore validates against and rebinds to the restored graph instance. |

| Immediate post-growth snapshot | SP-094 | With enabled/initialized STDP, add an edge and snapshot before the next STDP call; zero trace is present at last_processed_step and restore/replay succeeds. Disabled/uninitialized modes preserve empty trace semantics. |

| Audit trace completeness | SP-095 | Every structural decision/action carries monotonic sequence, step, policy version, evidence provenance/source, graph revision, affected IDs, reason code and cancellation counts; export/replay is deterministic. |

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
- Exact fixture sizes, score thresholds, decay constants, and acceptable false-positive rate remain unfrozen.


## 6. Additional proposed deterministic semantics

- Duplicate evidence within one episode/provenance pair must not increase independent-episode count twice.
- A candidate score should use a frozen bounded numeric representation (fixed-point integer is preferred for cross-platform threshold stability; compare against f64 only if a reproducibility proof is supplied).
- Regional quota accounting proposal: each directed edge consumes one unit in each distinct endpoint region (same-region edge counts once); global synapse count increments once.
- These are planning recommendations only and remain NOT FROZEN.
