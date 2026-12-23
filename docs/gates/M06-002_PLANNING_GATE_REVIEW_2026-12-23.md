# M06-002 Planning Gate Review — 2026-12-23

- Task ID: M06-002 — Deterministic Hebbian Association Rule.
- Risk: R2.
- Planning branch: plan/M06-002-hebbian-association.
- Baseline main: 327d6e275e76b714b71babdeb57d242da101ca01.
- Planning PR: #64 (Draft; exact-head CI must pass before merge).
- Planning decision: ACCEPTED.
- AI Verifier: PASS WITH PROCESS LIMITATION (same-model read-only review; no independent second agent was available; see docs/gates/M06-002_PLANNING_VERIFIER_REVIEW_2026-12-23.md).
- Implementation Gate: NOT RUN; implementation has not started.
- Implementation authorization: GRANTED only after PR #64 is merged and post-merge Rust CI, Documentation CI and Repository Backup all PASS. Do not start production source changes before those conditions.

## 1. Required dependencies

| Dependency | Evidence | Status |
|---|---|---|
| M03 sparse graph / event scheduler | M03 planning and implementation gates accepted; merged | ACCEPTED |
| M05 aggregate persistence/recovery/migration | M05 Aggregate Gate; PR #61 merged | ACCEPTED |
| M06-001 deterministic STDP | PR #63 merged at 327d6e275e76b714b71babdeb57d242da101ca01; final-head and post-merge Rust/Docs/Backup PASS | ACCEPTED |

M06-003 homeostasis, rule composition and bounded learning-event audit are explicitly separate and remain unfinished.

## 2. Accepted learning semantics

The accepted M06-002 rule is a deterministic binary Oja-style update for existing excitatory synapses only.

Normalize each weight by configured maximum: u = w / w_max.

For same-step binary presynaptic activity x and postsynaptic activity y:

\[
u' = u + \eta y(x-yu)
\]

with x,y ∈ {0,1}, 0 < eta <= 1, 0 <= u <= 1, and finite w_max > 0.

Consequences:
- Source and target both spike: weight strengthens toward w_max.
- Target spikes without this source: that incoming excitatory weight decays by (1-eta).
- Source-only or unrelated activity: no update.
- Inhibitory synapses: never updated by this rule.
- Reciprocal directed edges both qualify if both endpoints spike, but only pre-existing edges are considered; no edge is synthesized.
- Self-loop follows the same binary rule.
- Work is proportional to incoming excitatory edges of active targets; no global all-graph scan or population L1 budget.
- All candidate weights are bounded and computed before one atomic graph batch.
- No per-synapse trace or snapshot DTO; engine keeps only in-memory graph identity and last-step guards.
- Hebbian and STDP composition order remains M06-003 scope.

## 3. Public API and report contract

Accepted candidate public API:
- HebbianConfig { eta, w_max_na }.
- HebbianEngine::new, set_enabled, and process_step(graph, step, spikes).
- HebbianStepReport reports step, enabled state, spike count, visited incoming excitatory edge count, potentiation/depression counts and changed weight records.
- Each changed record includes SynapseId, old/new/delta weight and reason CoActivityPotentiation or PostOnlyDepression.
- Only changed weights are reported; records are SynapseId-ordered; report counts reconcile exactly to records.
- Disabled successful step has zero visited edges and no updates, while still enforcing graph identity and step ordering.
- Any error leaves graph weights and engine bookkeeping unchanged.

## 4. Frozen planning deliverables

| Artifact | Frozen contract |
|---|---|
| tasks/M06-002-hebbian-association.md | READY task brief; implementation remains gated as above |
| docs/decisions/ADR-022-hebbian-association-semantics.md | ACCEPTED |
| docs/benchmarks/M06-002-hebbian-reference-vectors.md | Version 1.0.0; HB-001..015 |
| docs/benchmarks/M06-002-hebbian-benchmark.md | Version 1.0.0; 9 fixtures, canonical serialization and SHA-256 hashes |
| docs/verification/M06-002-hebbian.md | Owner guide; planning-only until implementation merge |
| docs/gates/M06-002_PLANNING_VERIFIER_REVIEW_2026-12-23.md | PASS WITH PROCESS LIMITATION |
| workstreams/M06-002.md | Unique durable checkpoint |
| docs/FEATURE_VERIFICATION_CATALOG.md | Sole feature status row updated |
| PROJECT_LEDGER.md | Engineering state and active task pointer updated |

The benchmark fixture generator uses a fixed 64-bit integer mixer, a canonical UTF-8/LF serialization and SHA-256. All nine fixture hashes, input byte lengths, spike counts, co-active edge events and post-only edge updates are frozen. The Rust benchmark implementation must reproduce them exactly before any performance claim.

## 5. Verification review

- Mathematical bounds were checked by exhaustive binary activity case analysis:
  - y=0 -> u'=u.
  - y=1,x=1 -> u'=(1-eta)u+eta.
  - y=1,x=0 -> u'=(1-eta)u.
  Each result remains in [0,1] for the accepted eta interval.
- Graph API inspection confirmed incoming_synapses, crate-visible graph identity token and atomic update_synapse_weights_atomic are available without changing M03 topology semantics.
- Existing StdpEngine provides a proven transaction pattern: validate, compute temporary candidate state, apply one atomic batch, then commit engine bookkeeping.
- Test vectors cover positive association, source-only/target-only controls, directed-edge existence, self-loop, inhibitory exclusion, soft saturation, report reasons/counts, transactionality, step guards, enable/disable, replay, STDP/no-learning ablations and 10,000-step stability.
- The nine benchmark fixtures cover 1k/10k/100k synapses and fan-in 10/10/100 at 1%, 10% and 50% activity.
- No production source was modified in the planning PR.
- No semantic truth, causal inference or biological-validity claim is made.

## 6. Exact-head CI and merge conditions

PR #64 must remain Draft until:
1. Latest PR head SHA is freshly read from GitHub.
2. Rust CI passes on Ubuntu 24.04 and Windows 2025 for that exact head.
3. Documentation CI passes on Ubuntu and Windows for that exact head.
4. PR is confirmed mergeable and its head SHA has not changed since the checks.
5. PR is marked Ready and squash-merged using the exact tested head SHA.

After merge:
- Verify main branch points to the squash merge commit.
- Verify main Rust CI and Documentation CI both PASS on Ubuntu/Windows.
- Verify Repository Backup PASS and its artifact is successfully created, verified and restored.
- Only then create the implementation branch feat/M06-002-hebbian-association from the live main and begin TDD. Start with failing HB-001/002/003 tests; no implementation before the Planning Gate and merge conditions are met.

## 7. Known limitations and explicit exclusions

- This verifier pass is not an independent second-agent review; the limitation is disclosed rather than hidden.
- The rule only encodes binary same-step association. It does not prove meaning, truth, causality or useful knowledge.
- Inhibitory plasticity is excluded.
- No global incoming-weight budget, homeostasis, reward learning, structural plasticity, rule composition, learning-event audit or M05 wire-format change.
- No M06-002 runtime tests have been run because implementation does not yet exist.
- M06 and FR-005 remain PARTIAL until M06-002 and M06-003 are independently implemented and accepted.

## 8. Final decision

Planning Gate: ACCEPTED for M06-002 only.

Production implementation is authorized only after the exact-head PR #64 CI and post-merge main Rust/Documentation/Backup conditions in §6 are all verified PASS. M06-002 implementation and Implementation Gate remain NOT STARTED.
