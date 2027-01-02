# M07-001 — Structural Plasticity Planning and Acceptance Contract

- Status: PLANNING / NOT FROZEN
- Milestone: M07 / V0.7
- Depends on: M06 COMPLETE / ACCEPTED / MERGED
- Planning branch: `plan/M07-structural-plasticity-v2` (PR #73).
- Implementation is explicitly NOT authorized by this planning brief until a separate Planning Gate is ACCEPTED.
- Primary requirements: FR-006, FTS-003; relevant NFR-001/002/003/005/006/007/008.

## 1. Objective

Define and verify a bounded, deterministic structural-plasticity capability that can create and remove directed synapses from explicit evidence while preserving graph identity, pending-event semantics, atomicity, persistence compatibility, and hard capacity limits.

M07 must not equate edge count or weight growth with learning success. Structural changes are candidate operations whose evidence, policy decision, budget impact and final result are auditable.

## 2. Accepted upstream baseline

- M03 SparseGraph owns generation-safe NeuronId/SynapseId, directed sparse adjacency, one edge per ordered pair, self-edge support, deterministic event scheduling and cancellation on deletion.
- M05 owns versioned graph snapshots, migration and durable persistence.
- M06-001..003 provide STDP, Hebbian, fixed-population homeostasis, bounded learning event log and deterministic composition on fixed topology.
- M06-003 deliberately does not create or prune topology. Its event log records weight changes, not sufficient evidence by itself to infer that a new edge should exist.
- Current graph mutation APIs add/remove entities individually; there is not yet a public all-or-nothing structural batch API.
- The graph has no built-in region/group membership metadata. Any regional budget must define an explicit source of region membership rather than assume one exists.

## 3. Planning questions that must be resolved before implementation

1. Candidate evidence: compare repeated pairwise activity, eligibility evidence, prediction improvement, externally supplied task feedback, and combinations. A single co-activation must never permanently create an edge. Specify evidence provenance, confidence, decay, time window, and deterministic aggregation.
2. Candidate lifecycle: define deduplication, cooldown, expiry, re-evaluation and whether candidate state is bounded/persisted.
3. New-edge initialization: define explicit polarity, initial weight, delay, and whether these are policy outputs or caller-supplied validated fields. Do not infer polarity or semantic relation from raw co-activity.
4. Budgets: satisfy the M07 execution spec's neuron and synapse budgets at per-neuron, per-region and global levels. M07 does not create neurons, so define bounded ceilings over the fixed live population as well as per-neuron in/out degree, global synapse and regional synapse limits. SparseGraph has no region model or public canonical neuron iterator; test whether a complete immutable mapping can be validated by unique live IDs plus mapping length == graph.stats().neuron_count. Proposed cross-region accounting: count each edge once in each distinct endpoint region (same-region edge once); global synapse count once. Freeze with boundary vectors.
5. Pruning: define a multi-signal retention score and grace period. Avoid deleting an edge solely because it had one inactive interval. Define protected edges, minimum age, hysteresis, and tie-breaking.
6. Batch transaction: define a deterministic structural command plan, complete preflight, allocator reservation/rollback, atomic application and failure semantics. No adjacency mutation while iterating a live adjacency view.
7. Pending events and M06 state: preserve ADR-015 cancellation and immutable scheduled payloads. Source review confirms StdpEngine stores traces by SynapseId and returns StaleTrace after a referenced edge is removed. Define staged trace cleanup on prune and immediate zero-trace insertion on growth when STDP is enabled/initialized (using last_processed_step), so snapshot/restore succeeds even before the next STDP call; preserve disabled/uninitialized semantics, historical M06 event-log retention, coordinator restore and generation-reuse behavior.
8. Concurrent continuations: graph exposes active continuation lease count within the crate and rejects snapshot while a lease is active. Define a step-boundary structural commit that returns a typed retryable result while any activation continuation remains outstanding.
9. Persistence: decide how candidate/pruning policy state and structural event log are snapshotted. Assess SnapshotCodec v4 and explicit v1→v2→v3→v4 migration while preserving historical v1 bytes.
10. Audit: define typed bounded structural events and counters for growth, potentiation, depression, pruning, rejection and budget denial, with reason codes. M06 already owns weight-change events; define aggregate count attribution without duplicate audit records.
11. Scale and false connections: operationalize 100,000 structural updates, 20-run deterministic topology hashes, and false-connection measurement with a frozen labelled fixture.
12. Topology policy: freeze self-loop and directed-cycle defaults (M03 currently permits both); any optional cycle rejection must use deterministic bounded traversal.
13. Evidence-provider availability: M11 predictive/reward feedback is not implemented and M06 STDP traces are private. Separate the generic versioned evidence DTO from producers and identify the first implementable evidence producer.
14. Graph identity: bind candidate/region-map state to a graph instance, reject coincident IDs from a different graph and validate/rebind identity during snapshot restore.

## 4. Mandatory planning deliverables

- Proposed ADR (candidate evidence, policy, budgets, pruning, transaction and compatibility).
- Frozen reference-vector inventory and deterministic fixture-generation contract.
- Planning verifier report and Planning Gate decision.
- Self-contained planning audit/runbook with exact future implementation acceptance criteria.
- Updated requirement traceability and Catalog only when the Planning Gate is accepted.
- Explicit dependency/parallelism decision and rollback strategy.

## 5. Frozen upstream acceptance requirements (must not be weakened)

The current M07 roadmap contract requires:
- controlled candidates create only after their evidence threshold; below-threshold candidates are rejected;
- low-value test connections decay and are pruned only after a grace period; useful connections survive a single inactive window;
- at least 100,000 structural updates with every budget and degree cap respected at all times;
- no duplicate edge, dangling reference or stale-ID alias;
- 20 fixed-seed replays produce identical topology hashes and statistics;
- high-co-occurrence but no-predictive-value distractors do not cause unbounded edge growth; report false-connection rate;
- growth, potentiation, depression and pruning are separately counted with reason codes.

The planning process may clarify measurable definitions and add stricter safeguards, but may not remove these outcomes.

## 6. Planning test inventory (not yet frozen)

Candidate vector families to define:
- SP-CFG: invalid policy, budget arithmetic, threshold and cooldown configuration.
- SP-EVD: repeated evidence accumulation, one-shot evidence rejection, decay, expiry, provenance and conflicting evidence.
- SP-GRW: deterministic candidate ordering, duplicate candidate collapse, degree/global/regional budget boundaries and ID allocation.
- SP-PRN: grace period, hysteresis, protected edges, rare-use retention and deterministic ties.
- SP-TXN: atomic success/failure, stale endpoints, duplicate edge, allocator exhaustion, rollback and pending-event cancellation.
- SP-SNP: snapshot/restore mid-candidate-window, schema migration, event-log retention and bounded preflight.
- SP-DET: 20 replay hashes and cross-platform equality.
- SP-STRESS: at least 100,000 successful committed topology operations; separately report attempted candidates, acceptance/rejection, hard-budget invariants, bounded candidate queues and false-connection fixtures.

Names, expected values, fixtures and thresholds remain NOT FROZEN until the Planning Gate; see SP-001..SP-144 and the exact proposed stress schedule.

## 7. Non-goals and safety boundaries

- No natural-language semantic fact generation from co-activity.
- No claim that a new edge is a true relation or causal link.
- No unbounded graph growth, hidden auto-allocation or unbounded candidate queues.
- No mutation of frozen M03/M05/M06 behavior or historical snapshot bytes.
- No new neuron/assembly creation unless an explicit dependency and requirement analysis shows it belongs in M07; otherwise leave it for the concept/assembly workstream.
- No production implementation before Planning Gate ACCEPTED.

## 8. Exit criteria for the Planning Gate

- Every question in §3 has a documented decision or explicit deferred scope with traceability.
- ADR, vector inventory, deterministic generator, failure semantics, budgets and compatibility plan agree.
- Global/per-region neuron ceilings and global/per-region/per-neuron synapse/degree budgets are explicitly covered; fixed population and region-map completeness are validated.
- Self-loop and directed-cycle policies are explicit, compatible with M03 defaults unless configured otherwise, and any cycle search has a deterministic work bound.
- STDP trace cleanup on prune, zero-trace initialization on growth, historical M06 event-log retention and generation-safe slot reuse are specified.
- Structural commit boundary rejects outstanding activation-continuation leases without mutation.
- Growth/potentiation/depression/pruning counters are separately attributable without duplicate M06/M07 audit records.
- Snapshot v4 preflight limits cover candidate/evidence and structural-audit arrays before allocation. Proposed ceilings: 10m region entries, 100m retention entries, 1m candidates, 1m total evidence, 64 evidence/candidate, 1m structural events, 1m cooldown entries and 4,096 batch ops, under the existing 512 MiB payload cap.
- NFR-007's proposed trace-completeness contract is specified in ADR-024 and the canonical audit vectors: structural records include policy/source provenance, graph revisions, event sequence, step, affected IDs, reason codes and cancellation counts. This is not yet satisfied or verified: no M07 implementation or executable audit/export/replay tests exist.
- Candidate processing remains sparse: only submitted directed pairs are evaluated; no all-neuron-pairs scan or dense candidate matrix, and work is bounded by evidence/candidate/cycle-visit caps.
- SynapseProposal initial f64 nanoamp weight is finite and within explicit WeightBounds in nanoamps (matching active M06 rule bounds) and delay is in 1..=max_delay_steps; boundary and mismatch cases reject before mutation.
- Every upstream M07 acceptance criterion maps to one or more named executable tests/fixtures.
- Planning verifier and Gate review pass with any same-model/no-second-agent limitation explicitly disclosed; the second review PV-16..PV-46 must be closed.
- Exact-head Rust CI and Documentation CI pass on Ubuntu and Windows.
- Planning PR merged; only then create the implementation branch from current main.

## 9. Recovery

The unique planning checkpoint is workstreams/M07-001.md. On interruption, re-fetch live main, branch, PR, CI and checkpoint before acting. Do not infer local owner state.


## 10. Initial proposal artifacts — 2026-12-24

- Proposed decision record: docs/decisions/ADR-024-structural-plasticity-policy.md (PROPOSED / NOT ACCEPTED).
- Candidate vectors: docs/planning/M07-001-reference-vectors.md (DRAFT / NOT FROZEN).
- Candidate benchmark/stress protocol: docs/planning/M07-001-benchmark-spec.md (DRAFT / NOT FROZEN).
- Options inventory: docs/planning/M07-001-structural-plasticity-proposal.md.
- Planning audit: docs/verification/M07-001-planning-audit.md; docs/planning/M07-001-requirement-traceability.md; docs/planning/M07-001-canonical-fixtures.md.
- Planning Verifier reviews: docs/gates/M07-001_PLANNING_VERIFIER_REVIEW_2026-12-24.md and docs/gates/M07-001_SECOND_PLANNING_VERIFIER_REVIEW_2026-12-25.md (BLOCKED); third read-only review is recorded in docs/gates/M07-001_THIRD_PLANNING_VERIFIER_REVIEW_2026-12-25.md (BLOCKED; PV-47..PV-50 added). Same-model/no-second-agent limitation remains disclosed.
- Recommended resolution set: ADR-024 §17-18; SP-001..SP-144 expected outcomes and provisional constants are in docs/planning/M07-001-reference-vectors.md. Both remain PROPOSED / NOT FROZEN until the Planning Gate.
- The proposal is a review starting point, not an authorization to implement. Exact evidence/retention arithmetic and API lifecycle are proposed in ADR-024 §18; SP-103..SP-144 cover boundary cases but are not yet accepted. Requirement mapping is in docs/planning/M07-001-requirement-traceability.md. The second verifier review dated 2026-12-25 remains BLOCKED on PV-16..PV-46.

- Snapshot resource limits are a two-level proposed contract: the existing 512 MiB encoded-payload cap and the 1 GiB aggregate working-set budget in ADR-024 §19. Per-array ceilings remain independent hard limits; they do not imply that all maxima can coexist. The proposed preflight charge covers graph/allocator, M05, M06, M07 nested arrays/maps, owned strings, restore indexes and the decoded `RestoredNetwork`/Arc fixed-owner term before typed allocation. PV-47/PV-50 remain open until the charge is independently reconciled against concrete v4 DTO/restore allocations; SNP-ALLOC-001..048 are proposed fixtures only.

- Exact configuration validation and single-field SP-001..SP-006 oracles are documented in ADR-024 §20 and canonical-fixtures §11. Canonical fixtures now define SP-001..SP-144, but they remain proposed/unexecuted; PV-45 stays open for final semantic and cross-document verification plus digest-family applicability/golden closure.
- Follow-up source review identified the M06 STDP restore temporary Vec/BTreeSet allocation and the current encode path's simultaneous serialized-payload/final-envelope buffers. An interim generic 128 B/live-synapse scratch charge was proposed at that point; it is superseded by the type-aware `decoded_btree_node_charge` introduced later in this Task Brief and ADR-024 §19. The single-buffer envelope writer (one max-payload buffer) remains required; current main still uses two buffers. PV-47/PV-50 remain open until the future v4 DTO, restore and all-schema one-buffer writer paths are checked against the aggregate charge.

- Canonical-fixtures §12-13 now expands SP-007..SP-018 with exact G6 input records, confidence-adjusted Q16.16 scores, duplicate/conflict behavior, value-evidence rejection, TTL/window boundaries, overflow rollback, confidence rejection and deterministic candidate eviction. ADR §18 extends evidence sort order with source/target tie-breaks and specifies exact-duplicate audit idempotence.
- Literal SHA-256 golden outputs remain deferred until the first accepted implementation as specified by the benchmark contract. SP-001..SP-144 now have proposed canonical input/action/state fixtures; PV-45 remains open for final verifier closure and digest-family applicability, and no literal digest goldens are claimed.


## 2026-12-25 progress — growth-budget vectors SP-019..SP-026

- Exact-head Rust CI #51652025714 and Documentation CI #51652025776 both completed SUCCESS on f105fccd5fea8b501fa99a284b671a879f56beb4 (Ubuntu and Windows jobs).
- Added canonical-fixtures §14 with exact SP-019..SP-026 inputs and state oracles: fixed population at cap; invalid overfull region map; source out-degree, target in-degree and global-synapse denials; same-region versus cross-region quota charging; and atomic prune-plus-grow evaluated against final projected capacity.
- ADR-024 §17.1 proposes that a qualified candidate denied by a temporary topology budget remains bounded with its evidence/proposal, increments budget_denial_count (not candidate_rejection_count), emits BudgetDenied and retries at the next boundary until admission or TTL expiry. SP-021..SP-023 exercise this lifecycle.
- Additions remain documentary proposals. No source/tests/Cargo/runtime changes; PV-45 and Planning Gate remain open. No merge or implementation authorization.


## 2026-12-25 progress — retention/pruning vectors SP-027..SP-036

- Exact-head Rust CI and Documentation CI both PASS on preceding planning head f105fccd5fea8b501fa99a284b671a879f56beb4; the immediately preceding growth-budget commit 4f88744bbf9abcf0db5af02e5e970b9eecac5c12 also completed Rust Ubuntu/Windows and Documentation Ubuntu/Windows successfully.
- Added canonical-fixtures §15 and reference-vector status for SP-027..SP-036: keep-threshold hysteresis reset; first and second low windows; minimum age; explicit protection; positive-feedback protection; cooldown and expiry; deterministic score/last-use/SynapseId tie-break; per-step prune cap; and inactivity without retention evidence.
- ADR-024 §17.2 proposes inclusive prune-step/exclusive expiry cooldown semantics and terminal CandidateRejected(CooldownActive), with fresh evidence permitted at step >= expiry. SP-033 is the explicit review vector for this policy choice.
- These are documentary proposals only. No src/, tests/, Cargo or runtime changes; PV-45 remains open. No merge or implementation authorization.


## 2026-12-25 progress — exact-head verification and SP-032 correction

- Exact current planning head before this documentation refresh: `b9b13addec57d02908494e532ada0f96b5fac081`; Rust CI #51658348100 and Documentation CI #51658348070 both completed SUCCESS on Ubuntu and Windows.
- Rust CI passed formatting, workspace target compilation, Clippy (including all-features), unit/integration tests, documentation/build checks, CLI and deterministic/smoke demonstrations. The full M06-003 MB-001..009 benchmark matrix was explicitly skipped by workflow conditions and is not claimed as executed.
- Re-read SP-032 and made the protection-expiry oracle executable in principle: `evaluation_window_steps=1` is fixed at engine construction, step 601 is an evaluation boundary, the third low record after expiry prunes S0, and the prune provenance/cooldown/revision effects are stated. This remains a proposed fixture, not an executable test.
- Current planning head and CI evidence are being synchronized in the durable workstream checkpoint and PR description. PR #73 remains OPEN / DRAFT; branch is 455 commits ahead and 0 behind main. PV-45 and PV-47/PV-50 remain open; Planning Gate remains BLOCKED. No source, tests, Cargo or runtime changes; no merge or implementation authorization.


## 2026-12-25 progress — source-grounded SP-037..SP-052 batch/event/ID oracles

- Read-only source audit used current main `src/graph/sparse.rs`, `src/graph/ids.rs`, `src/plasticity/coordinator.rs`, `src/plasticity/stdp.rs`, and accepted ADR-015. Confirmed the current graph removes one edge at a time, scans pending events inside each individual removal, sorts each cancellation list by event ID, advances the current mutation revision per ordinary mutation, and the allocator uses a Vec free stack (`pop` allocation / `push` release) while retiring a slot at generation `u32::MAX`. Current main has no GraphStructuralBatch or topology_revision API; all such M07 contracts remain proposals.
- Added canonical-fixtures §16 with exact SP-037..SP-052 cases: stale generation removal; duplicate removals; duplicate pair additions; remove/add conflict; stale endpoint; global/region/degree projected-budget rejection; successful mixed batch with one revision increment; stale expected topology revision; three-edge pending-event cancellation; unrelated event preservation; cancellation event-ID ordering independent of delivery order; prepared-plan drop on M07 staging failure; generation-safe reuse; stale old handle; max-generation retirement; and deterministic LIFO multi-slot allocation.
- Corrected fixture-family mapping so SP-037..044 use G6-BATCH, SP-045..047 use G6-PENDING, SP-048 uses the staged-state fault fixture, and SP-049..052 cover allocator/batch behavior. Reference-vector family and exact-oracle status now agree with those ranges.
- SP-048 uses a test-only M07 staging failure seam after graph prepare, with `min_age_steps=0` so the seeded low-window count can reach prune eligibility; it does not claim a production failpoint. M06 staged-trace rollback remains covered separately by SP-143.
- All SP-037..SP-052 content remains proposed documentary specification, not executable tests. PV-45 remains open for SP-053..SP-144 and canonical digest-family applicability. PV-47/PV-50 remain open. No source, tests, Cargo or runtime behavior changes; no implementation branch or merge.


### SP-048 fixture precision correction

- SP-048 now uses a realistic prior budget-denied candidate rather than an empty audit baseline: at step3 the N0→N5 candidate qualifies but remains pending because max_synapses=4; S0 receives its first low-retention record. The step3 audit is exactly EvidenceAccepted×3, RetentionEvidenceAccepted(S0), CandidateAccepted and BudgetDenied (sequences1..6; next_event_sequence=7), following the cross-kind event order. At step4 the second low record makes S0 prune-eligible (min_age_steps=0), so the retained candidate and prune form one projected mixed batch. The injected M07-stage failure drops the prepared plan and preserves the pre-boundary graph, eight pending events, allocator, candidate, retention and audit snapshots. This remains a test-only failure seam; no production fault API is proposed.


## 2026-12-25 progress — SP-053..SP-060 snapshot/persistence contract

- Read-only source audit covered src/persistence/snapshot.rs, src/persistence/store.rs, src/graph/snapshot.rs, and existing persistence tests. Current main is schema v3: public encode() remains the v1 writer; current encoding writes v3; migration registry contains v1→v2 and v2→v3; decode validates envelope/checksum then runs streaming IgnoredAny array preflight before typed DTO construction; SnapshotStore uses the same codec decode path and two-slot atomic replacement.
- Critical migration compatibility invariant: after v4 becomes current, the existing v2→v3 migration must use a dedicated v3 encoder, not the new current-v4 writer. Preserve the v1 writer and exact v1→v2/v2→v3 intermediate bytes, then append v3→v4 which copies graph/models/M06 and writes structural_plasticity=None.
- Proposed v4 adds optional StructuralPlasticitySnapshot alongside optional M06 state; restore order is graph/allocator, M06 coordinator, then M07 engine. Graph identity tokens and process-local revisions remain un-serialized; restored M07 binds to the new graph instance/current topology revision.
- Added canonical-fixtures §17 and reference-vector exact-oracle status for SP-053..SP-060 and SP-133: legacy decode/migration; explicit absent state; mid-window candidate + complete retention/cooldown/audit round-trip and two-copy deterministic replay; candidate/evidence/audit/region preflight ceilings; SnapshotStore round-trip after SP-026; and exact one-retention-entry-per-live-SynapseId restore validation.
- SP-048 audit order was made explicit: formation evidence events, retention events by SynapseId, candidate decisions, prune events, then create events. The step3 baseline therefore contains EvidenceAccepted×3, RetentionEvidenceAccepted(S0), CandidateAccepted and BudgetDenied (sequences1..6; next sequence7).
- Historical checkpoint only: Snapshot allocation fixtures SNP-ALLOC-001..025 were then the proposed aggregate charge/lifetime oracle set, with illustrative helper totals 67,584 B / 71,697 B / 71,953 B under the earlier generic scratch/string/node charge policy. Those totals are no longer expected results; Canonical Fixtures SNP-ALLOC-001..003 now use the current DTO/tree-layout symbolic equations until SNP-ALLOC-032/035 produce accepted target Layouts.
- All SP-053..SP-060/SP-133 content remains proposed documentary specification. No source, tests, Cargo or runtime behavior changes; no implementation branch or merge.


## 2026-12-25 progress — SP-061..SP-066 audit and M06 report oracles

- Added canonical-fixtures §18 and exact reference-vector rows for SP-061..SP-066: cross-kind event order; stable numeric reason/event codes; FIFO eviction after whole-batch capacity preflight; sequence overflow; proof that dropped-counter overflow is unreachable for valid state; and M06 current-step appended-event aggregation.
- Audit ordering now has an exact shared order: formation EvidenceAccepted/EvidenceRejected in canonical evidence order; RetentionEvidenceAccepted by ascending SynapseId; candidate decisions by ordered pair; prunes by SynapseId; creations by ordered pair. SP-026/SP-060 and SP-048 baselines now agree with this order.
- Found and documented an invariant implication: because valid snapshots require dropped_event_count = next_event_sequence - 1 - audit_events.len(), a valid state cannot reach DropCounterOverflow before SequenceOverflow. Code43 remains defensive-only for corrupted in-memory state; SP-065 pins the arithmetic and malformed-snapshot rejection.
- Source-grounded M06 report fixture uses PlasticityStepReport.appended_events only; historical M06 event-log entries are not re-counted or duplicated in M07 structural audit.
- No source, tests, Cargo or runtime behavior changes. All vectors remain proposed and unexecuted; PV-45 remains open.


## 2026-12-25 progress — SP-067..SP-070 M06 aggregation and audit replay

- Source-inspected src/plasticity/event_log.rs and src/plasticity/coordinator.rs on main. Confirmed append_batch sorts by (LearningRule, SynapseId), returns the complete appended batch, then evicts oldest records from the bounded FIFO; PlasticityStepReport.appended_events carries that complete batch.
- Added canonical-fixtures §19 with SP-067 combined-rule potentiation/depression aggregation, SP-068 M06 FIFO eviction without loss of current-step counts, SP-069 exact StructuralEvent field/wire preservation, and SP-070 20-run audit export/import/replay equality.
- Tightened SP-055 naming to reflect its actually empty cooldown map; fixed SP-057's per-candidate evidence resource label; SP-059 now names all three exact region-map resource labels.
- Made audit wire widths explicit in ADR-024 and benchmark digest schema: event kind u8, reason code u16, IDs as slot/generation u32 pairs, revisions u128, digest32, cancellation count u32, and one-byte Option tags. This removes ambiguity in future serialization and cross-platform digest implementations.
- No source, tests, Cargo or runtime behavior changes. SP-067..SP-070 remain proposed/unexecuted; PV-45 remains open. PV-47/PV-50 remain open pending independent charge validation and allocation-focused implementation tests.


## 2026-12-25 progress — SP-069 audit schema precision

- Exact-head Rust CI #51664434979 and Documentation CI #51664434945 passed on Ubuntu and Windows for parent `cb7ebe26fca8bcd4595ef97f5c7bf80f8456ad92`.
- Corrected SP-069's previously invalid generic reason-code sequence and cancellation-count pattern. ADR-024 §18 now defines the complete event-kind → allowed reason → required/forbidden Option-field matrix for all 12 current kinds; only SynapsePruned may carry a nonzero cancellation count. Every current kind requires an evidence digest, so the fixture no longer demands an impossible None case for that field.
- Aligned audit restore validation across ADR-024 and benchmark spec: retained FIFO records must be the exact contiguous suffix beginning at dropped_event_count+1 and ending immediately before next_event_sequence. Updated SP-069 to test malformed combinations, sequence gaps and suffix/counter mismatch.
- Documentation-only; no src/, tests/, Cargo or runtime changes. SP-069 remains a proposed, unexecuted oracle; PV-45 and PV-47/PV-50 remain open; Planning Gate remains BLOCKED.


## 2026-12-25 progress — SP-071..SP-078 stress and negative-control oracles

- Exact-head CI for parent `1a1ea773b90b3d246d00f118b13b3ebb10c12a3b`: Documentation CI #51665602558 SUCCESS on Ubuntu/Windows; Rust CI #51665602569 SUCCESS on Ubuntu/Windows.
- Added canonical-fixtures §20 and reference-vector mapping for SP-071..SP-078. Reused the already-defined G1000-STRESS 50,000 growth + 50,000 prune schedule without changing its inputs; added every-step budget sampling, G4000 labelled positive/negative classification, an all-negative high-coactivity control, deterministic bounded cycle-search semantics, independent lowered-limit snapshot preflight, 50,000 generation-safe slot reuses and 20 full stress replays per platform.
- ADR-024 now defines cycle rejection traversal precisely: breadth-first from target to source, ascending outgoing NeuronId order, discovered-on-enqueue, and one visit per dequeued unique node. SP-075 distinguishes visit-budget exhaustion from a cycle found within budget.
- SP-076 deliberately lowers test SnapshotLimits and checks L/L+1 without trying to allocate every theoretical maximum; 512 MiB encoded payload and 1 GiB working-set budget remain aggregate constraints. PV-47/PV-50 remain open; no aggregate charge formula is declared independently verified.
- These are proposed documentary oracles, not executable tests. No src/, tests/, Cargo or runtime changes; no implementation authorization, ADR/vector freeze or merge. PV-45 remains open for SP-079..SP-144 and literal golden digests. Planning Gate remains BLOCKED.

## 2026-12-25 progress — SP-079..SP-086 fixed-population, topology and M06 boundary oracles

- Read-only source audit of main: `SparseGraph` stores generation-safe IDs in ordered maps, exposes `query_neuron` for live-ID validation, tracks active continuation leases, and rejects graph snapshot while a lease is outstanding. `StdpEngine` stores traces keyed by full SynapseId; processing rejects stale trace IDs, snapshot records initialization/last_processed_step and trace values, and restore validates trace IDs against the restored graph. `PlasticityCoordinator` snapshots/restores its component engines and bounded M06 event log.
- Added canonical-fixtures §21 and exact reference-vector status for SP-079..SP-086: fixed-population exact-equality/under-limit controls; external topology invalidation with no in-place remap on the stale engine (fresh-engine reconstruction or matching snapshot only); self-loop/cycle allow/reject policy; initialized versus disabled/uninitialized STDP trace reconciliation across generation-safe slot reuse; active-continuation retry/no-mutation; and separate M06 weight aggregation versus M07 structural audit.
- SP-083/084 explicitly distinguish initialized STDP (remove the old generation trace and seed a zero trace for the new generation at last_processed_step) from disabled/uninitialized STDP (preserve empty trace semantics). No stale SynapseId may survive slot reuse.
- SP-085 relies on the existing crate-internal continuation lease; it does not introduce a new public test-only runtime API. SP-086 counts only current PlasticityStepReport.appended_events and never duplicates M06 events into the structural audit.
- These are proposed documentary oracles, not executable tests. No src/, tests/, Cargo or runtime behavior changes. PV-45 remains open for SP-087..SP-144 and implementation-generated digest goldens; PV-47/PV-50 remain open. Planning Gate remains BLOCKED.

## 2026-12-25 progress — SP-087..SP-094 snapshot, cancellation, revision and STDP oracles

- Exact-head parent commit `f80cc79a1d582277c44b615aae2003d0dd665e13`: Documentation CI #51668020133 and Rust CI #51668020294 both SUCCESS on Ubuntu and Windows.
- Corrected SP-083/084: the prior draft incorrectly used step1/step2 despite the normative G6-M06 fixture being initialized at step10. All initialized traces now begin at step10; post-commit zero traces use last_trace_step=10; the next processing step is11. Disabled and re-enabled/uninitialized restore cases now establish last_processed_step=10 explicitly so they are valid at graph step10.
- Added canonical-fixtures §22 and reference-vector entries for SP-087..SP-094: complete per-array preflight matrix; v3→v4 clean restore; one-pass pending-event cancellation; dual revision success/no-op/rejection/overflow; initialized STDP trace equality; disabled/re-enabled lifecycle; graph identity mismatch and restore rebinding; immediate post-growth snapshot.
- Read-only source audit confirmed StdpEngine::restore requires last_processed_step to be no more than one step behind graph.current_step, requires empty traces when uninitialized, and when initialized requires trace IDs to equal all live synapse IDs. process_step lazily creates zero traces for newly live synapses, but that is too late for an immediate snapshot; ADR-024 therefore requires M06 topology reconciliation at commit.
- SP-087..SP-094 are proposed documentary oracles, not executable tests. No src/, tests/, Cargo or runtime changes. PV-45 remains open for SP-095..SP-144 and literal implementation-generated digest goldens; PV-47/PV-50 remain open. Planning Gate remains BLOCKED.


## 2026-12-25 progress — SP-095..SP-102 exact boundary oracles

- Exact-head predecessor 423ed4538172465ea131b7724a46496930f8ffc4: Documentation CI #51669289250 and Rust CI #51669289253 both SUCCESS on Ubuntu and Windows.
- Added canonical-fixtures §23 and reference-vector outcomes for SP-095..SP-102: all 12 structural audit event kinds and required field/reason/digest/cancellation matrix; missing/conflicting/identical SynapseProposal cases; pruning config sum/hysteresis/grace validation; exact RegionMap and quota-map coverage; zero/exhausted/detected BFS cycle cases; Q16.16 retention signal and last-use bounds; sparse 1,000-neuron provider scale; and f64 weight/delay/M06 bitwise-bound validation.
- Added G1000-SPARSE to the benchmark specification with explicit 1,000 candidates, 3,000 evidence records and bounded audit/config capacities. It is distinct from G1000-STRESS and makes no unsupported wall-clock/RSS threshold claim.
- SP-095..SP-102 remain proposed/unexecuted. No source, tests, Cargo or runtime changes; no implementation authorization, ADR/vector freeze or merge. PV-45 remains open for SP-103..SP-144 and literal implementation-generated digest goldens; PV-47/PV-50 remain open. Planning Gate remains BLOCKED.


## 2026-12-25 progress — SP-103..SP-110 deterministic arithmetic and retention oracles

- Added canonical-fixtures §24 and aligned reference vectors SP-103..SP-110 with ADR-024: signed confidence truncation toward zero; exact Q16.16 decay powers; inclusive evidence window versus independent TTL; provider-scoped episode identity and duplicate-key semantics; weighted retention score/penalty; missing/duplicate retention records; evaluation cadence and hysteresis; sparse complete RegionMap and exact quota-map keys.
- Exact arithmetic pinned: -32,769 × 5,000 / 10,000 truncates toward zero to -16,384; Q16.16 0.5^3 × 0.5 is 4,096; SP-107 positive subtotal 57,344 less penalty 16,384 yields 40,960.
- SP-105 uses window=5 at step10 (observed step6 included, step5 excluded), independently from TTL=8 (age8 retained, age9 expires before new evidence).
- SP-109 uses evaluation window4 with exact steps 7/8/12/16/20/24/28 and below/middle/keep hysteresis. SP-110 tests missing live ID, same-size stale ID and exact quota-map region keys.
- Benchmark spec links these as small deterministic correctness gates; no new timing/RSS thresholds or duplicate large-scale workload.
- SP-103..SP-110 remain proposed/unexecuted. No source, tests, Cargo or runtime changes; PV-45 remains open for SP-111..SP-144 and literal implementation-generated digest goldens; PV-47/PV-50 remain open; Planning Gate remains BLOCKED.


## SP-111..SP-118 planning completion note (2026-12-25)

- SP-111 is now precise about topology invalidation: an external neuron/synapse add/remove advances topology_revision and the bound engine returns GraphTopologyRevisionMismatch. There is no in-place rebind. Recovery means constructing a fresh engine against the current graph with a complete RegionMap (fresh retention, empty candidate/cooldown/audit state), or restoring only a snapshot that matches the target graph. Non-topology mutation_revision changes do not invalidate the binding.
- SP-112 isolates mutation_revision and topology_revision overflow in separate test-only probes for the same valid remove-S0/add-N0→N5 batch. Typed overflow must be raised during prepare, before any graph/allocator/event/M06-entry-state/M07/audit mutation; no production test seam is permitted.
- SP-113 reuses SP-087's exact byte/array preflight; SP-114 adds a separate two-slot corrupt-primary fallback oracle in canonical-fixtures §25, while SP-060 remains the independent before-replace atomic-save failure control; SP-115/116 reuse G1000-STRESS and G4000-CLASSIFICATION; SP-117 reuses the exact staged M06 reconciliation contract in SP-144/§§6,9; SP-118 uses the exact step100/199/200 cooldown boundary in §5. No duplicate workload is introduced.
- ADR-024, canonical fixtures, reference-vector inventory and benchmark linkage must agree on these boundaries. All vectors remain proposed/unexecuted; no source, tests, Cargo or runtime changes. Planning Gate remains BLOCKED pending the full remaining verification and acceptance work.


## SP-119..SP-126 planning completion note (2026-12-25)

- SP-119 defines the only valid M06 pairing states (None/None and Some/Some with matching step/mode), typed mismatch precedence, and no-partial-mutation guarantees.
- SP-120 pins RegionMap/policy replacement success and rejection controls, including exact live-ID/quota coverage, candidate/cooldown clearing, retention reseeding, historical audit preservation and unchanged graph revisions. It cannot recover an externally invalidated engine.
- SP-121 pins the inclusive positive-feedback protection boundary at step 600 and expiry at 601 for feedback recorded at step 100 with a 500-step window.
- SP-122 distinguishes per-record M07-EVIDENCE-v1 digests from the complete canonical M07-EVIDENCE-SET-v1 digest shared by CandidateAccepted and SynapseCreated; it specifies permutation determinism and rollback with no partial audit.
- SP-123 separates exact topology_revision and mutation_revision deltas for structural batches, ordinary graph mutations, and no-op boundaries.
- SP-124 fixes restore order and process-local identity/revision rebinding while preserving historical audit provenance. SP-125 separately tests all four ordinary topology mutation overflow paths at u128::MAX. SP-126 requires reuse of the existing SparseGraph Arc<u8> token by M06/M07, including fresh restore identity.
- Canonical fixtures §26 and reference-vector rows SP-119..SP-126 are aligned. ADR-024 already contains the normative APIs/semantics; no new runtime contract was invented. All vectors remain proposed/unexecuted. No src/, tests/, Cargo or runtime changes. Planning Gate remains BLOCKED.


## SP-127..SP-134 planning completion note (2026-12-25)

- Added canonical-fixtures §27 and aligned reference-vector rows SP-127..SP-134. SP-127 pins per-record retention provenance and latest-record SynapsePruned digest; SP-128 pins exact f64 bitwise M06 Homeostasis-only interval matching and the no-M06-type-dependency boundary.
- SP-129 pins positive-feedback timestamp persistence through snapshot/restore, neutral and missing evidence, including the inclusive step600 / expiry step601 boundary. SP-130 separates evaluation-boundary freshness from monotonic last_used_step clamping. SP-131 fixes proposal selection to the first Some in canonical evidence order, independent of caller order.
- SP-132 defines the complete five-event audit-capacity rejection/control and FIFO suffix behavior. SP-133 requires exact generation-safe retention coverage for all live S0..S3. SP-134 reuses G4000-CLASSIFICATION unchanged and records all four confusion-matrix cells.
- Benchmark linkage reuses the existing M07-RETENTION-v1 digest encoding and G4000-CLASSIFICATION workload; no duplicate scale workload or performance threshold. No literal digest golden is fabricated before an accepted implementation.
- All SP-127..SP-134 remain proposed/unexecuted. No src/, tests/, Cargo or runtime changes; PV-45 remains open for SP-135..SP-144 and implementation-generated literal digest goldens; PV-47/PV-50 remain open. Planning Gate remains BLOCKED.


## SP-135..SP-142 planning completion note (2026-12-25)

- Added canonical-fixtures §28 and aligned reference-vector rows SP-135..SP-142. SP-135 pins byte-level M07-DIGEST-v1 family/final and record-level digest contracts, explicit wire codes, Option/f64 encoding, sorted collections, M06 snapshot bytes, cross-platform determinism and exclusion of process-local identity/revisions.
- SP-136 distinguishes terminal MissingValueEvidence rejection from candidates that remain pending below score/episode thresholds. SP-137 makes record, evidence-set and retention digest provenance explicit across every relevant event kind.
- SP-138 pins deterministic candidate-cap eviction rank and all-or-nothing evidence-cap rejection. SP-139 pins the one-million live cooldown ceiling, preflight atomicity and zero-cooldown no-allocation path.
- SP-140..SP-142 cross-reference the already-defined G6 graph-step, empty-delta and active-continuation fixtures in §9; no duplicate fixtures or conflicting boundary rules were added. Benchmark linkage reuses the existing digest schema and scale workloads.
- All SP-135..SP-142 remain proposed/unexecuted. No src/, tests/, Cargo or runtime changes. PV-45 remains open for implementation-generated literal digest goldens; PV-47/PV-50 remain open. Planning Gate remains BLOCKED.



## 2026-12-25 progress — SP-143..SP-144 transaction-boundary reconciliation

- Reconciled the final two vector rows against the existing proposed ADR-024 transaction contract, canonical G6 prepared-batch/M06 staging fixtures, and the accepted M06 report/commit boundary. SP-143 is explicitly scoped after the same-step M06 weight/event commit: later M07 validation or topology failure cannot roll back those already-committed M06 weight updates/events; it discards only M07-uncommitted state and staged M06 topology-trace reconciliation.
- SP-144 pins prepare-before-stage ordering: GraphStructuralBatch preparation yields the exact generation-safe SynapseIds while holding the exclusive graph borrow; M06 trace reconciliation and M07 retention/audit staging consume those exact IDs; only after all staging succeeds does the infallible graph commit publish the prepared topology. Dropping the prepared plan on any staging failure leaves graph topology, allocator and pending events unchanged.
- The two semantics are consistent with ADR-024 and the existing G6 fixture contract; no duplicate transaction model, contradictory rollback scope, or new public API is introduced. SP-117 continues to reuse the same staged M06 reconciliation failure/success fixture.
- Updated the durable workstream checkpoint and benchmark correctness linkage. SP-001..SP-144 now have provisional vector definitions and requirement/test-module mapping; this does not mean their fixtures are executable or accepted. All vectors remain PROVISIONAL / NOT FROZEN, and ADR-024 remains PROPOSED / NOT ACCEPTED.
- Exact-head CI on parent `00ce1362265454773334171b8c272ed2d02a215e`: Documentation CI #51679477523 SUCCESS and Rust CI #51679477489 SUCCESS, both with Ubuntu and Windows jobs. These results validate the parent head only; the documentation refresh itself requires fresh exact-head CI.
- No source, tests, Cargo or runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45 remains open for implementation-generated literal digest goldens and final verifier closure; PV-47/PV-50 remain open for independent snapshot working-set/restore validation. Planning Gate remains BLOCKED; no implementation authorization or merge.



## 2026-12-25 cross-document audit correction — SP-136

- A full inventory pass confirmed exactly 144 unique SP rows in the reference-vector table (SP-001..SP-144) and explicit fixture mentions for all 144 IDs. The audit found one genuine mapping defect: SP-136 was incorrectly also classified as a config-only vector, and SP-137 was unnecessarily listed under the G1000 stress fixture despite being a G6 audit-provenance vector.
- Corrected canonical-fixture §1B: SP-136 maps only to G6-CANDIDATE; SP-137 maps only to G6-AUDIT. A subsequent arithmetic audit found the original SP-136 correction incorrectly reused SP-122's stated adjusted score: SP-122 records use 10,000bp confidence, whereas the intended SP-136 total of 65,536 requires its own 5,000bp inputs. The superseding exact SP-136 set uses provider/episode keys 1/7, 1/8, 2/7; all records are RepeatedAssociation with raw scores +32,768/+32,768/+65,536 and confidence 5,000bp, proposal=None. Contributions are +16,384/+16,384/+32,768, totaling 65,536 without positive-value corroboration. The all-+32,768 control totals 49,152 and remains pending.
- Re-ran the static inventory check after correction: 144 vector rows, no missing IDs, no duplicate vector rows, and fixture references cover all SP-001..SP-144. This checks document indexing/coverage only; it does not claim executable tests or close PV-45.
- No source, tests, Cargo or runtime changes. PV-45/PV-47/PV-50 remain open; ADR-024 PROPOSED / NOT ACCEPTED; all vectors PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 2026-12-25 snapshot working-set budget correction — PV-47 / PV-50 remain open

- Source-grounded finding: current `encode_envelope` serializes into a payload Vec, then allocates a second final envelope Vec while the payload Vec is still live. The earlier proposed encode formula reserved 2 × 512 MiB under a 1 GiB hard budget plus 65,536 B fixed reserve; this necessarily rejected every encode, including an empty snapshot. The prior proposal was internally inconsistent.
- Corrected ADR-024 §19 to require a single-buffer envelope writer: reserve one final envelope allocation with header space, serialize the JSON payload directly after the header through a bounded writer, hash the in-place payload slice and patch the header. The proposed encode charge now reserves one max_payload_bytes buffer. This is a future implementation obligation; current main has not been changed and still uses two buffers.
- Added a separate migration working-set formula for one retained input payload plus one maximum next-output payload, decoded runtime/state charge and fixed reserve. The migration design must avoid the current redundant initial `bytes.to_vec()` clone and release each prior intermediate after validating the next output. This is not yet implemented.
- Clarified allocator charging: free-list lengths remain independently preflighted in fixed error order, while the allocator-slot charge already covers worst-case free-list storage; do not double-charge the same free-list capacity.
- Added SNP-ALLOC-011 for migration exact-equality/+1 admission and buffer-lifetime assertions; updated SNP-ALLOC-010 to prove a small encode fits the default 1 GiB budget and a one-byte-under control rejects before DTO cloning. Benchmark spec links these as deterministic correctness checks, not timing/RSS benchmarks.
- Read-only source inspection covered graph DTOs/index rebuild, allocator slots/free lists, pending-event regrouping/event-ID set, STDP trace map and restore scratch, Homeostasis population/spike-count map, M06 event FIFO, current encode buffer lifetime and migration copy path. The charge table is still a proposal: M07 v4 DTOs/restore structures do not exist on main, so their nested collections/strings cannot yet be reconciled against concrete allocations.
- PV-47/PV-50 remain OPEN pending concrete v4 DTO/restore and encode/decode/migration/Store implementations plus independent charge-table verification. PV-45 remains open. No source, tests, Cargo or runtime changes; ADR-024 remains PROPOSED / NOT ACCEPTED, SP-001..SP-144 remain PROVISIONAL / NOT FROZEN, Planning Gate BLOCKED.


## 2026-12-25 migration decode-lifetime audit — PV-47/PV-50

- A further source-level lifetime check found a second migration issue beyond payload-buffer duplication: `migrate_to_current()` decodes the current `migrated_bytes` into an outer `network`, then its v1→v2 branch calls `migrate_v1_to_v2()`, which decodes the same bytes again before encoding. The outer restored value remains in scope during the helper call, so the current path can hold two decoded `RestoredNetwork` graphs concurrently on that edge.
- ADR-024 §19 now requires at most one decoded `RestoredNetwork` per migration edge. The edge should consume the already validated decoded state, or explicitly release it before another decode; the formula's single decoded-state charge must not rely on optimizer/lifetime assumptions.
- Added SNP-ALLOC-013 to instrument live decoded-state count for the v1→v2→v3 migration path. This is source-grounded planning only; current main is unchanged and does not satisfy the proposed single-decode contract.
- PV-47/PV-50 remain OPEN; PV-45 remains OPEN. No source, tests, Cargo or runtime changes; Planning Gate remains BLOCKED.



## 2026-12-25 migration lifetime accounting refinement

- A follow-up lifetime check identified that a borrowed `&[u8]` source remains caller-owned and live across all migration edges. Therefore a multi-edge migration can retain three payload buffers on later edges: original borrowed input, current intermediate, and next output. The earlier two-buffer migration expression would undercount this case.
- ADR-024 §19 and SNP-ALLOC-011 now use a per-edge formula charging the original input, actual current-intermediate length (zero on the first edge), one maximum next-output payload, decoded state and fixed reserve. The test requires a v1→v2→v3→v4 lifetime trace and exact-equality/+1 controls. No source change.
- PV-47/PV-50 remain open until the migration implementation enforces this charge and the complete v4 schema/restore allocations are independently verified.


## 2026-12-25 SnapshotStore two-slot recovery working-set finding

- Source inspection of `SnapshotStore::inspect_slots()` shows it reads and retains both slot byte buffers and both decoded `RestoredNetwork` values simultaneously. A per-slot decode budget therefore does not bound the actual two-slot recovery peak. `SnapshotStore::migrate_to_current()` also clones the selected source bytes while the slot state still retains its own copy.
- ADR-024 §19 now requires sequential slot validation: decode one slot, discard its restored network, keep only bounded generation/validity metadata, then validate the other; after selection, reread and decode only the winner. The store recovery charge is max(per-slot decode charge) plus bounded metadata. SNP-ALLOC-012 pins this and fallback behavior.
- The Store migration path must avoid the redundant source clone and apply the per-edge borrowed-input/intermediate/output formula from SNP-ALLOC-011. Current main does not satisfy these proposed lifetime requirements.
- PV-47/PV-50 remain OPEN; no source/tests/Cargo/runtime changes. This is documentary planning only and does not authorize implementation before Planning Gate acceptance.


## 2026-12-25 migration output-validation lifetime audit — PV-47/PV-50

- The migration loop retains the input `network` while calling `validate_migration_output()` after producing the next edge bytes. That helper decodes the output into a second `RestoredNetwork` before the input binding leaves scope. Thus even after removing the duplicate v1→v2 helper decode, the current loop can still overlap the input and output decoded states.
- ADR-024 §19 now requires the input decoded state to be released after encoding and before output validation. Added SNP-ALLOC-014 to instrument the full edge lifetime, including the output-validation decode. The source pre-validation decode must likewise be dropped before edge processing.
- Current main remains unchanged and does not satisfy this one-live-restored-state contract. PV-47/PV-50 remain OPEN; PV-45 remains OPEN; Planning Gate remains BLOCKED. No source, tests, Cargo or runtime changes.


## 2026-12-25 snapshot preflight string/key allocation audit — PV-47 / PV-50

- Read-only source inspection of `src/persistence/snapshot.rs` found that streaming map visitors use `map.next_key::<String>()`. Each JSON object key is therefore materialized as an owned String during preflight, including unknown keys that are later ignored by preflight and rejected by typed `deny_unknown_fields` deserialization. A very large unknown key can create a transient allocation not bounded by the proposed 65,536 B fixed reserve.
- Historical finding at this checkpoint: preflight did not compute aggregate decoded UTF-8 byte/count totals for DTO-owned strings. The then-proposed formula used `Σ(string_utf8_bytes + 64 × string_count)`. This has since been superseded by `decoded_string_buffer_bytes`, which charges backing allocation bytes only; DTO String descriptors belong to their containing record/root layout, and SNP-ALLOC-035 proves exact UTF-8-length capacity or requires a pre-admitted upper bound.
- ADR-024 §19 now requires schema-aware decoded-byte/count accounting before typed allocation and key scanning that does not materialize attacker-sized Strings. Unknown unescaped/escaped keys must be rejected deterministically with bounded scratch; the fixed reserve must bound preflight allocations independently of key length. Added SNP-ALLOC-015 for exact-charge/+1 and huge-key/escaped-key allocation sentinels, and linked it from the benchmark spec.
- This is a source-grounded specification/test-oracle correction only. Current main still has the owned-key preflight behavior and missing string accounting; no source/tests/Cargo/runtime changes were made. PV-47/PV-50 remain OPEN pending concrete v4 DTO/restore implementation and independent verification; PV-45 remains OPEN for implementation-generated digest goldens. ADR-024 remains PROPOSED / NOT ACCEPTED, SP-001..SP-144 remain PROVISIONAL / NOT FROZEN, and Planning Gate remains BLOCKED.


## 2026-12-25 snapshot charge-table partition audit — PV-47 / PV-50

- Source cross-check covered `SparseGraphSnapshot` and `SparseGraph::from_snapshot`, allocator restore, v1/v2/v3 LIF DTOs, STDP trace restore, homeostasis population/spike-count restore, learning-event log restore and the two-slot SnapshotStore path. Existing fixed-size charge families have corresponding DTO/runtime structures; the STDP full-synapse validation scratch is explicitly represented as its own per-live-synapse term.
- Historical finding at this checkpoint: the proposed string term was `UTF-8 bytes + 64 B/String`. The current normative partition replaces that with exact String backing-buffer bytes only; String descriptors are owned by the containing DTO/root record or B-tree node Layout and are not charged again. See ADR-024 §19 and SNP-ALLOC-035.
- Historical initial SNP-ALLOC-016 wording at this checkpoint charged decoded UTF-8 byte deltas plus 64 B per added String. That per-String header was later superseded: current canonical SNP-ALLOC-016 charges String backing-buffer Layouts only because descriptors are included in the containing root/LIF DTO record layout. The LIF 512 B row excludes only model_id/model_version backing buffers.
- This corrects the specification's charge partition; it does not establish measured allocator RSS or close PV-47/PV-50. M07 v4 DTOs and restore allocations do not exist on main, so their nested structures/strings remain unauditable until after Gate acceptance. Current main still has the known two-buffer encode, migration clone/overlap, dual-slot retention and preflight key/string accounting gaps. No source/tests/Cargo/runtime changes were made. PV-47/PV-50 remain OPEN; PV-45 remains OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 2026-12-26 SP-075/081/082/096/099/101/105/138 oracle precision audit

- A second PV-45 pass found under-specified or internally infeasible fixture details despite the vector IDs being present and mapped. SP-075/082 cycle probes lacked exact formation records and ordinary-budget headroom; SP-081's G6 region quota was already full, so its default-allowed self-loop could not be admitted; SP-096 did not pin the pending-state sequence for proposal conflict/idempotence; SP-099 lacked exact candidate evidence; SP-101 did not pin evidence payloads; SP-105's decay factor would let the intended threshold score decay below formation; SP-138 lacked exact record-level capacity inputs.
- Canonical Fixtures now pins exact evidence records, graph/RegionMap/budget setup, step ordering and state/event outcomes for those cases. SP-081 raises only Region A incident quota from4 to5; SP-105 uses decay_factor_q16=65,536 to isolate window/TTL behavior; SP-101 and G1000-SPARSE now share one exact 1,000-ring / 3,000-record fixture and explicit 10-pair control.
- Reference Vectors summaries and Benchmark Spec G1000-SPARSE were synchronized. The corrected fixtures remain proposed and unexecuted; no source/test/Cargo/runtime behavior changed. This is not PV-45 closure: all 144 oracles still need final disposition and implementation-generated digest golden values remain deferred.


## 2026-12-26 temporal and cooldown oracle audit — SP-118/121/127/129/138/139

- Cross-checking the evaluation cadence against the actual step numbers found that SP-127's steps12/16 were not boundaries under the G6-RETENTION default 50-step cadence and could not satisfy the default 100-step minimum age. The corrected fixture explicitly uses evaluation_window_steps=4, grace_windows=2 and min_age_steps=0, making the two provenance records valid boundaries and the prune at step16 reachable.
- SP-121's evaluation_window_steps=1 override is now explicit in its exact inputs; SP-129 reuses it and pins neutral/missing records plus the two low windows at600/601. SP-118 now gives exact step50/100 low records, step199 cooldown rejection and step200 regrowth. SP-139 now defines the exact million valid pair keys and the absent prune pair. SP-138 adds the incoming-candidate self-eviction control.
- These are documentary oracle corrections only; no source/tests/Cargo/runtime behavior changed. PV-45 remains OPEN pending full per-vector digest applicability and implementation-generated literal goldens; PV-47/PV-50 remain OPEN. No implementation authorization.


## 2026-12-26 graph-budget and M06-fixture audit — SP-079/083/084/086/094/096/119/120

- Found that SP-079's below-degree control did not name a graph whose measured degree exceeded a positive configured cap; SP-119's N0→N5 growth was blocked by G6's full A/B incident quotas; SP-120's proposed replacement map assigned four neurons to B despite the configured ceiling of three. SP-094 also attempted growth-only N0→N5 against full regional quotas.
- Corrected SP-079 with a separate N0→N1 graph whose N0 out-degree is2 against cap1; SP-083/084 now name N0→N5 as the cross-region replacement edge; SP-094 and SP-119 explicitly raise incident quotas to the minimum required; SP-120 swaps N2/N3 and preserves 3/3 populations. SP-067/068 now use live G6 synapse IDs; SP-086 pins its combined growth/prune/report/FIFO state. SP-096's proposal conflict/idempotence controls now attach the first proposal to a positive-value record.
- Documentation-only, proposed/unexecuted; no source/tests/Cargo/runtime changes. PV-45 remains OPEN; PV-47/PV-50 remain OPEN. No implementation authorization.


## 2026-12-26 Combined M06 oracle source audit — SP-067/SP-086

- Source inspection of `src/plasticity/coordinator.rs`, `stdp.rs`, `hebbian.rs`, `homeostasis.rs` and `event_log.rs` found that the previous SP-067/SP-086 oracle was not executable as written: §6 G6-M06 is STDP-only; the listed same-edge STDP/Hebbian reasons were not simultaneously achievable from one spike set; and `committed_weight_updates` counts unique overlay SynapseIds, not six per-rule event drafts.
- Added a separate G6-M06-COMBINED fixture with exact graph polarity/weights, coordinator snapshot configs/traces/homeostasis window state, M06 FIFO suffix and step10 spikes. Re-derived six events from the current rule order and formulas: STDP S0/S3; Hebbian S0/S1; Homeostasis S1/S2. Six appended events are three potentiations/three depressions but only four distinct SynapseIds are atomically committed.
- SP-086 now explicitly emits step9 retention event then step10 formation/retention/candidate/prune/create events in ADR-024 §18 cross-kind order, for exactly eight M07 audit records. It uses M06 None/None at step9 and the exact same-step coordinator/report pair at step10.
- Planning-only, proposed/unexecuted. No source/tests/Cargo/runtime changes. PV-45 remains OPEN; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation disclosed.


## 2026-12-26 M06 aggregation/FIFO versus M07 determinism taxonomy audit — SP-067..070

- Cross-document review found SP-067 (Combined M06 current-step aggregation) and SP-068 (M06 historical FIFO eviction versus the full current-step report) were incorrectly included in M07 Determinism / canonical-digest families and in M07 audit fixture ownership. Their semantics are M06 report/history lifetime contracts, not M07 replay or digest behavior.
- Canonical Fixtures now maps SP-067/SP-086 to G6-M06-COMBINED (§6A), SP-068 to a separate G6-M06-FIFO (§6B), and keeps SP-061..066 plus SP-069..070 in G6-AUDIT. The new §6B explicitly distinguishes the complete PlasticityStepReport.appended_events batch from the lossy bounded historical M06 FIFO.
- Reference Vectors now classifies SP-067..068 as M06 report aggregation/FIFO, SP-069..070 as structural-event wire/audit behavior, and SP-078 as the full 20-run stress replay. Requirement Traceability no longer claims SP-067..071 as the FR-006 topology/statistics replay; SP-078 is the exact full stress replay. NFR-007/NFR-008 and the M06 integration ownership rows were corrected accordingly.
- This is a taxonomy/fixture clarification only. No vector ID, policy, implementation or benchmark threshold changed. All fixtures remain proposed/unexecuted; no source/tests/Cargo/runtime changes. PV-45 remains OPEN; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation remains disclosed.


## 2026-12-26 Canonical fixture primary-ownership audit — SP-076, SP-118..129

- Exact predecessor head `f9f93360e54e47d3b5a9e0ee89579548d9bbec1f`: Documentation CI #51850963332 SUCCESS; Rust CI #51850963307 SUCCESS on Ubuntu 24.04 and Windows Server 2025, all 28/28 steps completed with no failed steps.
- Canonical Fixtures §1 now gives each SP-001..SP-144 vector exactly one primary fixture mapping. Removed duplicate SP-076 and SP-118..121 rows already represented by their primary fixture ranges; separated SP-119 (G6-M06), SP-120 (G6-IDENTITY), SP-122 (G6-CANDIDATE), SP-123..126 (G6-IDENTITY), SP-127/SP-129..130 (G6-RETENTION), and SP-076 (G6-SNAPSHOT). Removed SP-122/SP-127 from G6-AUDIT and SP-124/SP-129 from G6-SNAPSHOT secondary mappings. Cross-module assertions remain in the vector definitions.
- Range-expansion audit verified 144/144 IDs appear exactly once, with zero duplicate or missing IDs.
- Documentation-only; no source/tests/Cargo/runtime changes. All vectors remain proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation disclosed.


## 2026-12-26 SP-068 unique committed-weight oracle correction

- Re-read the current `main` implementation in `src/plasticity/coordinator.rs`: `PlasticityStepReport.committed_weight_updates` is assigned `final_weights.len()`, the number of unique SynapseIds in the final sparse overlay.
- SP-068's five ordered drafts touch S0, S1, S2, S3, S0; therefore the report's exact `committed_weight_updates` is **4**, not 5. The full `appended_events` list still contains all five records, and FIFO retention remains seq5..7 with four drops.
- Canonical Fixtures §6B/SP-068 and Reference Vectors SP-068 now state the exact count and its source-grounded derivation. This is an oracle precision correction only; no policy, implementation, tests, Cargo or runtime behavior changed. The fixture remains proposed/unexecuted.
- PV-45 remains OPEN; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation remains disclosed.


## 2026-12-26 traceability classification correction

- Narrowed NFR-005 to persistence, serialization/replay, arithmetic portability and explicit cross-platform digest vectors; removed SP-071/SP-072 stress/resource sampling and SP-115 operation-count workload from portability evidence.
- Narrowed NFR-008 to vectors that actually assert deterministic replay/bytes/digest provenance. Removed unrelated budget, arithmetic, stress-workload and policy-boundary vectors; added SP-055 restore-copy replay, SP-095 deterministic audit trace, SP-114 store recovery digests, SP-122 evidence-record/set digests, SP-127 retention digest and SP-137 digest completeness.
- Split stress workload classification from replay: SP-071..072/SP-077/SP-115 are workload/resource/allocator vectors; SP-078 remains the 20-run cross-platform replay vector. Canonical digest family index now includes the actual record/set/retention digest vectors.
- Documentation-only classification correction; no source/tests/Cargo/runtime changes. Planning Gate remains BLOCKED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN. Same-model/no-second-agent limitation remains disclosed.

PV-47/PV-50 encode-lifetime refinement: SNP-ALLOC-017 requires the working-set charge to include caller-owned live graph/allocator/LIF/M06 structures and source-owned strings that coexist with newly materialized snapshot DTO collections and copied DTO strings. Do not treat the encode formula as incremental allocation-only accounting; admission must precede the first DTO clone. This remains a proposed, unexecuted oracle pending v4 implementation.


PV-47 encode-string refinement: SNP-ALLOC-018 separates decode and encode string inventories. Decode counts the decoded schema-owned String set once. Encode counts still-live heap-owned source Strings and separately materialized DTO copies; `CoreConfig.instance_name` therefore contributes two allocations; test names must satisfy its 1–64 UTF-8-byte, non-empty, non-whitespace validation. Static model descriptor literals contribute only their owned DTO copies. Do not reuse decode string totals for encode. This oracle is proposed and unexecuted.


PV-47 encode source-capacity refinement: SNP-ALLOC-019 requires charging source-owned Strings by actual retained capacity, not UTF-8 length. `CoreConfig::new` accepts `impl Into<String>` and stores the incoming String without normalizing spare capacity; identical short names can therefore retain different source allocations. DTO-owned copies remain charged by UTF-8 bytes only if their construction helper guarantees capacity equal to length and a fixture verifies it. This oracle is proposed and unexecuted.

The source-capacity charge is not implementable through the current `CoreConfig::instance_name() -> &str` accessor alone. Before PV-47 can close, the accepted implementation must add a crate-private capacity accessor or normalize the stored representation at construction so source capacity is bounded by validated content length; this remains unimplemented while the Planning Gate is blocked.

PV-47 M06 event-log capacity refinement: SNP-ALLOC-020 requires charging the caller-owned `LearningEventLog`'s actual retained `VecDeque` spare slots (`capacity - len`) at the proposed 256 B per slot while the DTO event vector is materialized. The public `LearningEventLog::capacity()` reports configured logical capacity, not backing storage capacity; the encoder needs a crate-private storage-capacity accessor or a proven canonical representation. This remains a proposed, unexecuted dependency.

PV-47 source-vector capacity refinement: SNP-ALLOC-021/022 cover caller-owned M06 homeostasis population, graph allocator slot/free-list vectors and per-delivery pending-event vectors whose retained capacities can exceed their logical lengths. Encode admission must charge actual spare slots at 128 B or 256 B according to the existing entry family, without double-counting live entries; expose actual capacities or canonicalize the source representation. The current code does not provide all required capacity observability, so these oracles remain proposed/unexecuted.

PV-47 allocator restore scratch refinement: `SlotAllocator::from_snapshot()` creates a `BTreeSet<u32>` for the allocator currently being restored while its decoded slot/free vectors remain live. Because neuron allocator restoration completes and drops its local set before synapse allocator restoration begins, the validation-set entry count is `max(neuron_free_list_count, synapse_free_list_count)`, not the sum. Its bytes are now charged as that count × the measured `BTreeSet<u32>` node Layout in `decoded_btree_node_charge`, not a generic 128 B multiplier. This is separate from free-list vector storage already covered by the allocator-slot row; encode constructs neither validation set. SNP-ALLOC-032 is proposed/unexecuted pending implementation and allocator instrumentation.


## PV-47 pending-event sort allocation refinement — 2026-12-26

- Read-only `main` source audit found two persistence-path stable sorts in `SparseGraph`: snapshot capture sorts the flattened pending-event DTO vector by `(delivery_step, event_id)`, and restore sorts each delivery-step bucket by `event_id`. Rust's current stable `slice::sort_by_key` implementation may allocate auxiliary memory proportional to slice length; the existing pending-event row did not explicitly account for that transient peak.
- Confirmed event IDs are assigned from a checked, monotonically increasing `next_event_id`; restore inserts every ID into `event_ids` and rejects duplicates before sorting. Thus the composite capture key and per-bucket restore key are unique. ADR-024 now requires an in-place `sort_unstable_by_key` (or equivalent verified allocation-free sort) so unstable tie handling cannot change canonical order. The standard-library guarantee is documented here: https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by_key.
- Added SNP-ALLOC-024 to compare exact order/serialized bytes with the stable reference and instrument both sort sites for zero sort-specific allocations. Stable sorting is acceptable only if its actual peak scratch is instead explicitly charged and verified.
- This is a source-grounded planning correction only. No Rust source, tests, Cargo or runtime behavior changed; SNP-ALLOC-024 is proposed and unexecuted. PV-47/PV-50 and the Planning Gate remain OPEN/BLOCKED; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN.


## PV-47 SnapshotStore migration source-buffer lifetime audit — 2026-12-26

- Read-only `main` source inspection of `SnapshotStore::migrate_to_current()` found an additional Store-layer payload duplication: `inspect_slots()` returns both slot states, each of which can retain its slot bytes and decoded `RestoredNetwork`; the selected `active.bytes` is then cloned into `source_bytes` before `SnapshotCodec::migrate_to_current()` is called. The codec itself currently also clones its borrowed input into `migrated_bytes` before processing the first migration edge.
- The Store-level source copy is not represented by the proposed per-edge formula, which permits exactly one caller-retained original input, plus the current intermediate (zero on the first edge), plus the next output. The correct accepted path is: inspect each slot sequentially and discard slot bytes/decoded network after extracting bounded selection metadata; select the newest valid generation; reread the selected source slot exactly once; borrow that buffer through the codec migration; write the validated result to the inactive slot while leaving the source untouched.
- ADR-024 §19 now states this Store obligation. Added SNP-ALLOC-025 to instrument complete Store→Codec payload-buffer and RestoredNetwork lifetimes, including both invalid-slot fallback directions, source-slot preservation and per-edge output-validation lifetime. Benchmark linkage and Task Brief references are synchronized through SNP-ALLOC-025.
- This is a source-grounded documentation/oracle correction only. No Rust source, tests, Cargo or runtime behavior changed; the fixture is proposed and unexecuted. Current `main` still retains both slot states and performs the Store-level source clone. PV-47/PV-50 remain OPEN; PV-45 remains OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## PV-47 envelope writer allocation boundary refinement — 2026-12-26

- Read the current `BoundedVecWriter::new()` in `src/persistence/snapshot.rs`: it reserves only `min(max_payload_bytes, 64 KiB)` initially and grows its `Vec` as serialization proceeds. A design that merely says “one final buffer” but still grows that Vec does not prove a single allocation-lifetime peak; allocator reallocation may require a larger replacement while the old storage is still live.
- Tightened ADR-024 §19 and SNP-ALLOC-010: the accepted writer allocates the final envelope Vec once using checked capacity `HEADER_LEN + max_payload_bytes`, reserves the header region, and serializes after it without any later Vec growth/reallocation or second payload Vec. The fixed payload reservation is already present in the encode formula; the header remains covered by the fixed reserve.
- Benchmark Spec linkage now states the one-allocation/no-growth requirement explicitly. This is still a proposed requirement; the current main writer remains a 64 KiB initial reserve plus growth and a second final envelope Vec.
- Documentation-only; no source/tests/Cargo/runtime changes, no allocation fixture executed. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## PV-47 STDP restore scratch peak refinement — 2026-12-26

- Read-only `main` audit of `StdpEngine::restore()` found two alternative peak phases when `traces_initialized=true`. First, `graph.all_synapses()` materializes a temporary cloned `Vec<Synapse>` while the live-ID `BTreeSet` is collected. After that Vec is dropped, the live-ID set remains while a second snapshot-ID `BTreeSet` is collected from the restored trace map.
- Any trace reaching the set-comparison phase has already passed `graph.synapse(id)`, so the snapshot trace set cannot exceed the graph's live synapse count N. Phase A and Phase B each therefore peak at no more than 2N simultaneously live scratch entries; they are not three overlapping full-size structures. An excess/non-live trace fails during record validation before either set phase. When traces are not initialized, neither set is constructed.
- Refined ADR-024 §19 to remove the ambiguous generic 128 B/live-synapse scratch row and introduce `stdp_restore_validation_scratch_entries`, where the preflight count is `2 × graph_synapse_count` only when the persisted STDP state is initialized, otherwise zero. This is an entry count for two BTreeSet<SynapseId> validation sets, not a byte multiplier. Their bytes are charged through `decoded_btree_node_charge` as `2S × max_btree_node_layout_bytes<SynapseId,()>`; encode does not incur this restore-only term. SNP-ALLOC-032 now pins the concrete node Layout on both supported targets.
- Added SNP-ALLOC-026 to instrument both phases, exact/missing/excess trace controls, the no-scratch uninitialized path, exact-budget admission and one-byte-under pre-DTO rejection. Updated the canonical allocation sentinel and benchmark linkage to cover SNP-ALLOC-001..026.
- Scope is source-grounded planning/documentation only. No `src/`, `tests/`, Cargo or runtime files changed; SNP-ALLOC-026 is proposed and unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED. No implementation branch or merge is authorized.

## PV-47 SnapshotStore save-path working-set lifetime — 2026-12-27

- Read-only inspection of `SnapshotStore::save_internal()` in current `main` found that it calls `inspect_slots()` and retains both slot states before encoding. Each valid slot contains both its complete envelope `Vec<u8>` and a decoded `RestoredNetwork`. The method keeps those old slot buffers/networks alive while calling `encode_current_with_plasticity_and_limits()`, then keeps them and the returned output envelope alive while calling `SnapshotCodec::decode_with_limits(&bytes)` to validate the new output.
- This is an uncovered Store-save peak: sequential-slot recovery/migration requirements alone do not address `save()` / `save_with_plasticity()`. The accepted design must reduce old-slot inspection to bounded selection metadata and drop each old slot's bytes/network before beginning the encode. Preserve newest-generation selection, unsupported-version behavior, invalid-slot fallback and equal-generation byte-for-byte conflict semantics; if equal-generation comparison is needed, stream-compare with a bounded buffer rather than retain both full envelopes.
- After encode returns, snapshot DTOs have been dropped, but the caller-owned source `CoreConfig`, graph, LIF map and optional M06 coordinator remain live because the Store API borrows them. During final output validation, those source objects coexist with the returned output envelope (whose backing allocation is bounded by the proposed max-payload reservation) and one decoded output `RestoredNetwork`. ADR-024 §19 therefore adds a distinct `store_save_validation_working_set_charge` using a separately inventoried `source_runtime_live_charge`, the ordinary decoded-output entry/string/restore-scratch terms, output envelope capacity and bounded selection metadata. This checkpoint's first source-only proposal used retained Vec/VecDeque spare slots and a per-string header term. It is superseded by the exact owner and buffer partition in ADR-024 §19: whole top-level owner `size_of` layouts + unique Arc control-block Layouts + source B-tree nodes + complete source Vec/VecDeque/String backing Layouts, with no nested descriptor or source-buffer double count. The complete Store-save peak remains admitted before the first DTO clone.
- Added SNP-ALLOC-027 for both save APIs, two-valid-slot and fallback cases, identical/conflicting equal generations, large source graph plus M06 state, sequential discard, source/output overlap and exact-budget/pre-DTO rejection. Benchmark Spec references SNP-ALLOC-001..027; the canonical fixture allocation rows remain ordered by ID.
- Scope: source-grounded planning/documentation only. No `src/`, `tests/`, Cargo or runtime changes; SNP-ALLOC-027 is proposed and unexecuted. The exact source-runtime charge rates remain unmeasured and must be reconciled with deterministic allocation instrumentation before PV-47 closes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation or merge is authorized.



## PV-47 source-runtime census and fixed-cost audit — 2026-12-27

- Continued the read-only `main` source audit beyond the save-path lifetime. `SparseGraph` owns six outer `BTreeMap` collections (`neurons`, `synapses`, `outgoing`, `incoming`, `edge_index`, `pending`), each graph neuron has outgoing/incoming adjacency-root entries, each live synapse is represented in the authoritative synapse map, edge index and both adjacency memberships, and each pending delivery-step bucket owns a `Vec<ScheduledSynapticEvent>`. The current snapshot count tuple covers neurons, synapses, pending events and allocator slot counts, but does not expose the source pending-bucket count or the source-only index census. Both `SlotAllocator`s own `slots: Vec<SlotState>` and `free: Vec<u32>`.
- Historical source inventory checkpoint: the LIF/M06 owner fields and graph Arc handles were previously itemized piecemeal. Current ADR-024 instead counts each distinct top-level owner `size_of` once, deduplicates shared Arc handles by `Arc::ptr_eq` / stable `Arc::as_ptr` identity, with the control-block Layout measured separately, charges tree nodes in `source_btree_node_charge`, and charges complete Vec/VecDeque backing Layouts in `source_runtime_vec_buffer_bytes`; no nested owner/header or source buffer is counted twice.
- `CoreConfig::new` retains the input `String` without shrinking it, while `instance_name()` exposes only `&str`; equal logical names may therefore have different backing capacities. Source admission must use actual `String::capacity()`, not UTF-8 length. This is independent of the destination/DTO owned-string byte charge.
- Historical intermediate proposal only: source Vec/VecDeque slack was represented by 128/256/512 B per-slot classes. It is superseded by the full actual requested Layout charge for each source Vec/VecDeque allocation in `source_runtime_vec_buffer_bytes`; no fixed spare-slot rate is currently normative.
- Historical intermediate formula at this checkpoint: encode included a per-string 64 B term and source 128/256/512 B spare-slot classes. Those terms are superseded by exact `dto_string_buffer_bytes` plus the owner/tree/full-buffer `source_runtime_live_charge` partition in ADR-024 §19.
- Added SNP-ALLOC-028 to inventory source owner/header costs, graph index/bucket counts, both allocator live and spare entries, source String capacities, LIF/M06 state, M07 nested vectors/FIFO capacity, and pre-DTO exact-budget/one-byte-under admission on both Store save APIs. Canonical allocation sentinel and Benchmark Spec now cover SNP-ALLOC-028.
- The exact top-level owner size, unique Arc Layout, source tree-node and full Vec/VecDeque/String buffer terms remain unverified pending SNP-ALLOC-028/032/035. No allocation sentinel or these fixtures were executed, and no runtime implementation changed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## PV-50 current preflight and encode-admission source audit — 2026-12-27

- Read-only inspection of current `src/persistence/snapshot.rs` shows `SnapshotLimits` exposes the 512 MiB payload ceiling and current graph/LIF per-array limits, but no `max_snapshot_working_set_bytes` aggregate-budget field. The proposed ADR-024 §19 1 GiB default/hard aggregate contract is therefore not implemented in current `main`.
- `PayloadPreflightVisitor`, `GraphPreflightVisitor`, `AllocatorPreflightVisitor`, `PlasticityPreflightVisitor`, `PlasticityArrayPreflightVisitor` and `HomeostasisPreflightVisitor` all read object keys with `map.next_key::<String>()`. Unknown keys are consumed with `IgnoredAny` during preflight. The typed v1/v2/v3 DTO structs use `deny_unknown_fields`, but that check runs only after the preflight pass and therefore does not provide the required pre-DTO unknown-key rejection. Current preflight counts existing graph, allocator, LIF and M06 arrays only; it has no M07 region/budget/candidate/nested evidence/retention/cooldown/audit traversal and does not count decoded UTF-8 bytes or owned String counts.
- Current `preflight_payload()` maps only the existing resource-limit marker strings and otherwise returns `InvalidPayload`; it does not compute the proposed complete checked-u128 aggregate charge, fixed count-error precedence, unknown-key precedence or working-set budget error. The scanner also lacks bounded lexical handling for escaped/very long keys and strings.
- Current encode ordering is also not a complete pre-DTO admission: `encode_current_with_plasticity_and_limits()` obtains graph counts then calls `graph.snapshot()` before checking `lif_neurons.len()`. It builds LIF DTO records before it calls `plasticity.snapshot()`, so M06 trace/population/event-log DTO copies are not covered by an all-family pre-admission check. Existing tests need to pin that graph, LIF, M06 and future M07 limits all reject before the first DTO clone/snapshot.
- ADR-024 §19 already specifies the target scanner requirements and error order; its status paragraph now records the concrete current-main gaps. Added SNP-ALLOC-029 covering all v4 array/map counts, nested evidence, long/escaped/multibyte strings and keys, unknown keys at each schema layer, property-order-independent error precedence, aggregate exact-budget/one-byte-under checks, and the encode/decode allocation sentinel. Benchmark Spec links the same source-grounded oracle.
- Scope: read-only source audit and planning/documentation only. No code, test, Cargo or runtime change; SNP-ALLOC-029 is proposed and unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation or merge is authorized.


## PV-47 equal-generation exact-byte selection rule — 2026-12-27

- Re-read current `SnapshotStore::select_active()` in `src/persistence/store.rs`. For two valid slots with equal generations, current code compares `left.bytes == right.bytes`; byte-identical envelopes choose slot A, while any byte difference returns `ConflictingGeneration`. A SHA-256 digest alone is not a logically equivalent replacement for this exact byte-identity rule.
- ADR-024 now permits a digest only as an optional quick mismatch prefilter. When digests match, the accepted sequential-slot implementation must stream-compare the complete files through fixed-size buffers; equal digest with unequal bytes must still reject. It must not retain both full envelope buffers or decoded networks while comparing.
- Extended SNP-ALLOC-027 and Benchmark Spec with a test seam that forces matching digests for unequal underlying bytes, requiring the streamed equality check to return `ConflictingGeneration`. No runtime code changed and the new fixture remains proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 all-schema envelope writer coverage — 2026-12-27

- Audited current `src/persistence/snapshot.rs` writer call sites. The legacy public v1 `encode_with_limits()` uses its own `BoundedVecWriter` payload Vec followed by a second final envelope Vec; the v2 migration encoder and current v3 writer route through `encode_envelope()`, which has the same payload-then-envelope two-buffer shape. A one-buffer change limited to the future v4 writer would leave v1/v2/v3 and migration-intermediate peaks outside the proposed 1 GiB contract.
- ADR-024 §19 now requires the same reserved-header, single-final-envelope writer for every schema producer: legacy v1, dedicated v2 migration writer, current v3 compatibility writer and future v4 writer. The refactor must preserve frozen v1/v2/v3 serialized payload/envelope bytes, field order and digest exactly; each applicable encode entry point must run its count/working-set admission before source snapshot/DTO cloning.
- Added SNP-ALLOC-030 to instrument every schema writer, output capacity/reallocation, source/DTO/output overlap, exact-budget/pre-DTO admission and existing legacy byte goldens. Benchmark Spec references this all-writer oracle. SNP-ALLOC-030 is proposed and unexecuted; no implementation, tests or Cargo files changed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation or merge is authorized.


## PV-47 actual output and DTO Vec capacity audit — 2026-12-27

- Checked the Rust standard-library `Vec` contract: `Vec::with_capacity(n)` guarantees at least n elements, not that the reported capacity is exactly n; the allocator may provide more. The implementation cannot silently use requested capacity as the measured working-set charge.
- ADR-024 now requires the one output-buffer allocation's actual `capacity()` to equal its policy-charged `HEADER_LEN + max_payload_bytes` length, or requires the measured excess to be included before DTO construction. Every DTO-owned Vec must likewise have `capacity() == len()` at the admission/serialization boundary; otherwise a separate DTO spare-capacity term must be added to the formulas and admitted. Caller-source spare-slot terms do not cover DTO Vec storage.
- Extended SNP-ALLOC-030 and Benchmark Spec to record actual envelope/DTO vector capacities, not just allocation counts and reallocation events. Reference: Rust standard library [`Vec::with_capacity`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity). This is a proposed verification rule, not a claim that current writers pass it. No code/tests/Cargo changed; fixture unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-50 dynamic String map-key preflight census — 2026-12-27

- The v4 field inventory contains `RegionMap = BTreeMap<NeuronId, RegionId>` and two region-budget `BTreeMap<RegionId, usize>` fields. ADR §18 reuses the existing `crate::domain::RegionId(u32)` from `src/domain/activation.rs`; current main has no serde derives on this type. Implementation must add `Serialize`/`Deserialize` with `#[serde(transparent)]`. Once that prerequisite is implemented, both region-budget map keys are numeric newtypes, not retained Strings; preflight must validate their numeric wire form without creating an owned String. `region_map` wire entries are a JSON array carrying nested NeuronId struct values; they are not NeuronId-keyed JSON object entries. The scanner must distinguish these map keys from fixed DTO field names; only a future dynamic map key whose DTO representation actually retains an owned String contributes decoded UTF-8 backing-buffer bytes; its String descriptor is already included in the containing DTO record or B-tree node Layout.
- ADR-024 now distinguishes fixed schema field names (scanner only; not retained Strings) from retained String values/keys and numeric/newtype map keys. `RegionId(u32)` is already frozen in the proposed contract and must be preflighted numerically; NeuronId values are nested struct fields in the `region_map` entry array, not JSON object keys. Any future String-backed dynamic key is charged only when the DTO retains it. M07-owned String values/keys, if introduced, also belong in source-runtime capacity accounting.
- SNP-ALLOC-029 now includes long/escaped/multibyte retained String values and future String-backed dynamic keys, as well as RegionMap entry-array and RegionId numeric-object-key probes against the exact serializer contracts. RegionId(u32) budget keys are explicitly not counted as retained Strings. This is a planning/specification blocker only; no runtime code changed and the fixture remains unexecuted. PV-50 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## PV-50 RegionMap serde_json object-key incompatibility — 2026-12-27

- Audited the current `src/domain/graph.rs`: `NeuronId` derives `Serialize`/`Deserialize` as a two-field struct `{ slot: u32, generation: u32 }`. The checked `Cargo.lock` pins `serde_json = 1.0.157`. Its map-key serializer delegates newtype structs to their inner type and supports integer map keys, but declares `SerializeStruct` impossible for a map key; serializing a `BTreeMap<NeuronId, RegionId>` directly therefore fails with `key must be a string`. This is confirmed by the current serde_json source implementation, not inferred from the identifier's logical fields.
- The proposed runtime `type RegionMap = BTreeMap<NeuronId, RegionId>` remains unchanged, but ADR-024 now defines the v4 wire field `StructuralPlasticitySnapshot.region_map` as `Vec<RegionMapEntrySnapshot>`, where each entry contains a regular nested NeuronId struct value and a RegionId value. The array is strictly sorted by derived NeuronId order `(slot, generation)`; duplicates, descending order, stale IDs and incomplete coverage reject before building the live map. The two `BTreeMap<RegionId, usize>` budget maps remain JSON objects because RegionId is the numeric `u32` newtype supported by serde_json's integer map-key path after the required transparent serde derives are added to the existing domain type; current main does not yet implement those traits.
- Added SNP-ALLOC-031 to assert the direct-BTreeMap failure control, successful canonical entry-array encoding/decoding, sorted/unique ID validation, and numeric RegionId budget-key round-trip golden. The M07 region-map 256 B row now covers both the wire entry and eventual runtime map at the decode/restore overlap; the conservative sufficiency remains unverified.
- This is a documentation/schema correction only. No `src/`, tests, Cargo or runtime files changed. SNP-ALLOC-031 is proposed and unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation or merge is authorized.


## PV-50 numeric RegionId map-key deserialize verification — 2026-12-27

- Continued the locked-version serde audit on both directions. serde_json 1.0.157's `MapKey` deserializer implements `deserialize_u32` for JSON object keys and its `deserialize_newtype_struct` calls `visitor.visit_newtype_struct(self)`, allowing the transparent RegionId newtype visitor to delegate to u32. The encoded numeric key is therefore parsed without converting it into a retained owned String.
- Updated ADR-024 §18, SNP-ALLOC-031 and Benchmark Spec to require both `Serialize` and `Deserialize` transparent derives on the existing `crate::domain::RegionId`, verify decimal numeric key output, parse via the numeric-key path, reject non-numeric/out-of-range keys, and round-trip the budget maps. Versioned source references are pinned to serde_json 1.0.157 `ser.rs` and `de.rs`.
- This confirms serializer/deserializer compatibility only after the required derive is implemented; it does not mean current main supports RegionId serde. No code, tests or Cargo files changed; SNP-ALLOC-031 remains proposed/unexecuted and PV-50 remains OPEN.


## PV-47 BTreeMap/BTreeSet node-allocation observability — 2026-12-27

- Extended the source-runtime inventory review to the concrete container APIs. `SparseGraph` uses six outer BTreeMaps and per-neuron outgoing/incoming BTreeSets; caller LIF models are held in a BTreeMap; M06 STDP traces and Homeostasis spike counts are BTreeMaps; M07 uses maps for regions, budgets, candidates, retention and cooldown. These collections expose logical length but no retained-capacity API, so their `source_count_i` alone cannot reveal the allocated B-tree node bytes.
- SNP-ALLOC-028 now requires each BTreeMap/BTreeSet family to be isolated under a test allocator recorder that tracks live requested allocation bytes and peak outstanding bytes from alloc/realloc/dealloc Layout sizes. It must exercise identical key sets with ascending, descending and deterministic permuted insertion orders, deletion/reinsertion churn, and cardinalities around node split/merge boundaries. The policy fixed/per-entry charge must cover the maximum measured live node bytes for every supported target/toolchain, not just the average or one insertion order.
- Process RSS is explicitly insufficient as the oracle. If the supported Rust std/toolchain set cannot provide a proven conservative per-entry upper bound for these opaque node allocations, the source representation must use a custom deterministic capacity-observable collection/arena or PV-47 remains OPEN. No rate is assigned by this audit.
- Updated ADR-024 source census and SNP-ALLOC-028 / Benchmark Spec. Documentation only; no source/tests/Cargo changed and fixture remains proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-50 duplicate RegionId budget-key semantics — 2026-12-27

- Verified Serde's standard map visitor behavior: `BTreeMap` deserialization inserts each decoded key/value pair; when a duplicate key is encountered, the later value replaces the earlier one (last-value-wins). Serde documents this behavior in [serde-rs/serde issue #2897](https://github.com/serde-rs/serde/issues/2897). Without a preflight rule, duplicate numeric RegionId object members could silently collapse, making raw map-entry counts disagree with the typed map's final cardinality.
- ADR-024 and SNP-ALLOC-031 now require each `BTreeMap<RegionId, usize>` JSON object to use strictly increasing numeric RegionId keys, matching the serializer's BTreeMap iteration order. Preflight parses u32 keys without an owned String, retains only the previous key, and rejects `current <= previous` before typed map allocation. This catches duplicates and descending order in constant scratch space. Root/DTO field order remains flexible; the two numeric-key maps have their own canonical order rule.
- SNP-ALLOC-031 now tests duplicate members, descending keys, leading-zero/escaped-digit/non-numeric/out-of-range values and valid decimal key round-trip. This is a planning/schema guard; no runtime/tests/Cargo changed and fixture remains unexecuted. PV-50 remains OPEN; Planning Gate BLOCKED.


## PV-50 canonical numeric RegionId key token grammar — 2026-12-27

- Tightened the v4 budget-map contract to match the exact canonical output of the existing numeric-newtype BTreeMap serializer: each RegionId key is an unescaped ASCII decimal `u32` token (`0` or a nonzero leading digit followed by digits), with no leading zero, escape sequence, sign, or overflow. Parsed values must be strictly increasing numerically.
- This gives the preflight scanner a bounded O(1)-state path: scan raw key bytes, checked-accumulate u32, compare to the previous key, reject invalid/noncanonical/equal/descending values before typed `BTreeMap` construction. It aligns with `BTreeMap` serialization, and rejects the Serde last-value-wins duplicate-key case rather than allowing silent quota overwrite.
- ADR-024, SNP-ALLOC-031 and Benchmark Spec record this exact grammar. No code/tests/Cargo changes; SNP-ALLOC-031 remains proposed/unexecuted; PV-50 and Planning Gate remain OPEN/BLOCKED.


## PV-47 type-aware BTreeMap/BTreeSet node charge — 2026-12-27

- Re-read the current `main` collection definitions and the repository's supported toolchain matrix. The fixed source families are SparseGraph maps (`neurons`, `synapses`, `outgoing`, `incoming`, `edge_index`, `pending`), per-neuron outgoing/incoming BTreeSets, restore event-ID BTreeSet, allocator-validation BTreeSet, caller LIF map, M06 STDP trace map, Homeostasis spike-count map and (when implemented) M07 RegionMap, two budget maps, CandidateMap, RetentionMap and CooldownMap. Exact M07 key/value structs are fixed in ADR-024 §18; changing one invalidates this layout table.
- NeuralCore pins Rust 1.100.1 and CI target pair x86_64-unknown-linux-gnu / x86_64-pc-windows-msvc. That std B-tree has B=6, 11 key/value slots per node, split min 5; LeafNode stores fixed K/V arrays and InternalNode adds 12 child pointers. Every stable nonempty node has at least one key, therefore a tree with n entries has at most n nodes regardless of occupancy or insertion history. A measured maximum Layout across leaf/internal node allocations for each exact K,V type gives the conservative requested-byte bound `n × max_leaf_or_internal_node_Layout`.
- ADR-024 now separates B-tree node bytes from both `charge_i` and `source_runtime_charge_i`; the three tree-node terms are `source_btree_node_charge`, `dto_btree_node_charge` and `decoded_btree_node_charge`. No generic 128 B B-tree scratch multiplier remains. The entry-row table charges the non-tree DTO/value/vector parts only; tree nodes are charged exactly once in the node terms. If a DTO budget map is cloned while the caller-owned map remains live, charge two tree instances; if ownership moves into runtime without cloning, charge the one allocation once.
- Added SNP-ALLOC-032: a test-only, per-thread allocator recorder captures Layout size/alignment and live/peak bytes for every concrete map/set family on both CI targets, forces an InternalNode by inserting at least 12 items, records leaf/internal maximum Layouts, tests ascending/descending/permuted insertions and deletion/reinsertion split/merge boundaries, and proves actual live node bytes <= entry_count × cross-target max Layout. It also checks pending delivery-step bucket count B from canonical pending-event transitions. Exact Layout integers must come from test results; this specification does not invent or freeze them.
- Updated SNP-ALLOC-023 and SNP-ALLOC-026: allocator seen-set and STDP 2S scratch bytes are now the corresponding BTreeSet node-layout charges, not `128 B × entry count`. No source/tests/Cargo code changed; SNP-ALLOC-032 and existing allocation fixtures remain proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## PV-47 decode scratch and pending-bucket Vec capacity audit — 2026-12-27

- A further lifetime pass found one allocation that is not covered by the new tree-node charge: current `StdpEngine::restore()` calls `graph.all_synapses()`, which clones all live `Synapse` records into a temporary `Vec<Synapse>` while it builds the live-ID BTreeSet. This is a separate S-entry vector allocation, not a tree node. ADR-024 now requires a crate-internal borrowed `SparseGraph::synapse_ids()` iterator (or equivalent) that yields copied IDs directly from the synapse map without cloning records or allocating; STDP restore must use it. Phase A then builds only the live-ID set; Phase B builds the snapshot-ID set while the live set remains live, so 2S remains the maximum BTreeSet entry count with no additional all-synapse Vec.
- Historical SNP-ALLOC-033 checkpoint (superseded): the initial draft anticipated a generic `decoded_pending_vec_spare_slots_256` term. The current ADR-024 requirement is exact `decoded_pending_vec_spare_bytes`, the requested Layout excess of each grouped pending-event Vec, or a deterministic pre-admitted upper bound; no 256 B per-slot multiplier is used. The fixture also now sits alongside SNP-ALLOC-036, which checks every typed DTO Vec family.
- Added SNP-ALLOC-033 to verify bucket cardinalities 1/2/5/11/12 and mixed multi-step groups, actual capacity/length equality, exact BTreeMap bucket count, and release of the flat DTO event buffer. Updated SNP-ALLOC-026 to require no cloned `Vec<Synapse>` and use the borrowed ID iterator, while retaining its 2S BTreeSet node charge from SNP-ALLOC-032.
- No implementation, `src/`, tests or Cargo files changed. SNP-ALLOC-026/032/033 are proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## PV-47 tree-node Layout owns inline key/value bytes — 2026-12-27

- The measured BTreeMap/BTreeSet node `Layout` includes the concrete inline K and V storage and any embedded collection descriptors stored as V (for example, the BTreeSet descriptor in each outgoing/incoming graph root). These bytes must not also be included in `charge_i`, `source_runtime_charge_i` or the fixed source header charge. Those terms cover only wire DTO/vector storage, caller-owned non-tree buffers/fields and outer collection object headers; node terms own inline key/value bytes. Inner BTreeSet heap nodes and candidate evidence Vec buffers remain separate allocations and receive their own terms.
- ADR-024's per-entry table now describes only DTO/Vec backing records and non-tree buffers where values are inline in B-tree nodes. SNP-ALLOC-032 requires the Layout oracle to record the exact production K/V type so this ownership boundary is checked rather than estimated. Documentation only; no source/tests/Cargo changed; fixture proposed/unexecuted; PV-47 remains OPEN.


## PV-47 structural audit FIFO ownership transfer — 2026-12-27

- The proposed M07 DTO stores `audit_events` as `Vec<StructuralEvent>` while the live runtime log is `VecDeque<StructuralEvent>`. Rust 1.100.1 `VecDeque::from(Vec<T>)` is documented as O(1), with no reallocation or additional allocation; ADR-024 now requires this direct ownership transfer, not element-wise `push_back` into a second buffer. Reference: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/collections/vec_deque/mod.rs#L4054-L4075.
- Restore must not reserve the full configured audit FIFO ceiling. It moves the serialized event Vec buffer into the runtime deque; empty logs remain allocation-free. Caller-owned source VecDeque backing bytes are included in full through `source_runtime_vec_buffer_bytes`; DTO Vec must satisfy the writer's `capacity == len` rule.
- Added SNP-ALLOC-034 to verify pointer/capacity identity, zero alloc/realloc, content order and empty/partial/full controls. No implementation/tests/Cargo changed; fixture proposed/unexecuted; PV-47 remains OPEN and Planning Gate BLOCKED.


## PV-47 exact top-level owner and source backing-allocation census — 2026-12-27

- Re-read the concrete owner structs on `main`. `SparseGraph` is one top-level value containing both SlotAllocator objects, six BTreeMap descriptors, two Arc handles and scalar state. `PlasticityCoordinator` contains all present M06 engine structs and the LearningEventLog object/VecDeque descriptor. `CoreConfig` contains its String descriptor. The caller LIF-model BTreeMap header and (future) M07 engine are separate borrowed top-level owners. The old fixed-charge row separately listed nested headers already included in these owner layouts, which could double-count them.
- ADR-024 now computes `source_runtime_fixed_charge` from the cross-target maximum `size_of::<T>()` of each distinct top-level owner (`CoreConfig`, `SparseGraph`, LIF-model BTreeMap, optional PlasticityCoordinator, optional M07 engine) plus unique Arc control-block allocation Layouts deduplicated by `Arc::ptr_eq` / stable `Arc::as_ptr` identity. A whole-owner `size_of` includes nested inline descriptors and fields; do not add nested allocators, M06 engine structs, event log, graph map headers, Vec/VecDeque headers, String headers or Arc handles again. The graph's Arc identity is shared by M06/M07; its active-continuation Arc is a separate block.
- Source B-tree nodes remain in `source_btree_node_charge`. Source Vec/VecDeque backing buffers now use their complete actual requested Layout bytes (all capacity, not spare slots × 128/256/512 B) for allocator slots/free lists, each pending bucket, Homeostasis population, learning-event FIFO, candidate-evidence vectors and structural audit FIFO. Source String backing buffers use actual retained capacity/Layout. Their descriptors already belong to the top-level owner or B-tree node, so no additional per-string 64 B header term is charged.
- Encode/decoded String descriptors remain in their containing DTO/root records; `dto_string_buffer_bytes` / `decoded_string_buffer_bytes` cover backing buffers only. Preflight may use decoded UTF-8 byte length only after SNP-ALLOC-035 proves the deserializer's String capacity equals that length; otherwise add a deterministic pre-admitted capacity bound. `CoreConfig::instance_name()` currently returns only `&str`, so add a crate-private `String::capacity()` accessor or equivalent pre-admission census for caller source capacity.
- Added SNP-ALLOC-035 to test owner-size inclusion/no duplicate nested descriptors, Arc pointer deduplication, Vec/VecDeque full requested Layout vs capacity, source String over-capacity, DTO/decode String exact capacity, and exact-budget/one-byte-under Store-save admission before DTO construction on both targets. This supersedes the earlier 128/256/512 B source spare-slot policy and per-string 64 B source-header approach; old checkpoints remain historical only.
- No implementation, `src/`, tests or Cargo files changed. SNP-ALLOC-028/032/035 remain proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## PV-47 DTO Vec and pending-bucket spare-byte terms — 2026-12-27

- A final decode-lifetime pass found two distinct possible spare-capacity families: typed DTO Vec arrays created by serde (including graph/M05/M06/M07/nested candidate-evidence arrays), and runtime pending-event bucket Vecs rebuilt from the flat pending-event DTO array. They must not be conflated.
- ADR-024 decode/migration/Store-save validation formulas now include `decoded_dto_vec_spare_bytes` for every typed DTO Vec and `decoded_pending_vec_spare_bytes` for grouped pending delivery-step Vecs. Each is the checked sum of actual requested Layout excess beyond the live length (`Layout::array::<T>(capacity) - Layout::array::<T>(len)`), or a deterministic pre-admitted upper bound proven by the pinned target/toolchain. If all Vec capacities equal lengths, the terms are zero. `charge_i` continues to cover live DTO/event records and live grouped-event elements; it does not cover unused capacity. Encode analogously includes `dto_vec_spare_bytes` under SNP-ALLOC-030.
- Complete Store-save pre-admission is now explicitly `max(store_save_encode_working_set_charge, store_save_validation_working_set_charge)` before the first DTO clone; checking only post-encode output validation would leave an encode-peak gap. Store recovery inherits all decode terms and migration inherits both decoded spare-byte terms.
- Updated SNP-ALLOC-033 to replace the old generic 256 B pending spare-slot guess with exact `decoded_pending_vec_spare_bytes`. Added SNP-ALLOC-036 for every typed DTO Vec across legacy and v4 schema arrays, nested evidence, migration and Store paths. Final allocation fixture sequence is 001–036, contiguous.
- No implementation or test code changed; fixtures proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## PV-47 pending and typed DTO Vec spare-byte terms — 2026-12-27

- Decode has two separate spare-capacity families. `decoded_dto_vec_spare_bytes` covers all serde-created typed DTO arrays and nested evidence Vecs that remain live while restore builds runtime state. `decoded_pending_vec_spare_bytes` covers the new per-delivery-step event bucket Vecs allocated after grouping the flat DTO pending-event array. Both are the exact sum of requested Layout excess beyond live `len` (or an exact allocator-specific pre-admitted upper bound), not a generic per-slot policy rate. Their live records/elements remain covered by `charge_i`; tree nodes are charged separately.
- Encode uses `dto_vec_spare_bytes`, and SNP-ALLOC-030 must prove every encode-side DTO Vec has exact capacity or admit the exact excess. SNP-ALLOC-036 now inventories every typed DTO Vec in v1/v2/v3/v4, nested candidate evidence, direct decode, migration, recovery and Store-save output validation. SNP-ALLOC-033 separately verifies grouped pending bucket Vecs. Final fixtures are 001–036, contiguous.
- Store-save pre-admission now explicitly calculates the maximum of the encode peak and output-validation peak before first DTO construction. Store recovery inherits all decode terms; each migration edge inherits both decoded Vec spare-byte terms. No source/test/Cargo/runtime code changed; SNP-ALLOC-030/033/036 remain proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## PV-50 pinned Serde Vec capacity preflight — 2026-12-27

- The typed DTO Vec spare-capacity term is no longer an after-the-fact allocator measurement. Cargo.lock pins Serde 1.0.230 and serde_json 1.0.157; JSON streaming `SeqAccess` inherits the default `size_hint()==None`, Serde's VecVisitor applies `cautious(None)==0`, and Rust 1.100.1 RawVec allocates a minimum initial capacity then doubles on subsequent growth. For element size E, initial m(E)=8 when E=1, 4 when 1<E<=1024, 1 when E>1024; for n>0, repeatedly double m(E) until capacity>=n. Empty/ZST arrays have no backing bytes.
- Preflight already knows every schema Vec length, so it can calculate `decoded_dto_vec_spare_bytes` exactly before typed allocation from each Vec element type and `Layout::array::<T>(capacity)-Layout::array::<T>(len)`, taking the maximum across x86_64 Linux/Windows. SNP-ALLOC-036 tests every actual array type at m·2^k growth boundaries and confirms observed capacities equal the formula on both targets, including nested candidate evidence and migration/store paths. No post-allocation measurement is required for budget admission.
- The pinned source contracts are recorded in ADR-024 / Benchmark Spec. Any Serde, serde_json or Rust toolchain change invalidates this derivation and requires revalidation before PV-50 can close. No source/tests/Cargo changes; SNP-ALLOC-036 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## PV-50 streaming decoder entrypoint is part of the Vec capacity proof — 2026-12-27

- The exact `decoded_dto_vec_spare_bytes` preflight formula depends on the production DTO decoder using streaming `serde_json::from_slice` over the bounded payload. In locked serde_json 1.0.157 the streaming `SeqAccess` does not provide `size_hint`, so Serde 1.0.230 starts each typed Vec at capacity zero and Rust 1.100.1 applies the known 8/4/1 first-capacity then doubling rule. ADR-024, Canonical Fixtures and Benchmark Spec pin the upstream sources and growth boundaries.
- Do not replace this with `serde_json::Value` + `from_value`: Value-backed SeqAccess may provide a known exact size hint and therefore causes a different Vec preallocation/capacity path. SNP-ALLOC-036 includes a negative/control Value/from_value path to prove the distinction and requires production direct decode, every migration edge and v4 decoder to retain streaming from_slice or supply a new preflight capacity formula.
- Task Brief alignment only; no source/tests/Cargo changes. SNP-ALLOC-036 proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-50 escaped JSON String scratch buffer preflight — 2026-12-27

- Read the pinned serde_json 1.0.157 string parser. Its Deserializer owns one reusable `scratch: Vec<u8>`; unescaped strings return a borrowed slice with no scratch append, while escaped strings append unescaped UTF-8 spans and decoded escape bytes. The scratch Vec is cleared between string tokens but retains its largest capacity until deserializer drop, overlapping all previously materialized DTO Strings.
- ADR-024 now includes `decoded_json_scratch_buffer_bytes` in direct decode, migration and Store-save output-validation formulas. The schema preflight scans all string tokens and retains only `max_escaped_json_string_utf8_bytes` (D); since scratch is Vec<u8> with min initial allocation 8 and RawVec doubling, a conservative pre-admitted upper bound is zero if no escapes, otherwise `max(8,2×D)`. This includes escaped field keys and values; D is decoded UTF-8 length, so surrogate pairs contribute their final UTF-8 bytes, not JSON source escape bytes.
- Added SNP-ALLOC-037 for no-escape, simple escape, long prefix/suffix, repeated long/short, Unicode surrogate, escaped field keys, String/scratch overlap and `Value/from_value` control. Production decoder/migration must remain streaming `serde_json::from_slice` to preserve this derivation; any Value-based entrypoint requires its own preflight formula.
- No source/tests/Cargo changes. SNP-ALLOC-035/036/037 remain proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 slot-read buffer admission ordering — 2026-12-27

- Re-read current `main` `src/persistence/store.rs::inspect_slot()`. It obtains path metadata before open, allocates a Vec using that earlier length, then calls `read_to_end` up to max_envelope_bytes+1. If the opened file grows after the metadata observation, `read_to_end` may grow the Vec; the current over-limit check occurs only after reading. Charging the actual post-read capacity does not prove the new allocation was admitted before it happened.
- ADR-024 §26 now requires no-follow open, authoritative opened-handle metadata, pre-admission of one exact-size read buffer, exact-length read, and a one-byte stack sentinel for concurrent growth. No read_to_end-driven Vec growth is permitted. SNP-ALLOC-047 pins growth, truncation, exact-budget and one-byte-under controls on Linux/Windows; SNP-ALLOC-038 retains path-replacement/no-follow coverage.
- Documentation-only source-audit finding. No source/tests/Cargo/runtime changes; SNP-ALLOC-047 proposed/unexecuted; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 reconciliation — Store read fixtures use pre-admitted buffers — 2026-12-27

- Cross-audit found that the new ADR-024 §26 / SNP-ALLOC-047 contract prohibits read-time Vec growth and uses an opened-handle length, pre-admitted exact-length buffer, `read_exact` and a one-byte stack sentinel, while older SNP-ALLOC-025 and SNP-ALLOC-027 wording still required instrumentation/assertions for read-time growth and a max+1 bounded-read buffer.
- Reconciled SNP-ALLOC-025's migration-source reread and SNP-ALLOC-027's whole-Store save/recovery coverage with §26. Both now measure opened-handle metadata, pre-admitted read Layout, actual allocation capacity, sentinel/truncation behavior and full read-buffer lifetime. SNP-ALLOC-027 delegates detailed append, over-cap, exact-budget and one-byte-under controls to SNP-ALLOC-047. Neither fixture requires a Vec to grow during reading.
- This preserves SNP-ALLOC-025 migration ownership, SNP-ALLOC-027 aggregate Store peak and two-slot lifetime coverage, while SNP-ALLOC-047 remains the focused concurrent-growth oracle. The §19 discussion of the current main implementation's existing `read_to_end` behavior remains a source fact; §26 defines the proposed replacement contract.
- Documentation-only reconciliation. No Rust source/tests/Cargo/runtime changes. SNP-ALLOC-025/027/047 remain proposed/unexecuted; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 exact-layout buffer correction — 2026-12-27

- A further feasibility audit found that the prior §26 wording still required accounting for a possibly larger reported Vec capacity before allocation. That is not a valid pre-admission proof: a post-allocation capacity observation cannot retroactively authorize the allocation.
- ADR-024 §26 now requires an exact-layout fixed byte slice, such as a boxed uninitialized byte slice requested with `Layout::array::<u8>(opened_handle_len)`, fully initialized by `read_exact` before the slice is exposed to SnapshotCodec. The one-byte growth sentinel remains separate stack storage. The former `max_envelope_bytes + 1` Vec-growth path and §19 post-read Vec-capacity census describe current-main behavior only, not the future contract.
- SNP-ALLOC-025/027 read-lifetime language and SNP-ALLOC-047 were aligned to fixed byte-slice length/requested Layout rather than Vec capacity/growth. Benchmark linkage already identifies SNP-ALLOC-047 as an admission-order correctness fixture, not a performance target.
- Documentation-only. No source/tests/Cargo/runtime changes. SNP-ALLOC-025/027/047 proposed/unexecuted; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 verifier wording correction — SNP-ALLOC-047 fixed-slice oracle — 2026-12-27

- A final consistency pass found one stale sentence in ADR-024 §26's SNP-ALLOC-047 description: it still asked the test to assert that a pre-admitted Vec capacity never grows, although the same section and canonical fixture require an exact-layout fixed byte slice and prohibit a growable Vec.
- Replaced that impossible Vec-capacity assertion with executable allocation-oracle language: allocator-requested Layout must equal the pre-admitted `Layout::array::<u8>(opened_handle_len)`; slice length must equal the opened-handle length; `read_exact` must initialize the entire slice before codec exposure; the stack sentinel detects append; changed/oversized slots must produce zero codec invocations; and no growable Vec/read-to-end or second read-buffer allocation is permitted. Truncation fails closed without a larger-buffer retry; exact-budget and one-byte-under admission remain pre-allocation checks.
- Canonical SNP-ALLOC-047 already used the fixed-slice contract and required no Vec; this change restores ADR/canonical-fixture consistency. No fixture was executed and no runtime behavior was changed.
- Documentation-only. No source/tests/Cargo/runtime changes. SNP-ALLOC-047 remains proposed/unexecuted; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 Store formula reconciliation — fixed read slice, no Vec spare — 2026-12-27

- A follow-up cross-check found ADR-024 §19's Store working-set formulas still added `slot_read_buffer_spare_bytes` and `original_input_read_buffer_spare_bytes`, although §26 had replaced the future read buffer with an exact-layout fixed byte slice.
- Reconciled the proposed formulas: `slot_read_buffer_bytes` is now `Layout::array::<u8>(opened_handle_len)`; successful decode paths do not add a spare term because `payload_bytes` plus the fixed 65,536 B reserve already accounts for the full envelope slice including its header. The sentinel-append rejection path charges the full exact slice Layout plus bounded read/error scratch; an already-over-cap opened handle is rejected before allocating. Migration/hash phases no longer add a nonexistent input-Vec spare term; the borrowed input payload plus fixed reserve accounts for the fixed slice and header.
- Preserved the existing `Vec::with_capacity + read_to_end` description strictly as a current-main source fact. SNP-ALLOC-025/027 already require exact requested Layout and fixed-slice lifetime; SNP-ALLOC-047 remains the focused append/truncation/admission oracle.
- Documentation-only. No source/tests/Cargo/runtime changes. All SNP-ALLOC fixtures remain proposed/unexecuted; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 Store migration final-validation phase ordering — 2026-12-27

- A cross-document audit found that Workstream §114 and ADR-024 §19 described the separate Store-level validation of the generation-patched migration output, but canonical fixture SNP-ALLOC-025 still stopped at per-edge codec validation and did not explicitly test the final Store decode/hash lifetime.
- Aligned ADR-024 §19, canonical SNP-ALLOC-025 and Benchmark Spec: compute source and committed-envelope digests while original input and final output coexist; release the original input before decoding the exact generation-patched final output; charge the final-validation phase for the output plus one decoded state and bounded metadata. If an implementation retains the original input, it must charge those bytes in the final-validation phase. Publication remains after successful post-patch validation, and the original source slot must remain unchanged.
- This closes a documentary fixture-coverage gap only. SNP-ALLOC-025 remains proposed/unexecuted; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47/PV-50 decoded runtime fixed-owner charge — 2026-12-27

- Re-read current-main `RestoredNetwork` and `SparseGraph::from_snapshot()` construction against ADR-024 §19. The decode/migration/Store-validation formulas charged DTO records, strings, collection nodes and temporary sets, but did not explicitly charge the returned `RestoredNetwork` root's inline owner layout or the two restore-created Arc control blocks (graph identity and active-continuation). These are distinct from caller-owned source runtime allocations and cannot be assumed to be included in per-neuron/synapse rows.
- Added `decoded_runtime_fixed_charge` to decode, each migration edge, Store migration final validation and Store-save output validation. It is the cross-target maximum `size_of::<RestoredNetwork>()` plus unique restore-created Arc control-block requested Layouts. Nested owner/collection descriptors are included once in the root layout; M06/M07 clones of graph identity share one Arc block. The 65,536 B reserve is separately defined to cover schema-root DTO and bounded fixed parser/report/header state, not the decoded runtime root/Arc blocks.
- Added canonical SNP-ALLOC-048 for both-target owner/Arc allocation census, optional M06/M07 combinations, fixed-reserve sufficiency and exact-budget/one-byte-under admission. Benchmark Spec and active resource-limit summary are aligned. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-048 proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## PV-47 M06/M07 FIFO ownership-transfer oracle alignment — 2026-12-27

- Cross-checked ADR-024's M06 learning-event `charge_i` row against canonical SNP-ALLOC-034. The ADR already relied on `LearningEventLog::from_snapshot()` transferring its DTO Vec buffer into the runtime VecDeque without duplication, but the canonical fixture instrumented only the M07 structural-audit FIFO conversion.
- Expanded SNP-ALLOC-034 to test both M06 `Vec<LearningEvent>` → `VecDeque<LearningEvent>` and M07 `Vec<StructuralEvent>` → `VecDeque<StructuralEvent>` transfers, including pointer/capacity identity, zero allocation/reallocation/copy, empty/partial/full controls and sequence/drop counters. The benchmark explanation now covers both.
- Also corrected stale Benchmark Spec text that still prescribed the superseded 128/256 B per-spare-slot source-vector rates. SNP-ALLOC-020..022 are now explicitly historical component probes; current source buffers use complete requested Layouts under SNP-ALLOC-028/035. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-034 proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## PV-47 string descriptor/header charge reconciliation — 2026-12-27

- A cross-document check found canonical SNP-ALLOC-016/018 and Benchmark Spec still charged 64 B per owned String even though ADR-024 §19's final ownership partition includes each String descriptor in its containing root DTO, LIF record, owner or B-tree node Layout and charges only the separate String backing buffer.
- Corrected SNP-ALLOC-016 to assert exact decoded String backing-Layout deltas with no per-String header. Corrected SNP-ALLOC-018 to charge the source CoreConfig String's retained buffer Layout plus the DTO copy's buffer Layout, while descriptors remain in their owner/root DTO layouts. Updated the ADR LIF model row so its 512 B DTO-record charge includes String descriptors and excludes only their backing buffers. Benchmark Spec now reflects the same partition.
- The previous 64 B/String wording is superseded and must not be used for current budget calculations. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-016/018 remain proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## PV-47 preflight String-key descriptor wording — 2026-12-27

- A final ADR-024 §19/§17 cross-check found two preflight sentences that still said future String-backed map keys incur per-String overhead. That contradicted the finalized ownership partition: String descriptors belong to the containing DTO record/B-tree node Layout; only their backing-buffer requested Layout belongs in the String term.
- Updated both preflight sentences to specify decoded UTF-8 backing-buffer bytes only and no duplicate descriptor/header charge. This aligns key scanning with SNP-ALLOC-016/018/035 and the LIF DTO row. Documentation-only; no source/tests/Cargo/runtime changes. PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## PV-47 decoded fixed-owner term propagated into charge examples — 2026-12-27

- After adding `decoded_runtime_fixed_charge` to the normative decode/migration/Store-validation formulas, the two arithmetic examples in canonical SNP-ALLOC-001/002 still displayed only the older per-entry and B-tree terms.
- Updated both examples to add `decoded_runtime_fixed_charge` alongside `decoded_btree_node_charge`. SNP-ALLOC-003's +256 B delta remains unchanged because the decoded fixed-owner term is constant across that one-record variation. No total-byte golden is frozen before SNP-ALLOC-048 measures both targets.
- Documentation-only; no source/tests/Cargo/runtime changes. Fixtures proposed/unexecuted; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## PV-47 runtime pending-bucket Vec spare-capacity admission — 2026-12-27

- Source audit of `SparseGraph::from_snapshot()` found that pending-event DTO records are regrouped into newly allocated per-delivery-step `Vec<ScheduledSynapticEvent>` buffers. ADR-024's 256 B pending-event row covers live DTO/runtime elements, and `decoded_pending_vec_spare_bytes` covers typed DTO Vec slack, but neither covered spare capacity in these newly created runtime bucket Vecs.
- Added `decoded_runtime_pending_bucket_vec_spare_bytes` to decode, migration and Store validation peaks. It uses a conservative preflight-only upper bound from total pending-event count and the pinned Rust 1.100.1 RawVec growth rule; it charges only runtime bucket spare slots, without duplicating live elements, DTO spare capacity or BTreeMap nodes. Added canonical SNP-ALLOC-049 to test one-event-per-bucket worst case, single/mixed bucket distributions, input permutations, allocation Layouts and exact-budget admission on Linux/Windows.
- Cross-checked M06 restore: Homeostasis population Vec and LearningEventLog VecDeque are moved from their DTO buffers; STDP uses BTreeSet validation scratch already represented by decoded tree-node charges. No additional M06 runtime Vec slack family found in current main. M07 restore remains proposed and must satisfy the same ownership census. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-049 proposed/unexecuted; PV-47/PV-50 OPEN; Planning Gate BLOCKED.

- Added an explicit two-target check that the 256 B pending-event row covers `size_of::<PendingEventSnapshot>() + size_of::<ScheduledSynapticEvent>()`; if it does not, the live-element row must be revised independently of the spare-capacity term.

## PV-47 Store handle and path-buffer census — 2026-12-27

- A current-main Store source audit found that `SnapshotStore` retains a canonical `directory: PathBuf` throughout load/save/migration, while each operation also constructs transient lock, slot, directory-entry and tempfile paths. The existing Store formulas charged graph/config/model/M06/M07 source owners and bounded slot-selection metadata, but did not explicitly enumerate the Store owner or its retained/transient path backing allocations.
- Added `store_handle_live_charge` and `store_path_scratch_bytes` to all Store-specific working-set phases, separate from codec `source_runtime_live_charge` and the 65,536 B fixed reserve. Added canonical SNP-ALLOC-050 for cross-target owner/path Layout, path-length and lifetime instrumentation, and pre-admission before path allocation, lock open, read or DTO clone.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-050 proposed/unexecuted; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 Store path-representation census correction

- A follow-up source audit of `cleanup_stale_temps()` and the Windows `replace_slot()` wrapper found two transient allocation families not named by the initial SNP-ALLOC-050 wording: `to_string_lossy()` can allocate an owned `String` for invalid-UTF-8 directory-entry names, and Windows replacement constructs separate source/destination UTF-16 `Vec<u16>` buffers. These are not PathBuf/OsString allocations and cannot be assumed covered by the previous term definition.
- Expanded `store_path_scratch_bytes` and SNP-ALLOC-050 to cover every simultaneously live path representation: PathBuf/OsString, lossy-name String, platform syscall-encoding buffers (including both Windows UTF-16 vectors), and pinned tempfile-internal path/name buffers. Added invalid-UTF-8 entry-name coverage where supported and retained pre-admission/exact-budget requirements. Benchmark Spec synchronized.
- Documentation-only correction. No Rust source/tests/Cargo/runtime changes; SNP-ALLOC-050 remains PROPOSED / NOT EXECUTED; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 SnapshotStore construction-path admission audit

- Current-main `SnapshotStore::open()` calls `fs::canonicalize(directory)` and retains its returned PathBuf before any Store exists. SNP-ALLOC-050 charges that retained buffer in later operations, but neither it nor the Store operation formulas specified the canonicalization-time internal scratch and returned-path allocation peak.
- Added ADR-024 §27 and proposed SNP-ALLOC-051. The preferred contract pre-admits canonicalization scratch, retained canonical-path backing Layout, inline Store owner Layout and bounded metadata/error scratch before canonicalize; caller-owned input storage remains excluded. It also pins resolved paths longer than caller input, platform path limits/Windows long-path mode, exact-budget rejection before canonicalize, and no double-counting of the retained path after construction.
- SNP-ALLOC-050 remains responsible only for post-construction transient Store paths. This is a planning/documentation correction; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 Store-open canonicalization allocator-domain audit

- Audited the pinned Rust 1.100.1 implementation behind `fs::canonicalize()`. Unix `realpath(path, NULL)` allocates its result through the native C allocator; Rust then copies it into a `Vec<u8>` before freeing the C buffer, so the native and Rust allocations overlap and a Rust `GlobalAlloc` recorder cannot see the complete peak. Windows `fill_utf16_buf` uses a 512-u16 stack buffer, may spill into a Rust heap Vec, and constructs the returned OsString while that Vec is still live; the fallback path has another stack/output path.
- SNP-ALLOC-051's original request to record all canonicalization Layouts with a global allocation recorder was therefore incomplete. ADR-024 now separates Rust and native scratch visibility while retaining one combined `store_open_path_scratch_bytes` peak; added SNP-ALLOC-052 to prove the native/Rust overlap and require either bounded caller-buffer Unix resolution or a pre-admitted, instrumented native allocator bound. Windows must include heap growth and conversion overlap.
- No source/tests/Cargo/runtime changes; SNP-ALLOC-052 is PROPOSED / NOT EXECUTED. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 Post-canonicalization metadata path conversion audit

- Audited the exact `fs::metadata(&directory)` call in `SnapshotStore::open()` against pinned Rust 1.100.1 source. Unix metadata routes through `run_path_with_cstr`: paths below 384 bytes use a fixed stack workspace, while paths at/above the threshold allocate an owned CString. Windows metadata routes through `with_native_path -> maybe_verbatim -> to_u16s`, allocating a UTF-16 Vec sized from the canonical OsStr and potentially entering `get_long_path`/`fill_utf16_buf` for long/non-verbatim paths.
- The canonical PathBuf remains live while metadata path conversion occurs. The fixed 65,536 B metadata/error reserve therefore cannot stand in for arbitrary path-length-dependent CString/UTF-16 buffers. ADR-024 §27 now separates `store_open_metadata_path_scratch_bytes`; added SNP-ALLOC-053 to measure the actual canonical output path branches and require exact-budget admission before either canonicalize or metadata.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-053 PROPOSED / NOT EXECUTED; SNP-ALLOC-051/052 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 Store-open non-directory error allocation audit

- The SnapshotStore::open() source has a third allocation boundary after metadata path conversion: when metadata.is_dir() is false, it constructs io::Error::new(InvalidInput, "path is not a directory"). Rust documents Error::new as heap-allocating its custom payload; the canonical PathBuf remains live while this error is built.
- The fixed 65,536 B open metadata/error reserve is intended to cover this bounded branch, but the existing SNP-ALLOC-053 wording did not explicitly require the regular-file negative control or measure the custom error's requested Layouts and overlap.
- Expanded ADR-024 §27 and SNP-ALLOC-053 to measure the non-directory branch, metadata failure, and invalid-limits early rejection. The fixed error allocation remains separate from path-length-dependent metadata conversion scratch; revise the fixed reserve and synchronized formulas if either target exceeds it.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-053 remains PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-27 Allocation-free Store-open non-directory error representation

- Rechecked the current source: the non-directory branch calls io::Error::new(InvalidInput, "path is not a directory"). Rust documents Error::new as heap-allocating its custom payload; the allocation-free alternative is io::Error::from(ErrorKind), intended for cases where allocating is too costly.
- SnapshotStoreError::Io already has a static operation field, so the preferred design is to use io::Error::from(ErrorKind::InvalidInput) and preserve the non-directory explanation in that static operation context. This avoids adding a heap-backed custom error while the canonical PathBuf is live.
- Expanded ADR-024 §27 and SNP-ALLOC-053 to require the allocation-free representation, verify the error kind/context, and observe zero source-error allocator requests. If compatibility requires Error::new, the fixture must instead measure and charge its custom payload against the fixed reserve.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-053 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-27 SnapshotStore::open success-path ownership audit

- Completed the remaining explicit operations in SnapshotStore::open(): limits validation and checked envelope arithmetic use Copy/scalar values; canonicalize and metadata failures move their existing io::Error into SnapshotStoreError::Io; metadata.is_dir() is a metadata query; successful construction moves the canonical PathBuf into the Store and copies scalar limits without cloning or re-encoding the path.
- The only explicit custom error constructor in this method is the non-directory Error::new branch already addressed in §148. Prefer the allocation-free ErrorKind representation; the success-path fixture must verify the retained canonical path backing is not allocated a second time during Store construction.
- No additional allocation site was found in the remaining explicit SnapshotStore::open() body. This closes source inspection of the constructor body, but does not close the Store-open budget gate: canonicalization/native metadata scratch bounds and the SNP-ALLOC-051/052/053 execution evidence are still outstanding.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-051/052/053 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 SnapshotStore Clone admission audit

- The current public `SnapshotStore` derives `Clone` and owns a `PathBuf`. A clone duplicates the path backing allocation while the original handle remains live, so the existing `store_handle_live_charge` is a per-handle term and must be charged again for every independent clone.
- The type is publicly re-exported from `persistence` and the crate root. The audited persistence tests, fixtures and Store benchmark do not call `SnapshotStore::clone()`, but external callers can still invoke the derived public trait implementation.
- Unrestricted derived Clone cannot perform M07 pre-admission before allocating the second path buffer. Preferred design: remove Clone. If a use case justifies retaining it, provide an explicit fallible admission-aware clone operation with pre-allocation reservation and release-on-drop; an Arc-shared redesign needs a separately specified one-time shared-path/control-block charge.
- Added ADR-024 §28 and proposed SNP-ALLOC-054 / benchmark oracle for long-path clone Layout, overlapping live handles, two-handle accounting, API-level clone prevention or admitted-clone exact-budget controls, and drop release on both targets.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-054 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 stale-temp directory enumeration audit

- `cleanup_stale_temps()` is called by Store save and migration while the Store handle and exclusive lock are live. It streams `read_dir()` entries rather than collecting the entire directory, but its peak includes standard-library iterator ownership and one current entry's name/path representations.
- Pinned Rust 1.100.1 source shows Unix `read_dir` calls native `libc::opendir`, clones the root PathBuf and stores an Arc-backed iterator; readdir-based DirEntry owns a CString name. Windows clones the root, builds a wildcard search path, converts it through `maybe_verbatim`, and retains the enumeration handle/current find data. The caller loop adds OsString/lossy String and matching-entry PathBuf allocations.
- A Rust global allocator recorder alone cannot prove the Unix native `opendir` allocation bound. Added a distinct `store_directory_enumeration_scratch_bytes` and `store_cleanup_working_set_charge`; include this phase in Store save/migration max-of-phases admission without double-counting generic path scratch.
- Added ADR-024 §29, SNP-ALLOC-055 and benchmark requirements for cross-target allocation domains, one-entry peak overlap, many-entry streaming proof, exact-budget and one-byte-under pre-admission.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-055 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 2026-12-27 named-tempfile and atomic-publication allocation audit

- Audited both Store writers: save and migration use `tempfile::Builder::tempfile_in(&self.directory)` from the pinned direct dependency `tempfile 3.27.0`, then write, `sync_all()`, convert to TempPath, construct the inactive-slot destination PathBuf and call the custom platform `replace_slot()`. They do not use TempPath::persist/persist_noclobber.
- Pinned tempfile Builder source shows randomized OsString name construction, base-directory PathBuf join, bounded collision retries and a retained TempPath represented by Box<Path>. The candidate path may be reallocated/shrunk when converted to the retained boxed path; this must be measured, not assumed. Windows replacement creates two simultaneous UTF-16 vectors; those remain in the existing generic `store_path_scratch_bytes` term.
- Added `store_tempfile_name_path_scratch_bytes`, explicit save/migration tempfile-publication phase charges and SNP-ALLOC-056. The output buffer and source runtime (save), or final output buffer (migration), remain live during write/sync/publication. Lock and Store owners remain live; disk bytes and kernel handles are not Rust heap Layouts.
- SNP-ALLOC-056 requires Rust/native allocator separation, retry/failure-path lifetime checks, exact-budget and one-byte-under admission before tempfile creation on Linux and Windows.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-056 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 lock-file open and OS-lock audit

- Audited `acquire_lock()`: it joins `.neuralcore-snapshot.lock`, opens with `create(true)`/no truncation, then acquires shared/exclusive File lock. The current open follows final-component symlink/reparse points and does not validate the opened handle as a regular non-reparse file.
- Rust 1.100.1 stable `OpenOptions` does not expose stable `nofollow()`; the API is currently unstable. A metadata-before-open check is not an acceptable substitute. The accepted design needs an atomic platform-specific no-follow open and opened-handle validation, including Windows non-symlink reparse tags.
- Pinned std implementation uses nonblocking `flock` on Unix and `LockFileEx` on Windows. `SnapshotLock` owns the File and explicitly unlocks in Drop. Kernel handle/lock state is not a Rust heap Layout; lock path join/native conversion is generic `store_path_scratch_bytes`, while the File/SnapshotLock inline owner remains in bounded bookkeeping.
- Added `store_lock_open_path_scratch_bytes` as a named subcomponent of generic path scratch and SNP-ALLOC-057 for symlink/reparse rejection, handle validation, cross-process conflict matrix, stable identity, and exact-budget pre-admission on Linux/Windows.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-057 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 slot-open identity and bounded-read conformance audit

- Re-audited `SnapshotStore::inspect_slot()` against existing ADR-024 §§19/26 and SNP-ALLOC-038/047. Current code checks `symlink_metadata(path)` then uses ordinary `File::open(path)`, so it does not atomically prevent final-component symlink/reparse following and does not derive regular-file type/length from the opened handle. A path swap before open can change the opened object.
- Pinned Rust 1.100.1 Windows source shows `FileType::is_file()` is not a complete reparse-point rejection: it only marks a symlink when `FILE_ATTRIBUTE_REPARSE_POINT` is set together with the name-surrogate reparse-tag bit. A non-name-surrogate reparse point can be reported as a file. Extended SNP-ALLOC-038 to require raw `MetadataExt::file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0` on the opened handle.
- Current slot reads use `Vec::with_capacity(path_metadata_len)` plus `take(max+1).read_to_end()`. The byte count is bounded, but Vec growth/reallocation may occur after admission/read; this remains noncompliant with the pre-admitted exact-layout `read_exact` + one-byte stack-sentinel contract in §26/SNP-ALLOC-047.
- Existing tests cover a static oversized slot and a pre-existing Unix symlink, but do not execute the path-replacement race, Windows non-name-surrogate reparse check, opened-handle length/type validation, or exact fixed-buffer/sentinel controls. No duplicate fixture or additive charge term was added; SNP-ALLOC-038/047 remain the governing oracles.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-038/047 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 slot rejection diagnostics and selection-state ownership audit

- Audited every Store invalid-state producer. Literal non-regular/read-growth reasons are fixed-size; the oversized-length `format!` uses only bounded `u64`/`usize` decimal values. The decode-error path is not bounded: `SnapshotCodec` stores `serde_json::Error::to_string()` in `SnapshotError::InvalidPayload(String)`, and `inspect_slot()` calls `error.to_string()` again for `SlotState::Invalid(String)`.
- Pinned Serde 1.0.230 `de::Error::unknown_field()` formats the complete unrecognized field name. Pinned serde_json 1.0.157 `de::Error::custom()` creates a String and stores it as `ErrorCode::Message(Box<str>)`. Thus an input-controlled long unknown field/variant can be duplicated through parser, codec and Store error layers; payload max bytes do not make that fit the 65,536 B slot-selection reserve. Preflight `next_key::<String>()` remains a separate SNP-ALLOC-029/037 obligation and must not be double-counted here.
- `select_active()` invokes `invalid_reason()` for one-valid/one-invalid fallback; that helper clones the complete String while the source `SlotState::Invalid` remains live. With both slots invalid, both owned diagnostic Strings remain live even though the operation returns `NoValidSnapshot`. The clone and both-slot retention are independent of the valid slot payload/decoded-state issue already covered by SNP-ALLOC-027.
- Added ADR-024 §33 and SNP-ALLOC-058. Accepted design requires fixed-size internal reason codes, no input-controlled error text retained in SlotState/RecoveryReport, no String clone in `select_active()`, and at most one bounded public reason string (maximum 128 UTF-8 bytes) only after successful fallback selection. Existing 65,536 B slot-selection reserve is retained, subject to the new exact-budget/one-byte-under fixture; no additive charge term is added without measurement.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 public persistence error/report API compatibility audit

- `SnapshotError`, `SnapshotStoreError` and `RecoveryReport` are publicly re-exported from `persistence` and crate root. `SnapshotError` exposes String payload variants `InvalidPayload`, `InvalidNeuronModel` and `Neuron`; `SnapshotStoreError` exposes nested SnapshotError variants; `RecoveryReport` exposes `rejection_reason: Option<String>`.
- Repository-local tests mostly wildcard-match error payloads and only check that the recovery reason is Some. This does not establish compatibility for external exhaustive matches, constructors, field assignments or typed reads.
- Silent replacement of public String payloads/field types is a source-breaking change. Preferred M07 direction: fixed-size private Store rejection codes; preserve public `RecoveryReport` field type and create at most one static ≤128-byte reason after fallback selection. Keep direct public SnapshotCodec error compatibility separate from the bounded Store-retention path; classify every SnapshotError category, not only InvalidPayload, before retaining slot state.
- Added ADR-024 §34 and SNP-ALLOC-059. No Rust/API changes; no allocation charge duplication. SNP-ALLOC-059 PROPOSED / NOT EXECUTED; SNP-ALLOC-058 PROPOSED / NOT EXECUTED; Planning Gate BLOCKED.

## 2026-12-27 structured snapshot-error classification audit

- Traced all SnapshotError::Neuron(String) paths through LIF snapshot validation. NeuronError uses only fixed &'static str name/reason/operation fields and fixed variants; the formatted text does not echo neuron IDs, parameter values or payload data. The resulting String is bounded but still allocated.
- InvalidNeuronModel(String) uses fixed literals in both encode and decode; decoder rejection does not interpolate input-controlled model IDs or versions. These DTO strings remain separately budgeted while decoding and must not flow into Store diagnostics.
- GraphSnapshotError contains only enum variants, static reason strings and fixed-width u64 event IDs. SparseGraph::from_snapshot() propagates it as SnapshotError::Graph; graph display text is bounded, but must still be mapped to a private code before Store retention.
- Schema-v3 PlasticityCoordinator::restore() failures are formatted into SnapshotError::InvalidPayload(String). The inspected nested coordinator/STDP/Hebbian/homeostasis/event-log/GraphError types carry fixed labels and fixed-width IDs, steps or version integers, not arbitrary payload strings. This creates bounded temporary formatting allocations, distinct from the unbounded serde_json parser message identified in §155.
- Extended the existing SNP-ALLOC-058 acceptance scope: exhaustively map all SnapshotError/nested GraphSnapshotError categories to private fixed-size codes; cover decoder-reachable LIF, descriptor, graph and plasticity cases; keep encode-only ActiveContinuation as a separate control. No error-derived String or input-derived ID/descriptor may be retained in SlotState. RecoveryReport may hold only one static ≤128-byte message after successful fallback, with no input-derived detail; retain the existing 65,536 B reserve.
- No new fixture ID or allocation charge. No Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-27 direct public SnapshotCodec error ownership audit

- Public SnapshotCodec encode/decode/current-schema/migration APIs return the public SnapshotError enum. InvalidPayload(String), InvalidNeuronModel(String) and Neuron(String) remain part of the source-compatible public surface; Display borrows their content, while caller-requested to_string() can allocate another formatted copy. Downstream callers may also construct the public String-bearing variants directly.
- The decoder's preflight_payload() converts serde errors to String and returns InvalidPayload(message) unless a fixed resource-limit marker is recognized. Schema-v1/v2/v3 typed serde_json::from_slice() errors are likewise converted to String. Unknown field/variant diagnostics may include the complete input key, so the returned public InvalidPayload allocation can scale with the malformed key length, bounded by configured payload size rather than 128 bytes.
- encode_envelope() and schema-v1 encode also map non-limit serializer failures to InvalidPayload(error.to_string()); their current internal DTO writer errors are not arbitrary downstream Serialize callbacks. LIF validation creates bounded String variants; graph errors remain typed. migrate_to_current() propagates these errors across decode/encode steps.
- Do not change public signatures, variants, String payload types or descriptive Display behavior under this planning audit. Do not claim direct SnapshotCodec errors are allocation-free or capped at 128 bytes. The 128-byte limit applies only to the one static RecoveryReport reason after Store fallback.
- Store must not call to_string() on an already formatted SnapshotError or retain/copy its String. A compact Store-specific decoder may avoid the public codec String, but serde_json's parser-internal boxed message may still exist and must be measured. Separate parser/preflight scratch, direct public error ownership and Store selection/report lifetimes; do not double-count.
- Extended SNP-ALLOC-059 API compatibility coverage and benchmark ownership observations. No new aggregate charge; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-27 Store parser/codec/slot-state lifetime-overlap audit

- Rechecked current main source in snapshot.rs and store.rs, the pinned Cargo.lock versions (Serde 1.0.230; serde_json 1.0.157), and the exact current control flow. inspect_slots() retains A's SlotState while it inspects B; each slot read buffer remains live throughout its decode call. preflight_payload() fails early or returns successfully before typed v1/v2/v3 from_slice() is attempted.
- Corrected the earlier shorthand that described parser, codec and Store diagnostics as a single three-copy simultaneous peak. The actual typed path has two successive pairs: parser error internals overlap with the codec's new SnapshotError String; after that parser error is dropped, the SnapshotError String overlaps with Store's new SlotState String. Preflight has the analogous parser-error/preflight-String then codec-String/Store-String sequence. serde_json custom-message construction also needs a measured String-to-Box<str> / Box<ErrorImpl> overlap.
- A's invalid String remains alive while B is read and decoded. After both inspections, both-invalid retains two owned reason Strings but does not clone either before returning NoValidSnapshot. With one valid and one invalid slot, invalid_reason() does clone the full String while the original remains live; the clone/report phase is independent of the parse/format phases.
- Therefore neither the per-slot decode peak nor the 65,536 B selection reserve alone proves the Store working-set budget. Extend the slot selection budget with the sequential prior-A-state + B-inspection peak and a separate final selection/report peak. Keep parser error-to-SnapshotError and SnapshotError-to-Store formatting as a max of alternative peaks, not an additive three-copy sum. A compact Store-specific decoder can remove codec/Store String copies but still must account for serde_json's input-sized error unless unknown-field/variant processing is redesigned to emit bounded errors before message construction.
- Extended existing SNP-ALLOC-058 and SNP-ALLOC-059 / decode working-set acceptance; no new fixture ID or duplicated charge. Preflight next_key::<String>() stays with SNP-ALLOC-029/037. Documentation-only: no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-27 input-derived wrong-type string diagnostic audit

- Pinned Serde 1.0.230 Unexpected::Str formatting includes the complete received string. Its default invalid_type()/invalid_value() methods format Unexpected into the error text.
- Pinned serde_json 1.0.157 peek_invalid_type() parses a JSON string and passes Unexpected::Str(&s) to invalid_type. Thus a long string in a known field with the wrong expected type (for example, a numeric field) can create a payload-sized diagnostic even when no field name or enum variant is unknown. Escaped strings use serde_json's reusable scratch Vec; unescaped slice strings may be borrowed, but both still produce full-value diagnostic text.
- A compact Store rejection code or unknown-key-only preflight cannot remove this parser allocation. Preflight currently skips many nested typed values through IgnoredAny, so such mismatches can reach the derived DTO parser.
- Extended existing ADR-024 §38, SNP-ALLOC-058 and benchmark scope. Add long wrong-type string cases across v1/v2/v3 DTOs, plain/multibyte/escaped inputs, and custom Unexpected::Other/Error::custom sites. Keep JSON scratch, key scanning and diagnostic allocations distinct; no new fixture ID or charge.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 snapshot DTO and preflight diagnostic-source inventory

- Audited current-main v1/v2/v3 persistence DTOs, graph snapshot DTOs, plasticity snapshot DTOs, imported ID/step types, and the complete current preflight visitor chain.
- Dynamic diagnostic sources: derived structs with deny_unknown_fields can echo long unknown keys; enum derives can echo unknown variants; any non-string field receiving a long JSON string can enter Unexpected::Str invalid_type formatting. Covered DTO families include root/LIF/model/ModelStateV2, graph/allocator/ID/neuron/synapse/pending-event/polarity, coordinator/mode, STDP/config/trace, Hebbian/config, Homeostasis/config/population/spike-count, event-log/event/rule/reason and SimStep/NeuronId/SynapseId.
- Important compatibility correction: plasticity snapshot DTO structs do not currently declare deny_unknown_fields, so Serde's default unknown-field ignore behavior is accepted wire behavior. Do not make those structs strict as a side effect. Graph and persistence DTO structs do use deny_unknown_fields; enum unknown variants are rejected.
- Current preflight validates selected array cardinalities only. It uses IgnoredAny for root unknown fields, array entries, graph records, allocator records and most plasticity values; CountSeed counts elements but does not validate their schema. It therefore cannot prove bounded diagnostics for the later typed parse. The preflight itself can also create Unexpected::Str errors when a field expected to be a map/sequence receives a long string.
- Recommended next design to evaluate: schema-aware preflight covering every field's expected JSON kind, optional/required state, enum vocabulary, unknown-field policy and cardinality, with constant bounded rejection messages. Preserve current plasticity unknown-field ignore semantics and compare accepted/rejected behavior to main. Custom visitors are acceptable only with the same full compatibility matrix and constant error text.
- Extended ADR-024 §39 and existing SNP-ALLOC-058/benchmark matrix; no new fixture ID or duplicate charge. Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 field-level schema/preflight matrix

- Added ADR-024 §40 with exact current-main fields and expected JSON kinds for v1/v2/v3 root/LIF/model DTOs; graph/allocator/ID/neuron/synapse/pending-event DTOs; plasticity coordinator, STDP, Hebbian, Homeostasis, event-log DTOs and enums; and imported SimStep/NeuronId/SynapseId.
- Pinned Option absent/null behavior, required fields, tagged ModelStateV2 kind/data, enum wire spellings, per-array count limits, and exact preflight route.
- Corrected an important strictness boundary: persistence/graph structs and ModelStateV2 reject unknown fields; plasticity snapshot structs and imported NeuronId/SynapseId currently ignore unknown fields. Fixture must preserve both behaviors.
- The field matrix shows CountSeed and nested preflight visitors mostly count arrays and skip their records/other fields via IgnoredAny. No claim of complete schema validation is made.
- Extended existing SNP-ALLOC-058 and benchmark spec; no new fixture ID, duplicate charge or source changes. The matrix is planning evidence only and requires implementation/parity tests before acceptance.


## 2026-12-27 bounded Store preflight architecture evaluation

- Compared three paths: (A) schema-aware Serde Visitors, (B) extending the already-proposed §19 bounded byte scanner to validate field value kinds, and (C) truncating/sanitizing after serde error formatting.
- Candidate A can return static visitor errors, but serde_json parses escaped strings into its reusable scratch Vec before visit_str. It therefore removes the dynamic error message only if the scratch capacity is separately admitted; it is not automatically bounded.
- Candidate C is rejected because formatting/truncation happens after parser Box<str>, SnapshotError String and possible escaped scratch allocations already exist.
- Candidate B is the preferred Store-only prototype direction: extend the existing §19 scanner to validate every field's JSON kind, enum spelling, unknown-field policy, nested array entries, duplicate/missing fields and Option/tag behavior; reject a wrong-type string at the opening quote; count valid owned strings without allocation; skip default-ignored unknown values; and use fixed depth/field masks. Full JSON grammar and differential parity against serde_json are mandatory.
- Keep public SnapshotCodec's descriptive error behavior unchanged. A private Store-only bounded decode route is separate; scanner acceptance followed by an input-sized typed-parser error is a scanner defect.
- This is a prototype recommendation only, not accepted implementation. Extended SNP-ALLOC-058/benchmark; no new fixture or duplicate charge. Documentation-only; no Rust source/tests/Cargo/runtime changes. ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-27 pinned serde_json parser scratch/depth source audit

- Verified current Cargo.toml enables serde_json float_roundtrip only and does not enable unbounded_depth; Cargo.lock pins serde_json 1.0.157 and Serde 1.0.230.
- serde_json Deserializer initializes remaining_depth to 128. Its recursion guard applies to nested arrays/objects/enum containers. The scanner must match this exact accepted nesting boundary.
- SliceRead borrows unescaped strings, but after an escape it copies preceding bytes and decoded escapes into the reusable scratch Vec. IgnoredAny's ignore_str path can skip strings without materializing decoded scratch.
- Therefore Visitor-based preflight still has an escaped-string scratch peak before visit_str; raw byte scanning can avoid it for wrong-type values by rejecting at the opening quote and can skip ignored unknown strings without decoded scratch. Actual typed-pass scratch remains under decoded_json_scratch_buffer_bytes.
- Extended §41/SNP-ALLOC-058 and benchmark source oracle. No new fixture ID/charge; documentation-only, no Rust source/tests/Cargo/runtime changes. Planning Gate BLOCKED.


## 2026-12-27 bounded scanner state-machine contract

- Added ADR-024 §43 to formalize the §41 preferred Store scanner as a fixed-state, single-pass parser over the already-admitted payload slice. It defines root/object/array/token phases, fixed nesting frames, field bitsets, strict versus default-ignore key handling, schema-directed array items, and fixed private rejection categories.
- Specified JSON string escape/UTF-8/surrogate validation, decoded-string byte counting without allocation, number lexical grammar versus typed numeric range conversion, literal boundaries and trailing-data rejection.
- Pinned Serde compatibility obligations: duplicate/missing fields, Option absent/null behavior, escaped known keys/enums, ModelStateV2 adjacent tag/content order, and current strict persistence/graph versus default-ignore plasticity/ID policy.
- Separated scanner lexical/shape acceptance from residual serde_json numeric conversion and semantic restore failures. Every residual Store error must map directly to a fixed-size code without formatting or retaining parser text.
- Extended existing SNP-ALLOC-058 and benchmark matrix only; no new fixture ID or duplicate charge. Differential/fuzz/allocation/boundary tests remain PROPOSED / NOT EXECUTED. No Rust source/tests/Cargo/runtime changes; Planning Gate remains BLOCKED.


## 2026-12-28 Numeric parser scratch and typed conversion audit

- Corrected the §43/§42 scratch accounting after inspecting the pinned serde_json 1.0.157 source: with the repository's `float_roundtrip` feature, the same Deserializer scratch Vec is used by escaped strings and long numeric parsing.
- Long integer significands enter `parse_long_integer`; decimal significand overflow can enter `parse_decimal_overflow` and `parse_long_decimal`. These paths can grow scratch before typed conversion, including when an oversized integer is ultimately rejected by an integer target.
- This is a parser scratch allocation finding, not an input-sized diagnostic finding. Numeric range errors remain fixed-category errors; Store must still map residual typed errors directly to fixed private codes without formatting.
- ADR-024 §44 now requires one shared scratch charge whose preflight bound covers both escaped strings and scratch-producing numeric tokens. The charge is the maximum shared Vec capacity, never the sum of separate string/numeric buffers; the bound must include checked partial-significand/synthesized-zero allowance and be measured against actual RawVec growth on both targets.
- Added every §40 numeric target and Option wrapper to the differential matrix: integer width boundaries, unsigned negatives, fractional/exponent integer inputs, long integer/decimal significands, f32/f64 overflow/underflow, extreme exponents and negative zero. Mixed string/number order and numeric exact-budget / one-byte-under cases are mandatory.
- Extended existing SNP-ALLOC-058 and benchmark spec only. No new fixture ID or duplicate charge. Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


- Refined the numeric bound from a vague partial-significand allowance: scanner tracks serde_json's u64 significand overflow and digit count. Integer overflow needs at most total numeric digits; fractional overflow is conservatively bounded by digit_count + 20 for synthesized zeros/partial significand; exponent digits do not add scratch. Tokens without significand overflow are not charged numeric scratch.
- Confirmed Rust 1.100.1 RawVec growth uses max(double old capacity, required capacity, minimum non-zero capacity); retain max(8, 2 × D) only as a checked conservative bound and verify actual requested Layout/capacity.

## 2026-12-28 object-key allocation audit

- Read the current src/persistence/snapshot.rs preflight visitors: six map visitors use map.next_key::<String>(). This allocates owned decoded key Strings; the allocation is not represented by the DTO-owned string totals or the existing fixed reserve.
- Parent visitor key bindings remain live while nested next_value_seed calls run, so nested object keys can overlap along the active parse path. Escaped keys may also use the already-shared Deserializer scratch Vec; do not double-charge that scratch.
- A long attacker-controlled key can therefore exceed the fixed 65,536-byte reserve. The preferred Store scanner must compare key spellings from the admitted input without owned key allocation, preserve JSON escape equivalence, and issue fixed-size rejection codes for strict unknown keys. If Visitor preflight is retained, measure and charge the maximum simultaneous ancestor-key capacities plus per-allocation overhead.
- Verify pinned Serde 1.0.230 deny_unknown_fields diagnostics for very long unknown keys and ensure Store never formats/retains such input-derived text. This is documentation/spec work only; no Rust source/tests were changed or run. SNP-ALLOC-058 remains PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

- Additional current-main finding: src/persistence/store.rs inspect_slot converts decode errors with error.to_string() and retains the result in SlotState::Invalid(String). If the other slot is valid, load/select_active clones that String into RecoveryReport.rejection_reason while the original remains live. This is an actual input-dependent diagnostic allocation path and conflicts with the proposed fixed-code Store contract.
- SNP-ALLOC-058 must measure this formatting/retention/clone lifetime for every decoder error family, including long unknown keys. SNP-ALLOC-059 separately governs public RecoveryReport/SnapshotError compatibility; do not silently change the public String API. No source/tests changed or run; PV-50 remains OPEN.

## 2026-12-28 decoder diagnostic provenance audit

- Audited the current V1/V2/V3 typed DTO decode branches: each serde_json::from_slice failure becomes SnapshotError::InvalidPayload(error.to_string()).
- Audited preflight_payload: it calls error.to_string(), searches that String for M05_RESOURCE_LIMIT markers, and otherwise retains it in InvalidPayload. Even resource-limit classification therefore formats an input-derived Serde message first.
- Store then formats the returned SnapshotError again, retains Invalid(String), and clones the reason for RecoveryReport. The unbounded diagnostic path begins inside SnapshotCodec, before Store's outer conversion.
- Proposed compatible design: add an internal compact Store decode outcome that classifies preflight and DTO failures structurally, never formats/retains Serde's input-derived diagnostic, and maps exhaustively to fixed private codes. Keep public SnapshotCodec signatures, SnapshotError variants and Display behavior unchanged; public recovery text, if retained, must be generated from a bounded code at the API boundary, not copied from the payload. SNP-ALLOC-058 covers allocation/lifetime proof; SNP-ALLOC-059 covers API compatibility.
- No Rust source/tests changed or executed. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-28 — Semantic error provenance and public API boundary

- Audited the concrete current-main error definitions reachable from snapshot restoration: GraphSnapshotError, NeuronError, PlasticityCoordinatorError and nested STDP/Hebbian/Homeostasis/LearningEventLog/GraphError. The inspected semantic payloads are fixed categories, static labels and fixed-width numeric identifiers/steps/counters/versions; they do not carry arbitrary snapshot strings.
- These errors are nevertheless formatted into Strings by current SnapshotCodec restore wrappers. The future internal Store path must classify typed provenance before Display/formatting and map every variant exhaustively to fixed private codes. Bound any public semantic text from fixed templates and numeric widths; do not retain input-derived identifiers.
- Confirmed `RecoveryReport.rejection_reason` is a public `Option<String>`. Preserve it and the public SnapshotError String-bearing variants/Display under SNP-ALLOC-059. Materialize at most one bounded, non-input-derived report message at the public boundary after successful fallback; account for it separately.
- Extended ADR-024 §44.4, SNP-ALLOC-058/059 and benchmark acceptance. Documentation-only; no Rust source/tests/Cargo/runtime changes and no tests executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


- Compatibility refinement: retaining `RecoveryReport.rejection_reason: Option<String>` preserves field shape, not necessarily the current detailed diagnostic content. Current Store exposes SnapshotError Display text; in-repository tests pin rejected-slot identity but not exact reason text. The bounded generic/category message is therefore a proposed observable behavior change requiring an explicit API policy and release note if adopted. SNP-ALLOC-059 now requires this decision before implementation acceptance.


## 2026-12-28 — Typed Store decode and preflight classification design

- Audited `SnapshotCodec::decode_with_limits`: v1, v2 and v3 each call `serde_json::from_slice` and format parser errors into `SnapshotError::InvalidPayload(String)`; preflight also formats custom resource-marker errors and searches their text. Typed graph/LIF/plasticity failures are formatted into String-bearing public variants.
- `serde_json` is pinned by Cargo.lock to 1.0.157. The Store path can classify parser failures via structured `Error::classify()` without retaining input-derived Display text, while the public codec path keeps its existing descriptive behavior.
- Proposed preflight redesign: stack-owned shared state + closed resource enum, record overflow without synthesizing custom Serde errors, finish bounded traversal, then apply explicit malformed-input/resource precedence. Tests must pin malformed-before-overflow and malformed-tail-after-overflow behavior.
- Proposed internal Store-only decoder returns fixed codes; exhaustive typed matches occur before any formatting. Store SlotState/selection retains codes only. Public RecoveryReport text is created only at the API boundary under the still-open diagnostic-content policy.
- Store migration is a separate remaining route: current code clones bytes and repeatedly calls the public migration/decode path. It must use compact errors too and independently satisfy PV-50 lifetime accounting.
- Documentation-only; no Rust source/tests/Cargo changes and no tests executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.



- Preflight precedence was made deterministic: every Serde Syntax/Data/Eof/Io error wins over any recorded count overflow, regardless of input order. Emit a resource-limit code only after complete successful traversal and `deserializer.end()`; distinguish schema-v1 LIF-model count from schema-v2/v3 neuron-model count. This intentionally requires completing bounded traversal after overflow, so worst-case scan cost must be measured.



- Verified the pinned serde_json 1.0.157 source: `Error::classify()` maps custom `ErrorCode::Message(_)` to `Category::Data`. Thus replacing marker-string search with category-only detection would misclassify ordinary wrong-type errors as resource-limit failures. The stack-state/full-traversal preflight design is necessary unless a separate parser interface is proven.


## 2026-12-28 Store migration lifetime follow-up

A current-main source trace found a separate PV-50 blocker in `SnapshotStore::migrate_to_current()`:

- `inspect_slots()` retains both valid slots as `ValidSlot { bytes, network: Some(RestoredNetwork), ... }`.
- The selected slot bytes are cloned to `source_bytes` while both slot states remain live.
- `SnapshotCodec::migrate_to_current()` validates the original input by decoding it, clones the input into `migrated_bytes`, and decodes each intermediate again. The v1→v2 edge calls `migrate_v1_to_v2()`, which independently decodes v1 and validates v2 by decoding it; the outer migration loop then validates that v2 output again. The v2→v3 edge decodes v2 to encode v3 and separately decodes v3 for output validation.
- Store patches generation and performs another full final decode while the slot states and source clone remain live.

Required correction: sequential slot validation with released payload/network owners; bounded metadata-only selection; one selected-source reread and borrowed input; one decoded network per migration edge; no duplicate intermediate decode/validation; source and committed hashing in an explicitly budgeted overlap phase; release source bytes before the required post-generation-patch final decode; preserve exact same-generation conflict semantics and atomic source-slot safety. Store migration must use the compact Store error channel from ADR-024 §44.6 throughout.

Extend SNP-ALLOC-025 and SNP-ALLOC-058 with exact schema decode counts, one-live-network proof, sequential slot lifetimes, collision-safe equal-generation comparison, no source clone, phase-specific allocation Layouts, malformed/semantic failure cases and failure atomicity. This remains planning-only. No source/tests/Cargo changes or test results are claimed; PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 private Store failure-code inventory

The current public SnapshotError surface has been enumerated for the Store-only decoder design. Required code families include envelope integrity, unsupported versions, migration-path/registry failures, configured and payload resource limits, schema-specific preflight resource excess, Serde Syntax/Data/Eof/Io, invalid CoreConfig, unsupported model descriptor, missing model reference, duplicate model, every GraphSnapshotError variant, every NeuronError variant, and every PlasticityCoordinatorError plus nested STDP/Hebbian/Homeostasis/LearningEventLog/Graph variant.

Important provenance split: InvalidPayload(String) currently represents both Serde parser/preflight errors and typed plasticity restore errors. The internal route must classify the original source before the current String conversion; Error::classify() is only appropriate for actual serde_json errors. Migration registry static reason strings and resource labels must also become closed enums at their source branches. The private mapping must be exhaustive and must not retain dynamic error text, IDs or model descriptors.

Extend SNP-ALLOC-058 with one control per reachable variant and keep encode-only/migration-only cases labelled separately. Preserve public SnapshotCodec variants/Display and the unresolved RecoveryReport diagnostic-content decision under SNP-ALLOC-059. Documentation-only; no implementation/tests or gate closure.


## 2026-12-28 slot-selection compatibility and TOCTOU follow-up

Current selection semantics are now specified explicitly in ADR-024 §44.9: unsupported version in either slot wins; otherwise highest generation wins; equal generation requires exact complete-byte equality and deterministically selects A; same-generation different bytes conflict; one valid slot falls back with rejection metadata only for an Invalid opposite slot; both Missing return None, otherwise no valid slot errors. Load and migration must share this selection precedence.

Sequential metadata inspection introduces a reread race that the old retain-both implementation does not have in the same form. The design must detect slot replacement/truncation/growth between inspection, equal-generation comparison and selected-source reread, or otherwise bind the consumed bytes to the bytes validated. A digest match is not proof of exact equality. The current source scan did not locate direct tests for equal-generation exact equality/conflict; add the complete explicit control matrix. Planning-only; no code/tests run.

## 2026-12-28 Store lock and opened-handle race conformance follow-up

Current-main source inspection confirms the proposed persistence-boundary requirements are not yet implemented:

- `load()` takes a shared OS lock; save and migration take exclusive locks. The lock file is opened with ordinary `OpenOptions::open`, follows a final-component symlink/reparse point, and is not validated from the opened handle. The lock coordinates participating Store operations only; it is not a defense against arbitrary external writers.
- Slot inspection uses `symlink_metadata(path)` followed by ordinary `File::open(path)`, leaving a path replacement/symlink race. The bounded `max_envelope_bytes + 1` read does not prove that the opened file is the file whose metadata was inspected.
- The existing growth failpoint runs before `File::open`, not after opened-handle metadata; no opened-handle append/truncate/replacement identity tests were located. The only direct StoreBusy test found holds an exclusive lock in the same process; no independent-process shared/shared, exclusive/shared, exclusive/exclusive or lock identity/symlink tests were located.
- Existing Linux post-rename directory-sync uncertainty and Windows replacement-failure tests are partial coverage only; retain the complete existing SNP-ALLOC-040/056/057 matrix as acceptance criteria.
- ADR-024 §44.10 and Workstream §175 record the source/test gap. Keep fixture ownership in SNP-ALLOC-025/040/047/056/057/058. Documentation-only; no Rust source/tests/Cargo changes and no tests or benchmarks executed. PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.
## 2026-12-28 RecoveryReport and migration test-inventory follow-up

- Current public `RecoveryReport` retains `Option<String>` and Store fallback clones the full invalid-slot diagnostic into it. The current Store tests do not pin exact diagnostic text, category, UTF-8 bound or absence of input-derived content. This is an external-observable behavior question, not just a field-type question.
- Recommended but not accepted: preserve public field and SnapshotError API shapes while mapping internal fixed rejection codes to stable category-level report text (≤128 UTF-8 bytes), optionally with safe fixed-width numeric metadata. This intentionally generalizes the exact diagnostic text and requires release/API notes. Keep direct public SnapshotCodec descriptive errors unchanged. See ADR-024 §44.11 and SNP-ALLOC-059.
- Current migration tests do not assert decode-call counts, one-live-RestoredNetwork lifetime, no source-byte clone, or equal-generation identical/conflicting byte selection. Preserve these as explicit SNP-ALLOC-025/058 acceptance checks; existing ordinary migration/source-preservation tests do not prove the allocation design.
- Documentation-only; no Rust source/tests/Cargo changes and no tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.
- ADR-024 §44.12 proposes a closed fixed-code → stable public report-message mapping, including separate file type/size/read-growth/envelope/resource/payload/config/model/graph/neuron/reference/duplicate-model categories. Unsupported format/schema and fatal I/O remain fatal Store errors, not fallback report codes. Pin exact UTF-8 message bytes and ≤128-byte maximum in SNP-ALLOC-059 only after policy acceptance; no implementation or tests are implied.

## 2026-12-28 — Cross-platform opened-handle identity audit

Current-main source and dependency inspection confirms the Store path still has a pathname-to-handle race: lock acquisition uses ordinary OpenOptions::open; slot inspection uses symlink_metadata(path) followed by File::open(path). The latter check can be invalidated by replacement before open. The bounded max_envelope_bytes + 1 read limits memory but does not authenticate the opened file or prove handle metadata remained stable.

Cargo.toml directly enables windows-sys 0.61.2 with Foundation and Storage_FileSystem on Windows, but does not directly declare libc or rustix; transitive Cargo.lock entries cannot be used as undeclared direct dependencies. Windows currently publishes with MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH), so slot-reader share flags must be compatible with replacement.

