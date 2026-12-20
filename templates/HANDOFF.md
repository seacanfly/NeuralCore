# AI / Contributor Handoff Pointer

> 跨 AI 交接只指向 workstream checkpoint；不得在此複製一份可能過期的進度紀錄。

- Task ID:
- Checkpoint path: \`workstreams/<TASK-ID>.md\`
- Last verified remote task branch:
- Last verified task branch HEAD:
- Last verified main SHA:
- PR URL:
- Why handoff is happening: completed slice / timeout / model switch / tool failure / context limit / other.
- Known blocker requiring immediate attention:
- Handoff protocol version: 1.0 (provider-neutral; no prior chat/model memory required)
- Last durable checkpoint commit: (must be an ancestor of the verified live task HEAD)
- Last exact-head CI: (workflow, run ID, SHA, conclusion; distinguish pre-runner failures)
- Local-only/uncommitted work: NONE KNOWN / PRESENT / UNKNOWN
- Lease/heartbeat: (holder/provider ID, expiry UTC; UNKNOWN if not recorded)
- Single next allowed action: (copy from the checkpoint; do not invent a second plan)

## Receiver must do first

1. Read \`AGENTS.md\` and \`docs/AI_INTERRUPTION_RECOVERY.md\`.
2. Read the referenced \`workstreams/<TASK-ID>.md\` checkpoint.
3. Fetch current GitHub main/task branch refs, PR and Actions runs.
4. Reconcile the actual remote state with the checkpoint before writing.
5. Acquire the task-scoped atomic lease with `python scripts/ai_task_lease.py acquire`; renew every 15 minutes with `heartbeat`, then release it when finished. A tool-only agent must perform the same fast-forward-only compare-and-swap against `locks/<TASK-ID>`.
6. Continue only from the checkpoint's single next allowed action. The receiving AI may be a different provider/model.

A handoff pointer is not proof that local uncommitted work was saved. The receiving AI must distinguish remote commits from local-only or unknown changes.
