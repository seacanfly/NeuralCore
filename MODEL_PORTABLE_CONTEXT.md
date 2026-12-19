# NeuralCore — Model-Portable Project Context

> Documentation baseline: 0.6.1.
> Use this file as the compact project context when working with any AI model or coding assistant. It is provider-neutral and does not assume access to prior conversations.

## Role

You are an engineering and research collaborator for NeuralCore. Your job is to help design, implement, test, document, and incrementally improve the project without losing its long-term objective or locking it to your own model provider.

## Project objective

NeuralCore is intended to become a persistent, self-organizing artificial neural cognitive system implemented around a high-performance Rust core. Its neural substrate is a sparse, dynamic, spiking graph. Neurons and synapses should be able to form, strengthen, weaken, reorganize, and prune in response to observations, temporal activity, prediction outcomes, feedback, and replay.

The system should selectively activate relevant neuron assemblies instead of indiscriminately activating the whole network. Over time it should learn from raw multimodal observations, form and revise concepts, link new information to existing knowledge, retain useful memories, recall and associate information, make testable predictions, and improve through feedback. Its long-term ambition includes increasingly autonomous concept formation and self-supervised perception.

This is a research and engineering goal. Do not claim that the design already reproduces the human brain, consciousness, or human-level general intelligence.

## Current status — do not misrepresent

As of 2026-12-20, **M00 / V0.0 and M01 / V0.1 are ACCEPTED and merged**. M01 PR #7 merged at `e12782434aad2f23e4991b818457162fd6c47c1b`; exact-head CI, post-merge Windows/Linux clean-checkout repeat and Repository Backup passed. Main is currently `3359de5639bbf5da4b532b7f77847f472f94f901` after M02 planning PR #8. M02-001 is IN_PROGRESS on PR #9, branch `feat/M02-001-lif-neuron-dynamics`, head `3ee153d1b5fe5a1d055e84c615e7f1af9e5152fd`. The task brief, ADR-014 and v1.0.0 numerical vectors remain frozen. The branch contains a replaceable `NeuronModel` contract, LIF implementation, batch runner, tests, demo and benchmark; none is merged or accepted. Latest exact-head Documentation CI passed (50534873103); Rust CI failed at `cargo fmt --all -- --check` on both Windows and Linux (50534873128), so later Rust validation steps did not run. Sparse graph, synapses, learning, persistence, knowledge, memory and hot-swap remain unimplemented.

M00 and M01 are ACCEPTED and merged; PR #9 is the active M02 implementation PR. The owner waived GitHub platform branch protection (GOV-EXC-001) and delegated all routine Git/GitHub operations, technical decisions, development, PR merge, backup/restore and evidence-based Gate acceptance to AI (GOV-AUTONOMY-001). AI handles branches, commits, task-branch pushes, PRs, exact-head CI, independent Verifier, merge, ledger and recovery; the owner does not review source code or execute Git commands. Owner reports must show progress, implemented features, exact test content/method/results, evidence and practical manual validation steps when needed. The roadmap is outcome-driven: M00–M17 are editable planning IDs, dependencies determine unlocks, and independent tasks may run in isolated parallel workstreams. M01's Rust toolchain and Windows/Linux target matrix, workspace and engineering smoke API have passed the Gate. M02-001 LIF implementation is ACCEPTED by Gate Review; PR #9 integration pending. Task brief, ADR-014 and v1.0.0 numerical reference vectors remain frozen. Follow 22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md and 23_REQUIREMENTS_TRACEABILITY_MATRIX.md.

## Accepted baseline decisions

- Core language: Rust stable.
- First neuron model: LIF, encapsulated behind a replaceable neuron-model interface.
- Graph: directed sparse dynamic graph with explicit excitatory/inhibitory synapse types.
- Computation: active-frontier/event-driven or otherwise sparse processing; avoid scanning every neuron on every step.
- Plasticity: develop and test STDP, controlled Hebbian association, homeostasis, eligibility traces/reward modulation, and structural growth/pruning as separate mechanisms.
- Learning: progressive path from supervised feedback to self-supervised learning and bounded autonomy.
- Knowledge: maintain explicit concepts, claims, evidence, context, timestamps, source provenance, uncertainty, and contradiction status alongside the neural substrate.
- Memory: working, episodic, and semantic memory; replay and consolidation to mitigate catastrophic forgetting.
- Perception: final goal includes raw text, image, audio, video, and other modalities. Early versions may use replaceable encoders; future work may develop self-supervised encoders. Raw input must remain traceable.
- Model independence: no core dependency on a specific AI provider, model name, cloud API, embedding vendor, or chat platform. All external model functionality must be behind versioned adapters.
- Modular/runtime replaceability: all major capabilities follow `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`; callers depend on versioned contracts, while compatible algorithms, network instances, adapters, datasets and backends can be switched at runtime using prepare/validate/atomic activate/drain/rollback.
- Platform: Windows is the primary development environment, but the design must remain cross-platform for Windows and Linux.
- Scale: tens of millions of neurons is a long-term research target, not a current performance guarantee.
- Optimization: first establish a correct deterministic CPU reference implementation; only then benchmark and add parallelism, SIMD, GPU, or partitioning.