Before PV-47/PV-50 closure, implement and test no-follow handle opens and opened-handle regular-file/reparse validation on both platforms; derive size and identity from the handle; add post-open and post-metadata failpoints; verify metadata after bounded read; preserve exact in-memory bytes through decode/hash/migration; test Windows replacement/share-mode behavior and independent-process lock semantics. Explicitly document the private Store-directory/cooperating-writer precondition: metadata checks alone cannot guarantee protection from a hostile same-size in-place rewrite.

Reuse SNP-ALLOC-047/057/058 and SNP-ALLOC-025/040/056; no new fixture ID or duplicate charge. ADR-024 §44.13 records the platform contract. Documentation-only; no Rust source/tests/Cargo changes and no tests executed. PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 — Exact-head CI and PV-47 source recheck

Exact planning PR head `45bbfc546bd59b8d3d4a2047be7b335befb72c3b` passed Documentation CI run `52148240929` and Rust CI run `52148240968`; Ubuntu and Windows Rust jobs completed all 28 steps successfully. This verifies only current main/runtime code and documentation workflow, not proposed M07 acceptance vectors.

Current-main source still has two stable pending-event sorts: `SparseGraph::snapshot()` at `src/graph/sparse.rs:167` and `SparseGraph::from_snapshot()` at line 325. The proposed allocation-safe path requires `sort_unstable_by_key` once event-key uniqueness is established. Current `StdpEngine::restore()` still materializes `graph.all_synapses()` at `src/plasticity/stdp.rs:448-452`; `all_synapses()` clones all Synapse values into a Vec at `src/graph/sparse.rs:466-468`, before the live-ID and snapshot-ID BTreeSet checks. SNP-ALLOC-024/026 remain proposed and unexecuted.

