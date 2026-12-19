# Repository Bootstrap and Remote Setup

> Current baseline: documentation pack 0.4.0; remote audit: 2026-12-20. The GitHub remote already exists. This file records its verified state and the remaining owner-side setup. Every status must be verified against actual GitHub settings.

## 1. Repository identity

- Repository folder: `NeuralCore/`
- Local default branch: `main`
- Local object format: `sha1` (verify with `git rev-parse --show-object-format`).
- GitHub repository: [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)
- Current visibility: **Private** (do not change without explicit owner approval).
- Default branch: `main`; audited HEAD on 2026-12-20: `950b7b86bcab8355a5a98889af144c6af3604695`.
- License: **not selected**. Do not add a license or describe the project as open source without explicit owner approval.
- Rust source workspace: intentionally absent until M01 is unlocked.

## 2. Local baseline

The local bootstrap must include:

- all normative project documents and milestone specifications;
- `AGENTS.md`, `PROJECT_LEDGER.md`, portable AI context and all task/review templates;
- `.gitignore`, `.gitattributes`, `.editorconfig`;
- `.github/` issue and pull-request templates;
- the minimal documentation validation workflow;
- the non-binding technology radar and prototype/CI/CD policy.

After initialization, verify:

```bash
git status --short --branch
git branch --show-current
git rev-parse HEAD
git rev-parse --show-object-format
git log --oneline --decorate -5
python scripts/validate_docs.py
```

Expected local branch: `main`. The working tree must be clean after the baseline commit.

The bootstrap commits use the technical identity `NeuralCore Repository Bootstrap <neuralcore-bootstrap@localhost>`; this is not the owner's GitHub identity. Before making personal commits on the owner's workstation, configure the intended author identity (preferably repository-local if the machine is shared):

```bash
git config user.name "Your Display Name"
git config user.email "your-verified-email-or-GitHub-noreply-address"
git config --get user.name
git config --get user.email
```

Do not invent an email address or amend the bootstrap history merely to change its author label.

## 3. Backup and recovery baseline

Create a Git bundle outside the repository directory and verify it by cloning the bundle into a new temporary directory:

```bash
git bundle create ../NeuralCore-main.bundle main
git bundle verify ../NeuralCore-main.bundle
git clone --branch main ../NeuralCore-main.bundle ../NeuralCore-restore-check
```

Then run the document validator in the restored clone. Record the bundle path, commit hash, verification output and restore-check result in `PROJECT_LEDGER.md`.

A previously verified historical Bundle is `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`, SHA-256 `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11`, restored commit `950b7b86bcab8355a5a98889af144c6af3604695`. It predates later PR merges and is NOT a current-main backup. AI owns creating a Bundle from the live main ref, SHA-256 verification, `git bundle verify`, clean restore, HEAD equality and restored documentation validation. Current-main backup evidence remains PENDING until actually performed.

## 4. Existing GitHub remote

The remote repository has already been created and verified:

