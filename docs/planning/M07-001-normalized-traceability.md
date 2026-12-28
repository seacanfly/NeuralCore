# M07-001 Normalized SP-001..SP-144 Traceability Index — Proposed

- Status: PROPOSED / NOT FROZEN; documentary index only.
- Scenario and expected outcome source: `docs/planning/M07-001-reference-vectors.md`.
- Detailed initial states, actions and expected state source: `docs/planning/M07-001-canonical-fixtures.md`.
- Governing clauses and proposed test-module ownership source: `docs/planning/M07-001-requirement-traceability.md`.
- This index expands range mappings into one row per SP ID; it does not replace source files or claim executable coverage.

## Mechanical completeness contract

The index expands the existing requirement and test-module ranges and assigns the canonical fixture section that owns each vector. It checks that each SP ID in 001..144 has a scenario row, at least one requirement mapping, at least one proposed future test module, one fixture anchor and an explicit digest disposition. Detailed test inputs/actions/results remain in the linked canonical source rows/sections and must still be reviewed individually.

- Inventory rows found: 144.
- Rows generated: 144.
- Rows missing vector/requirement/test/fixture mapping: 0.
- Digest/replay vector set derived from NFR-008: 10 IDs (SP-055, SP-069, SP-070, SP-078, SP-095, SP-114, SP-122, SP-127, SP-135, SP-137).
- Digest N/A means no NFR-008 digest/replay acceptance assertion is assigned; it does not prohibit incidental state comparisons.
- “Required by NFR-008” does not mean expected bytes/hashes are frozen or captured from implementation. Reviewer-computed values remain provisional.

## Per-vector normalized mapping

