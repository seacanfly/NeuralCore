# Repository Bootstrap and Remote Setup

> Current baseline: documentation pack 0.6.1; remote audit: 2026-12-20. The GitHub remote already exists. AI owns routine Git/GitHub maintenance and repository recovery; this file records platform facts, AI-managed automation and access boundaries. Every status must be verified against actual GitHub settings.

## 1. Repository identity

- Repository folder: `NeuralCore/`
- Local default branch: `main`
- Local object format: `sha1` (verify with `git rev-parse --show-object-format`).
- GitHub repository: [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)
- Current visibility: **Private** (do not change without explicit owner approval).
- Default branch: `main`; always fetch the live ref before operations. Historical audit HEAD `950b7b86bcab8355a5a98889af144c6af3604695` is not a current pointer.
- M00–M03 engineering capabilities are accepted and merged. Earlier bootstrap text below records initial setup and is historical, not current software status.
- License: **not selected**. Do not add a license or describe the project as open source without explicit owner approval.
- Rust workspace is present on main; this line in earlier bootstrap snapshots was a pre-M01 historical condition.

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

## 3. AI-managed backup and recovery baseline

Routine repository backups and restore drills are AI responsibilities; the owner does not run Git commands or manually download bundles for routine maintenance.

The workflow `.github/workflows/repository-backup.yml` runs on every push to `main` and weekly. It:
1. checks out the complete Git history with read-only repository permission;
2. creates a Git bundle for `refs/heads/main`;
3. runs `git bundle verify`;
4. restores the bundle into a clean directory with `git clone --branch main`;
5. confirms the restored HEAD exactly equals the workflow's source commit;
6. runs `python scripts/validate_docs.py` in the restored clone;
7. uploads the bundle, SHA-256 checksum and machine-readable manifest as a GitHub Actions artifact.

Artifacts are retained for 90 days, subject to the repository's Actions retention settings. Each artifact name includes its source commit SHA. The workflow uses pinned Actions, `contents: read`, and no repository secrets. CI run and artifact IDs, commit SHA, checksum and restore result are recorded in `PROJECT_LEDGER.md`.

**Recovery boundary:** a GitHub Actions artifact is a separate downloadable recovery copy from the Git ref, but it is still stored within GitHub. It protects against ordinary branch mistakes and provides a clean restore path; it is not an independent cross-provider/offline disaster-recovery copy. The latter remains an additional backup tier and must be reported as PENDING if the available AI environment cannot write to a durable owner-controlled destination. Never claim it exists without verifying it.

## 4. Existing GitHub remote and local-clone visibility

The remote repository is managed by AI using the connected GitHub integration:
- URL: [https://github.com/seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)
- Visibility: Private
- Default branch: `main`
- Always fetch the live `main` ref before creating work or merging; do not rely on an old commit copied into a document.
- Never create a duplicate repository or overwrite an unknown remote.

AI must inspect remote refs, PRs, CI jobs and repository settings before each integration. The connected GitHub integration cannot see an unconnected offline local clone or its uncommitted files. This is an observability boundary only: AI should continue from a clean isolated clone/worktree and the verified remote base rather than asking the owner to perform routine Git checks. Ask for local-only material only when that material is genuinely required and cannot be reconstructed from the remote.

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

The GitHub Actions Documentation CI workflow `.github/workflows/docs-ci.yml` is enabled (`active`). It validates required governance files, M00–M17 planning headings, FR/FTS/NFR IDs, AI operating-policy sections, backup workflow safeguards and local Markdown links on Ubuntu and Windows.

Verified main push after PR #5:
- [Documentation CI Run 50527229776](https://github.com/seacanfly/NeuralCore/actions/runs/50527229776)
- Commit: `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff`
- `Validate project specifications (ubuntu-latest)`: success
- `Validate project specifications (windows-latest)`: success
- [Repository Backup Run 50527229691](https://github.com/seacanfly/NeuralCore/actions/runs/50527229691): Bundle, clean restore, restored docs validation and artifact upload success.

Because platform branch protection is waived, GitHub does not enforce required checks. AI Integrator must inspect every applicable job on the exact PR head and merge only after they are green. No Owner routine review or merge approval is required.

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
- optional cross-provider/offline backup tier and restore evidence, or `PENDING` (GitHub Actions artifact is not described as an offsite copy).

A file being present in the repository is not equivalent to a GitHub setting being enabled or a workflow having executed. A successful CI run is not automatically enforced as a merge check. Under the owner's explicit waiver, AI Integrator manually verifies green exact-head CI before merging; the Owner does not perform routine Git operations or code review.
## 9. Official GitHub references

- [Creating a new repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository)
- [About repositories and SHA-256 preview](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories)
- [Pushing commits and hash-algorithm mismatch](https://docs.github.com/en/get-started/using-git/pushing-commits-to-a-remote-repository)
- [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
- [Managing a branch protection rule](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/managing-a-branch-protection-rule)
- [GitHub Actions security hardening](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions)
