# M07-001 Normalized SP-001..SP-144 Traceability Index — Proposed

- Status: PROPOSED / NOT FROZEN; documentary index only.
- Source of truth for scenario and expected outcome text: `docs/planning/M07-001-reference-vectors.md`.
- Source of truth for detailed initial states, actions, expected state and fixture values: `docs/planning/M07-001-canonical-fixtures.md`.
- Source of truth for requirement clauses and proposed test module names: `docs/planning/M07-001-requirement-traceability.md`.
- This index expands the existing range mappings to one row per vector. It does not duplicate or override those normative source files and does not claim executable test coverage.

## Mechanical completeness contract

The generator cross-checks the SP inventory against the governing-requirement range table, vector-family test ownership table and canonical fixture section map. Each row must have exactly one SP ID in the 001..144 domain, at least one governing requirement, at least one proposed future test module, one canonical fixture anchor and an explicit digest disposition. Detailed inputs/actions/results remain in the linked canonical source rows/sections.

- Inventory rows found: 144.
- Rows generated: 144.
- Rows missing vector/requirement/test/fixture mapping: 100.
- Digest/replay vector set derived from NFR-008: 9 IDs (SP-055, SP-069, SP-078, SP-095, SP-114, SP-122, SP-127, SP-135, SP-137).
- Digest N/A means the vector is not assigned a digest/replay acceptance assertion by the current NFR-008 mapping; it does not prohibit incidental state comparison in its test.
- “Required by NFR-008” identifies digest/replay scope only. It does not mean expected bytes/hashes have been frozen or captured from implementation. Reviewer-computed values remain provisional.

## Per-vector normalized mapping

