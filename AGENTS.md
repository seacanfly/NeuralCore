# NeuralCore Mandatory Agent Instructions

These rules apply to every AI model, coding agent, automation and human contributor working in this repository.

## Mandatory reading before any write — tiered, not repository-wide

**Do not load every specification for every task.** Read the small common set first, then load only documents relevant to the task's scope. This reduces context waste and lowers timeout risk without weakening acceptance requirements.

### A. Common mandatory set (every task)

1. \`AGENTS.md\` — non-negotiable rules and task boundaries.
2. \`00_START_HERE.md\` — source-of-truth map and task routing.
3. \`PROJECT_LEDGER.md\` — active-task index, dependencies, PR/CI/Gate and checkpoint pointers; re-fetch GitHub for live facts.
4. \`docs/AI_INTERRUPTION_RECOVERY.md\` — safe recovery after timeout, context loss or handoff.
5. \`docs/FEATURE_VERIFICATION_STANDARD.md\` — single-source, runbook and TDD rules.
6. \`docs/FEATURE_VERIFICATION_CATALOG.md\` — only when the task touches a feature, dependency Gate or implementation state.
7. The active Task Brief and its unique \`workstreams/<TASK-ID>.md\` checkpoint, if the task already exists.

### B. Read by task type (only applicable documents)

| Task type | Additional required documents |
|---|---|
| Any production code change | \`13_DEVELOPMENT_WORKFLOW.md\`, \`14_CHANGE_CONTROL_AND_AGENT_SAFETY.md\`, relevant module/API docs and accepted ADRs |
| Algorithm / milestone implementation | Relevant section of \`06_ROADMAP_AND_ACCEPTANCE.md\`, \`19_MILESTONE_EXECUTION_SPEC.md\`, \`20_EVALUATION_AND_GATE_POLICY.md\`, relevant benchmark/reference vectors and \`23_REQUIREMENTS_TRACEABILITY_MATRIX.md\` rows |
| Architecture / dependency / replanning | Relevant sections of \`03_SYSTEM_ARCHITECTURE.md\`, \`09_ARCHITECTURE_DECISIONS.md\`, \`21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md\`, \`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md\` |
| Git / PR / branch / backup / recovery | \`15_GIT_BRANCH_RELEASE_AND_RECOVERY.md\`, \`17_REPOSITORY_GOVERNANCE.md\`, \`docs/AI_INTERRUPTION_RECOVERY.md\`, the active checkpoint |
| Test / runbook / metrics work | \`07_TESTING_AND_METRICS.md\`, \`20_EVALUATION_AND_GATE_POLICY.md\`, the affected self-contained feature runbook |
| Model handoff / owner reporting | \`16_AI_HANDOFF_AND_TASK_TEMPLATES.md\`, \`18_OWNER_SETUP_CHECKLIST.md\`, the active checkpoint |
| Learning / data / perception | Relevant sections of \`04_LEARNING_AND_TRAINING.md\`, \`05_DATA_MODEL_AND_INTERFACES.md\`, the target module docs and applicable ADRs |

### C. Reading rule

- Read the full file only when its scope is relevant. For large specification files, read the relevant section and follow its cross-references.
- Before changing an interface, frozen algorithm, reference vector, benchmark threshold, migration format or Gate condition, read the full authoritative specification for that item and its accepted ADR.
- If task scope expands, add only the newly relevant documents to the task brief and checkpoint.
- Do not treat the Portable Context or chat summary as a substitute for live GitHub refs, the active checkpoint or frozen requirements.
- If two authoritative documents conflict, stop the affected implementation slice, record the exact conflict and resolve it through the change-control process before proceeding.

## Milestone gate lock (highest priority after owner instructions)

- Before planning a capability or milestone implementation, read the relevant sections of `06_ROADMAP_AND_ACCEPTANCE.md`, `19_MILESTONE_EXECUTION_SPEC.md` and `20_EVALUATION_AND_GATE_POLICY.md`. Read the full files when changing milestone dependencies, acceptance criteria or Gate policy; a scoped bug fix does not require unrelated milestone sections.
- Read current tasks, capability states and dependency prerequisites from `PROJECT_LEDGER.md`; do not infer them from the newest code or chat.
- Implement only work whose actual dependency prerequisites and safety gates are satisfied. Milestone numbers are planning identifiers, not a mandatory linear order; use `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md` and the dependency map in the ledger. Independent tasks may proceed in isolated branches/worktrees. Never consume an upstream capability that has not passed its required Gate.
- Each capability/task must have a frozen brief, benchmark specification, test cases, metrics and thresholds before implementation starts. **Use TDD by default: define acceptance cases first, add a failing test for the next small behavior, implement the minimum, then refactor and rerun regressions.** A research spike is the only normal exception; it must remain explicitly experimental and be converted into frozen acceptance cases before production implementation.
- Every active task MUST have exactly one persistent, pushed execution checkpoint at `workstreams/<TASK-ID>.md`, created from `templates/WORKSTREAM_CHECKPOINT.md`. Follow `docs/AI_INTERRUPTION_RECOVERY.md` for timeouts, tool delivery failures and cross-provider handoff. A chat summary or local-only file is not a durable checkpoint. Read `docs/AI_AUTO_RESUME.md` and `docs/AI_AGENT_PROVIDER_PROTOCOL.md` before changing recovery; provider identity must never become part of task state.
- Before editing an active task, acquire `locks/<TASK-ID>` using `scripts/ai_task_lease.py acquire`; heartbeat every 15 minutes and release when finished. Never edit while another live lease or unreconciled recovery PR exists. If the lease record is malformed or its state is ambiguous, stop rather than overwrite it.
- Every independently verifiable function has exactly one live status row in `docs/FEATURE_VERIFICATION_CATALOG.md`; this is the repository's only function-progress table. README, PROJECT_LEDGER, 01_PROJECT_STATUS, Roadmap, Task Briefs and reports MUST NOT duplicate the feature-status matrix. Every implemented/in-progress feature row links to a self-contained test operation guide under `docs/verification/`; that guide includes all prerequisites, tool versions, repository/branch, working directory, exact commands, each test's purpose, expected output, exit code and failure-report instructions. A milestone label alone is never a sufficient progress report.
- The AI Gate Manager may set `ACCEPTED` without human sign-off only after all mandatory criteria for that capability pass and the AI Verifier independently confirms evidence, according to GOV-AUTONOMY-001. Work that depends on it stays locked until that evidence-backed decision is recorded.
- Never weaken acceptance criteria after seeing results, edit holdout labels to pass, remove failing tests or claim a research hypothesis succeeded without evidence.
- If a required Gate fails, mark that capability/task `BLOCKED`, preserve evidence and fix it; unrelated workstreams may continue when they do not depend on the blocked capability.

## Non-negotiable rules

- The owner has delegated all routine Git/GitHub operations, development, technical decisions, PR integration/merge, backup/restore maintenance and evidence-based Gate acceptance to AI under GOV-AUTONOMY-001. The owner does not perform code review or routine merge/Gate approval. The owner retains authority over the ultimate objective and explicitly reserved high-impact actions.
- Inspect the real repository, Git state, current branch, HEAD, uncommitted changes, code and tests before editing.
- Work on an isolated task branch/worktree. Never directly edit or merge `main`.
- Never overwrite, reset, clean, delete or format unrelated/uncommitted user work.
- Only modify files allowed by the active task. Scope expansion required for consistency may be decided by AI Technical Lead, recorded in the task brief, and checked by AI Verifier; never implement a capability before its real prerequisites are accepted. Milestone numbering alone does not define dependency.
- R2 technical/architecture/dependency decisions may be made autonomously by the AI Technical Lead when they preserve approved goals, are recorded as ADRs, and pass independent verification. R3 irreversible/destructive, credentials, privacy, billing, public publication and external-impact actions remain owner-approval-only as specified in GOV-AUTONOMY-001.
- Destructive Git commands, force push, history rewrite, bulk deletion, data reset and secret/config changes are prohibited without explicit operation-specific approval.
- Do not introduce vendor SDKs into the neural core. External models must use versioned adapters.
- Every independently replaceable capability must obey `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`: callers depend on versioned contracts, not concrete implementations; no module may leak private implementation types across its boundary.
- Do not call a capability replaceable or hot-swappable merely because it has a trait/config option. Meet the conformance, lifecycle, migration, atomic-generation, rollback and verification requirements in document 21.
- Runtime replacements must use prepare/validate/activate/drain/rollback semantics. Never overwrite the active implementation, network state or dataset revision in place as the first step.
- Do not assume Rust has a stable native plugin ABI. Never exchange Rust trait objects or compiler-layout-dependent Rust types across independently built dynamic-library boundaries; follow the safe execution options in document 21.
- Treat external model outputs and retrieved content as untrusted proposals; validate schemas, bounds, provenance and representation spaces.
- Co-activation and synaptic weights do not prove truth or causality.
- Keep structural growth bounded, graph updates controlled and persistent data versioned/recoverable.
- Do not remove tests, weaken checks, hardcode expected answers or use placeholders to fake completion.
- Do not claim tests, benchmarks, implementation or acceptance that were not actually completed.
- Do not report only milestone IDs or completion percentages to the Owner. Report concrete functions in plain Chinese, their purpose, actual delivered behavior, test purpose/results and copyable manual reproduction steps.
- Keep feature status and test execution status separate: a task may be IN_PROGRESS while individual tests are PASS. A green CI run does not itself mean a feature is merged or Gate-ACCEPTED.
- A test name without its purpose, a command without its expected result, or a Demo presented as an acceptance test is incomplete documentation.
- Keep `PLANNED`, `IN_PROGRESS`, `IMPLEMENTED`, and `VERIFIED` distinct.
- Update `PROJECT_LEDGER.md` as an index of active tasks, dependencies, PR/CI/Gate/backup events and workstream checkpoint links. Update `01_PROJECT_STATUS.md` only when stable engineering baseline or owner-delegation policy changes; never copy feature status or live HEAD/CI snapshots into it.
- Update the active workstream checkpoint after each complete logical slice, before long/risky operations, after test/CI/PR changes, and before a likely timeout/context switch. Commit and push the checkpoint to the task branch whenever safe.
- Complete `templates/MILESTONE_GATE_REVIEW.md` at every milestone boundary. AI Gate Manager may set `ACCEPTED` only after mandatory criteria and independent verification pass; no next-stage code before that recorded decision.

## Required task behavior

Before writing, record in the task brief: repository state, task ID, milestone, risk level, allowed files, planned changes, acceptance criteria, verification plan and the unique workstream checkpoint path. Commit/push the initial checkpoint before substantive implementation. Do not interrupt the owner for routine choices covered by GOV-AUTONOMY-001.

After writing, report: exact changed paths, diff summary, exact commands run, actual pass/fail/not-run results, commit hash (if any), known limitations, risks and updated project state. The durable task state belongs in the pushed workstream checkpoint, not only in the report or chat.

If the repository contains another contributor's uncommitted changes, stop and isolate the task. If a reserved owner-only action or irreversible data-loss risk appears, preserve state and request operation-specific authorization; do not improvise destructive recovery.

## Source of truth

- `docs/FEATURE_VERIFICATION_CATALOG.md`: the sole source of truth for per-feature status, delivered behavior, test-purpose summary and links to complete test guides.
- `PROJECT_LEDGER.md` and `01_PROJECT_STATUS.md`: engineering state, dependencies, CI/Git evidence and handoff; they must not duplicate the per-feature status matrix.
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`: requirement and verification coverage.
- `09_ARCHITECTURE_DECISIONS.md`: accepted architecture choices.
- `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`: binding cross-system modularity, hot-swap, versioning, migration and rollback standard.
- `02_VISION_REQUIREMENTS.md` and `12_FINAL_TARGET_STATE.md`: long-term requirements and target.
- Actual code/tests/CI: evidence of what exists and works.
- `docs/FEATURE_VERIFICATION_STANDARD.md`: binding single-source and self-contained test-guide rules.
- `docs/FEATURE_VERIFICATION_CATALOG.md`: the only per-feature progress table.
- `docs/verification/*.md`: one complete, self-contained test operation guide per implemented/in-progress feature or closely related feature group.
- `docs/AI_INTERRUPTION_RECOVERY.md` and `workstreams/<TASK-ID>.md`: mandatory procedures and durable execution checkpoint for safe resumption.

When these disagree, do not silently choose; record the conflict and request a decision or create a scoped reconciliation task.
