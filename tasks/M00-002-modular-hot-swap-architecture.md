# M00-002 — Modular and runtime hot-swap architecture standard

- Task ID: M00-002
- Milestone: M00 / V0.0 — specification freeze and engineering governance
- Status: VERIFIED / MERGED — integrated in PR #2 (merge commit `f46124649eca5610001f692078c1a081fcd367de`)
- Owner: Project owner; routine architecture decisions delegated to AI under GOV-AUTONOMY-001
- Risk: R2 — cross-cutting architecture/interface contract; documentation and ADR only
- Branch: `docs/m00-modular-hot-swap-architecture` (merged to `main` via PR #2)
- Base commit: `76fb19098a071df06a1460103fb6003513a53218`
- Repository: `seacanfly/NeuralCore` (Private)

## Objective

Define a mandatory architecture contract so neural models, algorithms, learning rules, encoders, datasets, retrieval, memory, persistence, schedulers and other capabilities can be replaced independently. Runtime replacement should avoid restarting the NeuralCore host process wherever compatibility and safe state migration permit.

## Baseline

- Repository exists; PR #1 is merged.
- Current `main` HEAD at task creation: `76fb19098a071df06a1460103fb6003513a53218`.
- M00 remains the active milestone; no Rust neural-core implementation is accepted.
- Existing docs already describe adapters, versioned schemas, model independence and replaceable strategies, but do not define a complete host registry, lifecycle, state migration, atomic activation, rollback or hot-swap acceptance contract.

## Scope

Documentation and architecture decision only. Add a normative modular/runtime reconfiguration specification and align the existing vision, architecture, interface, ADR, start-here, status and portable-context documents.

## Allowed paths

- `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` (new)
- `tasks/M00-002-modular-hot-swap-architecture.md` (new)
- `02_VISION_REQUIREMENTS.md`
- `03_SYSTEM_ARCHITECTURE.md`
- `05_DATA_MODEL_AND_INTERFACES.md`
- `06_ROADMAP_AND_ACCEPTANCE.md`
- `09_ARCHITECTURE_DECISIONS.md`
- `12_FINAL_TARGET_STATE.md`
- `00_START_HERE.md`
- `README.md`
- `AGENTS.md`
- `MODEL_PORTABLE_CONTEXT.md`
- `01_PROJECT_STATUS.md`
- `PROJECT_LEDGER.md`
- `docs/gates/M00_GATE_REVIEW_2026-12-20.md`
- `tasks/M01-001-rust-workspace-quality-baseline.md`

No Rust source, dependency, workflow, secret, credential, repository visibility, Git protection, billing or deployment changes.

## Planned architecture contract

1. Stable capability contracts and ports/adapters; core code depends on interfaces, not concrete implementations.
2. A runtime module registry, capability negotiation, versioned manifests, lifecycle and audit events.
3. Prepare → validate → state import/migration → shadow/canary → atomic activation → drain → finalize, with rollback.
4. Versioned state and data revisions; stable IDs, representation-space IDs and schema migrations.
5. Independent replacement for network instances, neuron models, graph/compute backends, plasticity/learning/activation algorithms, encoders, dataset sources, retrieval, memory and persistence.
6. Tiered replacement levels: config/routing, stateless strategy, stateful migration, and host/process-level upgrades.
7. Rust-specific safety: no unstable Rust ABI assumptions; built-in strategies, WASM or isolated workers, and a narrowly governed stable ABI only if justified by benchmarks.
8. Hot-swap, compatibility, failure-injection, rollback, state-consistency and performance test requirements.

## Explicit exclusions

- No Rust implementation of runtime registry, plugin loader, engine, network, neuron, learning algorithm or data migration in M00.
- No commitment to a particular WASM runtime, IPC framework, database, dynamic-library loader or third-party crate.
- No promise that an incompatible host executable/runtime update can happen without process restart.
- No weakening of existing M00/M01/M02 milestone boundaries.

## Acceptance criteria

- The new architecture specification is normative, specific, internally consistent and linked from project entry points.
- Existing vision, architecture, data/interface and final-target documents agree with it.
- Stable API/schema/representation versioning and incompatible migration behavior are explicit.
- Runtime switch and rollback lifecycle is explicit; unsafe partial activation is prohibited.
- All major capability classes are mapped to replacement semantics.
- M01 remains a workspace/quality-baseline task and does not prematurely implement neural behavior or the hot-swap runtime.
- Local docs validation and PR documentation CI pass; AI Verifier independently checks the complete diff and evidence.

## Verification plan

- Run `python scripts/validate_docs.py` in a clean clone if a repository checkout is available.
- Confirm every newly added relative Markdown link resolves.
- Inspect the complete diff for contradictions with M00/M01 locks and existing governance.
- Verify the PR exact-head Documentation CI run on Ubuntu and Windows.
- AI Verifier records PASS/FAIL/BLOCKED independently; do not claim implementation or runtime hot swapping exists yet.

## Risks and mitigation

- Over-abstraction may harm hot-path performance: separate stable control-plane contracts from optimized data-plane internals; benchmark before selecting dispatch/runtime technologies.
- Stateful modules may not be directly compatible: require explicit migration, shadow validation and immutable prior revisions.
- Rust native plugin ABI/lifecycle hazards: forbid reliance on Rust's unstable ABI across independently built dynamic modules.
- Full process replacement is not identical to in-process hot swap: document the boundary and use rolling worker replacement where suitable.

## Completion report

- Deliverable: `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` and ADR-011, with requirements synchronized across 17 related specifications/status/task/validator files (18 PR paths total).
- Independent AI Verifier: PASS for the architecture/documentation task; content head `6f88d40590faaeeb8367445650bb7f03c04ef48f`.
- Exact-head CI for that verified content: Run `50521695028`; Ubuntu and Windows jobs both completed successfully. The validator checked all required files, M00–M17 ordering and local Markdown links.
- Scope: documentation and documentation validator only; no Rust source, dependencies, workflow configuration, secret, deployment, or repository settings changed.
- Runtime state: **NOT IMPLEMENTED**. This task freezes requirements; it does not claim a working plugin registry or hot-swap engine.
- Integration: PR #2 merged successfully using expected head `42b46496ca190d19c5d88e7df5c60b543f3fb0f2`; merge commit `f46124649eca5610001f692078c1a081fcd367de`.
- Final PR exact-head CI: Run `50521886175`; Ubuntu and Windows jobs both completed successfully.
- Remaining at project level: refresh and verify a Git bundle for the current main revision before overall M00 Gate acceptance. M00 remains IN_PROGRESS; M01 remains LOCKED.

