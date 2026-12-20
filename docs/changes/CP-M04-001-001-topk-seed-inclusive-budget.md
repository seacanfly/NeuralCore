# Change Proposal CP-M04-001-001 — Clarify seed-inclusive Top-K fixture

- Status: APPROVED — separate read-only Verifier PASS (see `docs/gates/M04_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-20.md`)
- Date: 2026-12-20
- Scope: M04-001 frozen reference-vector clarification only
- Affected baseline: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0
- Proposed successor: `docs/benchmarks/M04-001-sparse-activation-reference-vectors-v1.1.md`
- Implementation currently under verification: `feat/M04-001-sparse-activation` first slice, synchronized on `recovery/M04-001-final-verification-ready`

## 1. Problem

The frozen v1.0.0 Top-K fixture says K=2 and global activation budget=2, while the same document's canonical rule and the M04 Task Brief explicitly state that accepted seeds consume the global activation budget. The fixture also labels the lower-ranked candidates as `Budget-truncated`, although Top-K rejects them before the global budget is exhausted.

The implementation test `top_k_uses_score_then_neuron_id_and_seed_counts_in_global_budget` intentionally exercises one seed plus two selected targets, sets total budget=3, and expects the lower-ranked candidates to be `PolicyRejected`. A separate test `global_activation_budget_includes_seed_and_traces_excess_candidate` covers true global-budget truncation.

## 2. Proposed normative clarification

1. Keep the canonical rule unchanged: accepted seeds count toward `max_total_activations`.
2. Keep Top-K selection as an independent per-region policy: rank at most K candidates by descending score, then ascending NeuronId. After selection, accepted candidates are scheduled in ascending NeuronId order as required by ADR-016.
3. Set the Top-K fixture's total global budget to 3: one seed plus two selected candidates.
4. Expected decisions: seed/A/B are `Activated`; C/D are `PolicyRejected` because they are outside the Top-K selection. They are not `BudgetTruncated`.
5. Include `PolicyRejected` in the v1.1 trace decision list and preserve a stable `policy_rejected` reason code so the vector's expected trace decisions are representable.
6. Keep true global-budget truncation in the dedicated section 6 fixture.
7. Preserve v1.0.0 unchanged as the historical pre-implementation frozen artifact. The proposed v1.1.0 is a versioned successor and must not overwrite it.

## 3. Why this is not a post-result threshold change

This proposal does not lower an acceptance threshold, remove a test, change algorithm behavior, or weaken a budget. It makes the fixture consistent with two already-explicit v1.0 rules: seeds count toward the global budget, and Top-K rejection is distinct from budget truncation. The implementation test and the dedicated global-budget test already exercise these two separate behaviors.

## 4. Compatibility and scope

- No public API change.
- No algorithm or runtime behavior change.
- No third-party dependency.
- No change to M00–M03 behavior.
- Only the Top-K fixture's accounting and expected decision labels are clarified.
- v1.0.0 remains immutable and traceable.

## 5. Required verification before approval

- Independent Verifier confirms this proposal follows ADR-016, Task Brief and the unchanged v1.0 canonical rules.
- Targeted Top-K and global-budget integration tests pass.
- Full workspace Rust CI and Documentation CI pass on the exact synchronized head for Ubuntu and Windows.
- Fresh-checkout repeat uses the exact same head SHA.
- The Verifier records PASS/FAIL and any remaining limitations. Until then this proposal and v1.1.0 remain proposed, not frozen.
