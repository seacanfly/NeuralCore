# M01-001 — Rust workspace and engineering quality baseline

- Task ID: M01-001
- Milestone: M01 / V0.1
- Status: ACCEPTED — M01-001 mandatory criteria passed; Gate Review `docs/gates/M01_GATE_REVIEW_2026-12-20.md`.
- Owner: Project owner (routine execution delegated to AI by GOV-AUTONOMY-001)
- Risk: R1 baseline implementation; material R2 decisions must be recorded as ADRs and independently verified
- Allowed scope: Rust workspace/toolchain, minimal library/CLI example, M01 CI and build documentation

## Architecture references

- Follow `09_ARCHITECTURE_DECISIONS.md` ADR-011 and `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` for logical boundaries and interface direction.
- The starter workspace uses one root package/workspace and a single library + CLI package. Source modules keep contracts/domain/runtime/adapters logically separate; no empty crates. ADR-013 records the selected layout.
- M01 does **not** implement the runtime registry, plugin loader, hot-swap engine, neuron model, neural network or state migration engine.

## Objective

Create a reproducible, cross-platform Rust engineering foundation that can build, test, lint and document a minimal callable library. This task establishes no neural behavior.

## Prerequisites

- M00 is ACCEPTED by AI Gate Manager under GOV-AUTONOMY-001 (Gate Review `docs/gates/M00_GATE_REVIEW_2026-12-20.md`).
- Frozen before implementation: Rust stable 1.100.1, Edition 2024, `windows-2025` / `x86_64-pc-windows-msvc`, `ubuntu-24.04` / `x86_64-unknown-linux-gnu`; see the M01-001 benchmark specification.
- Existing documentation CI must remain green.
- All changes use a fresh isolated task branch.

## In scope

1. Establish a Rust stable workspace and minimum crate layout chosen by AI Technical Lead, with a concise ADR for module boundaries and explicit conformity to ADR-011's ports/adapters direction.
2. Pin the exact Rust toolchain used by the task and commit appropriate toolchain/lock files.
3. Define minimal typed error handling and validated configuration; add logging/tracing only when an actual runtime use case requires it. M01 uses no third-party logging dependency.
4. Provide a small public library API and a minimal CLI or example that creates a library context and runs a smoke operation.
5. Add Rust CI checks on Windows and Linux:
   - `cargo fmt --all -- --check`
   - `cargo check --workspace --all-targets --locked`
   - `cargo clippy --workspace --all-targets --locked -- -D warnings`
   - `cargo test --workspace --locked`
   - `cargo doc --workspace --no-deps --locked`
   - `cargo build --workspace --all-targets --locked`
   - `cargo run --locked -- health ci-smoke`
6. Document clean-clone build/test steps and dependencies with purpose and license.
7. Add deterministic unit and integration smoke tests for the minimal API and CLI failure exit behavior.

## Explicitly out of scope

- LIF neuron model or neuron dynamics.
- Neuron/synapse graph, event queue, spikes, activation or plasticity.
- Embeddings, LLM/model APIs, modality encoders or vendor SDKs.
- Knowledge, concepts, memory, replay, prediction or autonomous cognition.
- Performance claims about NeuralCore's neural computation.

## Acceptance criteria

- A clean clone builds reproducibly on Windows and Linux using the recorded toolchain.
- All frozen format/check/Clippy/test/doc/build/CLI smoke commands pass in CI on both OS families; clean-clone results are recorded.
- The CLI/example calls the library rather than duplicating logic.
- Error paths return clear errors and non-zero exit codes.
- No unnecessary dependency, secret, unsafe block or generated artifact is added.
- AI Verifier independently checks scope, API/docs, build logs, tests and CI evidence.
- AI Gate Manager records M01 ACCEPTED only when every mandatory criterion passes.

## Frozen environment and validation specification

- Toolchain: Rust 1.100.1 stable, Edition 2024, MSRV 1.100.
- Windows: `windows-2025`, `x86_64-pc-windows-msvc`.
- Linux: `ubuntu-24.04`, `x86_64-unknown-linux-gnu`.
- Rust dependencies: zero in M01.
- Frozen verification procedure and criteria: `docs/benchmarks/M01-001-frozen-quality-baseline.md`.

## Verification plan

Record exact `rustc --version`, `cargo --version`, target OS/architecture, all frozen Cargo commands and exit codes, CI run URL/jobs, dependency tree/license review, and clean-clone smoke build output. The local agent environment lacks Rust/Cargo; local execution is NOT RUN and CI on both targets is mandatory.

A mandatory test marked NOT RUN, CI not green for the exact PR head, unresolved Critical/High issue, or unverified clean-clone reproducibility blocks acceptance.

## Execution protocol

M00 is ACCEPTED and M01-001 is IN_PROGRESS. The toolchain, target matrix and engineering acceptance procedure are frozen in the benchmark spec. AI owns technical choices, implementation, CI, PR creation, independent verification and merge under GOV-AUTONOMY-001. Once M01 is ACCEPTED, dependent neural implementation work may begin; do not implement LIF inside this task.

## Current implementation state

- M00 Gate decision: ACCEPTED.
- M01-001 is ACCEPTED; integrated through PR #7 from `feat/M01-001-rust-workspace-quality-baseline`.
- Rust 1.100.1 stable, Edition 2024, MSRV 1.100; Windows 2025 MSVC x86_64 and Ubuntu 24.04 Linux x86_64 are frozen.
- Workspace, library/CLI, tests, docs and Rust CI are IMPLEMENTED on the branch. PR #7 exact-head CI passed on tested head `5cd463a76d04fb91457f884ee7697f5874705a6d` on Ubuntu 24.04 and Windows 2025 using fresh runner checkouts; later status-only documentation commits require a final rerun. Independent AI verification and M01 Gate acceptance remain pending.
- Rust/Cargo are unavailable in the current local execution environment, so local Rust commands are NOT RUN; CI on both targets is mandatory.
- Owner code review, routine merge approval and Git commands are not required; AI owns implementation, CI, independent verification, merge and Gate management.


## Implementation note

- Workspace structure: one root package/workspace; logical modules contracts/domain/runtime/adapters; one library plus CLI. No empty crates.
- Toolchain/target criteria were frozen in M01-001 benchmark spec v1.0.0 before source implementation. The current branch contains only the engineering baseline; no neural simulation functionality is included.
