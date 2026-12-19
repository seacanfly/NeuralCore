# GOV-EXC-001 — Owner waiver of GitHub main branch protection

- Decision ID: GOV-EXC-001
- Date: 2026-12-20
- Scope: `seacanfly/NeuralCore`, default branch `main`
- Decision authority: Project owner
- Status: **APPROVED BY OWNER**
- Related audit: [M00 Repository Audit](../M00_REPOSITORY_AUDIT_2026-12-20.md)

## Context

The GitHub API reports `protected: false` for `main`. Repository rulesets are not available under the repository's current Private-repository entitlement. Enabling those platform controls would require a plan or visibility change. The owner has explicitly stated:

> 不需要分支保護，按照你的方式操作就行。

## Decision

The project will **not enable GitHub branch protection or repository rulesets** at this time. The repository will remain Private. No plan upgrade or visibility change is authorized or required by this decision.

This is an explicit owner-approved exception to the platform-level branch-protection part of M00. It does not mean GitHub protects `main`, and it does not make the platform enforce PR-only changes, required status checks, force-push restrictions, or branch-deletion restrictions.

## Compensating workflow (mandatory)

1. Every AI or automated implementation task must use a dedicated task branch (and isolated worktree/clone where appropriate).
2. AI agents must not directly edit, commit to, push to, or merge `main`.
3. Every proposed change must be presented through a Pull Request. For local/offline work, provide a patch and complete review evidence instead.
4. The owner must inspect the complete diff and task scope before merging.
5. Applicable CI must complete successfully before a PR is merged. CI status is a manual merge condition, not a GitHub-enforced required check.
6. No auto-merge or automated main-branch writes are permitted.
7. Keep independent backups and verify restoration before milestone acceptance and before high-risk changes.
8. If a future owner decision enables branch protection, update this record and verify the actual GitHub API/UI state; do not infer activation from documentation.

## Consequences and accepted risks

- GitHub will technically permit direct pushes, force pushes and branch deletion subject to ordinary permissions.
- The manual workflow depends on the owner and all contributors following repository instructions. It is not equivalent to platform enforcement.
- This choice avoids changing repository privacy or paying for a feature the owner does not want.
- Other M00 controls (CI evidence, backup/recovery, project ledger, explicit owner Gate Review) remain applicable.

## M00 gate treatment

The branch-protection criterion is considered **satisfied by an owner-approved exception and documented compensating workflow**, not by an enabled GitHub setting. The actual platform state must continue to be reported as `protected: false`.

This exception does not waive the independent-backup and owner Gate Review requirements. M01 remains LOCKED until the remaining M00 criteria are verified and the owner records M00 as ACCEPTED.