Graph, allocator, STDP, Homeostasis, event-log and Store allocation families are represented in ADR-024 §19, but future v4/M07 runtime DTOs do not exist on main and their actual Layout/lifetime partition cannot yet be measured against implementation. Keep PV-47/PV-50 open until source implementation and allocation oracles exist and are reviewed. The SP fixture index and detailed sections have grown through SP-144, but mapping coverage alone is not independent proof of complete per-vector input/action/state oracles; keep PV-45 open pending verifier acceptance.

No source/tests/Cargo changes or M07 tests/benchmarks were made. Planning Gate remains BLOCKED; PR #73 remains Draft and unmerged.


## 2026-12-28 — SP fixture-structure audit checkpoint

The SP reference index and canonical fixture document were read as a whole. The index contains 144 distinct entries (SP-001..SP-144), with no missing identifier or orphaned row found in this structural pass. Fixture coverage is organized as detailed sections for SP-001..SP-112, explicit canonical-fixture cross-references for SP-113..SP-118, detailed later sections for SP-119..SP-142, and §9 for SP-143..SP-144. Shared baselines and cross-references were checked across evidence/lifecycle, budget, retention/pruning, atomic batch/allocator, persistence/recovery, audit/digest, fixed-point, graph identity/revisions, M06 boundaries and stress/classification cases.

