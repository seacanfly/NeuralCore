# M07-001 Requirement-to-Vector and Future Test Traceability — Proposed

- Status: PROPOSED / NOT FROZEN; planning-only.
- Canonical vector inventory: `docs/planning/M07-001-reference-vectors.md`, SP-001..SP-144. Canonical small-graph and boundary fixtures: `docs/planning/M07-001-canonical-fixtures.md`.
- This matrix is the sole proposed mapping from governing requirements to vector families and future executable test names. A Planning Gate must verify every vector is mapped and every requirement is covered.

## 1. Governing requirement mapping

| Requirement | Required outcome | Vector IDs | Future executable test modules |
|---|---|---|---|
| FR-006 | Automatic growth/pruning; budgets, deduplication and ID safety | SP-001..006, SP-018..052, SP-071..082, SP-096..102, SP-110..112, SP-115, SP-118..120, SP-123..144 | `structural_config_vectors`, `structural_growth_vectors`, `structural_budget_vectors`, `structural_pruning_vectors`, `structural_transaction_vectors`, `structural_stress` |
| FTS-003 | Create/strengthen/weaken/prune from spikes, eligibility, feedback and budgets; prevent false connections and unbounded growth | SP-007..018, SP-021..036, SP-065..078, SP-086, SP-095..109, SP-115..116, SP-118, SP-121, SP-123..126, SP-128..131, SP-134, SP-136..139 | `structural_evidence_vectors`, `structural_retention_vectors`, `structural_false_connection_controls`, `structural_stress` |
| NFR-001 | Safe Rust, minimal justified unsafe, bounded resources and malformed-input isolation | SP-001..006, SP-016..017, SP-037..052, SP-056..059, SP-063..064, SP-075..077, SP-087, SP-096..100, SP-103..104, SP-108, SP-112..113, SP-117, SP-119..120, SP-123..126, SP-132..133, SP-138..144 | `structural_invalid_input_and_overflow`, `structural_transaction_faults`, `structural_resource_limits`, `structural_m06_staging` |
| NFR-002 | Bounded inputs, explicit errors, atomic commits and crash recovery | SP-037..048, SP-053..060, SP-063..064, SP-085, SP-087..094, SP-108, SP-112..114, SP-117, SP-119..120, SP-123..124, SP-132..133, SP-139..144 | `structural_atomicity`, `structural_snapshot_migration`, `structural_store_recovery`, `structural_continuation_boundary` |
| NFR-003 | Sparse computation and measurable resource/latency without unsupported performance claims | SP-045..047, SP-071, SP-075..078, SP-089, SP-101, SP-113, SP-115, SP-132, SP-138..139 | `structural_sparse_work`, `structural_pending_event_complexity`, `structural_stress_benchmark` |
| NFR-005 | Windows/Linux build and platform-neutral persistence | SP-053..060, SP-069..072, SP-087..095, SP-103..104, SP-113..115, SP-124..126, SP-128, SP-135 | `structural_snapshot_cross_platform`, `structural_replay_cross_platform` |
| NFR-006 | Versioned contracts/schema, documented API and low coupling | SP-053..060, SP-069..070, SP-087..088, SP-093..095, SP-117, SP-119..120, SP-124..126, SP-128, SP-133, SP-135 | `structural_public_contracts`, `structural_snapshot_v4_migration`, `structural_module_boundary` |
| NFR-007 | Input-to-output provenance, module/generation/state revision traceability | SP-061..070, SP-083..095, SP-111..112, SP-116..117, SP-120..SP-144 | `structural_audit_trace_completeness`, `structural_generation_trace`, `structural_revision_trace` |
| NFR-008 | Fixed-seed, ordered, reproducible state/topology hashes | SP-018, SP-034, SP-047, SP-052, SP-069..072, SP-078, SP-082, SP-088..095, SP-103..106, SP-109, SP-115..SP-144 | `structural_deterministic_replay`, `structural_canonical_digest` |

