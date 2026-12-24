# M07-001 Requirement-to-Vector and Future Test Traceability — Proposed

- Status: PROPOSED / NOT FROZEN; planning-only.
- Canonical vector inventory: `docs/planning/M07-001-reference-vectors.md`, SP-001..SP-136. Canonical small-graph and boundary fixtures: `docs/planning/M07-001-canonical-fixtures.md`.
- This matrix is the sole proposed mapping from governing requirements to vector families and future executable test names. A Planning Gate must verify every vector is mapped and every requirement is covered.

## 1. Governing requirement mapping

| Requirement | Required outcome | Vector IDs | Future executable test modules |
|---|---|---|---|
| FR-006 | Automatic growth/pruning; budgets, deduplication and ID safety | SP-001..006, SP-018..052, SP-071..082, SP-096..102, SP-110..112, SP-115, SP-118..120, SP-123..136 | `structural_config_vectors`, `structural_growth_vectors`, `structural_budget_vectors`, `structural_pruning_vectors`, `structural_transaction_vectors`, `structural_stress` |
| FTS-003 | Create/strengthen/weaken/prune from spikes, eligibility, feedback and budgets; prevent false connections and unbounded growth | SP-007..018, SP-021..036, SP-065..078, SP-086, SP-095..109, SP-115..116, SP-118, SP-121, SP-123..126 | `structural_evidence_vectors`, `structural_retention_vectors`, `structural_false_connection_controls`, `structural_stress` |
| NFR-001 | Safe Rust, minimal justified unsafe, bounded resources and malformed-input isolation | SP-001..006, SP-016..017, SP-037..052, SP-056..059, SP-063..064, SP-075..077, SP-087, SP-096..100, SP-103..104, SP-108, SP-112..113, SP-117, SP-119..120, SP-123..126 | `structural_invalid_input_and_overflow`, `structural_transaction_faults`, `structural_resource_limits`, `structural_m06_staging` |
| NFR-002 | Bounded inputs, explicit errors, atomic commits and crash recovery | SP-037..048, SP-053..060, SP-063..064, SP-085, SP-087..094, SP-108, SP-112..114, SP-117, SP-119..120, SP-123..124 | `structural_atomicity`, `structural_snapshot_migration`, `structural_store_recovery`, `structural_continuation_boundary` |
| NFR-003 | Sparse computation and measurable resource/latency without unsupported performance claims | SP-045..047, SP-071, SP-075..078, SP-089, SP-101, SP-113, SP-115 | `structural_sparse_work`, `structural_pending_event_complexity`, `structural_stress_benchmark` |
| NFR-005 | Windows/Linux build and platform-neutral persistence | SP-053..060, SP-069..072, SP-087..095, SP-103..104, SP-113..115, SP-119, SP-124..126 | `structural_snapshot_cross_platform`, `structural_replay_cross_platform` |
| NFR-006 | Versioned contracts/schema, documented API and low coupling | SP-053..060, SP-069..070, SP-087..088, SP-093..095, SP-117, SP-119..120, SP-124..126 | `structural_public_contracts`, `structural_snapshot_v4_migration`, `structural_module_boundary` |
| NFR-007 | Input-to-output provenance, module/generation/state revision traceability | SP-061..070, SP-083..095, SP-111..112, SP-116..117, SP-120..SP-136 | `structural_audit_trace_completeness`, `structural_generation_trace`, `structural_revision_trace` |
| NFR-008 | Fixed-seed, ordered, reproducible state/topology hashes | SP-018, SP-034, SP-047, SP-052, SP-069..072, SP-078, SP-082, SP-088..095, SP-103..106, SP-109, SP-115..SP-136 | `structural_deterministic_replay`, `structural_canonical_digest` |

## 2. Vector family ownership

| Vector range | Family | Primary future test module |
|---|---|---|
| SP-001..006, SP-112 | Configuration and capacity validation | `structural_config_vectors` |
| SP-007..018, SP-103..106 | Evidence, qualification, provenance and score | `structural_evidence_vectors` |
| SP-019..026 | Fixed-population, region, degree and global budgets | `structural_budget_vectors` |
| SP-027..036, SP-107..109, SP-118, SP-121, SP-129..130, SP-136 | Retention, grace, protection, cooldown and prune ordering | `structural_pruning_vectors` |
| SP-037..052 | Atomic graph batch, pending events and generation-safe IDs | `structural_transaction_vectors` |
| SP-053..060, SP-087..088, SP-113..114 | Snapshot v4, preflight and durable recovery | `structural_snapshot_vectors` |
| SP-061..070, SP-095, SP-122, SP-127, SP-132 | Structural event log, counters and export | `structural_audit_vectors` |
| SP-071..078, SP-115..116, SP-134..135 | Stress, deterministic replay and false-connection controls | `structural_stress_vectors` |
| SP-079..082, SP-098..100, SP-110..112, SP-120, SP-123..126, SP-133 | Region/topology/identity/revision policy | `structural_identity_policy_vectors` |
| SP-083..086, SP-091..094, SP-117, SP-119 | M06 trace reconciliation, continuations and staged commit | `structural_m06_integration_vectors` |
| SP-096..097, SP-102..109, SP-118, SP-121, SP-128..131, SP-136 | Proposal bounds, fixed-point arithmetic and retention cadence | `structural_arithmetic_vectors` |
| SP-089..090, SP-119, SP-132 | One-pass event cancellation and revision semantics | `structural_batch_complexity_vectors` |
| SP-101 | Sparse candidate generation | `structural_sparse_work_vectors` |

## 3. Coverage rules

1. Every SP row must be linked to at least one governing requirement and one future executable test module.
2. Every FR-006, FTS-003 and applicable NFR acceptance statement must link to at least one SP row; no prose-only coverage is accepted.
3. The future test module names above are proposed stable names; implementation may add subtests but must not silently remove a mapped requirement.
4. Exact canonical fixture bytes/values and expected state/digest oracles are still required before the Planning Gate. SP-118..SP-136 add cooldown, M06 report pairing, region-map replacement, feedback-protection persistence, per-episode provenance, audit-capacity, digest-schema and exact classification-fixture cases. This matrix does not claim that a test is implemented or passed.
5. NFR-005 exact-head CI is a build/platform check; it does not substitute for the cross-platform deterministic replay tests.
6. NFR-007 audit fields must include provider/episode provenance, policy version, graph mutation revision, event sequence, simulation step, affected IDs, reason and pending-event cancellation count.
