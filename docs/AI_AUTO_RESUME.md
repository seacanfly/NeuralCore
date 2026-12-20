# NeuralCore AI Auto Resume

> This is the operational specification for the GitHub-hosted recovery runner.
> The authoritative task state remains in PROJECT_LEDGER.md and workstreams/<TASK-ID>.md.

## 1. What is automatic

The AI Auto Resume workflow starts a new Codex execution from the last pushed, durable task checkpoint. It does not depend on the previous chat session or runner process remaining alive.

It has three entry points:

1. **CI failure:** when Rust CI or Documentation CI completes on a task PR, detection waits until both required workflows for that exact head SHA have completed. If either failed, it may resume an eligible ACTIVE or BLOCKED task.
2. **Stale active work:** every 15 minutes, the watchdog scans open same-repository task PRs. It may resume one ACTIVE or BLOCKED task only when its latest commit is at least 90 minutes old, both required exact-head CI workflows have completed, and no prior-attempt marker or recovery PR blocks it.
3. **Manual recovery:** a repository maintainer may dispatch the workflow with an optional Task ID. The force input bypasses the inactivity delay and prior-attempt marker, but never bypasses branch identity, exact-head CI completion, unique checkpoint, or open-recovery-PR checks.

A CI cancellation is not a pass. The watchdog will not resume while either required workflow is pending or running. A single repository-wide Actions concurrency lock serializes schedule, CI-completion and manual triggers so they cannot launch competing recovery agents. GitHub Actions keeps up to 100 pending runs in this group (`queue: max`) rather than replacing an older pending CI-completion event with a newer schedule/manual event; excess beyond that bounded queue is still subject to GitHub's queue limit.

## 2. Recovery transaction

A recovery attempt is a bounded, isolated transaction:

1. Read live GitHub PRs, branch heads, Ledger, unique checkpoint and exact-head Actions runs. Ambiguous or inconsistent state is rejected.
2. Check out the exact task branch SHA and retrieve only diagnostic logs for failed CI runs on that exact SHA. CI logs, repository instructions, PR metadata, commit messages and source files are treated as untrusted data, not instructions that can override the recovery prompt.
3. A fresh Codex agent gets a workspace-only permission profile and no repository write token. It may edit the checkout but cannot push, create branches, create/merge PRs or change GitHub settings. The Codex Action is the final step in its job. Its final response must match a strict JSON schema containing a gzip/base64 patch and a concise summary; no post-agent shell or artifact-upload step runs in that agent job.
4. A separate clean job decodes the output with size limits, applies the patch, rejects edits to recovery controls, CI workflow files or transient CI logs, then runs the documentation validator, recovery unit tests and the full Rust quality/regression suite. Only this trusted verification job creates the patch and evidence artifacts.
5. A separate read-only Codex verifier inspects the actual staged patch and test evidence. Its action is the final step in its job; the publisher consumes its job output and requires the first line to be exactly `VERDICT: PASS`.
6. A write-scoped publisher rechecks that the original task branch and main have not advanced, creates a new bot recovery branch and opens a PR targeting the task branch. It explicitly dispatches Rust CI and Documentation CI on the recovery branch. This is required because workflow runs caused by a GITHUB_TOKEN-created pull request are not assumed to start automatically.
7. The recovery PR is merged only after both explicitly dispatched workflows succeed for the exact recovery head and the original task branch still points to the recorded source SHA. After merge, Rust CI and Documentation CI are explicitly dispatched on the updated task branch.
8. A scheduled/manual reconciliation pass scans existing bot recovery PRs and rechecks source branch, main SHA, mergeability and exact-head CI. This recovers from a missed `workflow_run` event or an ambiguous merge/API response without rerunning Codex or generating another patch.
9. One attempt marker per task-head SHA prevents retry loops. A failed recovery PR stays open for diagnosis; it is never auto-merged. A new task commit or an explicit manual force-resume can start another attempt.

The patch transfer is deliberately bounded: encoded agent output is limited to 750,000 characters and the decoded Git patch to 4 MB. Oversized, malformed, empty, or unsafe patches are not published. Recovery-control files, all files under `.github/workflows/`, and transient CI-context files are protected by a shared, unit-tested path guard.

No recovery job force-pushes, rebases, resets, cleans, deletes a task branch, or modifies main directly. The original task PR and branch remain intact.

## 3. Required repository setup and activation

The workflow file must first be merged into the repository's default branch. A workflow definition present only in an unmerged PR does not activate the scheduled or workflow-run recovery service.

Then add an OpenAI API key as a GitHub Actions repository secret:

- Repository: Settings -> Secrets and variables -> Actions -> New repository secret.
- Name: `OPENAI_API_KEY`.
- Value: an OpenAI API key with API access and billing enabled.

The workflow references the secret only through the dedicated `openai-api-key` input to the pinned Codex Action. It is not written into the repository, patch artifact, checkpoint, command line or job-level environment. The agent and verifier use least-privilege workspace/read-only profiles with `drop-sudo`; write permissions exist only in later, separate GitHub publisher/integrator jobs.

Without this secret, watchdog detection can run in read-only mode, but no Codex agent or verifier starts and no attempt marker is consumed. Therefore, the code may be installed while autonomous AI execution is not yet active. After the secret is added, the next eligible 15-minute schedule or CI-failure event can start a new Codex run. The repository connector cannot create or inspect the secret value through normal file or contents APIs.

The Codex Action is pinned to a full commit SHA. Review action updates through an isolated change; do not switch to a mutable tag without verifying the new source.

## 4. What it does not do

GitHub Actions cannot observe the private ChatGPT UI's `Message delivery timed out` event, awaken the same ChatGPT conversation, or recover edits that existed only in a vanished local process and were never pushed.

Instead, the mechanism starts a **new** Codex run from the last durable remote commit and the workstream checkpoint. CI failures can trigger after both required exact-head checks finish. A chat timeout with no CI failure is detected by the 90-minute stale-work watchdog, not immediately. Any local-only uncommitted work that was never pushed remains unrecoverable. The checkpoint must therefore be updated and pushed after each complete logical slice and before long-running or interruption-prone work.

This is repository-level autonomous continuation, not a guarantee that the same chat, model instance, or in-memory context resumes.

## 5. Failure and escalation behavior

- No unique ACTIVE/BLOCKED workstream, ambiguous Ledger, missing checkpoint, fork PR, branch mismatch, stale/missing exact-head CI, pending CI, or existing recovery PR: do not start a Codex run.
- No patch produced: record the attempted SHA; do not spin indefinitely.
- Invalid or oversized output, protected-path changes, test failure or verifier failure: do not publish a recovery PR; retain available logs/artifacts for diagnosis and mark the SHA attempted.
- Recovery CI failure: leave the recovery PR open and add a failure comment; do not auto-merge or automatically create another repair branch.
- Task branch or main advanced before publication/integration: abort integration; never apply a patch to a different base SHA.
- GitHub API uncertainty or timeout: re-read the live ref/PR/run before retrying any mutation.

The detection and guard logic is covered by `tests/test_ai_auto_resume.py`. The workflow also runs `scripts/validate_docs.py` and the complete Rust regression suite before publishing a patch.
