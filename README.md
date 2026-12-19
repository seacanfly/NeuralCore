# NeuralCore

NeuralCore is a Rust-first research and engineering project for a sparse, dynamic, plastic neural-computation core. Its long-term goal is a continuously learning system that can form and revise associations, selectively activate relevant neural assemblies, preserve traceable knowledge, and progressively develop recall, prediction, generalization, and autonomous learning capabilities.

> **Current project state:** M00 / V0.0 — specification and repository bootstrap. No neural-core implementation is claimed as complete. M01 remains locked until the owner accepts M00.

## Start here

1. Read [`AGENTS.md`](AGENTS.md) before making any changes.
2. Read [`00_START_HERE.md`](00_START_HERE.md) for the project definition and document order.
3. Read [`PROJECT_LEDGER.md`](PROJECT_LEDGER.md) for the current milestone, task, branch, and verified state.
4. Use [`19_MILESTONE_EXECUTION_SPEC.md`](19_MILESTONE_EXECUTION_SPEC.md) and [`20_EVALUATION_AND_GATE_POLICY.md`](20_EVALUATION_AND_GATE_POLICY.md) as the binding milestone and acceptance specifications.
5. Use the task and review templates in [`templates/`](templates/).

## Current milestone

- Active milestone: **M00 — specification and engineering governance**.
- M01 Rust workspace and quality baseline: **LOCKED**.
- M02 LIF neuron implementation: **LOCKED**.
- CI currently validates the documentation baseline only. Rust CI is added in M01; no deployment/CD pipeline is enabled at this stage.

## Repository layout

- Root Markdown files: normative project specifications, status, and AI instructions.
- `templates/`: task briefs, change proposals, handoffs, implementation reports, benchmark specifications, ADRs, and gate reviews.
- `scripts/`: repository checks that do not require third-party Python packages.
- `.github/workflows/`: minimal documentation CI; Rust build/test CI is deferred to M01.
- `experiments/`: isolated, non-production research prototypes. Nothing here becomes core code without an accepted milestone task and review.
- `docs/research/`: non-binding technical exploration notes. No technology listed there is an adopted dependency.
- `docs/REPOSITORY_BOOTSTRAP.md`: exact local Git, remote GitHub, branch protection, backup and CI setup instructions.

## Local validation

Run from the repository root:

```bash
python scripts/validate_docs.py
```

This checks required governance files and the M00–M17 milestone map. It does **not** validate neural behavior, compile Rust, or prove that remote GitHub protection is configured.

## GitHub repository and safety baseline

The remote repository is [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore), currently **Private**, with `main` as its default branch. The latest audited `main` commit is `950b7b86bcab8355a5a98889af144c6af3604695` (audit date: 2026-12-20).

**Platform state: `main` is not protected** (`protected: false`). The owner has explicitly waived GitHub branch protection and rulesets; the repository will remain Private and no plan upgrade is required. This is a documented policy exception, not a technical control. GitHub can still permit direct pushes, force pushes, or branch deletion according to user permissions. Compensating controls are mandatory: AI agents use task branches only, changes go through PRs, CI must pass for the exact PR head, an AI Verifier must independently pass the change, and the AI Integrator merges the PR. AI never writes directly to `main`; no owner code review or per-PR merge approval is required. See `docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md`.

The Documentation CI workflow is active. Main push run [`50513484944`](https://github.com/seacanfly/NeuralCore/actions/runs/50513484944) succeeded on Ubuntu and Windows for commit `950b7b86bcab8355a5a98889af144c6af3604695`. The latest exact-head PR validation is recorded in the Pull Request checks and `PROJECT_LEDGER.md`; the AI Integrator must always use the live PR head SHA and confirm every applicable CI job is green before merging. Because platform branch protection is intentionally waived, AI manually verifies exact-head CI results before merging; GitHub does not enforce required checks. Rust CI remains an M01 deliverable.

A Git bundle matching the audited `main` commit is maintained as a downloadable recovery artifact outside the GitHub working repository. Its SHA-256 checksum and restore command are recorded in `PROJECT_LEDGER.md`. A second long-term off-device copy is recommended as additional redundancy, but routine development does not require the owner to manage each backup manually.

The local clone's own `origin` URL and working-tree state must be checked on the owner's machine; remote repository access does not prove local Git configuration.

## License

No license has been selected. Do not assume the repository is open source or add a license without the owner's explicit decision.
