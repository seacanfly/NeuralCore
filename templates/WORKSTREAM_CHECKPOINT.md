# Workstream Checkpoint — <TASK-ID>

> 本檔是此 Task ID 唯一的持久化執行檢查點，不是功能進度表。請放在 \`workstreams/<TASK-ID>.md\`，並將此路徑加入 \`PROJECT_LEDGER.md\`。
> 每次重要工作切片、測試、push、PR／CI／Gate 變化後更新；已提交還不等於已 push。

## 1. Identity and live refs

- Handoff protocol version: 1.0
- Task lease ref: locks/<TASK-ID>
- Current lease holder/provider/expiry (UTC): none / none / none
- Task ID:
- Execution status: ACTIVE / BLOCKED / PAUSED / COMPLETE
- Last updated (UTC):
- Owner-approved scope / allowed paths:
- Task Brief:
- Related ADR / frozen test vectors:
- Required dependency Gates:

## 2. GitHub state (must be freshly inspected)

- Repository:
- Live main SHA and observed time:
- Task branch:
- Task branch live HEAD:
- PR URL / number:
- PR base SHA:
- Compare against live main: ahead / behind:
- PR mergeable:
- Last durable checkpoint commit:
- Last push time:
- Local worktree availability: AVAILABLE / UNAVAILABLE / UNKNOWN
- Local working tree: CLEAN / DIRTY / UNKNOWN
- Uncommitted files or diff location (if known):

## 3. Scope and invariants

- Objective:
- Included:
- Explicitly excluded:
- Do not change:
- Risks and reserved actions:

## 4. Completed work (verified facts only)

| Item | Commit / file | Verification | Result |
|---|---|---|---|

## 5. Current work in progress

- Last completed logical slice:
- Current operation:
- Is an operation potentially still running?:
- Known partial/uncommitted state:
- What must be inspected before retrying:

## 6. Tests and CI evidence

| Exact command / workflow | Commit SHA | Environment | Result | Evidence |
|---|---|---|---|---|

Do not record queued, in-progress or unexecuted checks as PASS.

## 7. Specification / integration blockers

- Frozen specification conflicts:
- Branch divergence / merge conflicts:
- Missing test assertions:
- Missing benchmark metadata:
- Unresolved verifier comments:
- Explicitly blocked actions:

## 8. Next single allowed action

Write exactly one safe next action. Include the branch, file, or GitHub object it applies to and the expected observable result.

## 9. Explicitly forbidden next actions

List any action that must not be taken until the blocker is resolved. Include destructive Git operations, scope expansion, unapproved spec changes, and unverified merges where applicable.

## 10. Recovery integrity

- [ ] Current main and task branch were read from live GitHub, not inferred from chat.
- [ ] The recorded checkpoint commit exists on the task branch.
- [ ] All completed commits needed for recovery are pushed.
- [ ] Uncommitted work is explicitly marked CLEAN, DIRTY, or UNKNOWN.
- [ ] Exact-head CI is linked to the exact SHA.
- [ ] Last tool/API timeout was reconciled against remote state before retry.
- [ ] Next action is safe, single and within the frozen task scope.
- [ ] Feature status remains solely in FEATURE_VERIFICATION_CATALOG.md.
