# NeuralCore

NeuralCore is a Rust-first research and engineering project for a sparse, dynamic, plastic neural-computation core. Its long-term goal is a continuously learning system that can form and revise associations, selectively activate relevant neural assemblies, preserve traceable knowledge, and progressively develop recall, prediction, generalization, and autonomous learning capabilities.

> **Current project state:** M00 / V0.0, M01 / V0.1 and M02 / V0.2 are ACCEPTED and merged. M02-001 LIF model, replaceable `NeuronModel` contract, generic batch runner, analytic tests, demo and informational benchmark passed exact-head Windows/Linux Rust CI and Documentation CI; AI Verifier PASS, M02 Gate Review ACCEPTED, post-merge CI and Repository Backup passed. PR #9 merged at `47652a6435f17e32b47500f465ce902c9fbcc3eb`. M03-001 sparse graph implementation is ACCEPTED and merged in PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; post-merge CI and Repository Backup passed.

## Start here

1. Read [`AGENTS.md`](AGENTS.md) before making any changes.
2. Read [`00_START_HERE.md`](00_START_HERE.md) for the project definition and document order.
3. Read [`PROJECT_LEDGER.md`](PROJECT_LEDGER.md) for the current milestone, task, branch, and verified state.
4. Use [`21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`](21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md) for the mandatory modularity and runtime hot-swap architecture.
5. Use [`19_MILESTONE_EXECUTION_SPEC.md`](19_MILESTONE_EXECUTION_SPEC.md) and [`20_EVALUATION_AND_GATE_POLICY.md`](20_EVALUATION_AND_GATE_POLICY.md) as the binding milestone and acceptance specifications.
6. Use the task and review templates in [`templates/`](templates/).
7. Read [`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`](22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md) for AI-owned Git operations, adaptive planning and owner-facing reports.
8. Read [`23_REQUIREMENTS_TRACEABILITY_MATRIX.md`](23_REQUIREMENTS_TRACEABILITY_MATRIX.md) for FR/FTS-to-module/test/Gate traceability.

## Current milestone

- Accepted Gate: **M00 — specification, governance, AI delegation, traceability and verified current-main recovery**.
- Accepted milestone: **M01 — Rust workspace and engineering quality baseline (ACCEPTED)**.
- Current accepted capability: **M02-001 — LIF neuron dynamics (Gate ACCEPTED and merged in PR #9)**.
- M02 LIF neuron implementation: **ACCEPTED and merged; post-merge CI and backup passed**.
- Active task: **M03-001 — sparse graph and deterministic event propagation (ACCEPTED and merged; post-merge CI/backup passed). Next unlocked capabilities: M04 sparse activation and M05 persistence.**.
- CI validates documentation, runs the M01/M02 Windows/Linux Rust quality and feature checks, and automatically backs up/restores main. No deployment/CD pipeline is enabled at this stage.

## Repository layout

- Root Markdown files: normative project specifications, status, and AI instructions.
- `templates/`: task briefs, change proposals, handoffs, implementation reports, benchmark specifications, ADRs, and gate reviews.
- `scripts/`: repository checks that do not require third-party Python packages.
- `docs/BUILDING_AND_TESTING.md`: frozen Rust toolchain, platform targets and local build/test commands.
- `.github/workflows/`: documentation CI, verified main-backup workflow, and the Windows/Linux Rust quality, LIF demo and benchmark workflow.
- `experiments/`: isolated, non-production research prototypes. Nothing here becomes core code without an accepted milestone task and review.
- `docs/research/`: non-binding technical exploration notes. No technology listed there is an adopted dependency.
- `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`: mandatory system-wide contract, module registry, state migration, hot-swap lifecycle, rollback and verification standard.
- `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`: AI-owned Git operations, adaptive planning and owner reporting.
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`: requirement-to-module/test/Gate traceability.
- `docs/REPOSITORY_BOOTSTRAP.md`: exact local Git, remote GitHub, branch protection, backup and CI setup instructions.

## Build and test

The M01 toolchain and target matrix are pinned. See [`docs/BUILDING_AND_TESTING.md`](docs/BUILDING_AND_TESTING.md) for exact Windows/Linux build, test and CLI smoke commands. The quick smoke operation is:

```bash
cargo run --locked -- health local-smoke
```

## Local specification validation

Run from the repository root:

```bash
python scripts/validate_docs.py
```

This checks required governance files, M00–M17 planning headings, FR/FTS/NFR coverage, AI delegation policy sections, backup/Rust CI safeguards and local Markdown links. Rust compilation and tests run separately in the pinned cross-platform Rust CI. It does **not** validate neural behavior or prove remote GitHub settings.

## GitHub repository and safety baseline

The remote repository is [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore), currently **Private**, with `main` as its default branch. Consult `PROJECT_LEDGER.md` and the live GitHub ref for the current exact `main` HEAD; do not rely on a commit SHA copied into this overview.

**Platform state: `main` is not protected** (`protected: false`). The owner has explicitly waived GitHub branch protection and rulesets; the repository will remain Private and no plan upgrade is required. This is a documented policy exception, not a technical control. GitHub can still permit direct pushes, force pushes, or branch deletion according to user permissions. Compensating controls are mandatory: AI agents use task branches only, changes go through PRs, CI must pass for the exact PR head, an AI Verifier must independently pass the change, and the AI Integrator merges the PR. AI never writes directly to `main`; no owner code review or per-PR merge approval is required. See `docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md`.

The Documentation CI workflow is active. The main push and PR checks for each change must be verified against the exact commit being integrated; the latest run IDs and results are recorded in `PROJECT_LEDGER.md` and the live PR checks. The AI Integrator must always use the live PR head SHA and confirm every applicable CI job is green before merging. Because platform branch protection is intentionally waived, AI manually verifies exact-head CI results before merging; GitHub does not enforce required checks. Rust CI runs the M01 quality baseline and accepted M02 LIF checks on the frozen Windows/Linux matrix.

The AI-managed Repository Backup workflow creates a verified current-main Git bundle on each main push and weekly, then stores it as a downloadable GitHub Actions artifact with SHA-256 and restore manifest (90-day artifact retention, subject to repository limits). The artifact is a separate recovery copy from the Git ref, but it remains within GitHub; it is not an independent cross-provider/offline backup. The ledger records the exact commit, artifact ID, checksum and restore result.

The connected GitHub integration cannot see an unconnected offline local clone or its uncommitted files. This is an observability boundary, not a routine owner task: AI works from the verified remote in an isolated clone/worktree and asks for local-only material only when it is genuinely required and cannot be reconstructed.

## Architecture guarantees

The long-term design requires capabilities to be replaceable through versioned contracts. Compatible configuration, algorithm, network-instance, adapter, dataset and backend changes should be staged and activated at runtime without restarting the NeuralCore host (H0–H2), with state migration, generation-safe draining and rollback. Host/runtime ABI upgrades may require a controlled restart (H3). See [the mandatory architecture standard](21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md). This is a design requirement, not a claim that hot-swap code already exists.

## License

No license has been selected. Do not assume the repository is open source or add a license without the owner's explicit decision.
