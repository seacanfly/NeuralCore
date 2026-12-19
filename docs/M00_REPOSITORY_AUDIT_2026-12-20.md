# M00 Repository Audit — 2026-12-20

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

On 2026-12-20, the owner explicitly chose not to enable GitHub branch protection and to keep the repository Private. This is documented in [GOV-EXC-001](decisions/GOV-EXC-001-main-branch-protection-waiver.md). No plan upgrade or visibility change will be made. The decision accepts that GitHub does not technically block direct pushes, force pushes, or branch deletion. The compensating manual branch → PR → CI → owner review → manual merge workflow is mandatory.

## Documentation CI

- Workflow: `.github/workflows/docs-ci.yml`
- GitHub workflow state: `active`
- Trigger observed: `push` to `main`
- Run: [50513484944](https://github.com/seacanfly/NeuralCore/actions/runs/50513484944)
- Commit: `950b7b86bcab8355a5a98889af144c6af3604695`
- `Validate project specifications (ubuntu-latest)`: success
- `Validate project specifications (windows-latest)`: success

The workflow uses `permissions: contents: read`, `persist-credentials: false`, and an `actions/checkout` action pinned to a full commit SHA. The main push run and the repository-audit pull-request run both passed on Ubuntu and Windows. The PR run [50515593449](https://github.com/seacanfly/NeuralCore/actions/runs/50515593449) passed on commit `d6adab3cb46b35e97903e551a28734afe71b9b45`. The latest PR validation is [50516676065](https://github.com/seacanfly/NeuralCore/actions/runs/50516676065), on commit `14ae7c308a55abf4748062e663222f35facfd91d`; both Ubuntu and Windows jobs passed. Because the owner explicitly waived platform branch protection, the checks are not enforced as required status checks; the owner must manually confirm CI success before merging.

## Backup and restore

- Bundle: `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`
- SHA-256: `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11`
- Bundle ref: `refs/heads/main`
- Restored commit: `950b7b86bcab8355a5a98889af144c6af3604695`
- `git bundle verify`: passed.
- Restore clone: `git clone --branch main <bundle-path> <restore-dir>`: passed; required governance files were present.

The bundle has the `main` ref but no default HEAD symref. A plain `git clone <bundle-path>` may warn that the remote HEAD refers to a nonexistent ref; use the explicit `--branch main` option.

The bundle is available in the current execution environment and matches the audited remote commit. The owner's off-device copy and restore drill are not verified. The owner must download and store it outside this environment (for example, on an independently controlled device or backup account) before this gate is considered complete.

## M00 conclusion

M00 remains `IN_PROGRESS`, not `VERIFIED` and not `ACCEPTED`. The platform branch-protection criterion is satisfied by the explicitly approved owner exception GOV-EXC-001 and the documented manual compensating workflow; GitHub still reports `protected: false`.

Completed evidence:
- GitHub remote exists and is Private.
- Documentation CI is active and passed on Ubuntu and Windows for the audited main commit.
- Git bundle integrity and explicit-branch restore passed.

Outstanding:
1. Store the bundle in an owner-controlled independent location and perform a restore drill there.
2. Complete and record the owner M00 Gate Review.
3. Keep M01 LOCKED until the owner explicitly records M00 as ACCEPTED.

No Rust workspace, LIF implementation, neural graph, or learning feature is authorized by this audit.
