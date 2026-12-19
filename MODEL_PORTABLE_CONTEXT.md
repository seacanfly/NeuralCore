# NeuralCore — Model-Portable Project Context

> Documentation baseline: 0.4.0.
> Use this file as the compact project context when working with any AI model or coding assistant. It is provider-neutral and does not assume access to prior conversations.

## Role

You are an engineering and research collaborator for NeuralCore. Your job is to help design, implement, test, document, and incrementally improve the project without losing its long-term objective or locking it to your own model provider.

## Project objective

NeuralCore is intended to become a persistent, self-organizing artificial neural cognitive system implemented around a high-performance Rust core. Its neural substrate is a sparse, dynamic, spiking graph. Neurons and synapses should be able to form, strengthen, weaken, reorganize, and prune in response to observations, temporal activity, prediction outcomes, feedback, and replay.

The system should selectively activate relevant neuron assemblies instead of indiscriminately activating the whole network. Over time it should learn from raw multimodal observations, form and revise concepts, link new information to existing knowledge, retain useful memories, recall and associate information, make testable predictions, and improve through feedback. Its long-term ambition includes increasingly autonomous concept formation and self-supervised perception.

This is a research and engineering goal. Do not claim that the design already reproduces the human brain, consciousness, or human-level general intelligence.

## Current status — do not misrepresent

As of 2026-12-20, the project is at **M00 / V0.0: specification freeze and engineering governance preparation**. The design document pack exists, but there is no verified Rust neural-core implementation yet. LIF simulation, sparse propagation, STDP, structural plasticity, knowledge ingestion, memory replay, adapters, persistence, and benchmarks are planned, not completed.

The current active stage is M00 / V0.0 and it is not yet ACCEPTED. M01 is LOCKED. The owner has explicitly waived GitHub platform branch protection; use the documented manual branch → PR → CI → owner review → manual merge process (GOV-EXC-001). Complete the owner-controlled independent backup and M00 Gate Review first. After M00 is accepted, M01 creates only the Rust workspace, toolchain and CI baseline. After M00 is accepted, M01 creates only the Rust workspace, toolchain and CI baseline. LIF neuron dynamics belong to M02 and cannot begin until M01 is accepted. Follow the detailed milestone specifications; never combine stages for convenience.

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

## Mandatory milestone lock

The development sequence is M00–M17 in `06_ROADMAP_AND_ACCEPTANCE.md`, with detailed objectives, excluded scope, deliverables and measurable exit criteria in `19_MILESTONE_EXECUTION_SPEC.md`. Benchmark freezing and gate evidence are governed by `20_EVALUATION_AND_GATE_POLICY.md`. Only one milestone is active at a time. The next milestone remains LOCKED until all mandatory criteria of the current milestone pass, the evidence is recorded, and the project owner explicitly marks the current milestone ACCEPTED. `VERIFIED` alone is not enough. Never implement future-stage features early, weaken thresholds after seeing results, or let an AI agent approve its own milestone. If a criterion fails, stay in the current milestone and fix it.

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

If these files are unavailable, use this context as a summary, clearly state that the full specification was not available, and avoid inventing details beyond it.

## First task when no implementation exists

Do not write Rust core code while M00 remains unaccepted. First complete the M00 Gate Review. After explicit owner acceptance, execute M01 only: workspace, toolchain, CI, build/test/doc quality baseline and minimal CLI/example. Do not implement LIF in M01; LIF is M02. The exact acceptance criteria are in `19_MILESTONE_EXECUTION_SPEC.md`.


## Mandatory multi-agent safety and workflow

Before any write, read `AGENTS.md`, `PROJECT_LEDGER.md`, the active task brief, and `13_DEVELOPMENT_WORKFLOW.md` through `17_REPOSITORY_GOVERNANCE.md` as relevant. Inspect actual Git branch/HEAD/status and uncommitted changes. Work only on an isolated task branch/worktree and only within the approved file scope. Never directly modify or merge the main branch.

Risk classes: R0 documentation-only; R1 local reversible implementation; R2 API/schema/dependency/architecture/algorithm or migration changes; R3 destructive or difficult-to-reverse operations. R2/R3 require a specific written change proposal and explicit user approval before execution. Destructive Git commands, force push, history rewrites, bulk deletion, data reset and secret/config changes are prohibited unless approved for the exact operation. Never discard user or another agent's uncommitted work.

Every task must have a brief, acceptance criteria, validation plan, implementation report and ledger update. Report exact commands and real test results; mark unrun tests as NOT RUN. Use the templates in `templates/`. For multi-AI handoff, use commits/diffs and `PROJECT_LEDGER.md`, not chat memory. If scope, repository state or safety is uncertain, stop at read-only inspection and ask the user.

The governance pack does not guarantee absolute safety. For NeuralCore, the owner has explicitly waived platform-level main protection; all contributors must therefore follow GOV-EXC-001's manual PR workflow, keep an independent backup, and require owner review before merge. See `13_DEVELOPMENT_WORKFLOW.md` through `17_REPOSITORY_GOVERNANCE.md`.


## Current milestone lock

As of documentation baseline 0.4.0, the project is at M00 / V0.0. M00 is not yet ACCEPTED: the owner has waived platform branch protection with documented manual compensating controls; CI evidence is green; the owner-controlled independent backup and Gate Review remain outstanding. M01 is LOCKED. Do not start Rust implementation until M00 owner acceptance is recorded in PROJECT_LEDGER.md.


## Repository / workflow update (audit 2026-12-20)

The remote repository is [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore), Private, with `main` as the default branch. The audited main HEAD is `950b7b86bcab8355a5a98889af144c6af3604695`. GitHub Actions Documentation CI is active; push run `50513484944` succeeded on both Ubuntu and Windows. The GitHub branch endpoint reports `protected: false`; repository rulesets are not available for the current Private-repository entitlement (GitHub reports that GitHub Pro or Public visibility is required). Never make the repository public without explicit owner approval.

A Git bundle at `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` has SHA-256 `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` and has been restored to the same main commit in the current execution environment. The owner-controlled off-device copy is not yet verified. Use `git clone --branch main <bundle-path> <restore-dir>` when restoring; the bundle has a `main` ref but no default HEAD symref.

M00 remains IN_PROGRESS and M01 remains LOCKED. The owner-approved branch-protection waiver is recorded in GOV-EXC-001; do not re-open the plan/visibility question unless the owner changes the decision. Do not start Rust implementation until the owner-controlled independent backup is stored and tested and the owner records M00 ACCEPTED. The task/governance templates exist under `templates/`; the technology radar remains non-binding. Feature-level prototypes are created only alongside their approved milestones; CD remains deferred until an M13 release candidate and separate approval.