| SP-ID | Governing requirements | Canonical fixture anchor | Proposed future test module(s) | Digest disposition | Scenario / expected outcome (reference inventory) |
|---|---|---|---|---|---|
| SP-001 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Corroboration-count constraints: minimum distinct episodes and positive-value episode bounds |
| SP-002 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Confidence minimum and positive formation-threshold bounds |
| SP-003 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Evidence/decay windows, TTL ordering and Q16.16 decay-factor bounds |
| SP-004 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate, per-candidate evidence, total evidence and per-step evidence capacities |
| SP-005 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Pruning weight sum, penalty bound, prune/keep ordering, grace/cadence, prune cap and audit capacity |
| SP-006 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Fixed-population/global and regional budgets, batch/cycle/delay limits and region-quota map completeness |
| SP-007 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | One distinct episode only |
| SP-008 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Identical evidence key and payload repeated |
| SP-009 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Same evidence key with conflicting payload |
| SP-010 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Three repeated-association episodes, no predictive/task feedback |
| SP-011 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Three repeated episodes plus positive predictive improvement |
| SP-012 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Three repeated episodes plus positive task feedback |
| SP-013 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Eligibility-only evidence |
| SP-014 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Negative feedback offsets positive evidence below threshold |
| SP-015 | FTS-003 | §13 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Evidence qualification window versus candidate TTL |
| SP-016 | FTS-003, NFR-001 | §13 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Checked fixed-point accumulation overflow |
| SP-017 | FTS-003, NFR-001 | §13 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Confidence below configured minimum |
| SP-018 | FR-006, FTS-003 | §13 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Equal-score candidates compete for one slot |
| SP-019 | FR-006 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Live neuron count equals global neuron cap |
| SP-020 | FR-006 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Region mapping exceeds per-region neuron cap |
| SP-021 | FR-006, FTS-003 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate exceeds source out-degree cap |
| SP-022 | FR-006, FTS-003 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate exceeds target in-degree cap |
| SP-023 | FR-006, FTS-003 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate exceeds global synapse cap |
| SP-024 | FR-006, FTS-003 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Same-region edge admission |
| SP-025 | FR-006, FTS-003 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Cross-region edge admission |
| SP-026 | FR-006, FTS-003 | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Same batch prunes then grows within projected capacity |
| SP-027 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Retention score at or above keep threshold (32,768) |
| SP-028 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | First consecutive window below prune threshold |
| SP-029 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Second consecutive low window and minimum age met |
| SP-030 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Minimum age not met |
| SP-031 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Explicitly protected edge |
| SP-032 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Positive predictive/task feedback inside protection window |
| SP-033 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate targets a recently pruned pair inside cooldown |
| SP-034 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Multiple edges equally eligible for pruning |
| SP-035 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Per-step prune budget exhausted |
| SP-036 | FR-006, FTS-003 | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Inactivity alone, while retention score remains above prune threshold |
| SP-037 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Remove unknown/stale SynapseId |
| SP-038 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Duplicate removal command |
| SP-039 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Duplicate ordered-pair additions in one batch |
| SP-040 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Remove and add the same ordered pair in one batch |
| SP-041 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Addition references stale/missing endpoint |
| SP-042 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Projected global/region/degree budget fails |
| SP-043 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Valid mixed remove/add batch |
| SP-044 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Any rejected batch |
| SP-045 | FR-006, NFR-001, NFR-002, NFR-003 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Batch removes three edges with queued events |
| SP-046 | FR-006, NFR-001, NFR-002, NFR-003 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Pending events for unrelated edges |
| SP-047 | FR-006, NFR-001, NFR-002, NFR-003 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Several events cancelled across steps |
| SP-048 | FR-006, NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | M07 staging failure after graph prepare |
| SP-049 | FR-006, NFR-001 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Freed SynapseId slot reused |
| SP-050 | FR-006, NFR-001 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Use old SynapseId after reuse |
| SP-051 | FR-006, NFR-001 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Slot generation at u32::MAX released |
| SP-052 | FR-006, NFR-001 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Multiple free slots and additions |
| SP-053 | NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Direct v1/v2/v3 decode and migration to v4 |
| SP-054 | NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | v4 snapshot with structural state None |
| SP-055 | NFR-002, NFR-005, NFR-006, NFR-008 | §17 | `structural_snapshot_vectors` | Required by NFR-008 | v4 mid-window candidate, four retention entries, empty cooldown map and audit |
| SP-056 | NFR-001, NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate count exceeds SnapshotLimits |
| SP-057 | NFR-001, NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Nested per-candidate and total evidence exceed limits |
| SP-058 | NFR-001, NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Structural audit event count exceeds limit |
| SP-059 | NFR-001, NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Region map and both region-budget maps exceed limit |
| SP-060 | NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | SnapshotStore round-trip after SP-026 structural commit |
| SP-061 | NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | Cross-kind audit event order |
| SP-062 | NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | Stable numeric reason/event codes |
| SP-063 | NFR-001, NFR-002, NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | Audit FIFO eviction and whole-batch capacity preflight |
| SP-064 | NFR-001, NFR-002, NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | Event sequence at u64::MAX |
| SP-065 | FTS-003, NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | Drop-counter overflow reachability |
| SP-066 | FTS-003, NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | M06 current-step event aggregation |
| SP-067 | FTS-003 | §19 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 PlasticityStepReport contains potentiation/depression |
| SP-068 | FTS-003 | §19 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 bounded FIFO evicts old events; five event drafts touch four unique synapses, so `committed_weight_updates=4` |
| SP-069 | FTS-003, NFR-005, NFR-006, NFR-007, NFR-008 | §19 | `structural_audit_vectors`, `structural_canonical_digest` | Required by NFR-008 | Structural event serialization |
| SP-070 | FTS-003, NFR-005, NFR-006, NFR-007, NFR-008 | §19 | `structural_audit_vectors`, `structural_canonical_digest` | Required by NFR-008 | Export and replay structural audit |
| SP-071 | FR-006, FTS-003, NFR-003 | §20 | `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | 100,000 committed topology operations under fixed budgets |
| SP-072 | FR-006, FTS-003 | §20 | `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | Continuous bounded-invariant sampling |
| SP-073 | FR-006, FTS-003 | §20 | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | Labelled positive/negative classification |
| SP-074 | FR-006, FTS-003 | §20 | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | High-coactivity-only negative control |
| SP-075 | FR-006, FTS-003, NFR-001, NFR-003 | §20 | `structural_cycle_policy` | N/A — no NFR-008 digest/replay assertion | Deterministic cycle-search work cap |
| SP-076 | FR-006, FTS-003, NFR-001, NFR-003 | §20 | `structural_snapshot_preflight` | N/A — no NFR-008 digest/replay assertion | Independent snapshot-array preflight boundaries |
| SP-077 | FR-006, FTS-003, NFR-001, NFR-003 | §20 | `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | Repeated allocator churn and generation safety |
| SP-078 | FR-006, FTS-003, NFR-003, NFR-005, NFR-008 | §20 | `structural_canonical_digest`, `structural_stress_vectors` | Required by NFR-008 | Twenty-run full stress replay and platform equality |
| SP-079 | FR-006 | §21 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Fixed-population budget equality and invalid boundaries |
| SP-080 | FR-006 | §21 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | External topology mutation invalidates the bound RegionMap |
| SP-081 | FR-006 | §21 | `structural_cycle_policy`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Self-loop under default policy and explicit rejection |
| SP-082 | FR-006 | §21 | `structural_cycle_policy`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Directed cycle under default policy and RejectNewCycles |
| SP-083 | NFR-007 | §21 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Initialized STDP trace prune, slot reuse and preservation |
| SP-084 | NFR-007 | §21 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Disabled and uninitialized STDP reconciliation |
| SP-085 | NFR-002, NFR-007 | §21 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Active activation continuation during structural boundary |
| SP-086 | FTS-003, NFR-007 | §21 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 weight aggregation is separate from M07 structural audit |
| SP-087 | NFR-001, NFR-002, NFR-005, NFR-006, NFR-007 | §22 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | v4 payload exceeds any candidate/evidence/per-candidate/retention/cooldown/region/event ceiling |
| SP-088 | NFR-002, NFR-005, NFR-006, NFR-007 | §22 | `structural_canonical_digest`, `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | v3→v4 migration followed by clean restore |
| SP-089 | NFR-002, NFR-003, NFR-005, NFR-007 | §22 | `structural_batch_complexity_vectors`, `structural_canonical_digest`, `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Multi-edge prune with pending events |
| SP-090 | NFR-002, NFR-005, NFR-007 | §22 | `structural_batch_complexity_vectors`, `structural_canonical_digest`, `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Successful and rejected structural batches |
| SP-091 | NFR-002, NFR-005, NFR-007 | §22 | `structural_canonical_digest`, `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Enabled initialized STDP after prune and growth |
| SP-092 | NFR-002, NFR-005, NFR-007 | §22 | `structural_canonical_digest`, `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Disabled then re-enabled STDP around topology changes |
| SP-093 | NFR-002, NFR-005, NFR-006, NFR-007 | §22 | `structural_canonical_digest`, `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate state replayed against another graph with coincident IDs |
| SP-094 | NFR-002, NFR-005, NFR-006, NFR-007 | §22 | `structural_canonical_digest`, `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Immediate post-growth snapshot with initialized STDP |
| SP-095 | FTS-003, NFR-005, NFR-006, NFR-007, NFR-008 | §23 | `structural_audit_vectors`, `structural_canonical_digest` | Required by NFR-008 | Full NFR-007 structural audit trace |
| SP-096 | FR-006, FTS-003, NFR-001 | §23 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | Qualified candidate without SynapseProposal, or conflicting proposal for same pair |
| SP-097 | FR-006, FTS-003, NFR-001 | §23 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | Pruning weights do not sum to 65,536, prune threshold >= keep threshold, or grace_windows < 2 |
| SP-098 | FR-006, FTS-003, NFR-001 | §23 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Region map omits a live neuron or quota map omits a mapped region |
| SP-099 | FR-006, FTS-003, NFR-001 | §23 | `structural_cycle_policy`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | RejectNewCycles with max_cycle_visits=0, or traversal exhausts configured budget |
| SP-100 | FR-006, FTS-003, NFR-001 | §23 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Retention signal outside [0,65,536] or last_used_step > observed_step |
| SP-101 | FR-006, FTS-003, NFR-003 | §23 | `structural_sparse_work_vectors` | N/A — no NFR-008 digest/replay assertion | Sparse candidate provider on a large fixed population |
| SP-102 | FR-006, FTS-003 | §23 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | SynapseProposal at weight/delay boundaries and outside bounds |
| SP-103 | FTS-003, NFR-001, NFR-005 | §24 | `structural_arithmetic_vectors`, `structural_canonical_digest`, `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Confidence adjustment uses signed truncation toward zero |
| SP-104 | FTS-003, NFR-001, NFR-005 | §24 | `structural_arithmetic_vectors`, `structural_canonical_digest`, `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Q16.16 decay uses exponentiation by squaring |
| SP-105 | FTS-003 | §24 | `structural_arithmetic_vectors`, `structural_canonical_digest`, `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Evidence window and TTL boundaries |
| SP-106 | FTS-003 | §24 | `structural_arithmetic_vectors`, `structural_canonical_digest`, `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Episode identity is provider-scoped |
| SP-107 | FTS-003 | §24 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Exact retention weighted score and penalty |
| SP-108 | FTS-003, NFR-001, NFR-002 | §24 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Partial, missing and duplicate retention evidence |
| SP-109 | FTS-003 | §24 | `structural_arithmetic_vectors`, `structural_canonical_digest`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Retention evaluation cadence and hysteresis |
| SP-110 | FR-006 | §24 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Sparse complete region-map validation |
| SP-111 | FR-006, NFR-007 | §25 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | External topology mutation after engine binding |
| SP-112 | FR-006, NFR-001, NFR-002, NFR-007 | §25 | `structural_config_vectors`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Structural batch revision overflow |
| SP-113 | NFR-001, NFR-002, NFR-003, NFR-005 | §25 (SP-113..118 cross-reference) | `structural_snapshot_preflight`, `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Snapshot byte and array preflight ordering |
| SP-114 | NFR-002, NFR-005, NFR-008 | §25 (SP-113..118 cross-reference) | `structural_snapshot_vectors` | Required by NFR-008 | SnapshotStore recovery with structural payload |
| SP-115 | FR-006, FTS-003, NFR-003 | §25 (SP-113..118 cross-reference) | `structural_canonical_digest`, `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | Canonical 100,000 committed-operation workload |
| SP-116 | FTS-003, NFR-007 | §25 (SP-113..118 cross-reference) | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | Labelled false-connection confusion matrix |
| SP-117 | NFR-001, NFR-002, NFR-006, NFR-007 | §25 (SP-113..118 cross-reference) | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Staged M06 reconciliation failure boundary |
| SP-118 | FR-006, FTS-003 | §25 (SP-113..118 cross-reference) | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Post-prune cooldown exact expiry boundary |
| SP-119 | FR-006, NFR-001, NFR-002, NFR-006 | §26 | `structural_batch_complexity_vectors`, `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 coordinator and step report are an inseparable pair |
| SP-120 | FR-006, NFR-001, NFR-002, NFR-006, NFR-007 | §26 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | RegionMap replacement is an explicit atomic policy transition |
| SP-121 | FTS-003, NFR-007 | §26 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Positive-feedback protection expiry boundary |
| SP-122 | NFR-007, NFR-008 | §26 | `structural_audit_vectors`, `structural_evidence_vectors` | Required by NFR-008 | Per-episode evidence provenance audit |
| SP-123 | FR-006, FTS-003, NFR-001, NFR-002, NFR-007 | §26 | `structural_canonical_digest`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Topology and mutation revision separation |
| SP-124 | FR-006, FTS-003, NFR-001, NFR-002, NFR-005, NFR-006, NFR-007 | §26 | `structural_canonical_digest`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Restored graph revision rebinding |
| SP-125 | FR-006, FTS-003, NFR-001, NFR-005, NFR-006, NFR-007 | §26 | `structural_canonical_digest`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Ordinary topology revision overflow |
| SP-126 | FR-006, FTS-003, NFR-001, NFR-005, NFR-006, NFR-007 | §26 | `structural_canonical_digest`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Existing graph identity token reuse |
| SP-127 | FR-006, NFR-007, NFR-008 | §27 | `structural_audit_vectors`, `structural_canonical_digest` | Required by NFR-008 | Retention evidence provenance audit |
| SP-128 | FR-006, FTS-003, NFR-006, NFR-007 | §27 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Homeostasis-only M06 weight bounds |
| SP-129 | FR-006, FTS-003, NFR-007 | §27 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Positive-feedback protection persistence |
| SP-130 | FR-006, FTS-003, NFR-007 | §27 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Retention evidence freshness and monotonic use time |
| SP-131 | FR-006, FTS-003, NFR-007 | §27 | `structural_arithmetic_vectors`, `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Optional SynapseProposal selection |
| SP-132 | FR-006, NFR-001, NFR-002, NFR-003, NFR-007 | §27 | `structural_audit_vectors`, `structural_batch_complexity_vectors` | N/A — no NFR-008 digest/replay assertion | Audit batch capacity preflight |
| SP-133 | FR-006, NFR-001, NFR-002, NFR-006, NFR-007 | §27 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Snapshot retention-state coverage |
| SP-134 | FR-006, FTS-003, NFR-007 | §27 | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | Fully specified labelled confusion-matrix fixture |
| SP-135 | FR-006, NFR-005, NFR-006, NFR-007, NFR-008 | §28 | `structural_canonical_digest` | Required by NFR-008 | Canonical digest byte schema |
| SP-136 | FR-006, FTS-003, NFR-007 | §28 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Terminal rejection of value-free candidates |
| SP-137 | FR-006, FTS-003, NFR-007, NFR-008 | §28 | `structural_audit_vectors` | Required by NFR-008 | Evidence-record and candidate-decision digest completeness |
| SP-138 | FR-006, FTS-003, NFR-001, NFR-003, NFR-007 | §28 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate capacity eviction and evidence caps are deterministic and atomic |
| SP-139 | FR-006, FTS-003, NFR-001, NFR-002, NFR-003, NFR-007 | §28 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate-cooldown hard capacity |
| SP-140 | FR-006, NFR-001, NFR-002, NFR-007 | §28 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Graph-step boundary pairing |
| SP-141 | FR-006, NFR-001, NFR-002, NFR-007 | §28 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Empty structural boundary is a no-op for graph/M06 topology |
| SP-142 | FR-006, NFR-001, NFR-002, NFR-007 | §28 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Active continuation blocks every structural boundary |
| SP-143 | FR-006, NFR-001, NFR-002, NFR-007 | §9 | `structural_m06_integration_vectors`, `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | M07 transaction scope starts after M06 weight/event commit |
| SP-144 | FR-006, NFR-001, NFR-002, NFR-007 | §9 | `structural_m06_integration_vectors`, `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Prepared graph batch exposes exact SynapseIds before commit |

## Remaining acceptance work

1. Review each fixture anchor against the exact subsection and confirm vector-specific deltas to shared baselines.
2. Verify exact initial state, operation sequence, typed result, post-state and no-mutation assertions for every vector; this index links rather than duplicates those details.
3. For every digest-required row, complete domain, canonical byte schema, expected byte length/hash, permutation/restore/platform controls and provenance (reviewer-computed versus implementation-captured).
4. Identify the future executable test case name within each proposed module; module ownership is not implemented test evidence.
5. Mechanically validate no duplicate/missing SP IDs and ensure every governing requirement clause has vector coverage.

## Status boundary

All rows remain documentary/proposed. No Rust source/tests/Cargo/runtime changes, no executable M07 vectors or benchmarks are claimed. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; PV-45 remains OPEN until detailed fixture assertions and executable evidence are accepted.
