# M06-003 — Activity Homeostasis, Rule Composition and Bounded Learning Event Log

- Task ID: M06-003
- Owner: NeuralCore Owner (daily execution delegated to AI)
- Assigned AI/tool: AI Technical Lead / Implementer / Verifier / Gate Manager
- Created / updated: 2026-12-23
- Milestone: M06 — Fixed-Topology Synaptic Plasticity
- Risk level: R2
- Status: IN_PROGRESS (planning investigation only; Planning Gate not accepted; no implementation authorized)
- Baseline branch and commit: main @ 11fced10239a3400cbcb4f81d6c49cd5e9b258fd
- Working branch/worktree: docs/M06-003-post-merge-checkpoint (remote branch; no local worktree)
- PR #66: merged at fdfe3121d3de030ca379edf562bb4ad24ecc3079 (initial M06-003 planning baseline).
- Unique durable workstream checkpoint path: workstreams/M06-003.md
- PR #66 planning baseline merge: fdfe3121d3de030ca379edf562bb4ad24ecc3079.
- PR #67: merged at 11fced10239a3400cbcb4f81d6c49cd5e9b258fd (ADR-023 proposal and persistence investigation).
- Last pushed planning checkpoint: 907e81374bfd552f857f548fa1b325754b92df15; merged into main by PR #67.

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

The following are proposals to evaluate, not accepted decisions:

1. **Homeostasis policy:** measure firing rate over a deterministic fixed-length window and apply bounded multiplicative scaling to incoming excitatory weights of each member of a fixed neuron population. Compare this with intrinsic-threshold adaptation before choosing.
2. **Candidate update formula:** (r_i = n_i/W), (f_i = operatorname{clamp}(1 + \eta_h(r^* - r_i), f_{min}, f_{max})), and (w' = operatorname{clamp}(f_i w, w_{min}, w_{max})). Freeze all constants, clamping and zero-rate semantics in ADR-023 only after reference calculations.
3. **Composition order proposal:** STDP → Hebbian → Homeostasis at each simulation step, with homeostasis applying only at a completed activity-window boundary. The order must be confirmed against current engine state/step guards.
4. **Failure semantics:** decide whether composition is one cross-rule transaction or an explicitly ordered series of individually atomic commits. If partial commits are possible, the returned error and audit log must enumerate committed rules and changed weights.
5. **Bounded event log:** propose a fixed-capacity ring buffer; on overflow evict the oldest record, increment a monotonic dropped count and preserve monotonic sequence numbers. Decide whether the log is persisted or only snapshotted as a companion state object.
6. **State recovery:** inspect M05 GraphSnapshot and M06-001 StdpSnapshot contracts. Homeostasis window counters and log sequence/retained records must not silently reset on restore. Do not modify M05 wire bytes without a separate accepted compatibility decision.
7. **Population contract:** current graph API does not expose a canonical complete neuron enumeration. Decide whether the engine accepts a caller-supplied immutable neuron ID set or whether a narrowly scoped graph enumeration API is justified.
8. **Ablation:** freeze explicit STDP-only, Hebbian-only, Homeostasis-only and Combined modes with all inactive rules guaranteed not to mutate weights or hidden state.

## 7. Proposed reference-vector coverage (IDs not frozen)

Candidate HC-001..HC-018 vectors should cover config validation; exact-target-rate no-op; above-target depression; below-target potentiation; inhibitory exclusion; fixed-window boundary timing; counter reset; empty/invalid population; graph binding/stale IDs; deterministic STDP→Hebbian→Homeostasis order; multiple rules changing the same edge; typed event reasons; ring-buffer eviction/drop count; snapshot/restore mid-window equivalence; four ablation modes; 10,000-step bounded stability; explicit partial-failure semantics (if selected); and deterministic replay.

Exact formulas, values, tolerances, event counts and final test IDs remain UNFROZEN until ADR-023 and the reference vectors are accepted.

## 8. Planning Gate acceptance

- [ ] Homeostasis control variable, window/EMA semantics, formula, parameters, clamping, target-rate interpretation and population contract frozen in ADR-023.
- [ ] Rule order and same-step/window-boundary semantics frozen with exact before/after examples.
- [ ] Cross-rule failure/atomicity semantics frozen; no silent partial commit.
- [ ] Bounded event-log schema, capacity, eviction, dropped count, sequence overflow and snapshot/restore behavior frozen.
- [ ] M05 persistence compatibility decision documented; no wire-format change without migration tests.
- [ ] HC reference vectors and numeric tolerances frozen.
- [ ] Deterministic benchmark fixture sizes, activity generation, event counts, hashes and throughput measurements frozen.
- [ ] Four ablation modes have independent reference scenarios and expected outputs.
- [ ] Self-contained verification guide and unique checkpoint complete.
- [ ] Read-only Planning Verifier PASS; Planning Gate ACCEPTED.
- [ ] Exact-head Documentation CI and any applicable Rust CI pass before implementation branch is marked ready.

## 9. Implementation acceptance criteria (future; not authorized yet)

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

No M06-003 production code or executable vectors exist yet. Planning evidence is being assembled from the accepted roadmap, current graph API, M06-001 STDP and M06-002 Hebbian implementations, and M05 persistence contracts. Do not report this task as implemented or tested.

## 11. Manual reproduction (Owner-facing)

After Planning Gate acceptance and implementation, the Owner should be able to run the exact commands in docs/verification/M06-003-homeostasis-composition-audit.md. That guide does not exist yet and is a Planning Gate deliverable.

## 12. Risk and compatibility

- Homeostasis may destabilize or oscillate if target rates, window length or scaling gain are poorly selected; freeze analytic examples and long-run controls before implementation.
- Rule composition may create order-dependent changes; make order explicit and test overlapping updates to the same synapse.
- A bounded log can lose history; eviction and dropped count must be observable and snapshot semantics explicit.
- Mid-window restore must not silently reset rate counters.
- No unreviewed M05 wire-format change; any migration requires its own ADR and fixture matrix.
- Same-model verifier limitation must be disclosed if no independent second-agent runtime is available.

## 13. Decision and authorization

- Planning Gate: NOT ACCEPTED.
- Production implementation authorization: NOT GRANTED.
- Current authorization: inspect contracts, write ADR-023, reference vectors, benchmark specification and verification guide; no production source changes.
- Owner approval required? NO for routine planning within the M06 roadmap; no external service, billing, credential or irreversible action is involved.

## 14. Completion report

- Planning Gate: pending.
- Implementation Gate: not applicable.
- Production code: none.
- Tests: none; not run.
- Next single allowed action: inspect M05 snapshot and M06-001/M06-002 engine state/step contracts, then draft ADR-023 decision options with explicit trade-offs.
