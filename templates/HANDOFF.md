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

## Receiver must do first

1. Read \`AGENTS.md\` and \`docs/AI_INTERRUPTION_RECOVERY.md\`.
2. Read the referenced \`workstreams/<TASK-ID>.md\` checkpoint.
3. Fetch current GitHub main/task branch refs, PR and Actions runs.
4. Reconcile the actual remote state with the checkpoint before writing.
5. Continue only from the checkpoint's single next allowed action.

A handoff pointer is not proof that local uncommitted work was saved. The receiving AI must distinguish remote commits from local-only or unknown changes.