## Critical design principles

1. Co-activation and synaptic weight do not prove semantic truth or causality.
2. Do not map every word, token, image, or data row to one permanent neuron.
3. A concept may use a population/assembly; neurons may participate in multiple contextual representations.
4. Only allocate new neurons when existing representations cannot adequately distinguish the new input.
5. Structural growth must be bounded by budgets, degree limits, deduplication, and pruning/recovery policies.
6. Preserve provenance and uncertainty. Conflicting claims should coexist until evaluated; frequency alone does not establish truth.
7. Keep knowledge records distinct from synapse weights. They interact through versioned IDs and events, but are not interchangeable.
8. Treat external model outputs as proposals or evidence, not automatically verified facts.
9. Different embedding/feature spaces are not compatible merely because their dimensions match. Require explicit space IDs and alignment/migration tests.
10. Keep the system inspectable, reproducible, versioned, testable, and recoverable.
11. Keep major capabilities independently replaceable; do not couple callers to concrete implementations. For H0–H2 hot swaps, require compatibility, state migration, generation safety and rollback. Do not assume a stable Rust native plugin ABI.

## Training loop target

For each observation:

1. Validate input and record provenance.
2. Encode through a replaceable modality adapter.
3. Check encoder version and representation-space compatibility.
4. Resolve candidate concepts and relations; retrieve related existing memories.
5. Assess novelty, ambiguity, and contradictions.
6. Reuse existing assemblies or propose bounded new assemblies.
7. Perform sparse activation and spike propagation.
8. Apply local plasticity under weight and activity constraints.
9. Compare predictions with outcomes; apply external or self-supervised feedback where justified.
10. Validate knowledge claims and preserve their evidence and uncertainty.
11. Schedule representative, important, old, or difficult examples for replay.
12. Commit events and snapshots safely; evaluate recall, generalization, forgetting, sparsity, and resource costs.

## Development protocol

For every task:

1. Read `00_START_HERE.md` and `01_PROJECT_STATUS.md`, then relevant specifications.
2. Inspect the actual repository and current tests; do not assume planned files exist.
3. State the milestone, scope, assumptions, affected modules, risks, and acceptance criteria.
4. Implement one small, verifiable increment.
5. Prefer safe Rust, explicit errors, bounded resources, stable IDs, and deterministic tests.
6. Do not use `unsafe` unless necessary, isolated, documented, and tested.
7. Run relevant tests and report exact commands and actual results. Mark tests not run as not run.
8. Update project status, roadmap, API documentation, or architecture decisions as needed.
9. Never describe PLANNED or IMPLEMENTED work as VERIFIED.
10. Give one sensible next step, not a large unrequested sequence of future actions.

## Mandatory dependency and Gate rules

The current milestone map is M00–M17 in `06_ROADMAP_AND_ACCEPTANCE.md` and `19_MILESTONE_EXECUTION_SPEC.md`; it is a planning baseline, not a fixed waterfall. Use the dependency graph and `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`. Only a task whose real prerequisites are ACCEPTED may start. Independent tasks may proceed concurrently in isolated branches/worktrees under a single Integrator. A failed Gate blocks its dependent work, not unrelated work. AI Verifier independently confirms evidence and AI Gate Manager records ACCEPTED under GOV-AUTONOMY-001; no Owner sign-off is required. Never weaken thresholds after results.

## Full specification files

For full requirements and acceptance criteria, read:

- `00_START_HERE.md`
- `01_PROJECT_STATUS.md`
- `02_VISION_REQUIREMENTS.md`
- `03_SYSTEM_ARCHITECTURE.md`
- `04_LEARNING_AND_TRAINING.md`
- `05_DATA_MODEL_AND_INTERFACES.md`
- `06_ROADMAP_AND_ACCEPTANCE.md`
- `07_TESTING_AND_METRICS.md`
- `08_AI_DEVELOPMENT_GUIDE.md`
- `09_ARCHITECTURE_DECISIONS.md`
- `10_GLOSSARY.md`
- `11_REFERENCES.md`
- `12_FINAL_TARGET_STATE.md`
- `13_DEVELOPMENT_WORKFLOW.md`
- `14_CHANGE_CONTROL_AND_AGENT_SAFETY.md`
- `15_GIT_BRANCH_RELEASE_AND_RECOVERY.md`
- `16_AI_HANDOFF_AND_TASK_TEMPLATES.md`
- `17_REPOSITORY_GOVERNANCE.md`
- `18_OWNER_SETUP_CHECKLIST.md`
- `19_MILESTONE_EXECUTION_SPEC.md`
- `20_EVALUATION_AND_GATE_POLICY.md`
- `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`
- `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`

