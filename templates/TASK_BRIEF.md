# Task Brief

- Task ID: `NC-YYYY-NNN`
- Owner:
- Assigned AI/tool:
- Created / updated:
- Milestone: `Mxx`
- Risk level: `R0 | R1 | R2 | R3`
- Status: `PROPOSED | APPROVED | IN_PROGRESS | BLOCKED | IMPLEMENTED | VERIFIED | ACCEPTED`
- Baseline branch and commit:
- Working branch/worktree:
- Unique durable workstream checkpoint path: `workstreams/<TASK-ID>.md`
- Last pushed checkpoint commit:

## 1. Problem
Describe the observed problem or unmet requirement. Link requirement IDs and source evidence.

## 2. Objective
Describe one measurable outcome. Do not combine unrelated goals.

## 3. Scope
### Allowed paths
- `...`

### Explicitly out of scope
- `...`

## 4. Pre-conditions
- Required dependency capabilities and their Gate states:
- Confirm dependency/Gate state from the canonical feature catalog and live GitHub evidence.
- Create and push the initial workstream checkpoint before substantive implementation.
- Required ADRs/specifications:
- Required fixtures/data:
- Required benchmark specification:

## 5. Owner-facing feature explanation (plain language)
- The only progress row lives in `docs/FEATURE_VERIFICATION_CATALOG.md` (never create a second table in README or other docs).
- Complete self-contained operation guide path under `docs/verification/`:
- What problem does this solve?
- Why is it needed?
- What can the Owner observe when it works?
- What is explicitly not included?

## 6. Test-first plan (freeze before implementation)
| Test ID | Test name / path | Input / fixture | Why this test exists (failure it catches) | Expected result | Exact command |
|---|---|---|---|---|---|
| T-01 | | | | | |

- TDD sequence for first vertical slice: RED command/result → GREEN implementation → REFACTOR regression.
- Research spike exception? YES / NO; if YES, state why, where isolated, and what freezes production tests afterward.

## 7. Required implementation
1. ...

## 8. Acceptance criteria (freeze before implementation)
- [ ] ...

## 9. Tests and evidence
| Test ID / command | Test purpose | Expected result | Actual result / PASS-FAIL-NOT RUN | Environment / exact commit / evidence |
|---|---|---|---|---|
| | | | NOT RUN | |

## 10. Manual reproduction (Owner-facing)
- Full prerequisites, versions, branch, working directory, all commands, test purposes, expected output and exit codes must live in the linked self-contained operation guide; do not split prerequisites across documents.
- Operation guide link:
- Branch / checkout command:
- Prerequisites:
- Tool versions:
- Exact commands in order:
- Expected output and exit codes:
- If no direct CLI/UI path exists, what Demo/example/test harness is provided?

## 11. Risk and compatibility
- Public API/schema impact:
- Dependency impact:
- Persistence/migration impact:
- Performance/resource impact:
- Security/privacy impact:
- Rollback plan:

## 12. Decision and authorization
- AI Technical Lead decision (routine delegated work): ACCEPTED / REJECTED / REVISED / BLOCKED
- AI Verifier: PASS / FAIL / BLOCKED
- Owner authorization required? YES / NO
- If YES, identify the exact reserved action under GOV-AUTONOMY-001 and record operation-specific authorization; otherwise AI proceeds without Owner review or merge approval.

## 13. Completion report
- Update the one affected row in `docs/FEATURE_VERIFICATION_CATALOG.md`.
- Update the linked self-contained test operation guide.
- Do not duplicate feature status tables in README, Ledger, Status, Roadmap, Task Brief, PR or report.
- Changed paths:
- Commit hash:
- Tests run and results:
- Known limitations:
- Ledger/status files updated: YES / NO
- Gate review required: YES / NO
- Workstream checkpoint updated and pushed: YES / NO
- Exact last durable checkpoint commit:
