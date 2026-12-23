# M06-002 — Deterministic Hebbian Association Rule

- Task ID: M06-002
- Owner: NeuralCore Owner (daily execution delegated to AI)
- Assigned AI/tool: AI Technical Lead / Implementer / Verifier / Gate Manager
- Created / updated: 2026-12-23
- Milestone: M06 — Fixed-Topology Synaptic Plasticity
- Risk level: R2
- Status: COMPLETE / ACCEPTED / MERGED
- Baseline branch and commit: main @ 7bc80723fa73a759939a13b06a79af277b91cb94
- Working branch/worktree: feat/M06-002-hebbian-association (PR #65 squash-merged to main at 7bc80723fa73a759939a13b06a79af277b91cb94)
- Unique durable workstream checkpoint path: workstreams/M06-002.md
- Last pushed checkpoint commit: 17047a612f0f276c8024157a91cc2b04a67d9e78 (final implementation checkpoint before PR merge)

## 1. Problem

M06-001 now provides a deterministic pair-based STDP rule that changes fixed-topology synaptic weights according to causal/anti-causal spike timing. NeuralCore still lacks an independent Hebbian association primitive for strengthening directed synapses when their source and target neurons exhibit the explicitly defined co-activity pattern.

This task must not reinterpret co-activity as semantic truth, merge Hebbian and STDP into one formula, or introduce homeostasis/rule-composition behavior. It addresses FR-005 only as a separately measurable learning primitive.

## 2. Objective

Specify, implement and verify one deterministic, fixed-topology Hebbian association rule with bounded synaptic weights, explicit co-activity semantics, binary Oja-style postsynaptic normalization behavior, transactional graph updates, reproducible reports and no per-synapse trace state; add a versioned DTO only if the accepted design introduces non-derivable state.

The task is successful only if frozen control experiments distinguish Hebbian association from STDP and from a no-learning control, and repeated fixed inputs produce deterministic state.

## 3. Scope

### Allowed paths

Planning phase:
- tasks/M06-002-hebbian-association.md
- workstreams/M06-002.md
- docs/decisions/ADR-022-hebbian-association-semantics.md
- docs/benchmarks/M06-002-hebbian-reference-vectors.md
- docs/benchmarks/M06-002-hebbian-benchmark.md
- docs/verification/M06-002-hebbian.md
- docs/gates/M06-002_* review records
- docs/FEATURE_VERIFICATION_CATALOG.md (only the M06 Hebbian feature row)
- 23_REQUIREMENTS_TRACEABILITY_MATRIX.md (only relevant traceability entries)
- PROJECT_LEDGER.md (engineering evidence and active task pointer)

Implementation phase, only after Planning Gate ACCEPTED:
- src/plasticity/ and narrowly required public exports
- graph API only if a narrowly scoped atomic batch/read operation is proven necessary
- tests/hebbian.rs and narrowly scoped unit tests
- benches/hebbian_baseline.rs
- Cargo.toml benchmark registration
- .github/workflows/rust-ci.yml only for the dedicated benchmark invocation
- this task's frozen documentation and evidence files

### Explicitly out of scope

- STDP trace calculation or changes to M06-001 behavior.
- Activity homeostasis / firing-rate control (M06-003).
- Composition or ordering of multiple plasticity rules (M06-003).
- Learning-event audit log (M06-003).
- Reward/eligibility learning, structural plasticity, creating/deleting synapses, or changing graph topology.
- M05 snapshot wire-byte changes or claiming durable host integration without a separate accepted design.
- Claims that co-activity proves semantic similarity, truth, causality or useful knowledge.

## 4. Pre-conditions

- M03 graph/synapse/event scheduler: ACCEPTED / MERGED.
- M05 aggregate persistence/recovery/migration foundation: ACCEPTED / MERGED.
- M06-001 STDP implementation: merged to main at 327d6e275e76b714b71babdeb57d242da101ca01; exact-head PR Rust and Documentation CI passed. Post-merge Rust CI #51326148705, Documentation CI #51326148578 and Repository Backup #51326148507 all PASS on the merge commit.
- Initial unique checkpoint created and pushed: workstreams/M06-002.md.
- Required planning deliverables: ADR-022, reference vectors, benchmark specification, self-contained verification guide, Planning Verifier and Planning Gate.
- Planning Gate is ACCEPTED; PR #64 merged at 86eb3ee; post-merge main Rust #51335075913, Documentation #51335075964 and Repository Backup #51335075900 all PASS. Production implementation is authorized.

## 5. Owner-facing feature explanation (plain language)

- The only progress row lives in docs/FEATURE_VERIFICATION_CATALOG.md.
- Complete self-contained operation guide path: docs/verification/M06-002-hebbian.md.
- This feature applies a binary Oja-style rule to incoming excitatory synapses when the postsynaptic neuron spikes: co-active inputs strengthen toward the maximum, inactive inputs to that active target weaken, and source-only activity does not update weights.
- The tests will demonstrate exactly which co-activity patterns change a weight, which do not, how Oja-style postsynaptic normalization and bounds behave, and that a no-learning control remains unchanged.
- It does not understand concepts or determine whether two signals are semantically related; it only implements a measurable local association rule.

## 6. Test-first plan (freeze before implementation)

The exact formulas, parameter values, reference numbers, tolerances and final test IDs are FROZEN by accepted ADR-022 and HB vectors v1.0.0.

| Test ID | Test name / path | Input / fixture | Why this test exists (failure it catches) | Expected result | Exact command |
|---|---|---|---|---|---|
| HB-001 | Config validation / tests/hebbian.rs | finite and boundary parameters; NaN/Infinity/negative invalid values | Prevent invalid learning configuration | Valid config accepted; invalid config rejected without state | cargo test --test hebbian |
| HB-002 | Directed co-activity | source and target spike in same SimStep | Establish the association trigger | Frozen positive update and CoActivityPotentiation report record | cargo test --test hebbian |
| HB-003 | Source-only / target-only / unrelated spikes | controlled spike sets | Verify postsynaptic gating and Oja normalization | Source-only/unrelated: no update; target-only: incoming excitatory weights decay by (1-eta) | cargo test --test hebbian |
| HB-004 | Directed-edge eligibility | one directed edge, then a reciprocal edge | Ensure only existing edges are updated and no edge is synthesized | Existing directed edges whose endpoints co-spike are updated; reciprocal edges each qualify independently | cargo test --test hebbian |
| HB-005 | Repeated association | repeated fixed co-activity sequence | Verify monotonic strengthening and soft saturation | Matches frozen Oja recurrence; remains bounded | cargo test --test hebbian |
| HB-006 | Postsynaptic normalization | multiple incoming excitatory edges to one target | Verify coactive inputs strengthen and inactive inputs decay | Matches frozen binary Oja reference, reason enum and exact report counts | cargo test --test hebbian |
| HB-007 | Weight bounds / initial state | exact zero/max, below/above bounds | Prevent invalid or escaping weights | Exact frozen boundary behavior; invalid initial weights rejected transactionally | cargo test --test hebbian |
| HB-008 | Numeric failure atomicity | non-finite/out-of-range existing weight and invalid/stale IDs | Prevent partial graph or engine mutation | Typed error; graph and rule state unchanged | cargo test --test hebbian |
| HB-009 | Graph invariants | excitatory/inhibitory, delay, endpoints, IDs, topology | Prevent rule from mutating structural semantics | Only weight magnitude changes; topology/polarity/delay/IDs unchanged | cargo test --test hebbian |
| HB-010 | Step and duplicate-input semantics | duplicate neuron IDs, wrong/repeated/out-of-order step | Preserve deterministic host integration contract | Reject invalid step/input before mutation | cargo test --test hebbian |
| HB-011 | Enable/disable | accumulated association, disable, disabled steps, re-enable | Prevent latent learning while disabled | Disabled steps do not learn; re-enable behavior matches frozen contract | cargo test --test hebbian |
| HB-012 | Replay determinism | fixed graph and spike stream replayed twice | Detect nondeterministic ordering or math | Same-platform state/report digest identical | cargo test --test hebbian |
| HB-013 | Memoryless state contract | graph identity and step bookkeeping | Prevent accidental cross-graph reuse or repeated-step processing | No per-synapse trace DTO; graph binding and strictly increasing step enforced | cargo test --test hebbian |
| HB-014 | Control / ablation | Hebbian-only, STDP-only and no-learning controls | Distinguish independent rule contribution | Only expected control changes; no cross-rule side effect | cargo test --test hebbian |
| HB-015 | Long-run stability | frozen deterministic repeated and mixed fixtures | Detect saturation, overflow or drift | All weights remain finite and bounded for at least 10,000 updates | cargo test --test hebbian |

- TDD sequence: first add failing tests for config and the smallest co-activity fixture (RED); implement the minimal rule (GREEN); add postsynaptic-only depression, transaction, directed-edge eligibility and replay regression tests; refactor without changing frozen vectors.
- Research spike exception? NO for production source. The equations are frozen by Planning Gate; any change requires a versioned specification-change proposal and verifier review. No production prototype or untracked code.

## 7. Required implementation

1. A dedicated `HebbianConfig`, `HebbianEngine`, typed errors and reports, separate from `StdpEngine`.
2. Frozen binary activity/co-activity semantics on discrete `SimStep`; no wall-clock or hidden scheduler timing.
3. Bounded binary Oja update with finite numeric validation and no silent invalid-value clamping.
4. Deterministic incoming-edge selection and stable SynapseId update ordering.
5. `HebbianStepReport` with exact visited-edge, potentiation, depression and changed-update counts; each changed record carries `CoActivityPotentiation` or `PostOnlyDepression`.
6. All-or-nothing graph weight updates and no partial rule-state commit on failure.
7. Explicit enable/disable behavior; no latent activity or per-synapse trace state.
8. Deterministic replay and Hebbian-only / STDP-only / no-learning control evidence.
9. A deterministic benchmark with frozen fixtures, hashes, event counts, warm-up/measured steps, p50/p95, throughput, topology/state digests and environment metadata.
10. Public API docs and a self-contained Owner verification guide.


## 8. Planning Gate acceptance

- [x] M03, M05 and M06-001 dependencies are accepted/merged.
- [x] ADR-022 accepted with binary Oja-style update, excitatory-only eligibility, post-only depression, bounds, graph transaction and report semantics.
- [x] HB-001..015 vectors frozen as Version 1.0.0 with analytic expected values and executable test mapping.
- [x] Nine deterministic benchmark fixtures frozen as Version 1.0.0 with canonical serialization, input hashes and event counts.
- [x] Owner verification guide contains the required self-contained sections, safe clone handling, toolchain, working directory, commands and exit-code instructions.
- [x] Read-only Planning Verifier PASS WITH PROCESS LIMITATION; no independent second agent was available and this is disclosed.
- [x] No production source changes are included in PR #64.
- [x] PR #64 exact-head Rust CI and Documentation CI passed on Ubuntu and Windows.
- [x] PR #64 squash merged at 86eb3ee; post-merge main Rust, Documentation and Repository Backup all PASS before implementation started.

## 9. Implementation acceptance criteria

- [x] ADR-022 freezes the mathematical update, co-activity timing, Oja update, weight bounds and report semantics, disable semantics and graph transaction contract.
- [x] HB reference vectors v1.0.0 provide analytic expected values and map every mandatory vector to executable tests.
- [x] Positive co-activity, source-only/target-only controls, existing directed-edge eligibility and repeated learning produce the expected results.
- [x] Per-synapse bounds hold after every update; only incoming excitatory edges of active targets are visited; no global all-graph scan is introduced.
- [x] All invalid inputs and non-finite/out-of-range candidates fail before any graph/rule state mutation.
- [x] HebbianStepReport counts exactly match changed update records; changed records are SynapseId-ordered and distinguish CoActivityPotentiation from PostOnlyDepression.
- [x] Topology, IDs, endpoints, polarity and delay remain unchanged.
- [x] Fixed-input replay is deterministic on each platform; cross-platform numeric tolerance is frozen in advance.
- [x] Hebbian-only, STDP-only and no-learning controls isolate the Hebbian contribution; no semantic-learning claim is made.
- [x] At least 10,000 fixed-seed updates remain finite and bounded.
- [x] No per-synapse snapshot DTO is introduced; graph-instance binding and strictly increasing step guards are verified; no M05 wire-format change.
- [x] Dedicated benchmark passes on Ubuntu 24.04 and Windows 2025 with fixture and final-state digests agreeing.
- [x] Exact-head Rust and Documentation CI pass on Ubuntu and Windows.
- [x] Read-only Implementation Verifier PASS and Implementation Gate ACCEPTED before merge.
- [x] PR merge is followed by main Rust CI, Documentation CI and Repository Backup PASS.

## 10. Tests and evidence

| Test ID / command | Test purpose | Expected result | Actual result / PASS-FAIL-NOT RUN | Environment / exact commit / evidence |
|---|---|---|---|---|
| Planning Gate accepted | ADR-022 / vectors / benchmark frozen | Exact-head CI and post-merge main CI/Backup PASS | ACCEPTED | PR #64 merged |
| cargo test --test hebbian --locked | HB-001..015 | 15 passed, 0 failed on Ubuntu and Windows | PASS | PR #65 exact head 0cff2d2; Rust CI #51339882736 |
| cargo bench --bench hebbian_baseline --locked | Nine frozen fixtures | All hashes, byte lengths, event counts, topology digests and final-state replay digests match on both platforms | PASS | PR #65 exact head 0cff2d2; Rust CI #51339882736; results docs/benchmarks/M06-002-hebbian-results-2026-12-23.md |

## 11. Manual reproduction (Owner-facing)

- Full prerequisites, versions, Repository, branch, working directory, exact commands, expected outputs and safe existing-clone handling are recorded in docs/verification/M06-002-hebbian.md; the initial red stage is retained as historical TDD evidence.
- Current implementation state: production engine, public API, HB-001..015 tests, benchmark harness and Rust CI invocation are implemented; 15 dedicated tests and all nine benchmark fixtures pass on Ubuntu/Windows at exact head 0cff2d2.

## 12. Risk and compatibility

- Public API/schema impact: accepted new independent Hebbian API (HebbianConfig, HebbianEngine, HebbianStepReport, HebbianWeightUpdate, HebbianUpdateReason); no snapshot DTO.
- Dependency impact: no new crate expected; any dependency requires a separate justification and review.
- Persistence/migration impact: no M05 wire-byte change; no per-synapse trace or snapshot DTO in this memoryless rule.
- Performance/resource impact: work is proportional to incoming excitatory edges of active targets; no global all-synapses scan.
- Security/privacy impact: no external input or network behavior; reject non-finite values and stale IDs.
- Rollback plan: remove the independent Hebbian module and exports through a normal revert PR; do not alter STDP behavior or persisted bytes.

## 13. Decision and authorization

- AI Technical Lead decision: ACCEPTED; Planning Gate and Implementation Gate recorded; implementation verified at exact head 0cff2d2.
- AI Verifier: PASS WITH DISCLOSED SAME-MODEL LIMITATION; docs/gates/M06-002_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-23.md.
- Owner authorization required? NO. Routine delegated implementation is authorized; PR #64 merge and post-merge Rust/Documentation/Backup PASS are verified.

## 14. Completion report

- Update only the M06 Hebbian feature row in docs/FEATURE_VERIFICATION_CATALOG.md.
- Update docs/verification/M06-002-hebbian.md.
- Changed paths: src/plasticity/hebbian.rs; public exports; tests/hebbian.rs; benches/hebbian_baseline.rs; Cargo.toml; .github/workflows/rust-ci.yml; M06-002 docs and gate records.
- Implementation code exact-head commit: 0cff2d2857590c7ea1a9851fdff0ed405072608b. Final pre-merge PR head: 17047a612f0f276c8024157a91cc2b04a67d9e78. Main merge commit: 7bc80723fa73a759939a13b06a79af277b91cb94.
- Tests run: HB-001..015 15/15 PASS on Ubuntu and Windows; workspace suite PASS; fmt and both Clippy profiles PASS; nine benchmark fixtures PASS with identical final-state digests across platforms (PR Rust #51341589025, PR Docs #51341589003; post-merge main Rust #51342672717, Docs #51342672589, Backup #51342672549).
- Known limitations: numeric association only; no semantic inference; no homeostasis/rule composition/audit log; benchmark timings are informational, not an SLA.
- Ledger/status files updated: YES (PROJECT_LEDGER.md and docs/FEATURE_VERIFICATION_CATALOG.md updated on planning branch).
- Gate review: Planning Gate ACCEPTED; Implementation Gate ACCEPTED; PR #65 squash-merged at 7bc80723fa73a759939a13b06a79af277b91cb94; post-merge Rust #51342672717, Documentation #51342672589 and Repository Backup #51342672549 all PASS.
- Workstream checkpoint updated and pushed: YES (refresh after final CI/PR metadata update).
- Exact last durable checkpoint commit: 17047a612f0f276c8024157a91cc2b04a67d9e78.