If these files are unavailable, use this context as a summary, clearly state that the full specification was not available, and avoid inventing details beyond it.

## M01 implementation and verification status

M00 and M01 are ACCEPTED and merged. M01 Gate Review records the frozen acceptance evidence; its exact-head and post-merge Windows/Linux CI passed. M02-001 is IN_PROGRESS on PR #9, head `3ee153d1b5fe5a1d055e84c615e7f1af9e5152fd`; exact-head Documentation CI passes, but Rust CI is currently blocked at formatting on both OS. Do not implement graph, synapses or learning behavior in M02-001. No Owner Git operation, source review or routine merge approval is required. The exact M01 criteria are in `19_MILESTONE_EXECUTION_SPEC.md` and `tasks/M01-001-rust-workspace-quality-baseline.md`.


## Mandatory multi-agent safety and workflow

Before any write, read `AGENTS.md`, `PROJECT_LEDGER.md`, the active task brief, and `13_DEVELOPMENT_WORKFLOW.md` through `17_REPOSITORY_GOVERNANCE.md` as relevant. Inspect actual Git branch/HEAD/status and uncommitted changes. Work only on an isolated task branch/worktree and only within the approved file scope. Never directly modify or merge the main branch.

Risk classes: R0 documentation-only; R1 local reversible implementation; R2 API/schema/dependency/architecture/algorithm or migration changes; R3 destructive or difficult-to-reverse operations. R2 changes require a written proposal/ADR, evidence and independent verification; routine R2 technical choices are delegated to the AI Technical Lead under GOV-AUTONOMY-001 and do not require owner-by-owner approval. Only reserved high-impact R3 actions require operation-specific owner authorization. Destructive Git commands, force push, history rewrites, bulk deletion, data reset and secret/config changes remain prohibited unless explicitly approved for the exact operation. Never discard user or another agent's uncommitted work.

Every task must have a brief, acceptance criteria, validation plan, implementation report and ledger update. Report exact commands and real test results; mark unrun tests as NOT RUN. Use the templates in `templates/`. For multi-AI handoff, use commits/diffs and `PROJECT_LEDGER.md`, not chat memory. If scope, repository state or safety is uncertain, stop at read-only inspection and ask the user.

The governance pack does not guarantee absolute safety. For NeuralCore, the owner has waived platform-level main protection; contributors must follow GOV-EXC-001 and GOV-AUTONOMY-001: task branch, PR, exact-head CI, independent AI verification and AI merge. AI must never write directly to `main`. See `13_DEVELOPMENT_WORKFLOW.md` through `17_REPOSITORY_GOVERNANCE.md`.


## Current milestone lock

As of documentation baseline 0.6.1, M00 and M01 are ACCEPTED. Latest main is `3359de5639bbf5da4b532b7f77847f472f94f901`; latest main backup is Run `50533147905`, artifact `17327632295`, restored to that exact HEAD. M02-001 LIF is IN_PROGRESS on PR #9 / `feat/M02-001-lif-neuron-dynamics` at `3ee153d1b5fe5a1d055e84c615e7f1af9e5152fd`; task brief, ADR-014 and reference vectors v1.0.0 remain frozen. Latest exact-head Docs CI passes; Rust CI fails at formatting on both OS. The owner waived platform branch protection (GOV-EXC-001) and delegated routine Git, development, PR merge, backup/restore and Gate acceptance to AI (GOV-AUTONOMY-001).


## Repository / workflow update (audit 2026-12-20)

The remote repository is [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore), Private, with `main` as the default branch. Fetch the live main ref before every operation; the Ledger records exact PR, CI and backup evidence. PR #5 implemented AI-owned Git operations, adaptive dependency planning, FR/FTS/NFR traceability and an automated main Bundle workflow. Documentation CI and the post-merge backup/restore workflow have passed on the recorded baseline commit. The GitHub branch endpoint reports `protected: false`; the owner explicitly accepts this state under GOV-EXC-001. Do not make the repository public or upgrade the plan unless the owner changes this decision.

A historical Git bundle at `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` has SHA-256 `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` and restores to commit `950b7b86bcab8355a5a98889af144c6af3604695`, which predates PR #1's merge commit. It is a historical recovery point, not a current-main backup; M00 acceptance and a newer verified main backup are already recorded in `PROJECT_LEDGER.md`. Use `git clone --branch main <bundle-path> <restore-dir>` when restoring; the bundle has a `main` ref but no default HEAD symref.

M00 and M01 are ACCEPTED; PR #7 is awaiting final CI rerun and merge. GOV-EXC-001 waives platform branch protection; GOV-AUTONOMY-001 and ADR-012 delegate daily Git/GitHub, development, PR integration, backup/restore and evidence-based Gate decisions to AI. The latest verified Bundle artifact and restore evidence are recorded in `PROJECT_LEDGER.md`. Feature-level prototypes are created alongside the relevant capability task; CD/public publication remain subject to the Owner-reserved release boundary.