This is a same-model documentary structure/consistency pass only. It does not prove every semantic oracle independently correct; implementation-generated literal digest goldens remain outstanding, and future v4/M07 runtime DTO/restore code is not present on main. PV-45 therefore remains OPEN. Exact PR head `5b6872e79e50ea362b5da97c9a579fe386196cee` has Rust CI run `52150287612` SUCCESS on Ubuntu/Windows and Documentation CI run `52150287585` SUCCESS. These workflows do not execute proposed M07 vectors or allocation fixtures.

No source, tests, Cargo or runtime changes; no M07 tests/benchmarks executed; no merge. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-143 fixture topology correction

A read-only SP-vector cross-check found one concrete mismatch: SP-143 described G6 S1 as N1→N3 although canonical G6 §1 defines S1=N1→N4. Corrected the STDP explanation: S1=N1→N4 and S2=N2→N5 have neither the step-9 presynaptic spike nor step-10 postsynaptic spike, so neither emits an event; S0 and S3 remain the only two events. A bounded rescan of all explicit S0..S3 references found no further identity/topology mismatch. This is a documentation correction only, not independent semantic acceptance. No source/tests/Cargo/runtime changes. PV-45 remains OPEN and Planning Gate BLOCKED; verify exact-head CI before further gate decisions.