## 1A. Clause-level ownership and acceptance traceability

| Governing clause | M06/M07 ownership boundary | Canonical vectors / existing evidence | Future executable test modules and completion boundary |
|---|---|---|---|
| FR-006: controlled growth only after evidence threshold; reject below-threshold candidates | M07 StructuralPlasticityEngine consumes versioned provider records; one-shot co-activity cannot form an edge | SP-007..018, SP-096, SP-103..106, SP-122, SP-131, SP-136 | `structural_evidence_vectors`, `structural_growth_vectors`; caller-supplied synthetic provider in M07 tests |
| FR-006: global/per-region/per-neuron budgets, duplicate prevention and generation-safe IDs | M07 owns fixed-population and synapse budgets, pair deduplication, staged allocator and atomic graph batch | SP-019..026, SP-037..052, SP-079..080, SP-098, SP-110..112, SP-123..126, SP-133 | `structural_budget_vectors`, `structural_transaction_vectors`, `structural_identity_policy_vectors` |
| FR-006: low-value edges decay/prune after grace; useful/rare edges survive | M07 owns multi-signal retention score, grace/hysteresis, protection, cooldown and prune ordering | SP-027..036, SP-100, SP-107..109, SP-118, SP-121, SP-127, SP-129..130, SP-139 | `structural_pruning_vectors`, `structural_arithmetic_vectors` |
| FR-006: at least 100,000 topology operations without budget violation | M07 owns deterministic growth/prune batch schedule and continuous budget assertions | SP-071..072, SP-077..078, SP-115 | `structural_stress_vectors`; benchmark is correctness-gated, wall-clock/RSS informational |
| FR-006: 20 fixed-input replays yield identical topology hash/statistics | M07 owns canonical byte schema, allocator/event/candidate/retention digests and cross-platform replay | SP-067..071, SP-078, SP-088..095, SP-103..106, SP-115, SP-123..127, SP-135 | `structural_deterministic_replay`, `structural_canonical_digest`; Ubuntu/Windows exact equality |
| FR-006: graph-step and structural commit boundary | M07 rejects stale graph-step pairing before later validation, treats evidence-only empty deltas as graph/M06-topology no-ops, blocks active continuations and stages M06 reconciliation against exact prepared SynapseIds before one infallible graph commit | SP-140..144 | `structural_transaction_vectors`, `structural_m06_integration_vectors` |
| FTS-003: growth from repeated activity, eligibility, prediction and task feedback | M07 owns typed evidence intake/qualification; the first live production evidence provider is deferred to M11, while M07 uses a deterministic synthetic provider for contract tests | SP-007..018, SP-103..106, SP-122, SP-131, SP-136 | `structural_evidence_vectors`; M07 engine acceptance does not by itself claim end-to-end FTS-003 completion before M11 provider integration |
| FTS-003: strengthen/weaken existing connections | M06 owns STDP/Hebbian/Homeostasis weight changes; M07 does not duplicate them and only aggregates current-step report counts | Existing M06 STDP-001..022, HB-001..015, HC-001..039, MB-001..009; M07 SP-067, SP-086, SP-119, SP-128 | Existing M06 rule/coordinator suites plus `structural_m06_integration_vectors`; no second weight-change implementation in M07 |
| FTS-003: prune low-value connections and retain useful connections | M07 owns retention/pruning; M06 remains fixed-topology weight learner | SP-027..036, SP-083..086, SP-091..092, SP-107..109, SP-118, SP-121, SP-127, SP-129..130, SP-139 | `structural_pruning_vectors`, `structural_m06_integration_vectors` |
| FTS-003: false-connection control and bounded growth | M07 owns negative corroboration, labelled classification and bounded candidate growth; cycle traversal, snapshot preflight and stress workload have separate test ownership | SP-010, SP-073..074, SP-116, SP-134, SP-136, SP-138 | `structural_false_connection_controls`, `structural_resource_limits` |
| FTS-003: evidence and decision provenance | M07 binds evidence acceptance/rejection and candidate decisions to canonical record/evidence-set digests; retention evidence/prune decisions use the latest retention-record digest | SP-061..070, SP-095, SP-122, SP-127, SP-132, SP-137 | `structural_audit_vectors`, `structural_audit_trace_completeness` |
| FTS-003: candidate and cooldown capacity | M07 enforces deterministic candidate eviction, all-or-nothing evidence overflow and a hard live-cooldown ceiling | SP-015..018, SP-138..139 | `structural_resource_limits`, `structural_pruning_vectors` |
| NFR-001: safe Rust, bounded resources and malformed-input isolation | M07 adds no unsafe code; external DTO/config/snapshot arrays and candidate/evidence/cooldown capacities are bounded; arithmetic/input validation rejects malformed values; failed staged transactions preserve committed state | SP-001..006, SP-016..017, SP-037..052, SP-056..059, SP-063..064, SP-075..077, SP-087, SP-096..100, SP-103..104, SP-108, SP-112..113, SP-117, SP-119..120, SP-123..126, SP-132..133, SP-138..144 | `structural_invalid_input_and_overflow`, `structural_transaction_faults`, `structural_resource_limits`, `structural_m06_staging`; cargo fmt/clippy/test and source safety review
| NFR-002: explicit errors, atomic commit and crash recovery | M07 preflights bounded inputs and graph/M06/M07/audit state, pairs graph-step boundaries, skips graph/M06 topology staging for empty deltas, blocks active continuations and commits one prepared graph batch only after M06/M07 staging succeeds; SnapshotCodec v4/Store recovery remains bounded | SP-037..048, SP-053..060, SP-063..064, SP-085, SP-087..094, SP-108, SP-112..114, SP-117, SP-119..120, SP-123..124, SP-132..133, SP-139..144 | `structural_atomicity`, `structural_snapshot_migration`, `structural_store_recovery`, `structural_continuation_boundary`, `structural_m06_staging`
| NFR-003: sparse work and measurable resource use | M07 processes only submitted pairs, validates a sparse region map and scans pending events once per batch; bounded candidate/evidence/cooldown capacities prevent unbounded retained state | SP-045..047, SP-071, SP-075..078, SP-089, SP-101, SP-113, SP-115, SP-132, SP-138..139 | `structural_sparse_work`, `structural_pending_event_complexity`, `structural_resource_limits`, `structural_stress_benchmark`; no O(V²) candidate enumeration
| NFR-005: Windows/Linux and portable persistence | CI builds/tests both platforms; canonical snapshot and digest data are platform-neutral | SP-053..060, SP-069..072, SP-087..095, SP-103..104, SP-113..115, SP-124..126, SP-135 | `structural_snapshot_cross_platform`, `structural_replay_cross_platform` plus exact-head Ubuntu/Windows CI |
| NFR-006: versioned schema, documented API and low coupling | M07 uses optional SnapshotCodec v4 state and additive crate-internal M06 accessors without M06→M07 type dependency | SP-053..060, SP-069..070, SP-087..088, SP-093..095, SP-117, SP-119..120, SP-124..126, SP-128, SP-133, SP-135 | `structural_public_contracts`, `structural_snapshot_v4_migration`, `structural_module_boundary`
| NFR-007: input-to-output provenance and revision traceability | M07 emits per-record evidence events, complete evidence-set and retention-record digest provenance, dual graph revisions, stable reasons, exact graph-step/commit boundaries and bounded audit | SP-061..070, SP-083..095, SP-111..112, SP-116..117, SP-120..SP-144 | `structural_audit_trace_completeness`, `structural_generation_trace`, `structural_revision_trace`, `structural_m06_staging`
| NFR-008: deterministic state/topology hashes | M07 freezes ordering, fixed-width encoding, enum codes, family tags, canonical digest byte schema and replay state | SP-018, SP-034, SP-047, SP-052, SP-067..072, SP-078, SP-082, SP-088..095, SP-103..106, SP-109, SP-115..SP-144 | `structural_deterministic_replay`, `structural_canonical_digest`

