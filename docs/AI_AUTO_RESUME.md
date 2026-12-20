# NeuralCore AI Auto Resume

> Operational specification for provider-neutral, GitHub-backed task continuation.
> Durable task state remains in PROJECT_LEDGER.md and workstreams/<TASK-ID>.md.

## 1. Provider-neutral design

The recovery coordinator does not depend on a specific model vendor, chat session or model memory. It speaks the versioned HTTPS contract in [AI Agent Provider Protocol](AI_AGENT_PROVIDER_PROTOCOL.md). Any model/provider can participate by implementing that contract behind an HTTPS adapter or gateway.

Two independently configured roles are required:

- **Implementation agent:** reads the task packet and source archive, performs analysis with its chosen AI/model/toolchain, and returns a bounded binary Git patch plus a factual summary.
- **Independent verifier:** receives the same base source archive, proposed patch and test evidence; it is read-only and returns PASS or FAIL. Its provider ID must differ from the implementation provider ID.

Repository variables:
- `NEURALCORE_AGENT_ENDPOINT`
- `NEURALCORE_AGENT_PROVIDER_ID`
- `NEURALCORE_VERIFIER_ENDPOINT`
- `NEURALCORE_VERIFIER_PROVIDER_ID`

Repository Actions secrets:
- `NEURALCORE_AGENT_TOKEN`
- `NEURALCORE_VERIFIER_TOKEN`

The two provider IDs must differ. Endpoint URLs must be HTTPS. Tokens are sent only as bearer authorization to the configured endpoint; they are never included in the prompt or source archive. The bridge receives the tracked repository source archive, task/checkpoint metadata, and (when relevant) CI diagnostics.

**Privacy boundary:** this sends tracked repository source and diagnostics to the two explicitly configured provider endpoints. Do not configure an endpoint unless its operator and data handling are trusted. No endpoint or secret is configured by this PR. Until both roles are configured, detection remains read-only and automatic model execution stays disabled. This repository cannot silently select a third-party provider or create credentials on the Owner's behalf.

## 2. Stable request/response contract

Protocol version: `1.0`. Normative JSON schemas:
- [Request schema](schemas/ai-agent-request-v1.schema.json)
- [Response schema](schemas/ai-agent-response-v1.schema.json)

The request carries repository, Task ID, PR, task branch, exact source SHA, main SHA, checkpoint SHA and resume reason; a gzip-compressed Git archive of tracked files at the exact source SHA with SHA-256; untrusted CI diagnostics for implementation requests; proposed patch and verification evidence for verifier requests; and a fixed role/safety contract.

Implementation responses contain `provider_id`, `model_id`, `status`, `summary`, and `patch_gzip_base64`. `provider_id` identifies the configured adapter/gateway; `model_id` identifies the actual model/agent used for that request, so one gateway can route to different vendors without changing the protocol. The patch is limited to 5,600,000 encoded characters and 4 MB after decompression. A no-change response must return an empty patch and explain why.

Verifier responses contain `provider_id`, `model_id`, `verdict` (`PASS` or `FAIL`) and a concise review. A verifier must not edit files or perform publishing actions; CI success alone is insufficient proof.

The provider bridge never receives `GITHUB_TOKEN`, repository write permissions, or Git remote credentials. It returns data only. The isolated verification job applies the patch, rejects protected paths, and runs documentation, recovery-unit and full Rust checks. A separate publisher creates the recovery PR only after verification and independent review pass.

## 3. Automatic triggers

1. **CI failure:** after Rust CI and Documentation CI have both completed for the exact task-head SHA.
2. **Stalled work:** a 15-minute watchdog detects an eligible ACTIVE/BLOCKED task whose latest pushed commit is at least 90 minutes old and whose exact-head CI is complete.
3. **Manual recovery:** a repository maintainer dispatches the workflow with an optional Task ID. Force skips the stale delay and attempt marker only; it does not bypass branch identity, checkpoint, CI, provider, or safety checks.

A global Actions concurrency group serializes watchdog, workflow-run and manual triggers. The queue is bounded by GitHub's 100 pending-run limit.

**CI failures are actionable only if a runner was assigned and at least one job step actually ran.** A failure with `runner_id=0`, empty steps, missing job data or unknown execution state is classified as infrastructure/unclassified and does not launch a code-repair agent or consume an attempt marker. Resolve GitHub Actions runner/billing/policy issues separately.

## 4. Recovery transaction

1. Read live PRs, branch heads, Ledger, unique checkpoint, exact-head CI and compare ancestry.
2. Require exactly one eligible same-repository task PR, a consistent Ledger/checkpoint state, and a checkpoint commit that is an ancestor of the exact source SHA.
3. Send a tracked-source archive and task packet to the configured implementation endpoint. It returns a bounded patch only; no GitHub token is supplied.
4. Apply the patch in a clean verification job. Reject recovery-control, workflow, validator, test-control, Ledger/catalog, Task Brief, ADR, gate, benchmark and verification-specification paths; only the current task checkpoint may be updated. Run docs validator, both recovery test suites and the full Rust CI command set.
5. Send the exact base archive, proposed patch, implementation summary and test evidence to the separately configured read-only verifier.
6. Require verifier PASS, unchanged task branch and unchanged main before publishing a bot recovery PR.
7. Explicitly dispatch Rust CI and Documentation CI on the recovery branch. Merge only after both exact-head checks pass and the source task branch remains unchanged.
8. Reconcile open recovery PRs on scheduled/manual runs so a lost workflow event or ambiguous API response does not create a second patch.
9. Record one completed attempt per task-head SHA. Infrastructure failures before the provider returns a completed response do not consume the marker.