## 2026-12-28 — SP-024 degree-oracle correction

Corrected SP-024's target degree: canonical G6 has no incoming edge to N1, so adding N0→N1 yields N1 in-degree1, while N0 out-degree becomes2. The region incidence counts and allocated SynapseId are unchanged. A bounded scan of all explicit degree-oracle lines found SP-021/022/025/026/079/101 consistent with their baseline edges. Documentation-only; no source/tests/Cargo/runtime changes. PV-45 remains OPEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-080 topology-binding contract correction

SP-080 previously contradicted ADR-024/SP-111 by using RegionMapVersionMismatch and allowing the stale engine to recover through in-place RegionMap remapping after an external topology change. Corrected it to GraphTopologyRevisionMismatch and the required recovery paths: construct a fresh engine with a complete current map and fresh M07 state, or restore a snapshot matching the target topology. SP-120 remains the separate map-replacement operation on an otherwise valid engine. Documentation-only; no source/tests/Cargo/runtime changes. PV-45 remains OPEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-015 / budget-denial index reconciliation

The compact vector index had described SP-021..SP-023 as terminal candidate rejection. Canonical fixture §14 and ADR-024 §17.1 instead require a retryable BudgetDenied outcome: preserve the qualified candidate/evidence/immutable proposal, increment only budget_denial_count, and retry at the next boundary without resubmitting evidence. The index is corrected to match. SP-015's index now distinguishes the inclusive evidence qualification window from TTL retention: leaving the window stops qualification contribution but does not delete the record; expiry occurs only after candidate age exceeds TTL. Documentation-only; no source/tests/Cargo changes or tests executed.


