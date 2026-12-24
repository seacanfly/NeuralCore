# M06-003 — Activity Homeostasis, Rule Composition and Bounded Learning Event Log

> **Final status: COMPLETE / ACCEPTED / MERGED.** PR #71 merged at `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`; final exact-head and post-merge Rust/Documentation CI passed; Repository Backup artifact 17773270655 was independently verified and clean-restored. HC-001..039 and MB-001..009 passed cross-platform. The verifier/Gate same-model/no-second-agent limitation is disclosed. Historical planning and implementation checkpoints below are retained as an audit trail; this final closeout supersedes their intermediate statuses.

- Task ID: M06-003
- Owner: NeuralCore Owner (daily execution delegated to AI)
- Assigned AI/tool: AI Technical Lead / Implementer / Verifier / Gate Manager
- Created: 2026-12-23 / Updated: 2026-12-24
- Milestone: M06 — Fixed-Topology Synaptic Plasticity
- Risk level: R2
- Status: IMPLEMENTATION IN PROGRESS — PR #70 MERGED; PR #71 OPEN / DRAFT
- Baseline branch and commit: main @ e5d303795d52d5623cbcbd644ce5d853696114db (PR #71 base)
- Planning branch: plan/M06-003-design-decisions-mainbase (PR #70 merged); implementation branch: feature/M06-003-homeostasis-composition (PR #71).
- PR #66: merged at fdfe3121d3de030ca379edf562bb4ad24ecc3079 (initial M06-003 planning baseline).
- Unique durable workstream checkpoint path: workstreams/M06-003.md
- PR #66 planning baseline merge: fdfe3121d3de030ca379edf562bb4ad24ecc3079.
- PR #67: merged at 11fced10239a3400cbcb4f81d6c49cd5e9b258fd (ADR-023 proposal and persistence investigation).
- PR #68 checkpoint reconciliation merged at 66c8d39cf09cfffc39f2c5edfe972bcd81cc0db0.
- PR #69 was closed as superseded before review because its branch was based on the pre-squash PR #68 head.
- Current planning branch was recreated from live main to preserve clean ancestry.

## 1. Problem

M06-001 provides deterministic pair-based STDP and M06-002 provides an independent deterministic Hebbian association rule. NeuralCore still needs a homeostatic activity controller, an explicit deterministic rule-composition order, a bounded and inspectable learning event log, and controlled ablation modes. Without these, the system cannot distinguish the contribution of each rule or constrain persistent over-/under-activity in a reproducible way.

## 2. Objective

Plan, specify, implement and verify activity homeostasis, deterministic composition of STDP and Hebbian rules, bounded learning-event audit records and four ablation modes. This task completes the remaining M06 scope for FR-005; it does not claim semantic understanding or biological equivalence.

## 3. Scope

### In scope

- A deterministic activity-rate homeostasis mechanism for a fixed, explicitly defined neuron population.
- A documented and testable composition order for STDP, Hebbian and homeostasis.
- Typed learning events containing step/time, rule, reason, synapse ID and before/after weights.
- A bounded log with deterministic eviction and an explicit dropped-event count.
- Independent STDP-only, Hebbian-only, homeostasis-only and combined modes.
- Snapshot/restore design for homeostasis window state and bounded log state; compatibility with the M05 persistence boundary must be decided before implementation.
- Deterministic reference vectors, benchmark fixtures, verification guide, Verifier and Gate.

### Out of scope

- Creating or deleting neurons/synapses, structural plasticity or topology mutation.
- Semantic truth, natural-language understanding, biological realism or causal inference claims.
- Runtime plugin hot-swap, M13/M14 lifecycle features.
- Unbounded event history, external database/telemetry service or network dependency.
- Unreviewed changes to M05 snapshot wire bytes.
- Changes to the frozen STDP or Hebbian mathematical rules unless a versioned change proposal is separately accepted.

## 4. Pre-conditions

- M03 fixed-topology graph and deterministic scheduler ACCEPTED.
- M05 persistence base ACCEPTED.
- M06-001 STDP COMPLETE / ACCEPTED / MERGED (PR #63).
- M06-002 Hebbian COMPLETE / ACCEPTED / MERGED (PR #65 at 7bc80723).
- PR #67 exact-head Rust CI #51346810930 PASS on Ubuntu/Windows and Documentation CI #51346810903 PASS on Ubuntu/Windows. Main merge commit 11fced10239a3400cbcb4f81d6c49cd5e9b258fd: Documentation CI #51357221680 PASS on Ubuntu/Windows; Repository Backup #51357221697 PASS; Rust CI #51357221700 was still running at checkpoint update.

## 5. Owner-facing feature explanation (plain language)

STDP learns from the relative timing of spikes; Hebbian learning strengthens an existing connection when its endpoints co-activate. M06-003 adds a slower stabilizing controller that reacts to each neuron's recent activity rate, defines exactly how the learning rules are combined, and keeps a bounded history of which rule changed which weight and why. Four ablation modes make it possible to compare the rules independently and together.

## 6. Accepted design decisions

ADR-023 and the Planning Gate are ACCEPTED. The frozen design is:

1. Activity homeostasis uses a fixed, explicit sorted population and ten consecutive successful processing calls per window. Target rate is 0.2 unique spikes per processed step; gain is 0.5; multiplicative factor is clamped to [0.5, 1.5]; excitatory weight bounds are [0, 2.0] nA.
2. Composition order is STDP → Hebbian → Homeostasis. Every rule receives the same complete spike set and SimStep; later rules observe the earlier rule's staged weights.
3. Combined mode requires the exact common interval [0,w_max]. A step is all-or-nothing: rules stage engine state and weight changes, the event log batch is validated, then one atomic graph weight batch commits.
4. The composition uses a sparse weight overlay containing only touched synapses; a full SparseGraph clone is prohibited by the frozen O(E+P+L) complexity requirement.
5. The typed event log has default capacity 4,096, allowed capacity 1..=1,000,000, FIFO eviction, checked u64 sequence/drop counters, deterministic rule/SynapseId ordering and actual-change-only records.
6. SnapshotCodec v3 contains optional plasticity DTO state in the same payload; preserve the legacy v1 writer and explicit v1→v2→v3 migrations. Preflight all new variable-length arrays before typed allocation.
7. Four immutable ablation modes are required: STDP-only, Hebbian-only, Homeostasis-only and Combined.
8. Population IDs are caller-supplied, immutable and revalidated on every processing call; no topology mutation or intrinsic LIF parameter adaptation is introduced.

## 7. Frozen reference-vector coverage

HC-001..039 are frozen in docs/planning/M06-003-reference-vectors.md. They cover analytic homeostasis values, window timing, population validation, transactional composition, event-log overflow, snapshot/migration, ablations and long-run determinism. MB-001..009 are frozen in docs/planning/M06-003-benchmark-spec.md. The implementation must preserve these IDs, fixture definitions, tolerances and canonical test-name mappings.

## 8. Planning Gate acceptance

- [x] Homeostasis control variable, window/EMA semantics, formula, parameters, clamping, target-rate interpretation and population contract frozen in ADR-023.
- [x] Rule order and same-step/window-boundary semantics frozen with exact before/after examples.
- [x] Cross-rule failure/atomicity semantics frozen; no silent partial commit.
- [x] Bounded event-log schema, capacity, eviction, dropped count, sequence overflow and snapshot/restore behavior frozen.
- [x] M05 persistence compatibility decision documented; no wire-format change without migration tests.
- [x] HC-001..039 reference vectors and numeric tolerances frozen.
- [x] MB-001..009 benchmark fixtures and complexity/memory bounds frozen.
- [x] Deterministic benchmark fixture sizes, graph/activity generation, warm-up/sample counts, digest algorithm and reported metrics frozen; exact output hashes/counts and observed throughput are generated and recorded by the implementation benchmark (not invented during planning).
- [x] Four ablation modes have independent reference scenarios and expected outputs.
- [x] Self-contained planning verification guide and unique checkpoint complete; implementation-specific outputs remain reserved until implementation.
- [x] Read-only Planning Verifier PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION; Planning Gate decision recorded separately.
- [x] PR #70 planning merge and post-merge checks completed; PR #71 implementation branch is active.

## 9. Implementation acceptance criteria (frozen)

- [x] HC-001..039 all pass under their frozen canonical Rust test names on Ubuntu 24.04 and Windows Server 2025 at benchmark-tested PR #71 head `5bb4db56893bf9e4fd9e888f57c949491f844502` (Rust CI #51448472726).
- [x] Every weight remains finite and within the frozen [w_min, w_max] bounds (HC-001..008, HC-025; exact-head tests pass).
- [x] STDP → Hebbian → Homeostasis order is deterministic and observable in event records (HC-013, HC-014, HC-038).
- [x] Every event record identifies rule, reason, step, synapse and before/after values (typed event schema, HC-013..020).
- [x] Event-log capacity is never exceeded; FIFO eviction, sequence and dropped counts are exact, including overflow rollback (HC-017..020; MB-008 overflow result).
- [x] Snapshot/restore resumes mid-window with identical subsequent events and weights; legacy v1 writer and v1/v2 decode/migration remain compatible (HC-021..023, HC-027, HC-035..036).
- [x] STDP-only, Hebbian-only, Homeostasis-only and Combined ablation outputs match frozen references (HC-024).
- [x] At least 10,000 deterministic updates remain finite and bounded (HC-025).
- [x] No topology mutation and no full graph clone; composition uses a sparse changed-weight overlay and one final atomic graph batch (code-path audit, HC-015/016/024 and all MB topology digests).
- [x] MB-001..009 complete on Ubuntu 24.04 and Windows Server 2025 with identical deterministic topology, fixture, final-weight, event-log and final-state digests; p50/p95, throughput, per-rule counts and peak RSS recorded without an arbitrary absolute throughput gate (Rust CI #51448472726; report `docs/benchmarks/M06-003-full-results-2026-12-24.md`).
- [x] Benchmark-tested head `5bb4db56893bf9e4fd9e888f57c949491f844502`: Rust CI #51448472726 and Documentation CI #51448472742 pass on Ubuntu and Windows. Later documentation/comment commits require another exact-head CI before merge.
- [ ] Post-merge Rust, Documentation and Repository Backup pass.

## 10. Tests and evidence

Implementation branch: `feature/M06-003-homeostasis-composition`; PR #71 OPEN / DRAFT.

Implemented source slices:
- Homeostasis engine and HC-001..012.
- Bounded FIFO typed event log and canonical snapshot validation.
- PlasticityCoordinator with four modes, STDP → Hebbian → Homeostasis order, sparse weight overlay and atomic commit.
- Engine/coordinator snapshot DTOs and SnapshotCodec v3 with v1 → v2 → v3 migration and variable-length preflight.
- Coordinator rollback/mid-window replay tests and SnapshotCodec v3 round-trip/migration/preflight tests.
- MB-001..009 deterministic benchmark harness; CI smoke is configured for MB-006.

Latest benchmarked PR #71 head: `5bb4db56893bf9e4fd9e888f57c949491f844502`. Exact-head Rust CI #51448472726 and Documentation CI #51448472742 both PASS on Ubuntu 24.04 and Windows Server 2025. The Rust jobs completed the full MB-001..009 matrix on both platforms. All five digest families (topology, fixture, final weights, event log and final state) match across platforms for every fixture. MB-008 retained 32 events and dropped 155,034 per iteration, confirming bounded FIFO overflow. Full p50/p95, throughput, peak RSS, counts and digests are recorded in `docs/benchmarks/M06-003-full-results-2026-12-24.md`. Implementation Verifier and Implementation Gate remain NOT STARTED.

## 11. Manual reproduction (Owner-facing)

The Owner can run the exact commands in docs/verification/M06-003-homeostasis-composition-audit.md from a clean clone of PR #71. The guide pins the benchmark-tested commit and provides complete Windows/PowerShell and POSIX commands. Full MB-001..009 measurements and digest evidence are in `docs/benchmarks/M06-003-full-results-2026-12-24.md`.

## 12. Risk and compatibility

- Homeostasis may destabilize or oscillate if target rates, window length or scaling gain are poorly selected; freeze analytic examples and long-run controls before implementation.
- Rule composition may create order-dependent changes; make order explicit and test overlapping updates to the same synapse.
- A bounded log can lose history; eviction and dropped count must be observable and snapshot semantics explicit.
- Mid-window restore must not silently reset rate counters.
- No unreviewed M05 wire-format change; any migration requires its own ADR and fixture matrix.
- Same-model verifier limitation must be disclosed if no independent second-agent runtime is available.

## 13. Decision and authorization

- Planning Gate: ACCEPTED; see docs/gates/M06-003_PLANNING_GATE_REVIEW_2026-12-24.md.
- PR #70 planning merge and required post-merge checks are complete; production implementation is authorized on PR #71.
- Current authorization: implement only the frozen scope. No changes to frozen STDP/Hebbian formulas, no topology mutation, no full graph clone and no scope expansion.
- Owner approval required? NO for routine planning within the M06 roadmap; no external service, billing, credential or irreversible action is involved.

## 14. Completion report

- Planning Gate: ACCEPTED; PR #70 merged.
- Implementation acceptance vectors and full benchmark matrix: PASS at tested head `5bb4db56893bf9e4fd9e888f57c949491f844502`.
- Implementation self-audit: `docs/gates/M06-003_IMPLEMENTATION_SELF_AUDIT_2026-12-24.md` (no blocking defect found; NOT independent).
- Implementation Verifier: PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION in `docs/gates/M06-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-24.md`, following the accepted M06-002 / M05-004 precedent.
- Implementation Gate: ACCEPTED WITH THE SAME DISCLOSED LIMITATION in `docs/gates/M06-003_IMPLEMENTATION_GATE_REVIEW_2026-12-24.md`. PR #71 remains Draft pending final exact-head CI after the decision-document commits.
- Production code: homeostasis, bounded FIFO event log, sparse transactional coordinator overlay, four modes, engine/coordinator snapshots, SnapshotCodec v3 and explicit v1→v2→v3 migration are implemented on PR #71.
- HC-001..039: all 39 canonical test names are present across the homeostasis, event-log, coordinator and snapshot modules; exact-head workspace tests pass on Ubuntu (299/0) and Windows (297/0).
- Exact-head CI: Rust #51446283752 PASS on Ubuntu/Windows; Documentation #51446283553 PASS on Ubuntu/Windows; exact commit `edc60cebab7384970e5471d257e8a75533195f56`.
- MB-006 CI smoke: PASS on Ubuntu and Windows; all deterministic SHA-256 digests match. Informational timing and peak-RSS outputs are recorded in `docs/benchmarks/M06-003-smoke-results-2026-12-24.md`.
- Snapshot migration benchmark: v1→v3, 100 measured cycles at 1k and 10k neurons, passes on both platforms; outputs recorded in the benchmark result report.
- MB-001..009 full matrix: NOT RUN; MB-006 smoke is not a substitute for full matrix results.
- Independent implementation verifier: NOT STARTED. Any eventual verifier review must disclose same-model/no-second-agent limitations if applicable.
- Next action: run the complete MB-001..009 matrix on Ubuntu and Windows, record deterministic digests and metrics, then complete disclosed implementation verifier and Implementation Gate. Keep PR #71 Draft until all acceptance gates pass.


## 15. Additional planning constraints from repository contract review

- Homeostasis factor bounds must contain 1, so the exact target rate is a mathematical no-op.
- Combined weight bounds are exactly [0,w_max]; the frozen Hebbian API cannot enforce a positive minimum.
- Window boundaries are based on ten consecutive successful calls, starting at the first processed graph.current_step, not on step-number modulo.
- Revalidate immutable population IDs on every call to detect same-graph removal and generation reuse.
- Document and test that multiplicative scaling cannot revive zero-weight edges.
- HC-015 uses only a private unit-test seam for a later proposal error; no public failpoint or environment-controlled production path.
- SnapshotCodec v3 must preserve encode() as the legacy v1 writer, provide v3 current encoders, preserve the v1→v2 migration implementation, and add v2→v3 as a second explicit migration edge. Streaming preflight must cover all new variable-length plasticity DTO arrays.
- Planning inventory is HC-001..039 and MB-001..009; every identifier must appear consistently in this brief, ADR, vectors, benchmark specification, verification guide and checkpoint.


## 15. Latest recovery note — 2026-12-24

- Current live PR #71 head at checkpoint update: `987d2230fd0e2932a46e338b53dc4883b35574f0`; base `main` `e5d303795d52d5623cbcbd644ce5d853696114db`; OPEN / DRAFT.
- Benchmark evidence remains tied to code head `5bb4db56893bf9e4fd9e888f57c949491f844502` and CI #51448472726 / #51448472742.
- Full benchmark report, implementation self-audit and BLOCKED Gate review are linked from the repository.
- Re-run Rust and Documentation CI on the final live PR head after the latest documentation/checkpoint commits. Independent verifier evidence is still required; do not merge while the Gate is BLOCKED.


## 16. Verifier / Gate decision and final exact-head CI handoff — 2026-12-24

- Read-only verifier report: `docs/gates/M06-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-24.md`; PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION. The limitation is explicit and follows prior accepted M06-002 / M05-004 Gate precedent; no separate second-agent execution is claimed.
- Implementation Gate review: `docs/gates/M06-003_IMPLEMENTATION_GATE_REVIEW_2026-12-24.md`; ACCEPTED WITH THE SAME DISCLOSED LIMITATION.
- Reviewed exact head before verifier/Gate docs: `a5130969703956945d74c89d96bb6e3c4dffe2a1`; Rust CI #51582355582 and Docs CI #51582355700 PASS on Ubuntu/Windows.
- Verifier, Gate and runbook synchronization commits advance the branch. Re-fetch live PR #71, run exact-head Rust and Documentation CI on the resulting SHA, and keep PR Draft until both pass.
- Post-merge Rust, Documentation and Repository Backup remain mandatory. Do not update Catalog to COMPLETE / ACCEPTED / MERGED until those post-merge checks and backup verification pass.


## 17. Final implementation closeout — 2026-12-24

- PR #71 MERGED via squash at `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`.
- Final PR exact-head Rust CI #51588769857 and Documentation CI #51588769893 PASS on Ubuntu / Windows.
- Post-merge Rust CI #51596954605 and Documentation CI #51596954513 PASS on exact merge commit; Repository Backup #51596954584 PASS.
- Backup artifact 17773270655 (1,268,789 bytes) independently inspected. Bundle SHA-256 `6053e210484ec3c850388f8456e8009e4aa9879afdd2d3228c0a5a0f79ec6e56`; checksum, `git bundle verify`, clean restore to exact merge commit and restored `scripts/validate_docs.py` all PASS.
- HC-001..039 and MB-001..009 pass on Ubuntu / Windows with all five deterministic digest families matching. Implementation Verifier / Gate accepted with the explicit same-model / no-second-agent limitation.
- M06-003 status: COMPLETE / ACCEPTED / MERGED. Historical sections above describe intermediate checkpoints and are superseded by this final closeout.
