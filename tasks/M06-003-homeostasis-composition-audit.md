# M06-003 — Activity Homeostasis, Rule Composition and Bounded Learning Event Log

- Task ID: M06-003
- Owner: NeuralCore Owner (daily execution delegated to AI)
- Assigned AI/tool: AI Technical Lead / Implementer / Verifier / Gate Manager
- Created / updated: 2026-12-23
- Milestone: M06 — Fixed-Topology Synaptic Plasticity
- Risk level: R2
- Status: PLANNING GATE ACCEPTED — WAITING FOR PR #70 MERGE AND POST-MERGE CHECKS
- Baseline branch and commit: main @ 66c8d39cf09cfffc39f2c5edfe972bcd81cc0db0
- Planning branch: plan/M06-003-design-decisions-mainbase (PR #70); implementation branch will be created from live main after planning PR merge.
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

## 6. Planning investigation (not yet frozen)

The following are proposals for Verifier review; none is accepted until Planning Gate:

1. **Homeostasis policy:** preferred proposal is bounded multiplicative scaling over a fixed 10-step window, with explicit immutable sorted population; intrinsic-threshold adaptation is rejected for this milestone because graph and neuron-model ownership are separate and LIF parameters are immutable through the public API.
2. **Candidate update formula:** (r_i = n_i/W), (f_i = operatorname{clamp}(1 + \eta_h(r^* - r_i), f_{min}, f_{max})), and (w' = operatorname{clamp}(f_i w, w_{min}, w_{max})). Freeze all constants, clamping and zero-rate semantics in ADR-023 only after reference calculations.
3. **Composition order proposal:** STDP → Hebbian → Homeostasis at each simulation step, with homeostasis applying only at a completed activity-window boundary. The order must be confirmed against current engine state/step guards.
4. **Failure semantics:** preferred proposal is pure per-rule proposal calculation against a deterministic weight overlay, followed by one final atomic graph batch; engine state and log commit only after graph success.
5. **Bounded event log:** preferred default capacity 4,096 (configurable 1..=1,000,000), FIFO eviction, checked u64 sequence/dropped counters, only actual weight changes logged; state belongs in coordinator snapshot.
6. **State recovery:** preferred proposal is SnapshotCodec schema v3 with optional plasticity DTO in the same two-slot payload; v2→v3 adds None and v1→v2→v3 preserves historical fixtures. A sidecar is not crash-atomic. Requires explicit migration fixtures and accepted M05 compatibility change.
7. **Population contract:** current graph API does not expose a canonical complete neuron enumeration. Decide whether the engine accepts a caller-supplied immutable neuron ID set or whether a narrowly scoped graph enumeration API is justified.
8. **Ablation:** freeze explicit STDP-only, Hebbian-only, Homeostasis-only and Combined modes with all inactive rules guaranteed not to mutate weights or hidden state.

## 7. Proposed reference-vector coverage (IDs not frozen)

HC-001..039 are drafted in docs/planning/M06-003-reference-vectors.md. They cover analytic homeostasis values, window timing, population validation, transactional composition, event-log overflow, snapshot/migration, ablations and long-run determinism. MB-001..009 are drafted in docs/planning/M06-003-benchmark-spec.md. Both remain PROPOSED/UNFROZEN.

## 8. Planning Gate acceptance

- [ ] Homeostasis control variable, window/EMA semantics, formula, parameters, clamping, target-rate interpretation and population contract frozen in ADR-023.
- [ ] Rule order and same-step/window-boundary semantics frozen with exact before/after examples.
- [ ] Cross-rule failure/atomicity semantics frozen; no silent partial commit.
- [ ] Bounded event-log schema, capacity, eviction, dropped count, sequence overflow and snapshot/restore behavior frozen.
- [ ] M05 persistence compatibility decision documented; no wire-format change without migration tests.
- [ ] HC-001..039 reference vectors and numeric tolerances frozen.
- [ ] MB-001..009 benchmark fixtures and complexity/memory bounds frozen.
- [ ] Deterministic benchmark fixture sizes, graph/activity generation, warm-up/sample counts, digest algorithm and reported metrics frozen; exact output hashes/counts and observed throughput are generated and recorded by the implementation benchmark (not invented during planning).
- [ ] Four ablation modes have independent reference scenarios and expected outputs.
- [x] Self-contained planning verification guide and unique checkpoint complete; implementation-specific outputs remain reserved until implementation.
- [x] Read-only Planning Verifier PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION; Planning Gate decision recorded separately.
- [ ] Final exact-head Documentation CI and Rust CI pass on Ubuntu and Windows before PR #70 merge; post-merge Rust/Documentation/Repository Backup pass before implementation branch creation.

## 9. Implementation acceptance criteria (frozen; implementation starts after PR merge)

- [ ] Homeostasis rate measurements and weight changes match all frozen HC vectors.
- [ ] Every weight remains finite and within the frozen [w_min, w_max] bounds.
- [ ] STDP → Hebbian → Homeostasis order is deterministic and observable in event records.
- [ ] Each event record identifies the exact rule, reason, step, synapse and before/after values.
- [ ] Event-log capacity is never exceeded; oldest-event eviction and dropped count are exact.
- [ ] Snapshot/restore resumes mid-window with identical subsequent events and weights.
- [ ] STDP-only, Hebbian-only, Homeostasis-only and Combined ablation outputs match frozen references.
- [ ] At least 10,000 deterministic updates remain finite and bounded.
- [ ] No topology mutation; M03 scheduler and M06-001/M06-002 contracts remain intact.
- [ ] Rust/Documentation CI pass on Ubuntu and Windows; Repository Backup passes after merge.

## 10. Tests and evidence

No M06-003 production code or executable vectors exist yet. Proposed HC/MB specifications are documentation-only, not executable tests. Do not report this task as implemented or tested.

## 11. Manual reproduction (Owner-facing)

After Planning Gate acceptance and implementation, the Owner should be able to run the exact commands in docs/verification/M06-003-homeostasis-composition-audit.md. A planning guide now exists at that path; its reserved commands are NOT RUN and it must be updated with exact implementation commit, test output and exit codes after implementation.

## 12. Risk and compatibility

- Homeostasis may destabilize or oscillate if target rates, window length or scaling gain are poorly selected; freeze analytic examples and long-run controls before implementation.
- Rule composition may create order-dependent changes; make order explicit and test overlapping updates to the same synapse.
- A bounded log can lose history; eviction and dropped count must be observable and snapshot semantics explicit.
- Mid-window restore must not silently reset rate counters.
- No unreviewed M05 wire-format change; any migration requires its own ADR and fixture matrix.
- Same-model verifier limitation must be disclosed if no independent second-agent runtime is available.

## 13. Decision and authorization

- Planning Gate: ACCEPTED after final exact-head Documentation CI and Rust CI PASS; see docs/gates/M06-003_PLANNING_GATE_REVIEW_2026-12-24.md.
- Production implementation authorization: conditional on PR #70 merge and post-merge Rust/Documentation/Repository Backup PASS.
- Current authorization: documentation-only planning PR may be finalized; create the implementation branch only after the merge and post-merge checks. Then implement frozen scope using TDD; no changes to frozen STDP/Hebbian formulas, no topology mutation, and no scope expansion.
- Owner approval required? NO for routine planning within the M06 roadmap; no external service, billing, credential or irreversible action is involved.

## 14. Completion report

- Planning Gate: ACCEPTED; final PR-head CI is the mandatory merge precondition recorded in the Gate document.
- Implementation Gate: NOT STARTED.
- Production code: none in the planning PR.
- Planning tests: static specification review only; no M06-003 executable tests or benchmarks run.
- Next single allowed action: finalize PR #70 exact-head CI, merge it, verify post-merge Rust/Documentation/Backup, then create a fresh implementation branch from live main and begin TDD with HC-001.


## 15. Additional planning constraints from repository contract review

- Homeostasis factor bounds must contain 1, so the exact target rate is a mathematical no-op.
- Combined weight bounds are exactly [0,w_max]; the frozen Hebbian API cannot enforce a positive minimum.
- Window boundaries are based on ten consecutive successful calls, starting at the first processed graph.current_step, not on step-number modulo.
- Revalidate immutable population IDs on every call to detect same-graph removal and generation reuse.
- Document and test that multiplicative scaling cannot revive zero-weight edges.
- HC-015 uses only a private unit-test seam for a later proposal error; no public failpoint or environment-controlled production path.
- SnapshotCodec v3 must preserve encode() as the legacy v1 writer, provide v3 current encoders, preserve the v1→v2 migration implementation, and add v2→v3 as a second explicit migration edge. Streaming preflight must cover all new variable-length plasticity DTO arrays.
- Planning inventory is HC-001..039 and MB-001..009; every identifier must appear consistently in this brief, ADR, vectors, benchmark specification, verification guide and checkpoint.