- URL: [https://github.com/seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)
- Visibility: Private
- Default branch: `main`
- Historical audit HEAD (2026-12-20): `950b7b86bcab8355a5a98889af144c6af3604695`; always fetch the live main ref before operations.
- GitHub API reports repository hash-format-compatible history matching the SHA-1 backup bundle.

Do not create another repository or overwrite an existing local `origin`. On the owner's workstation, inspect first:

```bash
git remote -v
git status --short --branch
git branch --show-current
git rev-parse HEAD
git rev-parse --show-object-format
```

If `origin` is absent, add the verified URL and fetch before making changes. If an `origin` exists but points elsewhere, stop and ask before replacing it. The GitHub connector cannot verify the owner's local clone configuration or uncommitted files.
## 5. `main` policy — owner-approved platform protection waiver

The current GitHub API response for `GET /repos/seacanfly/NeuralCore/branches/main` includes `protected: false`. Therefore `main` is **not protected** and GitHub does not currently enforce PR-only changes, required checks, force-push blocking, or deletion blocking.

GitHub's current official plan documentation states:

- Protected branches and repository rulesets are available in public repositories on GitHub Free.
- For private repositories, those features require GitHub Pro, GitHub Team, or GitHub Enterprise Cloud / Server.

The Rulesets API for this Private repository also returned HTTP 403 with the message that GitHub Pro upgrade or public visibility is required. This is consistent with the documented plan limits.

The owner has explicitly decided **not** to enable GitHub platform branch protection or rulesets. The repository remains Private; no plan upgrade or visibility change is required. The decision is recorded in `docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md`.

This is an accepted policy exception, not a claim that the platform is protected. GitHub still reports `protected: false` and can technically permit direct pushes, force pushes, or branch deletion according to permissions.

The mandatory compensating process is:
- use an isolated task branch for every change;
- open a PR for review;
- wait for all applicable CI checks to succeed;
- AI Verifier inspects the complete diff and test evidence;
- AI Integrator merges after exact-head CI and independent verification pass; no Owner source review or routine merge approval is required;
- AI must never directly edit, commit or push `main`;
- maintain an independent backup and recovery drill.

If the owner later changes this decision, update the decision record and verify GitHub's actual branch API/UI state before claiming protection is active.

Official references:
- [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Managing a branch protection rule](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/managing-a-branch-protection-rule)
- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
## 6. CI status

The GitHub Actions workflow `.github/workflows/docs-ci.yml` is enabled (`active`) and currently validates required documents, milestone sequence and local Markdown links on Ubuntu and Windows.

Verified main push run:
- [Run 50513484944](https://github.com/seacanfly/NeuralCore/actions/runs/50513484944)
- Commit: `950b7b86bcab8355a5a98889af144c6af3604695`
- `Validate project specifications (ubuntu-latest)`: success
- `Validate project specifications (windows-latest)`: success

The latest verified main push run in the previous audit was Run 50522524810 for commit cc15ad6efc217cd38119e38f9b876234e450b0ab; Ubuntu and Windows jobs both succeeded. Because platform branch protection is waived, GitHub does not enforce required checks. AI Integrator must inspect every applicable job on the exact PR head and merge only after they are green.

M01 adds Rust build, formatting, Clippy, tests and documentation checks only after M00 is ACCEPTED. No Rust workflow is required in M00 because no Cargo workspace exists yet.
## 7. AI and automation access

- Give AI tools the least repository permission compatible with their task.
- Prefer read access for research and planning.
- For coding, use a dedicated branch and pull request; avoid granting administrator or ruleset-bypass permission.
- Do not store personal access tokens in files, prompts, issues, commits or logs.
- Do not expose secrets to workflows triggered by untrusted pull requests.
- AI may maintain routine workflow configuration with least privilege and independent verification. Any workflow requiring new secrets, credential exposure, permission escalation, billing or external deployment remains an Owner-reserved matter.

## 8. Current status fields to maintain

`PROJECT_LEDGER.md` must record, without guessing:
- GitHub repository URL, visibility, default branch and audited HEAD;
- owner's local branch, `origin`, current HEAD and working-tree state, or `UNKNOWN` if not inspected;
- main protection state and exact evidence (`protected: false` until verified otherwise);
- ruleset / branch-protection plan availability and owner decision;
- workflow run URL/ID, event, commit, exact jobs and results;
- bundle path, SHA-256, ref, restore commit and exact restore command;
- owner-controlled independent backup location and restore evidence, or `PENDING`.

A file being present in the repository is not equivalent to a GitHub setting being enabled or a workflow having executed. A successful CI run is not automatically enforced as a merge check. Under the owner's explicit waiver, AI Integrator manually verifies green exact-head CI before merging; the Owner does not perform routine Git operations or code review.
## 9. Official GitHub references

- [Creating a new repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository)
- [About repositories and SHA-256 preview](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories)
- [Pushing commits and hash-algorithm mismatch](https://docs.github.com/en/get-started/using-git/pushing-commits-to-a-remote-repository)
- [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
- [Managing a branch protection rule](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/managing-a-branch-protection-rule)
- [GitHub Actions security hardening](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions)