## 2026-12-28 — SP-128 fixture ownership correction

SP-128's body requires a HomeostasisOnly coordinator, but the family map previously grouped it under G6-M06, whose shared fixture is STDP-only. Corrected canonical-fixtures §1B to give SP-128 a dedicated G6-M06-HOMEOSTASIS fixture mapping to §27. Other STDP trace-lifecycle vectors remain on G6-M06. Documentation-only; no source/tests/Cargo changes or tests executed.


## 2026-12-28 — SP-095 audit revision phase

Corrected the SP-095 canonical oracle: ADR-024 §18 requires accepted evidence/retention and candidate-decision events to carry pre-batch graph revisions, while SynapsePruned/SynapseCreated carry post-batch revisions. A mixed prune/create batch from 20/10 therefore uses 20/10 for decisions and 21/11 for topology-action records. No policy change; documentation-only, no tests/source changes.


## 2026-12-28 — SP-095 event-source fixture refinement

Refined SP-095 beyond the revision-phase correction: it is explicitly an isolated serialization/import matrix assembled from legal event examples in SP-011, SP-026, SP-010, SP-015, SP-018, SP-021..SP-023, SP-081, SP-082 and SP-017, not a claim that one process_boundary generates all twelve event kinds. Each event retains its source vector's step, policy version, IDs, provenance and digest family; only the isolated fixture's audit sequence is renumbered contiguously. Revision values remain phase-correct per ADR-024 §18 and source vector. This prevents synthetic test data from pretending to be a single live boundary. Documentation-only; no source/tests/Cargo changes or tests executed.