No recovery job force-pushes, rebases, resets, cleans, deletes a task branch or writes directly to main.

## 5. Cross-provider handoff

Any AI can continue a task if it can read the GitHub repository and follow the common protocol. It does not need the previous provider's chat history, hidden reasoning, local cache or model-specific memory.

The receiver must read AGENTS.md, 00_START_HERE.md, PROJECT_LEDGER.md, docs/AI_INTERRUPTION_RECOVERY.md, the active Task Brief and the unique workstream checkpoint; fetch live main/task refs, open PRs, exact-head CI and backup state; compare the checkpoint commit with the live branch and inspect every later commit; distinguish pushed work from local-only/uncommitted work; and continue only from the checkpoint's single next allowed action.

The portable checkpoint, not the AI vendor, is the continuity boundary. A provider can be replaced at any point by another provider implementing protocol v1.0 or by a human/AI manually following the same handoff contract.

## 6. Atomic task lease

Before editing, every automated or manual agent must acquire the task-scoped lease using `scripts/ai_task_lease.py acquire`. The lease is stored as a small append-only commit history on `locks/<TASK-ID>`, separate from the task branch. Updates are fast-forward-only; competing agents that race from the same lease head cannot both win. The default lease lasts 90 minutes and must be renewed with `heartbeat` at least every 15 minutes while work continues. Release it when the agent finishes. A CLI agent needs a GitHub token with Contents: write and must set `GITHUB_REPOSITORY`, `TASK_ID`, `TASK_BRANCH`, `TASK_SHA`, `LEASE_HOLDER_ID` (unique per session) and `LEASE_PROVIDER_ID`, then run `python scripts/ai_task_lease.py acquire`; use the same identity for `heartbeat` and `release`. A tool-only agent must perform the equivalent fast-forward-only Git Database compare-and-swap against `locks/<TASK-ID>`. If an agent disappears, the lease expires and another agent may acquire it. The recovery workflow acquires the lease before invoking a provider and retains it until its recovery PR is integrated; failed/no-patch transactions release it. An abandoned recovery PR is still a blocker and must be reconciled before a new agent edits the task branch.

## 7. Platform and privacy limitations

- GitHub Actions cannot observe the private ChatGPT UI's `Message delivery timed out` event or awaken the same conversation. The watchdog detects remote inactivity; it cannot know with certainty that a remote AI is still thinking.
- A task can only resume from pushed commits and remote checkpoint data. Unpushed local changes in a vanished environment are not recoverable.
- Any AI provider needs an adapter/gateway implementing protocol v1.0. There is no universal API shared by every AI vendor; the protocol removes vendor lock-in but cannot make an unintegrated model callable.
- GitHub Actions runner allocation, account billing, repository Actions policy and external provider availability are infrastructure dependencies, not code-level recovery problems.
- The workflow file must be merged into the default branch before schedule and workflow_run triggers become active.

## 8. Failure handling

- Missing provider config, multiple active tasks, inconsistent Ledger/checkpoint, missing checkpoint, fork PR, branch mismatch, stale/missing CI, unclassified runner failure or existing recovery PR: fail closed.
- Invalid/oversized provider response, protected-path patch, tests failure or verifier FAIL: do not publish.
- Recovery CI failure: keep the recovery PR open for diagnosis; never auto-merge.
- Branch/main advancement before publication or merge: abort integration.
- API timeout: re-read live GitHub refs, PRs and Actions before retrying.


## 9. Emergency pause and interruption

To stop an automatic recovery safely:

1. Set the active task checkpoint to `Execution status: PAUSED`, then commit and push that checkpoint on the task branch. Keep the Ledger task state as `IN_PROGRESS` or `BLOCKED`; the PAUSED/checkpoint mismatch intentionally makes detection fail closed. Manual force dispatch does not bypass this guard.
2. If an `AI Auto Resume` run is already active, open **Actions → AI Auto Resume → the active run → Cancel workflow**. The workflow uses `cancel-in-progress: false`; a new trigger is queued and will not cancel the current run automatically.
3. The publish job rechecks the exact task branch SHA and main SHA immediately before creating a recovery PR. The PAUSED checkpoint commit advances the task branch SHA, so a patch generated from the earlier source SHA cannot be published.
4. The `release_lease` job uses `always()` and attempts to release an acquired lease when no recovery PR was created. Verify `locks/<TASK-ID>` afterward; if release did not complete, wait for TTL expiry rather than overwriting another holder's lease.
5. To disable future provider execution globally, remove/disable the configured provider endpoint or token. Without complete provider configuration, the workflow remains detection-only.

**Remote cancellation limitation:** Protocol v1.0 is synchronous and has no separate provider-side cancellation endpoint. Cancelling the GitHub Actions run stops runner-side work, but cannot by itself prove that the remote provider stopped computing. The provider must terminate work when the HTTP client disconnects, or it must be cancelled separately in the provider's own console. No provider endpoint/token is configured in this repository, so no live takeover has been run; the stop path is validated with simulated unit/workflow-guard tests only.
