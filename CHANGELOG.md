# Changelog

## Unreleased — M04 selective sparse activation (IN_PROGRESS)

- M04 planning Gate READY; implementation started on isolated task branch `feat/M04-001-sparse-activation`.
- Added the first implementation slice for model-agnostic active-frontier propagation, replaceable Top-K/threshold policies and InputGate, activation budgets, decision/path trace, in-memory continuation and quality metric calculation.
- Added M04 integration tests, deterministic demonstration and 100k/1M sparse-scaling benchmark harness.
- Added M04 build/CI commands and owner-facing manual reproduction instructions to README.
- **Not yet accepted:** exact-head Windows/Linux CI, fresh-checkout repeat, AI Verifier and M04 Gate are still required. Do not treat this entry as a release or completed capability.

# Changelog

## 0.3.0 — M03 sparse graph (Gate ACCEPTED and merged)

- M02 / V0.2 LIF capability accepted and merged in PR #9 at `47652a6435f17e32b47500f465ce902c9fbcc3eb`.
- Post-merge Windows/Linux Documentation CI and Rust CI passed; Repository Backup verified/restored the exact main commit (artifact `17327794960`).
- Froze M03-001 sparse graph task brief, ADR-015 and reference vectors/benchmark v1.0.0 before implementation.
- M03 contract covers generation-safe IDs, sparse directed adjacency, synapse polarity/weight/delay, deterministic delayed event delivery and deletion cancellation.
- M03 implementation merged in PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`: generation-safe IDs, sparse adjacency, synapse lifecycle, delayed event scheduler, cancellation, tests, deterministic demo and informational benchmark passed exact-head and fresh-checkout Windows/Linux CI; AI Verifier and M03 Gate Review PASS. Post-merge Documentation CI, Rust CI and Repository Backup passed.


## 0.2.0 — M02 LIF neuron dynamics (accepted and merged in PR #9)

- Added the replaceable `NeuronModel` contract and public LIF domain types.
- Implemented f64 exact exponential integration, endpoint spike timestamps, reset and absolute-deadline refractory behavior.
- Added a sequential generic batch runner with explicit partial-progress errors.
- Added analytic/boundary/determinism tests, a deterministic LIF example and a dependency-free informational benchmark.
- Extended Windows/Linux CI with the LIF example and benchmark commands.
- Exact-head Windows/Linux CI passed; AI Verifier PASS and M02 Gate Review ACCEPTED. PR #9 merged at `47652a6435f17e32b47500f465ce902c9fbcc3eb`; post-merge Windows/Linux CI and Repository Backup passed. No graph, synapse or learning implementation is included in M02.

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