**Scope boundary:** M07 can deliver the bounded structural engine and its typed evidence-provider boundary. The live production provider that converts runtime eligibility/prediction/task-feedback into evidence is deferred to M11; final end-to-end FTS-003 must remain pending until that provider is integrated and validated. Strengthen/weaken remain owned by the already accepted M06 rule engines.

## 2. Vector family ownership

| Vector range | Family | Primary future test module |
|---|---|---|
| SP-001..006, SP-112 | Configuration and capacity validation | `structural_config_vectors` |
| SP-007..018, SP-103..106, SP-122, SP-131, SP-136 | Evidence, qualification, provenance and score | `structural_evidence_vectors` |
| SP-019..026 | Fixed-population, region, degree and global budgets | `structural_budget_vectors` |
| SP-027..036, SP-107..109, SP-118, SP-121, SP-129..130, SP-139 | Retention, grace, protection, cooldown and prune ordering | `structural_pruning_vectors` |
| SP-037..052, SP-089..090, SP-140, SP-143..144 | Atomic graph batch, boundary pairing, pending events and generation-safe IDs | `structural_transaction_vectors` |
| SP-053..060, SP-087..088, SP-113..114 | Snapshot v4, preflight and durable recovery | `structural_snapshot_vectors` |
| SP-061..070, SP-095, SP-122, SP-127, SP-132, SP-137 | Structural event log, counters and export | `structural_audit_vectors` |
| SP-071..072, SP-077..078, SP-115 | Canonical stress workload and deterministic replay | `structural_stress_vectors` |
| SP-073..074, SP-116, SP-134 | Labelled false-connection controls and confusion-matrix classification | `structural_false_connection_controls` |
| SP-075, SP-081..082, SP-099 | Cycle policy and bounded traversal correctness | `structural_cycle_policy` |
| SP-076, SP-113 | Snapshot preflight and resource-limit controls | `structural_snapshot_preflight` |
| SP-067..070, SP-078, SP-088..095, SP-103..106, SP-109, SP-115, SP-123..127, SP-135 | Canonical byte schema, digest families and deterministic replay | `structural_canonical_digest` |
| SP-079..082, SP-098..100, SP-110..112, SP-120, SP-123..126, SP-133 | Region/topology/identity/revision policy | `structural_identity_policy_vectors` |
| SP-083..086, SP-091..094, SP-117, SP-119, SP-128, SP-141..144 | M06 trace reconciliation, continuations and staged commit | `structural_m06_integration_vectors` |
| SP-096..097, SP-102..109, SP-118, SP-121, SP-129..131, SP-138..139 | Proposal bounds, fixed-point arithmetic and retention cadence | `structural_arithmetic_vectors` |
| SP-089..090, SP-119, SP-132 | One-pass event cancellation and revision semantics | `structural_batch_complexity_vectors` |
| SP-101 | Sparse candidate generation | `structural_sparse_work_vectors` |

## 3. Coverage rules

1. Every SP row must be linked to at least one governing requirement and one future executable test module.
2. Every FR-006, FTS-003 and applicable NFR acceptance statement must link to at least one SP row; no prose-only coverage is accepted.
3. The future test module names above are proposed stable names; implementation may add subtests but must not silently remove a mapped requirement.
4. Exact canonical fixture bytes/values and expected state/digest oracles are still required before the Planning Gate. SP-118..SP-144 add cooldown, M06 report pairing, region-map replacement, feedback-protection persistence, per-episode provenance, audit-capacity, digest-schema and exact classification-fixture cases. This matrix does not claim that a test is implemented or passed.
5. NFR-005 exact-head CI is a build/platform check; it does not substitute for the cross-platform deterministic replay tests.
6. NFR-007 audit fields must include provider/episode provenance, policy version, graph mutation revision, event sequence, simulation step, affected IDs, reason and pending-event cancellation count.