## 2026-12-28 — SP-080..SP-084 reference-index alignment

Aligned the compact reference-vector inventory with canonical-fixtures §21: SP-080 forbids in-place remap of the stale engine and requires GraphTopologyRevisionMismatch; SP-081 names the explicit `allow_self_loops=false`/SelfLoopPolicy rejection; SP-083 records generation2 zero-trace creation and preservation of other traces; SP-084 distinguishes disabled and re-enabled-uninitialized STDP paths. Documentation-only; no source/tests/Cargo changes and no tests executed.

## 2026-12-28 — SP-128 STDP fixture-scope cross-reference correction

Corrected a remaining §6A introductory cross-reference that still named SP-128 as an STDP-only G6-M06 vector. SP-128 is exclusively mapped to G6-M06-HOMEOSTASIS in §27; G6-M06 remains STDP-only for SP-083..085, SP-091..094, SP-117 and SP-119. Documentation-only; no source/tests/Cargo changes or tests executed.

## 2026-12-28 — SP-080 fresh-engine recovery budget completeness

Clarified SP-080's add-neuron recovery control: N6 is assigned to Region B; fresh engine receives the complete seven-ID map, max_live_neurons=7 and Region B neuron ceiling=4. The mapping now distinguishes SP-080 external invalidation/reconstruction from SP-120 explicit map/policy replacement on a still-valid engine. Documentation-only; no source/tests/Cargo changes or tests executed.


## 2026-12-28 — SP-087..SP-094 source-audit checkpoint

Rechecked canonical-fixtures §22 against current main. SP-089 revision arithmetic is consistent (22/10 before the batch, 23/11 after one successful batch); SP-091/092's initialized, disabled and re-enabled-uninitialized STDP semantics match current StdpEngine; SP-093's fresh graph identity premise matches SparseGraph::from_snapshot. The M07-specific acceptance behavior remains unimplemented: current SnapshotCodec is v3, with no M07 DTO/v4 migration, GraphStructuralBatch, topology_revision, M07 preflight, multi-edge one-pass cancellation or topology-triggered STDP reconciliation. This was a bounded read-only source audit, not an executed M07 test or independent verifier sign-off. No source/tests/Cargo changes.


## 2026-12-28 — SP-103..SP-110 audit checkpoint

Recomputed SP-103..107 exact fixed-point values and checked SP-105/106 window, TTL and provider-scoped identity boundaries; the listed values are arithmetically consistent. SP-109's below/middle/keep hysteresis sequence is consistent with the thresholds. SP-110's complete-map check is sound for unique map keys when every key is live and length equals the graph's live neuron count. Found and corrected the SP-108/ADR-024 §18 ambiguity: caller-supplied retention batches may be partial, at most one record per live SynapseId is accepted, omitted entries remain unchanged, and duplicate SynapseIds reject the whole submitted batch; full coverage applies to new-engine seeding and snapshot restore. Canonical fixture and reference-vector index are synchronized. These are documentary/manual checks only; current main has no M07 implementation and no SP-103..110 tests were executed. No Rust source/tests/Cargo changes.

## 2026-12-28 — SP-111..SP-112 topology and overflow source-audit checkpoint

Read canonical-fixtures §25 and current-main `src/graph/sparse.rs`. SP-111's required topology-vs-mutation distinction is not implemented: main has only `mutation_revision`, no `topology_revision` or M07 engine. Ordinary topology changes and non-topology state changes all currently advance the same mutation marker. SP-112's structural batch and typed preflight overflow errors are also absent; current `mark_mutated()` uses `wrapping_add(1)`. A related SP-125 implementation constraint is recorded: `remove_neuron()` mutates/removes incident synapses and cancels pending deliveries before its final neuron mutation marker, so a checked revision guard must preflight before the first inner removal, not at the end. This was a bounded read-only source audit, not a test result or independent verifier acceptance. No source/tests/Cargo/runtime changes; PV-45/PV-47/PV-50 remain OPEN and Planning Gate BLOCKED.

## 2026-12-28 — SP-113..SP-118 persistence/stress/cooldown audit checkpoint

Checked the SP-113..SP-118 cross-references against current-main persistence and the benchmark specification. SP-113's proposed M07 v4 array preflight is absent because main remains SnapshotCodec v3. Current Store selection semantics support newest-valid generation, exact-byte same-generation comparison, unsupported-version fatality and one-valid-slot fallback, but there is no v4 structural restore path or dedicated v4 corrupt-newest fallback test; existing bounded-reader and publication-failpoint tests are not substitutes. SP-115/116 correctly reuse G1000-STRESS and G4000-CLASSIFICATION rather than duplicating workloads. SP-117's staged M06 trace reconciliation is absent with GraphStructuralBatch/M07 integration. SP-118's cooldown arithmetic is consistent (step100 + 100 means blocked through step199, expires before processing step200), but no M07 cooldown runtime exists. Read-only bounded audit; no source/tests/Cargo changes and no proposed tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-119..SP-126 coordinator/revision/identity audit checkpoint

Checked canonical-fixtures §26 against current-main coordinator, STDP and graph source. Current `PlasticityCoordinator::process_step()` returns a report containing step/mode/appended events after committing staged M06 rules, event-log batch and graph weight updates, but no M07 boundary API enforces SP-119's paired coordinator/report validation or no-replay aggregation. SP-120's atomic RegionMap replacement and SP-122 digest provenance remain M07-only. SP-121's inclusive protection arithmetic is consistent (age500 protected, age501 expired after two low windows). SP-123's separate topology revision is absent; current graph has only mutation_revision. SP-124/SP-126's base identity premise is source-grounded: restore creates a new graph Arc token, resets mutation revision to zero, and STDP binds through the existing getter. SP-125 preflight constraint: add operations allocate/mutate before mark_mutated; remove_synapse_inner mutates indexes, allocator and pending events before mark; remove_neuron invokes it repeatedly. Overflow must be preflighted before the first mutation, not checked in the final marker. Current marker wraps. Bounded read-only source/manual audit, not independent acceptance; no M07 tests/source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-127..SP-134 retention/audit/classification audit checkpoint

Checked canonical-fixtures §27 against current-main source. M07 retention provenance, positive-feedback timestamp persistence, freshness/monotonic last-use and exact snapshot coverage (SP-127/129/130/133) are absent. SP-128 is not covered by current M06 validation: HomeostasisOnly bypasses `validate_combined_bounds()`, Combined compares numeric values rather than f64 bit patterns, and no M07 WeightBounds/coordinator interval API exists. SP-131 proposal selection is absent. SP-132's M07 structural audit FIFO must not reuse M06 LearningEventLog semantics: M06 `append_batch()` can evict earlier records from the same oversized batch, whereas SP-132 requires whole-batch capacity rejection and no current-batch eviction. SP-134 correctly reuses the one G4000-CLASSIFICATION workload. Bounded read-only source/manual audit only; no M07 tests or benchmark runs; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-135..SP-142 digest/capacity/boundary audit checkpoint

Read canonical-fixtures §28. Manually checked SP-136 adjusted score (16,384+16,384+32,768=65,536; lower control=49,152), SP-138 deterministic eviction/tie and one-record-overflow controls, and SP-139 exact cooldown cardinality (1,000×1,000=1,000,000; attempted insertion=1,000,001; 999,999 control reaches cap). SP-135/137 digest schemas and all M07 candidate/cooldown capacities remain unimplemented; no literal digest goldens are claimed. SP-140/141 require the absent M07 process_boundary/GraphStructuralBatch; current M06 coordinator/STDP validation order does not prove M07's graph-step-first precedence. SP-142's graph-level continuation lease and snapshot guard exist, but M07 engine construction/restore/boundary guards do not. Bounded manual/source audit only; no M07 tests, golden digests or benchmarks. No source changes; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-143..SP-144 transaction-boundary source audit checkpoint

Current M06 `process_step()` stages rule engines and event-log changes, commits graph weights, installs M06 state/log and returns its report. Therefore SP-143 correctly scopes later M07 failure: already committed M06 weights/events remain; only M07 state and not-yet-committed topology trace staging may roll back. The M07 boundary/trace stage is absent. SP-144 is also absent: ordinary `add_synapse()` allocates and publishes an ID immediately; `SlotAllocator` mutates in place; no prepared structural plan exposes exact IDs before commit. Future implementation must prepare an exclusive-borrow plan, stage M06/M07 against exact IDs, drop it without side effects on stage failure, and finish with one infallible commit. Read-only source audit; no M07 tests or source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-125 mutation-revision error wording correction

Corrected SP-125's phrase “existing typed error”: current-main `GraphError` has no mutation-revision overflow variant and `mark_mutated()` wraps. `GraphStructuralBatchError::MutationRevisionOverflow` is a proposed SP-112 structural-batch error, distinct from `GraphError::TopologyRevisionOverflow`; it is not existing runtime behavior. Canonical fixture now states this explicitly. Documentation-only; no source/tests/Cargo changes.

## 2026-12-28 — SP-001..SP-144 traceability range-expansion check

Programmatically expanded vector singleton/range references in the governing requirement matrix, clause-level ownership matrix and future test-family matrix. The reference inventory has exactly 144 unique rows; all three mapping layers cover SP-001..SP-144 with no orphan IDs. This proves mapping presence only, not fixture semantics, executable-oracle sufficiency, digest goldens or independent verification. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED. Documentation-only.

## 2026-12-28 — SP-001..SP-018 config/evidence/lifecycle oracle pass

Re-read canonical-fixtures §§11–13. Manually checked config bound relationships and SP-007..018 exact score/window/TTL/ID/tie-break controls. The 5,000bp contributions are half raw score; SP-011/012 total65,536 and allocate slot4/generation1 after G6's four baseline edges; SP-010/013 are score-qualified but value-free terminal rejections; SP-014 totals49,152 and remains pending; SP-015 separates evidence qualification age100 from TTL expiry age501; SP-016 overflows on the second i64::MAX contribution; SP-018 evicts N0→N5 on the canonical tie-break. No arithmetic contradiction found in this bounded manual pass. M07 runtime is absent, so no executable tests or digest goldens. Documentation-only; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-019..SP-036 budget and pruning oracle pass

Manually rechecked canonical-fixtures §§14–15. SP-019/020 exact global/regional neuron ceilings; SP-021/022 projected degree denials; SP-023 global cap; SP-024 same-region single charge; SP-025 cross-region dual charge; SP-026 revisions10→11→12→13/11, final quotas4/4 and slot0/gen2 are consistent. SP-027..036 threshold, grace, min-age, explicit/positive-feedback protection, cooldown expiry, SynapseId tie-break, prune cap and inactivity controls are internally consistent. No contradiction found in this bounded manual pass. No M07 runtime/tests/goldens; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-037..SP-052 atomic batch/allocator oracle pass

Manually checked §16: SP-037..044 are isolated preflight failures; SP-043/049/050 reuse slot0 as generation2 and preserve old-handle staleness; SP-052's LIFO free stack [0,1] assigns slot1/gen2 then slot0/gen2. SP-045/046 cancellation [1,2,3,5] and unrelated-event retention [4,6,7,8] match G6-PENDING. SP-047 revisions progress10→14 during drains/scheduling, event delivery order differs from cancellation ID order, and one batch yields15/11. SP-048's step3 budget-denied state and step4 projected prune+grow failure preserve the boundary-entry state at22/10. SP-051's generation-max retirement matches current SlotAllocator source. No M07 GraphStructuralBatch or staged allocator exists on main; manual/source audit only, no tests. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-053..SP-060 / SP-133 snapshot oracle pass

Manually checked canonical-fixtures §17. Migration paths v1→v2→v3→v4 and frozen historical writers are distinct; SP-054 explicit null does not create defaults. SP-055 candidate scores32768 then65536, restores bind fresh graph identity, and revisions restore0/0→drain1/0→growth2/1; observed_step10 remains valid at current step11. SP-056..059 cover independent preflight array/map counts before typed allocation. SP-060's SP-026 state (4 edges, slot0/gen2, revisions13/11, expiry102, audit1..8) and before_replace inactive-slot failure preserve generation1. SP-133 exact live retention coverage excludes historical audit IDs. Main remains schema v3 without M07 DTO/Store support; no tests/goldens. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-061 first-boundary revision oracle correction

Pinned the previously omitted seq1 step-1 RetentionEvidenceAccepted revision pair as11/10 (G6 starts10/10; drain_due(1) increments mutation only). Step-2 decisions remain12/10 and prune/create13/11. Documentation-only; no source/tests/Cargo changes.

## 2026-12-28 — SP-061..SP-070 audit and M06 report oracle pass

Checked §§18–19 against ADR-024 and current M06 source. SP-061 revision phases now explicitly pin seq1=11/10, step2 decisions=12/10 and prune/create=13/11. SP-062/069 code and field matrices match ADR's stable reason/event codes and event-kind Option/provenance rules. SP-063 capacity3 result [3,4,5]/next6/drop2 and capacity1 whole-batch rejection are consistent; SP-064/065 sequence/drop overflow states satisfy the invariant. Current M06 coordinator reports the full appended batch while its FIFO retains only the suffix, supporting SP-066..068 current-step counts. M07 audit serialization/replay SP-069/070 is absent. No M07 tests/goldens/replays. Documentation-only bounded audit; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-071..SP-078 stress/classification oracle pass

Manually checked §20 against benchmark-spec §§2/8. G1000 totals are consistent: 100k topology commits, 150k drains, 250k evidence records, 400k audit events, peak101/final100 edges, revisions251,100/101,100, slot100 generation50,001. Continuous limits remain within candidate/evidence/degree/region/audit caps. G4000 yields TP/FN/FP/TN=1000/0/0/1000, 9,000 events; negative-only transform yields2,000 terminal rejections/8,000 events. SP-075 BFS visits N0..N4; budget4 fails closed and5 detects cycle. SP-077 generation arithmetic and SP-078 20-run cross-platform requirement are consistent. Manual/documentary only; no stress/classification/cycle/resource/replay tests run. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-098 RegionMap duplicate-input clarification

The live RegionMap is `BTreeMap<NeuronId, RegionId>`, so duplicate keys cannot be supplied to the constructor. Corrected SP-098 to keep constructor tests for missing/extra/stale IDs and quota keys, and move duplicate/descending-order controls to the v4 `Vec<RegionMapEntrySnapshot>` restore path before BTreeMap collection. Documentation-only; no source/tests/Cargo changes.

## 2026-12-28 — SP-095..SP-102 audit/proposal/sparse oracle pass

Checked §23 against ADR-024. SP-095 legal event-source/revision phases align; SP-096 first-Some proposal immutability/conflict/None-neutral cases align; SP-097 config constraints align. Corrected SP-098 because live RegionMap is BTreeMap (no duplicate constructor keys); duplicate/descending cases belong to v4 wire Vec restore. SP-099 BFS path N3→N4→N5→N1 means budget2 fails and4 detects; SP-100 signal endpoints/range and last-use checks align; SP-101 ring score65,536 and revisions1,002/1,001 align; SP-102 explicitly rejects -0.0. Current graph `validate_weight` accepts -0.0 (`is_finite && >=0`), so M07 must reject its sign bit before graph staging. No M07 runtime/tests/benchmarks/goldens. Documentation-only; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-111..SP-126 topology/coordinator/restore audit

Checked §§25–26 against ADR-024 and current graph/M06 source. SP-111 separates topology mutations from non-topology mutation_revision changes; current main has no topology_revision. SP-112 needs independent checked preflight for both revisions; current `mark_mutated()` wraps. SP-113..118 reuse existing payload/recovery/stress/M06/cooldown vectors; v4 restore remains absent. SP-119 matches current M06 report fields (`step`, `mode`, full `appended_events`) and coordinator `mode()`, while pair validation is future M07 behavior. Corrected SP-120: live RegionMap is BTreeMap, so duplicate replacement input is impossible; duplicate/descending entries stay on SP-098 wire Vec restore path. SP-121/122 boundaries and digest roles are coherent. SP-123/125 revision deltas and preflight atomicity are proposed, not current behavior. SP-124/126 reuse current single Arc identity token; restore creates a fresh one. No M07 tests/v4 restore/overflow tests/goldens; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-127..SP-134 provenance/M06/audit oracle pass

Checked §27 against benchmark spec. SP-127 latest retention provenance/digest at prune is provider3/episode42; missing windows preserve state. SP-128 bitwise M06 interval matching is an additive coordinator query, not a type dependency. SP-129 neutral step101 score equals keep_threshold exactly (16,384+16,384=32,768), preserving timestamp100; protection expires after600 at601. SP-130 clamps older last_used_step via max while rejecting stale/future observations. SP-131 canonical proposal selection is permutation-invariant. SP-132 capacity5 append5 retains seq6..10/drop5/next11; capacity4 rejects atomically. SP-133 exact live SynapseId coverage required. SP-134 matches G4000 benchmark: 1,000 TP, 1,000 TN, 9,000 events, 1,000 retention entries, revisions4,002/4,001. No M07 tests/restore/audit/classification/goldens executed; documentation-only. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-135..SP-142 digest/capacity/boundary oracle pass

Checked §28 against benchmark spec and ADR. SP-135 byte-before-hash and digest domain separation are explicit; literal goldens deferred. SP-136 score65,536 but zero positive-value episodes correctly maps MissingValueEvidence; SP-137 keeps record/set/retention digests distinct. SP-138 eviction rank includes incoming candidate and caps reject whole boundary. Corrected SP-139: G6-RETENTION defaults (evaluation window50,min age100) made the original step2 probe invalid; added window1/grace2/min-age0 so it is an evaluation and eligible second-low prune. SP-140/141/142 precedence, empty-delta and continuation contracts align with ADR. No M07 digest/capacity/restore/boundary tests executed; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-143..SP-144 M06 post-commit/prepared-batch oracle pass

Source-checked current STDP formula and coordinator report. Step9 N0 initializes S0 pre/S3 post traces; step10 N3 updates S0 to≈0.5951229424500715 and S3 to≈0.3847052673017212, with exactly two events. SP-143 M07 MissingSynapseProposal must preserve that already-committed M06 state. SP-144 remove S0/add N0→N5 predicts slot0/gen2; staged M06 traces replace old ID with zero new trace at step10 while preserving other traces/event log; stage failpoint drops prepared plan before commit. Main lacks M07 batch/engine/topology revision/staging. No tests/failpoint executed; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — G1000/G4000 independent arithmetic replay

Recomputed all 50,000 G1000 candidate pairs: unique, directed, non-self; each neuron has50 incoming/outgoing candidates; offsets1..50 do not overlap baseline +100. Sequential three-step schedule ends at150,000; peak synapses101 and degree51; eight audit events per pair yield400,000; allocator slot100 is free at generation50,001 after release increments on each cycle. Revisions finish mutation251,100/topology101,100. G4000 has100 pairs per region, 1,000 positive/1,000 negative outcomes and 9,000 events. Rechecked SNP-ALLOC-001..005: 67,456 / 70,545 / +256 B; 1,267,200,000 B DTO floor >1 GiB. Manual arithmetic/source review only; no stress/replay/preflight tests run; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — Snapshot v4 positive-feedback timestamp correction

Found SP snapshot fixture S3 had `predictive_utility=65,536` at observed_step10 but `last_positive_feedback_step=9`. ADR-024 requires any accepted positive predictive utility to set that timestamp to observed_step. Corrected snapshot oracle to10; last_observed/last_used remain10 and provenance unchanged. Documentation-only; no restore test run. PV-45 OPEN; no source changes.

## 2026-12-28 — Snapshot v4 cooldown oracle made exact

SP snapshot fixture previously specified only an unspecified cooldown pair/future expiry. Pinned exact entry N1→N5, expiry20 at graph step10; endpoints are live and pair is not a baseline edge. Deterministic restore/digest input now fixed. Documentation-only; no restore test run; PV-45 OPEN.



## 2026-12-29 — PV-47/PV-50 source conformance checkpoint

Read-only review of current-main persistence, graph and plasticity restore source is recorded in `docs/verification/M07-001-planning-audit.md` §60. Confirmed the aggregate working-set limit is not present in SnapshotLimits; the encoder retains payload and envelope buffers; some family limits occur after graph DTO cloning; current migration/Store lifetimes do not meet the proposed aggregate model; and graph/allocator/STDP/Homeostasis restore paths contain the documented temporary collections. Store path metadata checks are not bound to the subsequently opened file handle.

This is source conformance evidence only, not allocator measurement or a second independent verifier. PV-47/PV-50 remain OPEN. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-29 — PV-47 concrete DTO/runtime allocation inventory

Planning audit §61 now maps current graph/M06 DTO element types to their declared scalar fields, records the dedicated graph snapshot module, and separates field-width arithmetic from target-specific Rust Layout. It enumerates restore-side B-tree node families and live overlap for graph, allocator, STDP and Homeostasis, plus a concrete Linux/Windows measurement protocol. This is not a measured memory bound: no allocator recorder, size_of/align_of capture, M07 v4 source or peak-live proof was run. PV-47 remains OPEN; PV-45/PV-50 remain OPEN; no Rust implementation/tests/Cargo/runtime changes.


## 2026-12-29 — PV-47 measurement environment pinned

Confirmed `rust-toolchain.toml` pins Rust 1.100.1 and Rust CI verifies Ubuntu 24.04 `x86_64-unknown-linux-gnu` plus Windows 2025 `x86_64-pc-windows-msvc`. Planning audit §62 specifies the metadata and allocation artifacts required on both targets. Existing CI success is not an allocator measurement. No recorder/tests/benchmarks run; PV-47 remains OPEN.


## 2026-12-29 — PV-50 phase admission/lifetime matrix

Planning audit §63 now maps the ADR-024 §19 aggregate working-set contract to each actual operation phase: schema writers, direct decode, every migration edge, recovery slot selection, Store save selection/encode/output validation, and Store migration codec/hash/final validation. It identifies the earliest pre-admission point, required simultaneously live objects, and current source nonconformance. Existing SNP-ALLOC fixture owners are cross-referenced without creating duplicate IDs.

This is static source-to-contract analysis, not measured allocation evidence or implementation. No Rust source/tests/Cargo/runtime changes; no tests/benchmarks run. PV-50/PV-47/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-29 — PV-47 allocation-recorder architecture

Planning audit §64 defines the proposed test-only Rust GlobalAlloc recorder and its limits: fixed non-allocating metadata, pointer/Layout-aware alloc/dealloc/realloc tracking, same-thread live-byte high-water, isolated concrete B-tree node-family histories, Vec/VecDeque/String/Arc captures, production-phase scopes and Linux/Windows machine-readable artifacts. It explicitly excludes native C allocations, allocator metadata/rounding, RSS and OS memory from what the Rust allocator hook can prove.

