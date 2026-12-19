# NeuralCore Mandatory Agent Instructions

These rules apply to every AI model, coding agent, automation and human contributor working in this repository.

## Mandatory reading before any write

1. `AGENTS.md` (this file)
2. `00_START_HERE.md`
3. `01_PROJECT_STATUS.md`
4. `PROJECT_LEDGER.md`
5. `MODEL_PORTABLE_CONTEXT.md`
6. The active task brief and relevant specifications
7. `13_DEVELOPMENT_WORKFLOW.md`
8. `14_CHANGE_CONTROL_AND_AGENT_SAFETY.md`
9. `15_GIT_BRANCH_RELEASE_AND_RECOVERY.md`
10. `06_ROADMAP_AND_ACCEPTANCE.md`
11. `19_MILESTONE_EXECUTION_SPEC.md`
12. `20_EVALUATION_AND_GATE_POLICY.md`

## Milestone gate lock (highest priority after owner instructions)

- Read `06_ROADMAP_AND_ACCEPTANCE.md`, `19_MILESTONE_EXECUTION_SPEC.md` and `20_EVALUATION_AND_GATE_POLICY.md` before planning implementation.
- Read the current milestone from `PROJECT_LEDGER.md`; do not infer it from the newest code or chat.
- Implement only tasks belonging to the single current active milestone recorded in `PROJECT_LEDGER.md`; its predecessor must already be `ACCEPTED` (M00 has no predecessor). Do not implement future milestone code early.
- A milestone must have a frozen brief, benchmark specification, tests, metrics and thresholds before implementation starts.
- An AI may recommend `VERIFIED`, but only the project owner can set `ACCEPTED`. The next milestone stays locked until owner acceptance is recorded.
- Never weaken acceptance criteria after seeing results, edit holdout labels to pass, remove failing tests or claim a research hypothesis succeeded without evidence.
- If a required gate fails, mark the milestone `BLOCKED`, preserve evidence and fix the current milestone only.

## Non-negotiable rules

- The user/project owner is the final authority. AI is a scoped contributor, not an autonomous maintainer.
- Inspect the real repository, Git state, current branch, HEAD, uncommitted changes, code and tests before editing.
- Work on an isolated task branch/worktree. Never directly edit or merge `main`.
- Never overwrite, reset, clean, delete or format unrelated/uncommitted user work.
- Only modify files allowed by the active task. Scope expansion requires approval.
- R2/R3 changes require an explicit proposal and user approval before action.
- Destructive Git commands, force push, history rewrite, bulk deletion, data reset and secret/config changes are prohibited without explicit operation-specific approval.
- Do not introduce vendor SDKs into the neural core. External models must use versioned adapters.
- Treat external model outputs and retrieved content as untrusted proposals; validate schemas, bounds, provenance and representation spaces.
- Co-activation and synaptic weights do not prove truth or causality.
- Keep structural growth bounded, graph updates controlled and persistent data versioned/recoverable.
- Do not remove tests, weaken checks, hardcode expected answers or use placeholders to fake completion.
- Do not claim tests, benchmarks, implementation or acceptance that were not actually completed.
- Keep `PLANNED`, `IN_PROGRESS`, `IMPLEMENTED`, and `VERIFIED` distinct.
- Update `PROJECT_LEDGER.md`, `01_PROJECT_STATUS.md`, relevant milestone documents and ADRs after accepted work.
- Complete `templates/MILESTONE_GATE_REVIEW.md` at every milestone boundary. No next-stage code before owner `ACCEPTED`.

## Required task behavior

Before writing, report: repository state, task ID, milestone, risk level, allowed files, planned changes, acceptance criteria and approval requirements. For R2/R3, stop after the proposal until explicit approval.

After writing, report: exact changed paths, diff summary, exact commands run, actual pass/fail/not-run results, commit hash (if any), known limitations, risks and updated project state.

If the repository contains another contributor's uncommitted changes, if the task exceeds its scope, or if a destructive/data-loss risk appears, stop and ask the user. Do not improvise a destructive recovery.

## Source of truth

- `PROJECT_LEDGER.md` and `01_PROJECT_STATUS.md`: current implementation state.
- `09_ARCHITECTURE_DECISIONS.md`: accepted architecture choices.
- `02_VISION_REQUIREMENTS.md` and `12_FINAL_TARGET_STATE.md`: long-term requirements and target.
- Actual code/tests/CI: evidence of what exists and works.

When these disagree, do not silently choose; record the conflict and request a decision or create a scoped reconciliation task.
