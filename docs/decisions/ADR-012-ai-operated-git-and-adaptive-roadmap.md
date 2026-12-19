# ADR-012 — AI-operated Git lifecycle and outcome-driven adaptive roadmap

- Status: Accepted under the owner's standing delegation
- Date: 2026-12-20
- Scope: NeuralCore repository maintenance, engineering workflow, milestones M00–M17 and future replanning

## Context

The owner wants AI to perform all routine Git/GitHub maintenance and development integration. The owner does not want to review source diffs, click merge buttons, perform backup commands or approve routine technical choices. The owner-facing deliverable is an accurate report of implementation progress, features, test content/method/results, evidence, manual validation steps and remaining risks.

The fixed M00–M17 linear plan is a useful initial decomposition but should not become a constraint when evidence shows a different order, parallel workstream or technical method is more effective. The ultimate project outcomes remain binding.

## Decisions

1. AI is delegated routine repository operations end-to-end: inspect, fetch, branch/worktree, commit, push task branches, PR creation/update, exact-head CI inspection, conflict resolution, AI review, merge, tag/release preparation within approved release boundaries, backup, restore drill, ledger and branch maintenance.
2. Continue to use task branch → PR → exact-head CI → independent AI Verifier → AI Integrator merge. The owner does not review code or approve normal PRs. AI must never write directly to main, even though platform branch protection is waived.
3. AI Verifier and AI Gate Manager may independently verify and accept work/milestones only when all frozen mandatory criteria pass. Missing evidence, unrun required tests or unresolved Critical/High risks block acceptance.
4. AI Technical Lead may re-sequence, split, combine, parallelize, replace implementation methods and revise milestone decomposition while preserving every approved FR/FTS/NFR outcome. Planning IDs are organizational aids, not immutable waterfall constraints.
5. Dependencies, not ordinal milestone numbers, determine unlocks. Independent tracks can proceed in isolated branches/worktrees; one AI Integrator controls mainline integration.
6. The owner-facing report prioritizes implemented capability, status, exact test methods and results, reproducible evidence, manual validation instructions and known limitations. Source-code review detail is secondary and never a routine owner obligation.
7. Owner approval remains required only for the reserved high-impact actions already listed in GOV-AUTONOMY-001, including changing the ultimate objective, public publication/visibility, access/credentials, billing, legal/licensing, irreversible destruction of unique data/backups, shared history rewrite and external real-world side effects.

## Consequences

- Remove stale owner-review/owner-merge/owner-Gate-signoff language from lower-level documents and templates.
- Replace strict linear-only sequencing with an evidence-backed dependency DAG.
- Maintain 23_REQUIREMENTS_TRACEABILITY_MATRIX.md as the source for FR/FTS/module/test/Gate coverage.
- Routine Git operations and technical planning do not interrupt the owner for approval.
- The GitHub platform remains protected: false per GOV-EXC-001; AI process controls are mandatory but are not represented as platform enforcement.
- Backups and restores remain AI responsibilities; any inaccessible owner-controlled/off-device storage limitation is explicitly reported as PENDING rather than shifted silently to the owner.

## Consequences / boundaries

This ADR does not grant authority to change repository visibility, account permissions, credentials, billing, licenses or publicly publish private project materials. It also does not authorize destructive shared-history rewrites or deletion of unique recovery data. Such operations remain owner-reserved.
