# Repository Bootstrap and Remote Setup

> Current baseline: documentation pack 0.4.0. This file describes the local repository bootstrap and the remaining remote setup. Every status must be verified against the real Git repository and GitHub settings.

## 1. Repository identity

- Repository folder: `NeuralCore/`
- Local default branch: `main`
- Local object format: `sha1` (verify with `git rev-parse --show-object-format`).
- Suggested GitHub repository name: `NeuralCore`
- Recommended initial visibility: **Private**, unless the owner explicitly chooses Public.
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
git clone ../NeuralCore-main.bundle ../NeuralCore-restore-check
```

Then run the document validator in the restored clone. Record the bundle path, commit hash, verification output and restore-check result in `PROJECT_LEDGER.md`.

A bundle stored on the same disk or in the same runtime is only a local recovery artifact. It is not an independent/off-site backup. Before M00 can be ACCEPTED, make at least one independent backup outside the working machine/account and perform a restore drill.

## 4. Create the GitHub remote

Remote creation requires an authenticated GitHub account and explicit confirmation of the repository name and visibility. Do not create a public repository by default.

**Hash-format compatibility is mandatory.** This local repository is SHA-1. Create the GitHub remote as SHA-1 too (the GitHub default), then verify the remote hash algorithm before pushing. GitHub SHA-256 repositories are currently marked public preview; Git cannot push or fetch between SHA-1 and SHA-256 repositories, and the repository format cannot be converted in place. If the owner explicitly chooses SHA-256, stop before creating the remote and recreate the local repository from the working tree with SHA-256 instead of attempting a conversion.

When the owner has created the empty GitHub repository (do not initialize it with a README, `.gitignore`, or License because the local baseline already contains them), configure it locally:

```bash
git remote add origin https://github.com/OWNER/NeuralCore.git
git remote -v
git push -u origin main
```

Replace `OWNER` only with the verified account or organization. Never guess it. Verify the remote URL before pushing. If an `origin` already exists, inspect it and ask before replacing it.

After pushing, confirm:

```bash
git ls-remote --heads origin main
git status --short --branch
```

Record the exact remote URL, visibility, default branch and push result in `PROJECT_LEDGER.md`.

## 5. Protect `main`

Create a GitHub branch ruleset or branch protection rule targeting `main`. Recommended controls:

- require changes to enter through pull requests;
- block force pushes and branch deletion;
- require all conversations to be resolved;
- require the successful documentation CI status check after its first remote run;
- do not allow routine bypass of the rules;
- restrict repository administration and write access to the minimum necessary;
- keep GitHub Actions permissions read-only unless a separately approved workflow needs more.

For a solo owner, GitHub may not allow the PR author to approve their own pull request. Do not configure an impossible approval count. The owner should still perform an explicit review of every PR; add a required independent approval if a second trusted reviewer becomes available. The absence of a second reviewer must not be represented as an independent review.

GitHub feature availability differs by plan and repository visibility. Check the actual account plan and the ruleset UI; do not claim a private-repository rule is active until GitHub confirms it.

## 6. CI status

M00 enables documentation-only CI. It validates required documents, milestone sequence and local Markdown links on Ubuntu and Windows. Its workflow file is not proof of a remote run.

After the first successful push-triggered or pull-request run:

1. Record the workflow run URL and run ID.
2. Identify the exact check name exposed by GitHub.
3. Add that check as a required status check on `main`.
4. Verify that a deliberately failing documentation change is blocked from merging, then restore the file and verify green status.

M01 adds Rust build, formatting, Clippy, tests and documentation checks only after M00 is ACCEPTED. No Rust workflow is required in M00 because no Cargo workspace exists yet.

## 7. AI and automation access

- Give AI tools the least repository permission compatible with their task.
- Prefer read access for research and planning.
- For coding, use a dedicated branch and pull request; avoid granting administrator or ruleset-bypass permission.
- Do not store personal access tokens in files, prompts, issues, commits or logs.
- Do not expose secrets to workflows triggered by untrusted pull requests.
- Any workflow requiring write permissions, release credentials or deployment secrets is R2/R3 and needs a separate approved proposal.

## 8. Current status fields to maintain

`PROJECT_LEDGER.md` must record, without guessing:

- local branch and current HEAD;
- initial/bootstrap commit hash;
- bundle path and restore-check commit;
- remote URL and visibility, or `not configured`;
- branch ruleset state and evidence URL, or `not configured`;
- workflow run URL/ID, or `not run`;
- independent backup and restore evidence, or `pending`.

A file being present in the repository is not equivalent to a GitHub setting being enabled or a workflow having executed.

## 9. Official GitHub references

- [Creating a new repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository)
- [About repositories and SHA-256 preview](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories)
- [Pushing commits and hash-algorithm mismatch](https://docs.github.com/en/get-started/using-git/pushing-commits-to-a-remote-repository)
- [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
- [Managing a branch protection rule](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/managing-a-branch-protection-rule)
- [GitHub Actions security hardening](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions)
