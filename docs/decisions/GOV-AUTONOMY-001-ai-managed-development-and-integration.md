# GOV-AUTONOMY-001 — Delegation of development and integration authority to AI

- Decision ID: GOV-AUTONOMY-001
- Date: 2026-12-20
- Scope: NeuralCore repository, all milestones M00–M17
- Decision authority: Project owner
- Status: **APPROVED BY OWNER**

## 1. Owner instruction

The owner has delegated routine project execution to AI and does not want to review source-code diffs or approve individual PR merges. The owner primarily wants transparent reports of what has actually been implemented, current milestone/progress, test methods and datasets, exact commands/environments, actual outcomes, regressions and remaining risks. This is a standing delegation, not a request for per-task approval.

## 2. Authority delegated to AI

Within the accepted final project goal and safety boundaries, AI agents are delegated end-to-end routine execution authority: plan and re-plan architecture, algorithms, tasks and dependency-based milestones; select technologies and dependencies after due diligence; implement, refactor, test, benchmark and document; perform all routine Git/GitHub operations (inspect/fetch, branch/worktree, commit, push task branches, PR create/update, CI inspection, conflict resolution, AI verification, PR merge, tags, changelog, routine branch cleanup); create and verify backups and restore drills; complete Gate Reviews; mark work/milestones VERIFIED/ACCEPTED when every mandatory criterion is objectively met; update the ledger and progress. The owner does not need to run Git commands, review diffs, press Merge or sign routine Gate decisions.

The owner does not need to inspect code or press a merge/accept button for routine work.

## 3. AI roles and separation of duties

- **AI Technical Lead:** task decomposition, implementation choices, ADRs and architecture consistency.
- **AI Implementer:** code, tests and documentation.
- **AI Verifier:** independently checks the frozen brief, complete diff, test adequacy, failure paths, security findings and acceptance evidence. Prefer a separate agent/model; otherwise run a separate evidence-based verification pass.
- **AI Integrator:** checks the exact PR head SHA, CI jobs and verifier result, then merges when all conditions pass.
- **AI Gate Manager:** evaluates milestone criteria, records ACCEPTED or BLOCKED, and unlocks the next milestone only on a pass.

No implementation agent may substitute narrative assertions for test evidence. If independent verification cannot be performed or evidence is inaccessible, the change remains unmerged or the milestone remains BLOCKED.

## 4. Mandatory PR merge conditions

A PR may be merged by AI without human review only when all applicable conditions pass:

1. It targets the current default branch and is tied to a recorded task and active milestone.
2. The PR head has not changed since validation; the integrator uses the exact expected head SHA.
3. The complete diff and changed-file list have been inspected by AI for scope, accidental edits, secrets, generated files, destructive changes and compatibility impact.
4. All applicable CI jobs for that exact head SHA have completed successfully. With platform branch protection waived under GOV-EXC-001, this is manually verified evidence, not a GitHub-enforced required check.
5. Relevant local tests, static analysis, format/lint, unit/integration/property/regression/security tests and benchmarks have been run as required. A mandatory test marked NOT RUN blocks merge.
6. The AI Verifier records PASS with evidence and no unresolved Critical/High issue.
7. The PR has an implementation report, test results, risk/rollback notes and synchronized project status.
8. The merge uses the normal PR merge API; no direct write to `main`, force push, history rewrite or auto-merge bypass.

If any condition fails, AI must not merge. It fixes the task or records BLOCKED. PRs are an audit/integration mechanism, not a human-approval queue.

## 5. Milestone acceptance and progression

The final requirements, frozen per-capability datasets/thresholds, benchmark definitions and safety invariants remain binding. M00–M17 are planning identifiers, not an immutable waterfall order. AI Technical Lead may split, combine, reorder or parallelize independent work while preserving the full FR/FTS/NFR coverage and dependency Gates. Dependencies, not ordinal numbering, determine when work can start.

AI Gate Manager may mark a milestone `ACCEPTED` without human sign-off only when every mandatory criterion in `19_MILESTONE_EXECUTION_SPEC.md` passes; required tests/benchmarks are reproducible and attached to the Gate Review; AI Verifier confirms the evidence independently; no mandatory failure or Critical/High blocker remains; and ledger/status files record the evidence commit and decision.

A failed or unavailable check means `BLOCKED` or `IN_PROGRESS`, never ACCEPTED. Thresholds may not be weakened after results are observed. Passing a capability Gate automatically authorizes AI to begin work that depends on it; independent workstreams need not wait for unrelated Gates. No additional user confirmation is required.

## 6. Boundaries retained by the owner

This delegation does not authorize AI to change the ultimate project objective or silently remove core requirements; change repository visibility, ownership, billing or paid subscriptions; expose/rotate/transmit credentials, signing keys or private user data; perform irreversible bulk deletion, overwrite irreplaceable data, destroy unique backups or rewrite shared Git history; publish private materials, change licensing, enter legal agreements, or deploy externally with real-world side effects outside an approved release plan.

For these exceptional actions, preserve state, explain the specific risk and request operation-specific authorization. Routine technical decisions, R2 architecture proposals, dependency choices and reversible code changes do not require per-task owner approval; AI decides and documents them within the approved objectives.

## 7. Main branch and repository protection exception

GOV-EXC-001 remains in force: GitHub branch protection/rulesets are not enabled and `main` remains technically unprotected. The compensating control is AI-managed: task branch → PR → exact-SHA CI → AI verification → AI integration/merge. This does not claim platform enforcement. AI must never directly write to `main`.

## 8. User-facing reporting contract

Owner-facing reports prioritize: (1) current progress; (2) completed and actually working features; (3) test content, purpose, exact methods/commands, datasets/checksums, seeds, OS/toolchain/hardware; (4) actual results (pass/fail/blocked/not-run, exit codes, benchmark values and evidence links); (5) concise hands-on validation steps with expected results when a real device/GUI/environment check is needed; and (6) risks, limitations and next actions.

Do not require the owner to inspect diffs, choose routine technical options, approve PRs or sign Gate Reviews. Provide links/commits for traceability, but keep code-review detail secondary unless requested.

The owner may change or revoke this delegation at any time. Until then, it is the standing operating policy for NeuralCore.