Design only. No recorder implementation, Rust source/tests/Cargo/runtime changes, tests, benchmarks or measurements. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


Recorder accounting clarification: audit §64.7 separates the independently measured pre-existing owner baseline from allocations first observed inside the scope. Unmatched pre-scope frees/reallocations do not reduce the captured ledger; baseline owners must remain alive through scope close unless explicitly instrumented. The recorder does not claim to detect arbitrary double frees.


## 2026-12-30 — PV-47 collection fixture matrix and B-tree bound criteria

Planning audit §65 now defines the concrete per-family B-tree fixture matrix and separates stable checkpoint node count from transient mutation-peak node count. It requires exact production collection types, deterministic key-order histories, continuous allocator event capture, pinned Rust standard-library source evidence for split/deletion transients, node Layout histograms, teardown reconciliation, and independently matching Ubuntu/Windows policy charges. A history suite is explicitly regression evidence rather than a proof of every possible mutation sequence.

Planning only: no recorder implementation, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 pinned standard-library source proof

Planning audit §66 records the immutable Rust 1.100.1 source commit and relevant B-tree implementation ranges. It derives a conditional single-key vacant insertion node-count bound of h+2 (h+1 possible right-sibling splits along the search path plus one new root) and a zero B-tree-node-allocation expectation for ordinary removal/repair, where merge/root shrink deallocate and stealing moves entries. The bound explicitly excludes bulk/specialized APIs until source call paths are traced.

This is source review only: no recorder implementation, tests, benchmarks, allocation measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 production call-path and FromIterator review

Planning audit §67 traces the actual restore-side B-tree constructors in SparseGraph, SlotAllocator, STDP and Homeostasis. It confirms individual insert paths and identifies BTreeMap/BTreeSet FromIterator paths. Rust 1.100.1 FromIterator collects/sorts a temporary Vec and uses the sorted bulk builder; pinned Root::bulk_push has a conditional h+2 node-allocation ceiling per overflow at root height h. The input Vec remains separately charged and overlaps tree construction. For the reviewed paths, insertion/bulk-build node counts are monotonic and peak at final nodes (≤ final entries); ordinary removal/repair is nonincreasing with zero B-tree node allocations.

Source review only; no recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 runtime B-tree mutation-path audit

Planning audit §68 extends the restore-side B-tree inventory to runtime SparseGraph insert/remove/retain paths and temporary ordered collections in graph, allocator, STDP and Homeostasis. It classifies BTreeSet operations as backing-map operations and confirms the pending-map BTreeMap::retain path delegates to extract_if and ordinary deletion repair in pinned Rust 1.100.1. The next recorder matrix now explicitly separates long-lived indexes, short-lived sets, pending Vec buckets, FromIterator input Vecs, and graph/population/query Vecs.

The audit is intentionally limited to four exact source modules; it is not a repository-wide B-tree absence claim. Source review only: no recorder implementation, tests, benchmarks, allocation measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 exact B-tree Layout and attribution boundary

Planning audit §69 now defines the exact Rust 1.100.1 LeafNode/InternalNode storage fields, concrete production collection-type fixture list, per-target Layout evidence, and BTreeSet's zero-sized backing-map value. It explicitly prohibits deriving exact allocated bytes from field-width arithmetic. It also records that GlobalAlloc has no generic type identity: overlapping same-Layout collections must be reported as aggregate node charge unless a reviewed allocation-owner tag is available.

Source-derived design only. No size/align capture, recorder, tests, benchmarks, allocation measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 full production B-tree inventory and admission gaps

Planning audit §70 records the current-branch scan of all 36 production Rust source files under `src/`; the 14 test files, 3 examples and 10 benchmarks were enumerated, with only selective non-production spot-checks and adds activation continuation/temporary sets and maps, shared RegionAssignments, SynapseWeightOverlay, restored LIF model map, and runtime migration registry to the B-tree fixture inventory. It separates persistent and transient owners and keeps test/benchmark/example allocations outside the production working-set charge.

The audit identifies missing hard cardinality caps for caller-controlled activation budgets/seeds/region assignments, touched-synapse overlays, and migration registry entry/string sizes. The 10,000,000 restored-LIF model cap and 512 MiB snapshot payload ceiling are explicit decode-side bounds, not generic runtime graph limits. No specialized append/split_off/cursor or BTreeSet retain production path was found in the scanned tree.

Source inventory only; no finite memory-bound proof, recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 cardinality-derived B-tree height ceilings

Planning audit §71 derives checked-integer maximum B-tree heights from pinned B=6 occupancy and source-backed cardinality ceilings: height 8 for 10M-entry families, height 9 for 100M-entry families, and theoretical height 11 for the u32 allocator free-list domain. The source-derived single-insert node-count ceilings are respectively 10, 11 and 13. These are node counts, not Layout bytes or measured peaks.

Activation continuation/region maps, weight overlays and migration registries still lack finite module-local admission ceilings. The section also flags the terminal u32 allocator slot versus snapshot length guard discrepancy for a separate invariant decision. Source-derived mathematics only; no recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 snapshot working-set scope reconciliation

Planning audit §72 distinguishes production B-tree inventory from the actual SnapshotCodec/Store operation owner set. Activation continuation/report state is excluded from snapshot overlap because active continuation leases block snapshot capture; activation RegionAssignments is not the proposed persisted M07 RegionMap; SynapseWeightOverlay is a stack-local M06 transaction owner; RuntimeStateMigrationRegistry is separate from SnapshotCodec's bounded borrowed migration path. Each still requires a separate finite admission and operation-peak contract under its owning runtime milestone.

The proposed M07 persisted caps were cross-checked against ADR-024: 10M region entries, 100M retention entries, 1M candidates/total evidence/audit/cooldowns, 64 evidence per candidate, 1M evidence records per boundary, 4096 graph batch operations, and cycle visits bounded by max_live_neurons. ADR-024 still needs an explicit max_live_neurons <= SnapshotLimits.max_neurons <= 10M invariant and a 10M maximum on region-budget map cardinalities. This is a planning correction, not implementation evidence.

No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-30 — ADR-024 population and region-map cap correction

Following audit §72, ADR-024 §17 now explicitly bounds max_live_neurons by SnapshotLimits.max_neurons (10,000,000), max_synapses by SnapshotLimits.max_synapses (100,000,000), per-region neuron ceilings by max_live_neurons, regional incident quotas by max_synapses, and RegionMap plus both regional quota maps by SnapshotLimits.max_region_entries (10,000,000). Runtime config and SnapshotLimits must share the same hard-maximum definitions. This closes the proposal-level unbounded population/map ambiguity; it does not establish implementation or measured working-set evidence.

Documentation-only; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-30 — RuntimeStateMigrationRegistry identifier-cap audit correction

Targeted source review confirmed validate_identifier already caps each module/schema/migration identifier at 128 ASCII bytes. The unresolved gap is the total number of registered validators, migration edges and migration IDs; a hard registration-count cap makes aggregate retained identifier bytes finite. Audit §70 and §72 now reflect this distinction. No runtime source change.


## 2026-12-30 — PV-47 audit disposition checkpoint

The audit's final disposition now reflects the ADR-024 §17 population/region-map cap correction. The migration registry source finding was narrowed: each identifier already has a 128-byte ASCII limit; only total registration counts remain unbounded. Exact audit head: 75a5cbb3636b8612167ba539bcc0700da5ba1054. Fresh exact-head CI remains required.

Documentation-only; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 future M07 B-tree fixture matrix

Planning audit §73 adds the exact ADR-024 §18 proposed M07 collection types, hard cardinality ceilings, checked-height results and single-insert node-count bounds: RegionMap and each regional budget map 10M / height 8 / <=10 nodes; CandidateMap and CooldownMap 1M / height 7 / <=9; RetentionMap 100M / height 9 / <=11. Both RegionId-to-usize maps are separate simultaneous owners with identical node Layout families and must be charged together. Nested candidate evidence Vecs, audit VecDeque and wire DTO arrays remain separate allocation families. Combined-owner, capacity/+1, canonical preflight, target Layout and continuous-peak fixture requirements are specified. Documentation-only; PV-47/PV-50/PV-45 remain OPEN.


## 2026-12-30 — PV-47 independent map ceilings and aggregate admission correction

Cross-document review of planning-audit §73 against ADR-024 §19 corrected the combined-owner fixture: the six map-family ceilings are independent rejection limits, not a promise that all six maximum cardinalities fit simultaneously under the 1 GiB working-set budget. SNP-ALLOC-060 now requires per-family exact-limit/+1 preflight, a budget-feasible combined-owner measurement with both RegionId-to-usize maps live, and a synthetic over-budget plan that rejects before any collection/DTO allocation. Encode/decode/migration ownership phases and same-Layout aggregation are explicit. Documentation-only; no maximum-size allocation, recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 — PV-47 two-stage M07 admission clarification

SNP-ALLOC-061 separates per-family count checks from aggregate memory admission. Exact family ceiling passes only the count gate; ceiling+1 fails it. The exact-ceiling plan is then independently charged against the complete 1 GiB phase-specific owner set and may reject before collection/DTO allocation. The 100M RetentionMap ceiling is not a promise that 100M nodes can be allocated. No maximum-sized collection is materialized. Documentation-only; no tests, benchmarks, recorder or measurements; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50 remain OPEN.


## 2027-01-01 — PV-47 glibc 2.39 canonicalization and Store-open stack-budget correction

Planning audit §§130–131 corrected the pinned glibc 2.39 model. The earlier three-scratch_buffer/final-strdup/417,792-byte candidate was from a different glibc implementation and is withdrawn. glibc 2.39 uses heap rpath malloc/realloc and returns that same buffer; per-symlink __alloca(path_max) occurs before the K+1 threshold check, plus one reusable extra_buf alloca. The returned native rpath overlaps Rust's output Vec, but the per-link/extra stack buffers have ended. The Store-open formula now separately admits canonicalize heap scratch and stack high-water, and metadata heap scratch and stack high-water, taking the maximum of the two sequential phase sums plus the retained Store handle/path and fixed metadata/error reserve. SNP-ALLOC-051/052/053 and the benchmark specification were synchronized. Source review only; no runtime stack probe, native allocator recorder, tests, benchmarks or measurements. No Rust source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 — PV-47 glibc rpath growth and kernel PATH_MAX source derivation

Planning audit §132 derives a conditional x86_64 Linux GNU glibc 2.39 rpath bound. With P=4096, caller input <=P-1, and every actual readlink target <=P-1, the only rpath growth request is 2P=8192; the immediately following lstat path is rejected by the kernel's PATH_MAX-including-NUL rule, so no second realloc occurs. A moving realloc may overlap old P and new 2P; plus a P-byte Rust CString gives a 4P=16,384-byte heap-scratch candidate. The separate alloca/adapter stack candidate is (K+2)P+384=172,416 bytes for K=40. These are source-derived candidates only; allocator behavior, stack high-water, libc/kernel identity and no-truncation evidence remain unexecuted. SNP-ALLOC-085 added and benchmark spec synchronized. No source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.




## 2027-01-01 — Windows canonicalization and metadata path budget audit

Rust 1.100.1 Windows source audit added as planning-audit §133, ADR-024 §51 and SNP-ALLOC-086. The primary `fill_utf16_buf` starts with 512 u16 on stack and spills to allocator-sized Vec storage; result conversion overlaps that scratch. The ERROR_INVALID_FUNCTION fallback uses a fixed MAX_PATH-u16 QueryDosDevice buffer without growth/retry and builds further output storage. Subsequent metadata conversion uses `to_u16s` with an `OsStr::len()+1` capacity request and may enter long-path normalization. No numeric Windows bound is inferred. Next evidence required: pin supported UTF-16 resolved-path ceiling and long-path mode; execute primary and forced fallback branches; capture every requested Layout/actual capacity and simultaneous lifetime; measure stack high-water; prove preflight exact-limit/+1 before canonicalize and metadata. Documentation-only; no runtime tests, allocator/stack probes or source changes. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2027-01-01 — Exact glibc 2.39 release-tag correction

The exact annotated glibc-2.39 release tag (target commit ef321e23c20eebc6d6fb4044425c00e6df27b05f) uses three scratch_buffer instances (rname, extra, link), each with 1,024-byte inline stack storage. rname and extra grow-preserve (doubling; later growth via realloc); link growth frees the previous heap allocation before allocating double capacity. readlink retries when n >= bufsize-1 rather than consuming the first full-buffer result. Successful realpath(path,NULL) makes a final strdup while rname scratch remains live, then releases all scratch buffers before returning. Rust's output Vec copy overlaps the returned native result. This source model invalidates the former per-link __alloca(PATH_MAX) model, K+2 PATH_MAX stack candidate and 16,384-byte heap candidate; all are withdrawn. No runtime allocator or stack measurement has run.

See planning-audit §134, ADR-024 §52, canonical fixture SNP-ALLOC-087 and benchmark protocol SNP-ALLOC-087. Runtime allocator/stack evidence remains missing; no implementation or runtime changes authorized.




## 2027-01-01 — glibc 2.39 allocation-failure cleanup audit

Planning audit §136 checked scratch_buffer_grow and scratch_buffer_grow_preserve at the exact release-tag commit. First grow-preserve malloc failure leaves inline storage; later realloc failure frees the old heap allocation and resets inline; link growth frees old storage before allocating the doubled replacement and resets inline on failure. Final strdup failure returns through the common cleanup epilogue. SNP-ALLOC-089 now requires deterministic fault injection at each transition, mixed states of the other owners, exact free order/errno and zero outstanding allocations. Source-derived test design only; no runtime fault injection, tests or measurements. No Rust source/tests/Cargo/runtime/CI changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.



## 2027-01-03 — Exact rustix 1.1.6 openat2 errno and fallback source audit

Planning audit §147 inspected the official rustix v1.1.6 release-tag source commit `4a563ad698b2c20ff848515821023d2265a788d0`. Both `linux_raw` and Linux libc backend openat2 implementations issue the `openat2` syscall directly and preserve `ENOSYS` versus `EPERM` as distinct errors. The openat2 functions themselves do not retry through `open`, `openat`, canonicalization or weaker resolve flags. SNP-ALLOC-095 adds future runtime/seccomp/syscall-trace proof requirements. This closes the release-tag source-review gap but not the byte-for-byte crates.io archive checksum comparison or any runtime validation. No build, source/Cargo/test/runtime/CI change, seccomp test, syscall trace or benchmark was performed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 2027-01-03 — rustix package archive identity gap and verification procedure

The rustix v1.1.6 upstream Git tag/source commit is identified, and Cargo.lock separately specifies the expected crates.io archive SHA-256. The review environment could not retrieve the crate archive, so those identities have not been cryptographically linked. Planning audit §148 and SNP-ALLOC-096 now define the clean-runner procedure: cargo fetch --locked, hash the cached .crate file, compare to Cargo.lock, inspect embedded VCS metadata if present, and compare relevant source files to the release tag. This remains NOT VERIFIED. No Cargo/source/runtime/CI changes, compile, checksum calculation or benchmark was performed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-03 — Retained directory FD and complete Store operation closure

Planning audit §149 adds an important Linux persistence boundary: rustix `openat2` returns an `OwnedFd`, but a successful admission call alone does not convert the existing SnapshotStore's later path-based operations into descriptor-relative operations. Current-main `store.rs` still resolves paths for lock acquisition, slot metadata/open/read, stale-temp enumeration/removal, tempfile creation, rename publication and parent-directory sync. The next accepted design must retain and validate the root directory FD and route the entire operation set through it, preserving the existing same-directory temp write/file-sync/atomic-replace/directory-sync sequence.

SNP-ALLOC-097 specifies root FD ownership, path replacement/rename semantics, same-FD metadata+read, symlink/FIFO substitution, operation closure, descriptor lifetime and no-path-fallback controls. It also requires the design to distinguish stable opened-object identity from the directory's later namespace location. No implementation or tests were run; this is planning-only. Archive-to-tag verification remains open; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-03 — Directory iteration and stale-temp replacement race

Planning audit §150 verified rustix v1.1.6 `Dir::read_from(&root_fd)` and descriptor-relative `unlinkat`. This provides a route to replace current path-based stale-temp enumeration, but does not make the enumerate/check/unlink sequence atomic: another writer can replace a directory entry between inspection and deletion. The future design must use raw CStr leaf-name matching, restrict deletion to the generated one-component temp namespace, test replacement windows and explicitly decide whether hostile same-user directory writers are out of scope and how that is enforced. A cooperative Store lock alone is not proof that arbitrary writers honor it. SNP-ALLOC-098 defines the required controls. No implementation or tests were run; this is planning-only. Archive-to-tag verification remains open; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-03 — SnapshotStore lock-file identity and split-brain risk

Planning audit §151 found that the current Store locks a pathname-resolved file handle, not an abstract permanent lock name. On Linux, `flock` attaches to the open file description: if the lock-file entry is replaced while a process holds the old FD, a second process can open and lock the new object independently. The current open also follows symlinks by default and does not validate the opened object as a regular file. The design must either enforce a directory ownership/permission premise that prevents hostile same-user lock-leaf replacement, or provide a stable coordination design. SNP-ALLOC-099 specifies multi-process contention, pathname replacement, special-file/symlink, handle lifetime and per-platform tests. Rust documents Unix `flock` and Windows `LockFileEx` as current mappings, but Windows behavior must be tested separately. No implementation or tests were run; planning only. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-03 — Store root directory access policy remains an unenforced premise

Planning audit §152 found that `SnapshotStore::open` uses `canonicalize`, a separate `metadata` call and `is_dir()`; it does not inspect ownership, Unix permissions/ACLs, Windows DACLs, ancestor write authority or the identity of a retained directory handle. “Application-controlled” is currently documentation, not an enforced security condition. The threat model must distinguish different-UID, same-UID, privileged and remote actors. Same-UID hostile processes cannot generally be excluded by ordinary owner/mode checks; Windows needs a separate DACL policy. SNP-ALLOC-100 specifies exact-object admission and platform-specific tests. No implementation or tests were run; planning only. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-03 — Snapshot slot metadata/open race

Planning audit §153 found a TOCTOU gap in `inspect_slot`: `symlink_metadata` and size validation occur before a separate path-based `File::open`. A slot entry replaced in between can cause the read to follow a symlink or open a different/special object. The later max+1 read cap bounds bytes consumed but does not bind type/length validation to the opened handle or prevent special-file open hazards. SNP-ALLOC-101 now requires descriptor-relative no-follow admission, metadata from the opened object, bounded read preservation, symlink/FIFO/device/replacement tests and exact recovery compatibility on Linux and Windows. No code or tests were changed/run; planning only.


## 2027-01-03 — Cross-platform publication durability semantics

Planning audit §154 found that Linux and Windows publication paths must not be described as providing identical durability guarantees. Linux writes and syncs the temp file, renames it, then syncs the parent directory; post-rename sync failure is already reported as durability uncertain, but the directory is reopened by pathname rather than the retained root FD. Windows uses `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)`; Microsoft documents this flag's write-through behavior and a specific copy/delete flush guarantee, not an equivalent explicit parent-directory fsync contract. SNP-ALLOC-102 now requires separate atomic-visibility and durability claims, per-platform failure injection, source/destination volume identity, exact failure-state inspection and crash/recovery evidence. No code or tests were changed/run; planning only.


## 2027-01-03 — Temporary-file cleanup ownership and destructor race

Planning audit §155 inspected a browsable `tempfile 3.27.0` source snapshot (with Cargo.lock checksum `32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd` corroborated by a published docs.rs Cargo.lock view; archive bytes not locally hashed) and current-main Store lifecycle. `TempPath::drop` calls pathname-based `remove_file` and ignores errors; explicit `close` is also pathname-based. After the Store closes the named temp handle but before/during replacement, a same-name substitution can cause cleanup to unlink a different entry. Process exit bypasses destructors and leaves an orphan for later cleanup. SNP-ALLOC-103 now specifies ownership handoff, pre-publish failure cleanup, replacement/uncertainty, same-name substitution, crash-orphan recovery and exact slot generation/hash preservation. No runtime/race/destructor/crash tests or benchmarks were run; planning only. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-03 — Store-root trust boundary and writer threat model

Planning audit §156 found that `SnapshotStore::open` documents an application-controlled root but only canonicalizes it and checks that it is a directory; owner, permissions/ACL and namespace mutation are not verified. The descriptor-rooted design can anchor lookup but cannot prevent writes by an actor allowed to mutate the directory. SNP-ALLOC-104 now requires explicit same-UID/different-UID threat-model decisions, POSIX/Windows permission tests, root rename/replacement tests and verification that all operations stay on the retained directory object. No permission, ACL, multi-user or runtime test was run; planning only. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

Planning audit §157 found that SNP-ALLOC-103's unconditional “never delete a substituted entry” Pass claim exceeds the proposed POSIX `unlinkat(root_fd, leaf)` primitive: it removes the current name-relative directory entry, not an inode conditionally matched to an earlier stat. A same-UID writer can replace the leaf between inspection and deletion. SNP-ALLOC-105 now requires an explicit threat-model choice, enforced different-UID permission boundary, same-UID race characterization, platform-specific Windows audit and reconciliation of SNP-ALLOC-098/103/104. Do not claim atomic identity-conditional unlink. Source/API and contract review only; no race/runtime/syscall/Windows deletion test or benchmark was run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

Planning audit §158 identified Windows handle-bound cleanup candidates: `FILE_FLAG_OPEN_REPARSE_POINT`, `FILE_ID_INFO`, `FileDispositionInfoEx`, directory enumeration file IDs and `FILE_RENAME_INFO.RootDirectory`. Current main still uses path-based `fs::remove_file` and `MoveFileExW`. A documentation discrepancy remains: the FILE_INFO_BY_HANDLE_CLASS enum lists FileDispositionInfoEx, but the current SetFileInformationByHandle valid-class table omits it. SNP-ALLOC-106 requires exact SDK/build/filesystem proof, pre-open and post-open replacement races, hard-link/reparse/share/ACL characterization and a separate publication audit. This is documentation-only; no Windows runtime test, source change or benchmark was run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2027-01-03 — Integrated SnapshotStore acceptance matrix

Planning audit §159 consolidates the root trust boundary, opened-slot identity, lock-file replacement, temporary-file ownership, cleanup, publication and durability findings into SNP-ALLOC-107. These operations must be accepted as one protocol: every operation remains rooted in the same retained directory object; metadata and bytes refer to one opened regular file; lock identity survives pathname replacement; temp cleanup follows an explicit ownership lifecycle; Linux name-based `unlinkat` is not described as inode-conditional; Windows extended disposition remains unproven despite directory enumeration file-ID support; publication and namespace durability are separate failure boundaries; and recovery preserves the last valid generation/hash. Microsoft documents `FILE_ID_EXTD_DIR_INFO` (128-bit file ID) and enumeration support on documented ReFS/SMB 3.0 configurations, but this does not prove rooted leaf-open or `FileDispositionInfoEx` support. The enum/SetFileInformationByHandle documentation discrepancy remains open. No integrated race, multi-process, crash, filesystem matrix, API trace or benchmark was run. Documentation-only; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2027-01-03 — Lock identity and Windows publication failure classification

Planning audit §160 found that the current lock guard retains an opened file handle, but each Store acquisition still resolves `.neuralcore-snapshot.lock` by pathname. Replacing that name can allow a second process to lock a different file object. Linux `flock` is open-file-description-associated; Windows `LockFileEx` is HANDLE/byte-range-based and does not protect mapped views. The current Rust code calls `File::try_lock`, so its exact platform backend must be verified against a pinned toolchain rather than assumed. Linux NFS/SMB and Windows ReFS/SMB behavior require independent tests. Current Windows publication uses MoveFileExW replace/write-through; official documentation does not establish that every failed return proves no namespace change. SNP-ALLOC-108 requires lock replacement/multi-process tests, exact backend pinning, Windows failure-state inspection by identity and generation/hash, and uncertain classification for ambiguous outcomes. Documentation-only; no runtime lock, mapped-view, network filesystem, API failure-injection or crash test ran. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2027-01-03 — Two-slot recovery selector and generation monotonicity

Planning audit §161 / SNP-ALLOC-109 compared the current `select_active` rules with the persistence test inventory. Existing failpoint tests cover selected pre-publication and post-rename process boundaries, but the current tests do not directly cover the complete two-slot matrix: corrupt newer-slot fallback, equal-generation identical/conflicting envelopes, unsupported-version precedence with a valid peer, and generation advance after fallback. The Linux post-rename observation is not power-loss evidence; the Windows MoveFileEx failpoint is pre-call only. Added exact recovery matrix, A/B hash and RecoveryReport assertions, fallback-save monotonicity, and evidence-class separation. Documentation-only; no tests were executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2027-01-03 — PV-45 golden-generation circular dependency

Repository-tree inspection found no independent M07 digest reference encoder on current main. PV-45 currently defers goldens to the first accepted implementation, while implementation is blocked until Planning Gate acceptance. Recorded this circular ordering gap as audit §162 / SNP-ALLOC-110. Proposed Phase A: independent review-only reference encoder, exact bytes/hash inputs/final envelope, independent hash recomputation, reviewer sign-off and immutable fixtures before gate closure. Proposed Phase B: Rust byte-for-byte and Ubuntu/Windows conformance after gate acceptance, mandatory before runtime release but not a prerequisite for authorizing implementation. No encoder/hash/test was executed; documentation-only. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-03 — PV-45 partial SHA-256 utility cross-check

Recomputed the existing §38 439-byte final-digest input and 248-byte retention-cooldown family hash input using GNU coreutils sha256sum 9.7. Both digests match the documented provisional values. This independently checks the hash utility result for the transcribed bytes only; it does not derive or validate the nine family payloads, M06 JSON bytes or complete schema mapping. No reference encoder or fixture promotion occurred. PV-45 Phase A remains OPEN; Phase B remains a post-gate release requirement. Documentation-only.


## 2027-01-03 — PV-45 semantic G6 encoder seed

Added a review-only standalone Python reference encoder at `tools/review/m07_g6_reference_encoder.py`, limited to canonical-fixtures §38. Independently rebuilt all nine G6 initial-state family payloads from semantic fixture values and the canonical field schema; all lengths and family hashes matched, and the 439-byte final-digest input reproduced the documented final digest. This is stronger than rehashing already-transcribed hex, but remains one vector only. The checked-in script's clean invocation, expanded non-empty/M06-present vectors, independent hash-tool reproduction and second reviewer remain outstanding. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No Rust source/tests/Cargo/runtime/CI changes.


## 2027-01-03 — M06-present JSON reference-vector extension

Extended the review-only G6 encoder with the §39 STDP-only M06-present DTO. Independent compact Python JSON construction matches the exact 372-byte documented JSON stream; the 373-byte tagged M06 family payload and 439-byte final envelope reproduce the provisional family/final digests. This is not proof of pinned Rust serde_json 1.0.157 byte identity or restore validity. PV-45 remains OPEN; no golden frozen and no runtime/source/test/Cargo/CI changes.