| SP-ID | Governing requirements | Canonical fixture anchor | Proposed future test module(s) | Digest disposition | Scenario / expected outcome (reference inventory) |
|---|---|---|---|---|---|
| SP-001 | FR-006, NFR-001 | §11 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Corroboration-count constraints: minimum distinct episodes and positive-value episode bounds |
| SP-002 | MISSING | §11 | MISSING | N/A — no NFR-008 digest/replay assertion | Confidence minimum and positive formation-threshold bounds |
| SP-003 | MISSING | §11 | MISSING | N/A — no NFR-008 digest/replay assertion | Evidence/decay windows, TTL ordering and Q16.16 decay-factor bounds |
| SP-004 | MISSING | §11 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate, per-candidate evidence, total evidence and per-step evidence capacities |
| SP-005 | MISSING | §11 | MISSING | N/A — no NFR-008 digest/replay assertion | Pruning weight sum, penalty bound, prune/keep ordering, grace/cadence, prune cap and audit capacity |
| SP-006 | MISSING | §11 | MISSING | N/A — no NFR-008 digest/replay assertion | Fixed-population/global and regional budgets, batch/cycle/delay limits and region-quota map completeness |
| SP-007 | FTS-003 | §12 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | One distinct episode only |
| SP-008 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Identical evidence key and payload repeated |
| SP-009 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Same evidence key with conflicting payload |
| SP-010 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Three repeated-association episodes, no predictive/task feedback |
| SP-011 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Three repeated episodes plus positive predictive improvement |
| SP-012 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Three repeated episodes plus positive task feedback |
| SP-013 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Eligibility-only evidence |
| SP-014 | MISSING | §12 | MISSING | N/A — no NFR-008 digest/replay assertion | Negative feedback offsets positive evidence below threshold |
| SP-015 | MISSING | §13 | MISSING | N/A — no NFR-008 digest/replay assertion | Evidence qualification window versus candidate TTL |
| SP-016 | NFR-001 | §13 | MISSING | N/A — no NFR-008 digest/replay assertion | Checked fixed-point accumulation overflow |
| SP-017 | MISSING | §13 | MISSING | N/A — no NFR-008 digest/replay assertion | Confidence below configured minimum |
| SP-018 | FR-006 | §13 | MISSING | N/A — no NFR-008 digest/replay assertion | Equal-score candidates compete for one slot |
| SP-019 | MISSING | §14 | `structural_budget_vectors` | N/A — no NFR-008 digest/replay assertion | Live neuron count equals global neuron cap |
| SP-020 | MISSING | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Region mapping exceeds per-region neuron cap |
| SP-021 | FTS-003 | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate exceeds source out-degree cap |
| SP-022 | MISSING | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate exceeds target in-degree cap |
| SP-023 | MISSING | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate exceeds global synapse cap |
| SP-024 | MISSING | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Same-region edge admission |
| SP-025 | MISSING | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Cross-region edge admission |
| SP-026 | MISSING | §14 | MISSING | N/A — no NFR-008 digest/replay assertion | Same batch prunes then grows within projected capacity |
| SP-027 | MISSING | §15 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Retention score at or above keep threshold (32,768) |
| SP-028 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | First consecutive window below prune threshold |
| SP-029 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Second consecutive low window and minimum age met |
| SP-030 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Minimum age not met |
| SP-031 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Explicitly protected edge |
| SP-032 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Positive predictive/task feedback inside protection window |
| SP-033 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate targets a recently pruned pair inside cooldown |
| SP-034 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Multiple edges equally eligible for pruning |
| SP-035 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Per-step prune budget exhausted |
| SP-036 | MISSING | §15 | MISSING | N/A — no NFR-008 digest/replay assertion | Inactivity alone, while retention score remains above prune threshold |
| SP-037 | NFR-001, NFR-002 | §16 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Remove unknown/stale SynapseId |
| SP-038 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Duplicate removal command |
| SP-039 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Duplicate ordered-pair additions in one batch |
| SP-040 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Remove and add the same ordered pair in one batch |
| SP-041 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Addition references stale/missing endpoint |
| SP-042 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Projected global/region/degree budget fails |
| SP-043 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Valid mixed remove/add batch |
| SP-044 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Any rejected batch |
| SP-045 | NFR-003 | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Batch removes three edges with queued events |
| SP-046 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Pending events for unrelated edges |
| SP-047 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Several events cancelled across steps |
| SP-048 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | M07 staging failure after graph prepare |
| SP-049 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Freed SynapseId slot reused |
| SP-050 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Use old SynapseId after reuse |
| SP-051 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Slot generation at u32::MAX released |
| SP-052 | MISSING | §16 | MISSING | N/A — no NFR-008 digest/replay assertion | Multiple free slots and additions |
| SP-053 | NFR-002, NFR-005, NFR-006 | §17 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Direct v1/v2/v3 decode and migration to v4 |
| SP-054 | MISSING | §17 | MISSING | N/A — no NFR-008 digest/replay assertion | v4 snapshot with structural state None |
| SP-055 | NFR-008 | §17 | MISSING | Required by NFR-008 | v4 mid-window candidate, four retention entries, empty cooldown map and audit |
| SP-056 | NFR-001 | §17 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate count exceeds SnapshotLimits |
| SP-057 | MISSING | §17 | MISSING | N/A — no NFR-008 digest/replay assertion | Nested per-candidate and total evidence exceed limits |
| SP-058 | MISSING | §17 | MISSING | N/A — no NFR-008 digest/replay assertion | Structural audit event count exceeds limit |
| SP-059 | MISSING | §17 | MISSING | N/A — no NFR-008 digest/replay assertion | Region map and both region-budget maps exceed limit |
| SP-060 | MISSING | §17 | MISSING | N/A — no NFR-008 digest/replay assertion | SnapshotStore round-trip after SP-026 structural commit |
| SP-061 | NFR-007 | §18 | `structural_audit_vectors` | N/A — no NFR-008 digest/replay assertion | Cross-kind audit event order |
| SP-062 | MISSING | §18 | MISSING | N/A — no NFR-008 digest/replay assertion | Stable numeric reason/event codes |
| SP-063 | NFR-001, NFR-002 | §18 | MISSING | N/A — no NFR-008 digest/replay assertion | Audit FIFO eviction and whole-batch capacity preflight |
| SP-064 | MISSING | §18 | MISSING | N/A — no NFR-008 digest/replay assertion | Event sequence at u64::MAX |
| SP-065 | FTS-003 | §18 | MISSING | N/A — no NFR-008 digest/replay assertion | Drop-counter overflow reachability |
| SP-066 | MISSING | §18 | MISSING | N/A — no NFR-008 digest/replay assertion | M06 current-step event aggregation |
| SP-067 | MISSING | §19 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 PlasticityStepReport contains potentiation/depression |
| SP-068 | MISSING | §19 | MISSING | N/A — no NFR-008 digest/replay assertion | M06 bounded FIFO evicts old events; five event drafts touch four unique synapses, so `committed_weight_updates=4` |
| SP-069 | NFR-005, NFR-006, NFR-007, NFR-008 | §19 | `structural_audit_vectors`, `structural_canonical_digest` | Required by NFR-008 | Structural event serialization |
| SP-070 | MISSING | §19 | MISSING | N/A — no NFR-008 digest/replay assertion | Export and replay structural audit |
| SP-071 | FR-006, NFR-003 | §20 | `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | 100,000 committed topology operations under fixed budgets |
| SP-072 | MISSING | §20 | MISSING | N/A — no NFR-008 digest/replay assertion | Continuous bounded-invariant sampling |
| SP-073 | MISSING | §20 | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | Labelled positive/negative classification |
| SP-074 | MISSING | §20 | MISSING | N/A — no NFR-008 digest/replay assertion | High-coactivity-only negative control |
| SP-075 | NFR-001, NFR-003 | §20 | `structural_cycle_policy` | N/A — no NFR-008 digest/replay assertion | Deterministic cycle-search work cap |
| SP-076 | MISSING | §20 | `structural_snapshot_preflight` | N/A — no NFR-008 digest/replay assertion | Independent snapshot-array preflight boundaries |
| SP-077 | MISSING | §20 | `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | Repeated allocator churn and generation safety |
| SP-078 | NFR-005, NFR-008 | §20 | `structural_canonical_digest` | Required by NFR-008 | Twenty-run full stress replay and platform equality |
| SP-079 | MISSING | §21 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Fixed-population budget equality and invalid boundaries |
| SP-080 | MISSING | §21 | MISSING | N/A — no NFR-008 digest/replay assertion | External topology mutation invalidates the bound RegionMap |
| SP-081 | MISSING | §21 | `structural_cycle_policy` | N/A — no NFR-008 digest/replay assertion | Self-loop under default policy and explicit rejection |
| SP-082 | MISSING | §21 | MISSING | N/A — no NFR-008 digest/replay assertion | Directed cycle under default policy and RejectNewCycles |
| SP-083 | NFR-007 | §21 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Initialized STDP trace prune, slot reuse and preservation |
| SP-084 | MISSING | §21 | MISSING | N/A — no NFR-008 digest/replay assertion | Disabled and uninitialized STDP reconciliation |
| SP-085 | NFR-002 | §21 | MISSING | N/A — no NFR-008 digest/replay assertion | Active activation continuation during structural boundary |
| SP-086 | FTS-003 | §21 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 weight aggregation is separate from M07 structural audit |
| SP-087 | NFR-001, NFR-002, NFR-005, NFR-006 | §22 | `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | v4 payload exceeds any candidate/evidence/per-candidate/retention/cooldown/region/event ceiling |
| SP-088 | MISSING | §22 | `structural_canonical_digest` | N/A — no NFR-008 digest/replay assertion | v3→v4 migration followed by clean restore |
| SP-089 | NFR-003 | §22 | `structural_batch_complexity_vectors`, `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Multi-edge prune with pending events |
| SP-090 | MISSING | §22 | MISSING | N/A — no NFR-008 digest/replay assertion | Successful and rejected structural batches |
| SP-091 | MISSING | §22 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Enabled initialized STDP after prune and growth |
| SP-092 | MISSING | §22 | MISSING | N/A — no NFR-008 digest/replay assertion | Disabled then re-enabled STDP around topology changes |
| SP-093 | NFR-006 | §22 | MISSING | N/A — no NFR-008 digest/replay assertion | Candidate state replayed against another graph with coincident IDs |
| SP-094 | MISSING | §22 | MISSING | N/A — no NFR-008 digest/replay assertion | Immediate post-growth snapshot with initialized STDP |
| SP-095 | FTS-003, NFR-008 | §23 | `structural_audit_vectors` | Required by NFR-008 | Full NFR-007 structural audit trace |
| SP-096 | FR-006, NFR-001 | §23 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | Qualified candidate without SynapseProposal, or conflicting proposal for same pair |
| SP-097 | MISSING | §23 | MISSING | N/A — no NFR-008 digest/replay assertion | Pruning weights do not sum to 65,536, prune threshold >= keep threshold, or grace_windows < 2 |
| SP-098 | MISSING | §23 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Region map omits a live neuron or quota map omits a mapped region |
| SP-099 | MISSING | §23 | `structural_cycle_policy` | N/A — no NFR-008 digest/replay assertion | RejectNewCycles with max_cycle_visits=0, or traversal exhausts configured budget |
| SP-100 | MISSING | §23 | MISSING | N/A — no NFR-008 digest/replay assertion | Retention signal outside [0,65,536] or last_used_step > observed_step |
| SP-101 | NFR-003 | §23 | `structural_sparse_work_vectors` | N/A — no NFR-008 digest/replay assertion | Sparse candidate provider on a large fixed population |
| SP-102 | MISSING | §23 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | SynapseProposal at weight/delay boundaries and outside bounds |
| SP-103 | NFR-001, NFR-005 | §24 | `structural_canonical_digest`, `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Confidence adjustment uses signed truncation toward zero |
| SP-104 | MISSING | §24 | MISSING | N/A — no NFR-008 digest/replay assertion | Q16.16 decay uses exponentiation by squaring |
| SP-105 | MISSING | §24 | MISSING | N/A — no NFR-008 digest/replay assertion | Evidence window and TTL boundaries |
| SP-106 | MISSING | §24 | MISSING | N/A — no NFR-008 digest/replay assertion | Episode identity is provider-scoped |
| SP-107 | MISSING | §24 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Exact retention weighted score and penalty |
| SP-108 | NFR-001, NFR-002 | §24 | MISSING | N/A — no NFR-008 digest/replay assertion | Partial, missing and duplicate retention evidence |
| SP-109 | MISSING | §24 | `structural_canonical_digest` | N/A — no NFR-008 digest/replay assertion | Retention evaluation cadence and hysteresis |
| SP-110 | FR-006 | §24 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Sparse complete region-map validation |
| SP-111 | NFR-007 | §25 | MISSING | N/A — no NFR-008 digest/replay assertion | External topology mutation after engine binding |
| SP-112 | NFR-001, NFR-002 | §25 | `structural_config_vectors` | N/A — no NFR-008 digest/replay assertion | Structural batch revision overflow |
| SP-113 | NFR-003, NFR-005 | §25 (SP-113..118 cross-reference) | `structural_snapshot_preflight`, `structural_snapshot_vectors` | N/A — no NFR-008 digest/replay assertion | Snapshot byte and array preflight ordering |
| SP-114 | NFR-008 | §25 (SP-113..118 cross-reference) | MISSING | Required by NFR-008 | SnapshotStore recovery with structural payload |
| SP-115 | FR-006, FTS-003, NFR-003 | §25 (SP-113..118 cross-reference) | `structural_canonical_digest`, `structural_stress_vectors` | N/A — no NFR-008 digest/replay assertion | Canonical 100,000 committed-operation workload |
| SP-116 | NFR-007 | §25 (SP-113..118 cross-reference) | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | Labelled false-connection confusion matrix |
| SP-117 | NFR-001, NFR-002, NFR-006 | §25 (SP-113..118 cross-reference) | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Staged M06 reconciliation failure boundary |
| SP-118 | FR-006, FTS-003 | §25 (SP-113..118 cross-reference) | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Post-prune cooldown exact expiry boundary |
| SP-119 | NFR-001, NFR-002, NFR-006 | §26 | `structural_batch_complexity_vectors`, `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | M06 coordinator and step report are an inseparable pair |
| SP-120 | NFR-007 | §26 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | RegionMap replacement is an explicit atomic policy transition |
| SP-121 | FTS-003, NFR-007 | §26 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Positive-feedback protection expiry boundary |
| SP-122 | NFR-007, NFR-008 | §26 | `structural_audit_vectors`, `structural_evidence_vectors` | Required by NFR-008 | Per-episode evidence provenance audit |
| SP-123 | FR-006, FTS-003, NFR-001, NFR-002, NFR-007 | §26 | `structural_canonical_digest`, `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Topology and mutation revision separation |
| SP-124 | NFR-005, NFR-006, NFR-007 | §26 | MISSING | N/A — no NFR-008 digest/replay assertion | Restored graph revision rebinding |
| SP-125 | NFR-007 | §26 | MISSING | N/A — no NFR-008 digest/replay assertion | Ordinary topology revision overflow |
| SP-126 | NFR-007 | §26 | MISSING | N/A — no NFR-008 digest/replay assertion | Existing graph identity token reuse |
| SP-127 | NFR-007, NFR-008 | §27 | `structural_audit_vectors` | Required by NFR-008 | Retention evidence provenance audit |
| SP-128 | FTS-003, NFR-006, NFR-007 | §27 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Homeostasis-only M06 weight bounds |
| SP-129 | NFR-007 | §27 | `structural_arithmetic_vectors`, `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Positive-feedback protection persistence |
| SP-130 | NFR-007 | §27 | MISSING | N/A — no NFR-008 digest/replay assertion | Retention evidence freshness and monotonic use time |
| SP-131 | NFR-007 | §27 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Optional SynapseProposal selection |
| SP-132 | NFR-001, NFR-002, NFR-003, NFR-007 | §27 | `structural_audit_vectors`, `structural_batch_complexity_vectors` | N/A — no NFR-008 digest/replay assertion | Audit batch capacity preflight |
| SP-133 | NFR-006, NFR-007 | §27 | `structural_identity_policy_vectors` | N/A — no NFR-008 digest/replay assertion | Snapshot retention-state coverage |
| SP-134 | FTS-003, NFR-007 | §27 | `structural_false_connection_controls` | N/A — no NFR-008 digest/replay assertion | Fully specified labelled confusion-matrix fixture |
| SP-135 | NFR-005, NFR-006, NFR-007, NFR-008 | §28 | `structural_canonical_digest` | Required by NFR-008 | Canonical digest byte schema |
| SP-136 | FTS-003, NFR-007 | §28 | `structural_evidence_vectors` | N/A — no NFR-008 digest/replay assertion | Terminal rejection of value-free candidates |
| SP-137 | NFR-007, NFR-008 | §28 | `structural_audit_vectors` | Required by NFR-008 | Evidence-record and candidate-decision digest completeness |
| SP-138 | NFR-001, NFR-003, NFR-007 | §28 | `structural_arithmetic_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate capacity eviction and evidence caps are deterministic and atomic |
| SP-139 | NFR-002, NFR-007 | §28 | `structural_pruning_vectors` | N/A — no NFR-008 digest/replay assertion | Candidate-cooldown hard capacity |
| SP-140 | NFR-007 | §28 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | Graph-step boundary pairing |
| SP-141 | NFR-007 | §28 | `structural_m06_integration_vectors` | N/A — no NFR-008 digest/replay assertion | Empty structural boundary is a no-op for graph/M06 topology |
| SP-142 | NFR-007 | §28 | MISSING | N/A — no NFR-008 digest/replay assertion | Active continuation blocks every structural boundary |
| SP-143 | NFR-007 | §9 | `structural_transaction_vectors` | N/A — no NFR-008 digest/replay assertion | M07 transaction scope starts after M06 weight/event commit |
| SP-144 | NFR-007 | §9 | MISSING | N/A — no NFR-008 digest/replay assertion | Prepared graph batch exposes exact SynapseIds before commit |

## Remaining acceptance work

1. Review every fixture anchor against the exact subsection and confirm any vector-specific delta to a shared baseline is explicit.
2. Add or verify exact initial-state, operation-sequence, typed-result, post-state and no-mutation assertions for every vector; this index deliberately links rather than copies those details.
3. For every “Required by NFR-008” row, complete the domain, canonical byte schema, expected byte length/hash, permutation/restore/platform controls and provenance of each expected value (reviewer-computed versus implementation-captured).
4. For every row, identify the future executable test case name within its proposed module; module ownership alone is not an implemented test.
5. Mechanically validate no duplicate/missing SP IDs and ensure all governing requirement clauses have at least one mapped vector.

## Status boundary

All rows remain documentary/proposed. No Rust source/tests/Cargo/runtime changes, no executable M07 vectors or benchmarks are claimed. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; PV-45 remains OPEN until detailed fixture assertions and executable evidence are accepted.
