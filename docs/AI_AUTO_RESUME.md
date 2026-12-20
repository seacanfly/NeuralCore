# NeuralCore AI Auto Resume

> This is the operational specification for the GitHub-hosted recovery runner.
> The authoritative task state remains in PROJECT_LEDGER.md and workstreams/<TASK-ID>.md.

## 1. What is automatic

The AI Auto Resume workflow is designed to start a new Codex run from the last pushed, durable task checkpoint. It does not depend on the previous chat session or the previous runner process remaining alive.

It has three automatic entry points:

1. **CI failure:** when Rust CI or Documentation CI completes on a task PR, the detector waits until both required workflows for that exact head SHA have completed. If either failed, it may resume an ACTIVE or BLOCKED task.
2. **Stale active work:** every 15 minutes, the watchdog scans open same-repository task PRs. It may resume one ACTIVE or BLOCKED task only when its latest commit is at least 90 minutes old, both required exact-head CI workflows have completed, and no prior attempt marker or recovery PR blocks it.
3. **Manual recovery:** a repository maintainer may dispatch this workflow with an optional Task ID. The force input bypasses the inactivity delay and prior-attempt marker, but never bypasses branch identity, exact-head CI completion, unique checkpoint, or open-recovery-PR checks.

A CI cancellation is not a pass. The watchdog will not resume while either required CI workflow is still pending or running.

## 2. Recovery transaction

A recovery attempt is a bounded transaction:

1. Read live GitHub PRs, branch heads, Ledger, unique checkpoint and exact-head Actions runs. Ambiguous or inconsistent state is rejected.
2. Check out the exact task branch SHA. A fresh Codex process reads the mandatory project documents and continues only the checkpoint's next safe action.
3. Codex may edit the workspace only. It cannot push, create branches, create/merge PRs or change GitHub settings. Its changes are exported as an immutable patch artifact.
4. A separate job applies that patch to a clean checkout and runs the documentation validator, recovery unit tests and the full Rust quality/regression suite.
5. A separate Codex verifier runs in read-only mode. It checks the actual patch, frozen requirements, checkpoint and test evidence. It must return an explicit PASS.
6. A write-scoped publisher checks that the original task branch has not advanced, creates a new bot recovery branch and opens a PR targeting that task branch. It explicitly dispatches Rust CI and Documentation CI on the recovery branch. This is required because GitHub suppresses most workflow runs triggered by GITHUB_TOKEN-created events; workflow_dispatch is an allowed trigger.
7. The recovery PR is merged only after both explicitly dispatched workflows succeed for the exact recovery head and the original task branch still points to the recorded source SHA. After merge, Rust CI and Documentation CI are explicitly dispatched on the updated task branch.
8. One attempt marker per task-head SHA prevents retry loops. A failed recovery PR stays open for diagnosis; it is never auto-merged. A new task commit or an explicit manual force-resume can start another attempt.

No recovery job force-pushes, rebases, resets, cleans, deletes a task branch, or modifies main directly. The original task PR and branch remain intact.

## 3. Required repository setup

Add an OpenAI API key as a GitHub Actions repository secret:

- Repository: Settings -> Secrets and variables -> Actions -> New repository secret.
- Name: \`OPENAI_API_KEY\`.
- Value: an OpenAI API key with API access and billing enabled.

The workflow references the secret only as the dedicated \`openai-api-key\` input to the pinned Codex Action. It is not written into the repository, patch artifact, checkpoint, command line or job-level environment. The Codex action uses isolated workspace/read-only permission profiles. Recovery jobs do not receive contents-write permission until the patch has passed tests and independent review.

Without this secret, watchdog detection can run in read-only mode, but no Codex agent/verifier job starts and no attempt marker is consumed. After the secret is added, the next 15-minute schedule can resume an eligible task without a manual reset. If a prior run did consume a marker after the secret was present but the agent failed, a maintainer can use workflow_dispatch with force=true; this still cannot bypass any branch, checkpoint or CI safety guard. This repository cannot create or inspect the secret value through Git commits or normal contents APIs.

The action is pinned to a full commit SHA. Review action updates through an isolated change; do not switch to a mutable tag without verifying the new source.

## 4. What it does not do

GitHub Actions cannot observe the private ChatGPT UI's \`Message delivery timed out\` event, awaken the same ChatGPT conversation, or recover edits that existed only in a vanished local process and were never pushed.

Instead, this mechanism starts a **new** Codex run from the last durable remote commit and the workstream checkpoint. Any local-only uncommitted work that was never pushed remains unrecoverable. The checkpoint must therefore be updated and pushed after each complete logical slice and before long-running or interruption-prone work.

This is repository-level autonomous continuation, not a guarantee that the same chat, model instance, or in-memory context resumes.

## 5. Failure and escalation behavior

- No unique ACTIVE/BLOCKED workstream, ambiguous Ledger, missing checkpoint, fork PR, branch mismatch, stale/missing exact-head CI, pending CI, or existing recovery PR: do not start a Codex run.
- No patch produced: record the attempted SHA; do not spin indefinitely.
- Test or verifier failure: do not publish a recovery PR; retain logs/artifacts for diagnosis and mark the SHA attempted.
- Recovery CI failure: leave the recovery PR open and add a failure comment; do not auto-merge or automatically create another repair branch.
- Task branch advanced before publication or integration: abort integration; never apply a patch to a different base SHA.
- GitHub API uncertainty or timeout: re-read the live ref/PR/run before retrying any mutation.

The current detection and guard logic is covered by \`tests/test_ai_auto_resume.py\`. The workflow also runs \`scripts/validate_docs.py\` and the complete Rust regression suite before publishing a patch.
