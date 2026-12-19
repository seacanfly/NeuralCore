# M00 Repository Audit — 2026-12-20

> Historical point-in-time audit. Its main HEAD, workflow list and bundle statements describe the audit date only and are not the current live repository state. Use `PROJECT_LEDGER.md` and fetch the live GitHub main ref for current status. Owner routine Git/PR/backup operations are now delegated to AI under GOV-AUTONOMY-001.

## Scope

Read-only audit of the GitHub remote, `main` protection, GitHub Actions documentation CI, and the existing Git bundle. This report records observed state only; it does not mark M00 VERIFIED or ACCEPTED.

## Repository identity

- Repository: [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)
- Visibility: Private
- Default branch: `main`
- Audited main HEAD: `950b7b86bcab8355a5a98889af144c6af3604695`
- Local clone configuration on the owner's workstation (`origin`, local branch, dirty worktree): not inspected; status remains UNKNOWN.

## Main branch protection

The GitHub branch endpoint returned:

- `name: main`
- `protected: false`
- `protection.enabled: false`

Therefore, as of this audit, `main` is not protected by GitHub. The repository does not technically enforce PR-only changes, required status checks, force-push blocking, or branch-deletion blocking.

The Rulesets API returned HTTP 403 with the message: "Upgrade to GitHub Pro or make this repository public to enable this feature." GitHub's official documentation says protected branches and rulesets are available on GitHub Free for public repositories, and on GitHub Pro / Team / Enterprise for private repositories:

- [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Managing a branch protection rule](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/managing-a-branch-protection-rule)
- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)

### Owner decision — accepted

On 2026-12-20, the owner explicitly chose not to enable GitHub branch protection and to keep the repository Private. This is documented in [GOV-EXC-001](decisions/GOV-EXC-001-main-branch-protection-waiver.md). No plan upgrade or visibility change will be made. The decision accepts that GitHub does not technically block direct pushes, force pushes, or branch deletion. The compensating AI-managed branch → PR → exact-head CI → AI Verifier → AI Integrator merge workflow is mandatory.

## Documentation CI

- Workflow: `.github/workflows/docs-ci.yml`
- GitHub workflow state: `active`
- Trigger observed: `push` to `main`
- Run: [50513484944](https://github.com/seacanfly/NeuralCore/actions/runs/50513484944)
- Commit: `950b7b86bcab8355a5a98889af144c6af3604695`
- `Validate project specifications (ubuntu-latest)`: success
- `Validate project specifications (windows-latest)`: success

The workflow uses `permissions: contents: read`, `persist-credentials: false`, and an `actions/checkout` action pinned to a full commit SHA. Previous main and PR runs passed on Ubuntu and Windows. For each PR, the AI Integrator must query the current PR head SHA and verify all applicable workflow jobs for that exact SHA have completed successfully. Because the owner explicitly waived platform branch protection, GitHub does not enforce required status checks; exact-head verification is mandatory under GOV-AUTONOMY-001.

## Backup and restore

- Bundle: `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`
- SHA-256: `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11`
- Bundle ref: `refs/heads/main`
- Restored commit: `950b7b86bcab8355a5a98889af144c6af3604695`
- `git bundle verify`: passed.
- Restore clone: `git clone --branch main <bundle-path> <restore-dir>`: passed; required governance files were present.

The bundle has the `main` ref but no default HEAD symref. A plain `git clone <bundle-path>` may warn that the remote HEAD refers to a nonexistent ref; use the explicit `--branch main` option.

The Bundle described above is a historical recovery artifact only and must not be treated as a current-main backup after subsequent PR merges. Current backup automation is defined in `.github/workflows/repository-backup.yml`: on main pushes and weekly it creates a current-main Bundle, verifies it, restores into a clean directory, validates documentation and uploads a 90-day GitHub Actions artifact. The workflow's first post-merge run and its artifact must be checked before claiming current-main backup evidence. An Actions artifact is a separate recovery copy within GitHub, not an independent cross-provider/offline copy.

## M00 conclusion

M00 remains `IN_PROGRESS`, not `VERIFIED` and not `ACCEPTED`. The platform branch-protection criterion is satisfied by the explicitly approved owner exception GOV-EXC-001 and the documented AI-managed compensating workflow; GitHub still reports `protected: false`.

Completed evidence:
- GitHub remote exists and is Private.
- Documentation CI is active and passed on Ubuntu and Windows for the audited main commit.
- Git bundle integrity and explicit-branch restore passed.

Outstanding:
1. Complete the AI Verifier and AI Gate Manager M00 Gate Review under GOV-AUTONOMY-001.
2. Keep M01 LOCKED until AI Gate Manager records M00 ACCEPTED.

No Rust workspace, LIF implementation, neural graph, or learning feature is authorized by this audit.
