# Changelog

## 0.2.0 — M02 LIF neuron dynamics (accepted and merged)

- Added the replaceable `NeuronModel` contract and public LIF domain types.
- Implemented f64 exact exponential integration, endpoint spike timestamps, reset and absolute-deadline refractory behavior.
- Added a sequential generic batch runner with explicit partial-progress errors.
- Added analytic/boundary/determinism tests, a deterministic LIF example and a dependency-free informational benchmark.
- Extended Windows/Linux CI with the LIF example and benchmark commands.
- Exact-head Windows/Linux CI passed; AI Verifier PASS and M02 Gate Review ACCEPTED. PR #9 merged at `47652a6435f17e32b47500f465ce902c9fbcc3eb`; post-merge CI and Repository Backup passed. No graph, synapse or learning implementation is included.

## 0.1.0 — M01 engineering baseline (accepted)

- Pinned Rust 1.100.1 stable and the initial Windows/Linux target matrix.
- Added a minimal Cargo workspace with one public library and CLI binary.
- Added validated core configuration, typed error and health capability contract.
- Added library-backed CLI smoke operation and deterministic integration tests.
- Added cross-platform Rust quality CI and build/test instructions.
- No LIF neuron, neural graph, learning, cognition or hot-swap runtime is implemented by M01.

## Documentation Pack 0.4.0 — 2026-12-20

- Initialized the local Git repository on `main`; created initial documentation baseline commit `46fd8039eb709a0c078031f48f474a502f6f8ee1`.
- Created and verified a Git bundle backup with a clean clone/restore check; the bundle is local to the working environment and is not an off-site backup.
- Added root repository metadata: `.gitignore`, `.gitattributes`, `.editorconfig`, PR/Issue templates and root `AGENTS.md`.
- Added the missing task, change proposal, implementation, handoff, ADR, benchmark and incident templates.
- Added a dependency-free documentation validation script and minimal Windows/Ubuntu GitHub Actions documentation CI.
- Added a non-binding Technology Radar and a binding Prototype, Testing, CI and CD policy.
- Clarified that M00 has only local repository/bootstrap evidence; remote GitHub rulesets and remote CI remain pending.
- Clarified that feature prototypes are created alongside their milestone and CD is deferred until a release candidate.

## Documentation Pack 0.3.0

- Added M00–M17 milestone execution specifications and quantitative evaluation gates.
- Added cross-AI change-control, handoff, repository governance and milestone acceptance policies.
