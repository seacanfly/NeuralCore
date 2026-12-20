# NeuralCore

Rust-first neural computation core. M00–M03 provide an engineering/runtime baseline, a replaceable single-neuron LIF model, and a sparse directed graph with deterministic delayed spike-event delivery. M04 selective activation is in active development on PR #14; learning, persistence and cognition-related capabilities remain out of scope for the current implementation.

> **Status snapshot — 2026-12-20**  
> Main: `8c21632c510f9019ded452ede8dd5de5244a258f` · Private GitHub repository · Default branch: `main`  
> M00–M03 are accepted and merged. M04-001 planning is accepted and merged. **M04 implementation has begun on PR #14** at head `e40c241c3a42ff0c2c0076168afaf0c655788a4f`; it is not yet verified or accepted.

## Status icon legend

Use these icons consistently in the feature tables, task reports and progress documents:

| Icon | Status | Meaning |
|---|---|---|
| ✅ | **ACCEPTED / 完成** | Implementation is in `main`, required tests and CI passed, and the relevant Gate is accepted. |
| 🔄 | **IN_PROGRESS / 進行中** | Implementation is actively being developed on a task branch. It is not yet accepted. |
| ❌ | **FAILED / 失敗** | The current required test or CI check failed, or the task is blocked by a confirmed failure. Record the failing test/run and do not hide it. |
| 🟡 | **READY / 已準備** | Task, ADR, reference tests and acceptance criteria are frozen; implementation has not started. |
| ⏳ | **PLANNED / 尚未開始** | Roadmap item only; prerequisites or a detailed implementation task are not yet ready. |

A past cancelled or superseded CI run is not a current failure. A planning Gate does not mean the feature itself is implemented. Only use ✅ for a capability that is accepted and merged.

## Current feature status

| Capability / function | Status | What is actually delivered |
|---|---|---|
| Repository governance, requirements and AI-operated Git workflow (M00) | ✅ | Project requirements, ownership boundaries, traceability, task/Gate workflow, backup and restore procedure. This is governance/documentation, not neural runtime code. |
| Rust workspace, pinned toolchain, library and CLI baseline (M01) | ✅ | Rust 1.100.1 / Edition 2024, public library, CLI health smoke command, typed core configuration/errors, Windows/Linux Rust CI. |
| Core health API and CLI | ✅ | `NeuralCore`, `HealthCheck`, `health <instance-name>`, validation and stable exit behavior. |
| Single-neuron LIF dynamics (M02) | ✅ | f64 exact-exponential integration, explicit ms/mV/nA/MΩ units, threshold/reset, absolute refractory deadline and partial-step refractory handling. |
| Replaceable neuron contract and batch runner (M02) | ✅ | `NeuronModel` trait, generic `run_sequence`, ordered results and explicit partial progress on failure. |
| Generation-safe neuron/synapse IDs (M03) | ✅ | Slot/generation handles, slot reuse, stale-handle rejection and generation-overflow retirement. |
| Directed sparse graph and synapse lifecycle (M03) | ✅ | Sparse adjacency; unique ordered source-target edge; reverse and self edges; query/update/remove; polarity, non-negative nA weight and positive integer delay. |
| Deterministic delayed spike-event scheduler (M03) | ✅ | Transactional fan-out, sequential step drains, stable event ordering, queued-event snapshots and cancellation when graph entities are removed. |
| Selective sparse activation and competitive inhibition (M04-001) | 🔄 | First implementation slice is on [PR #14](https://github.com/seacanfly/NeuralCore/pull/14): active-frontier engine, Top-K/threshold policy, InputGate, budgets, trace, continuation/resume, metrics, integration tests, demo and benchmark. Exact-head CI and Gate are pending; not yet accepted. |
| State persistence, snapshot, restore and migration (M05) | ⏳ | Roadmap item only. No accepted M05 task brief, ADR, reference vectors or implementation exists on main. |
| STDP/Hebbian plasticity and structural growth/pruning (M06/M07) | ⏳ | Not implemented. |
| Knowledge/provenance, concepts/assemblies, recall, prediction and replay (M08–M12) | ⏳ | Not implemented. |
| Multimodal adapters, self-supervised representation and controlled autonomy (M14–M17) | ⏳ | Not implemented. |
| Runtime module registry and live hot-swap | ⏳ | Architecture specification exists; runtime registry, migration and hot-swap implementation do not. |

The exact feature scope, decisions and acceptance evidence are linked from [`01_PROJECT_STATUS.md`](01_PROJECT_STATUS.md), [`06_ROADMAP_AND_ACCEPTANCE.md`](06_ROADMAP_AND_ACCEPTANCE.md), [`PROJECT_LEDGER.md`](PROJECT_LEDGER.md), and [`23_REQUIREMENTS_TRACEABILITY_MATRIX.md`](23_REQUIREMENTS_TRACEABILITY_MATRIX.md).

## Accepted milestones and current work

| Milestone | Status | Implementation / evidence |
|---|---|---|
| M00 — specification and governance | ✅ Accepted | [M00 Gate Review](docs/gates/M00_GATE_REVIEW_2026-12-20.md) |
| M01 — Rust engineering baseline | ✅ Accepted and merged | [PR #7](https://github.com/seacanfly/NeuralCore/pull/7) · [M01 Gate Review](docs/gates/M01_GATE_REVIEW_2026-12-20.md) |
| M02 — LIF neuron dynamics | ✅ Accepted and merged | [PR #9](https://github.com/seacanfly/NeuralCore/pull/9) · [M02 Gate Review](docs/gates/M02_GATE_REVIEW_2026-12-20.md) |
| M03 — sparse graph and event propagation | ✅ Accepted and merged | [PR #11](https://github.com/seacanfly/NeuralCore/pull/11) · [M03 Gate Review](docs/gates/M03_GATE_REVIEW_2026-12-20.md) |
| M04 — selective sparse activation | 🔄 Implementation in progress | [PR #14](https://github.com/seacanfly/NeuralCore/pull/14) · [planning PR #13](https://github.com/seacanfly/NeuralCore/pull/13) · [M04 Planning Gate](docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md) · [Task brief](tasks/M04-001-sparse-activation.md) |
| M05 — state persistence | ⏳ Planned | Detailed task/Gate not yet established on main. |

### Latest verified main CI and backup

The following runs target the exact current main commit shown above:

- [Documentation CI #50615009916](https://github.com/seacanfly/NeuralCore/actions/runs/50615009916) — Windows and Ubuntu passed.
- [Rust CI #50615009930](https://github.com/seacanfly/NeuralCore/actions/runs/50615009930) — Windows and Ubuntu passed.
- [Repository Backup #50615009945](https://github.com/seacanfly/NeuralCore/actions/runs/50615009945) — successful bundle verification, clean restore and restored documentation validation. Artifact: `17361164733`; restored HEAD: `8c21632c510f9019ded452ede8dd5de5244a258f`.

## Automated test coverage on main

Current main Rust CI ran on Ubuntu 24.04 and Windows 2025. Both platforms reported **58 passed, 0 failed**:

| Test suite | Tests | What it checks |
|---|---:|---|
| Library/unit tests | 35 | LIF equation, boundaries, numeric validation, transactionality, graph ID allocator and event overflow. |
| CLI integration | 3 | Valid health command, unsupported command exit code, invalid instance name. |
| Neuron/batch integration | 6 | Alternate model implementations, trait object, batch progress/error behavior, deterministic replay and reset. |
| Public API integration | 2 | Ready context creation and invalid configuration. |
| Sparse graph integration | 12 | ID lifecycle, directed/self edges, synapse update/snapshot, delay, fan-in ordering, deletion/cancellation, invalid input, determinism and LIF-to-graph step mapping. |

The test names and frozen reference vectors are in:
- [`tests/cli.rs`](tests/cli.rs)
- [`tests/neuron.rs`](tests/neuron.rs)
- [`tests/public_api.rs`](tests/public_api.rs)
- [`tests/sparse_graph.rs`](tests/sparse_graph.rs)
- [M02 LIF reference vectors](docs/benchmarks/M02-001-lif-reference-vectors.md)
- [M03 graph reference vectors](docs/benchmarks/M03-001-sparse-graph-reference-vectors.md)

## Manual reproduction guide

These are command-line reproduction steps for the currently implemented features. They are not GUI tests. Run them from the repository root in PowerShell on Windows or Bash on Linux.

### 1. Verify toolchain and run the full automatic suite

~~~bash
rustc --version
cargo --version
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
python scripts/validate_docs.py
~~~

Expected: Rust 1.100.1; each command exits with code 0. The full test command should report 58 passed and 0 failed for the current main snapshot.

For one suite at a time:

~~~bash
cargo test --lib -- --nocapture
cargo test --test cli -- --nocapture
cargo test --test neuron -- --nocapture
cargo test --test public_api -- --nocapture
cargo test --test sparse_graph -- --nocapture
~~~

### 2. Manually reproduce the core health API / CLI

Run:

~~~bash
cargo run --locked -- health manual-check
~~~

Expected standard output:

~~~text
status=ready instance=manual-check version=0.1.0
~~~

Expected process exit code: `0`.

Negative-path reproduction (run separately):

~~~bash
cargo run --locked -- unknown-command
~~~

Expected: usage/error text on standard error and exit code `2`. In PowerShell, inspect it with `$LASTEXITCODE`; in Bash, inspect it with `echo $?` immediately after the command.

### 3. Manually reproduce the LIF neuron

Run:

~~~bash
cargo run --example lif_demo --locked
~~~

Expected deterministic result:

~~~text
model=neuralcore.lif steps=20 spikes=[14.0] final_time_ms=20.0 final_voltage_mv=-58.406401
~~~

This checks the frozen 20-step example input and its expected spike at 14.0 ms. It is a deterministic model fixture, not a claim of biological realism.

Useful targeted regressions:

~~~bash
cargo test --lib resting_voltage_remains_at_equilibrium
cargo test --lib passive_leak_matches_analytic_reference
cargo test --lib partial_refractory_step_integrates_only_active_remainder
cargo test --test neuron batch_failure_reports_index_and_preserves_only_prior_progress
cargo test --test neuron identical_sequences_are_deterministic_for_one_hundred_runs
~~~

### 4. Manually reproduce sparse graph propagation

Run:

~~~bash
cargo run --example sparse_graph_demo --locked
~~~

Expected event summary (the debug-formatted IDs should match the deterministic slot/generation allocation):

| Delivery step | Event | Current contribution | Meaning |
|---:|---:|---:|---|
| 2 | 2 | -0.250 nA | A → C inhibitory |
| 3 | 1 | +0.500 nA | A → B excitatory |
| 4 | 4 | +0.750 nA | B → D excitatory |
| 4 | 3 | -0.125 nA | C → D inhibitory |

The final line must be:

~~~text
summary neurons=4 synapses=4 pending_events=0 current_step=4
~~~

This reproduces delayed delivery, inhibition, branch/fan-in ordering and complete draining of the pending queue.

Run focused graph regressions:

~~~bash
cargo test --test sparse_graph neuron_and_synapse_ids_reuse_slots_with_new_generations
cargo test --test sparse_graph directed_edges_are_unique_but_reverse_and_self_edges_are_allowed
cargo test --test sparse_graph single_edge_is_delivered_only_at_its_due_step
cargo test --test sparse_graph branch_fan_in_is_delivered_in_stable_source_order
cargo test --test sparse_graph removing_synapse_cancels_its_pending_events
cargo test --test sparse_graph removing_neuron_removes_incident_edges_and_cancels_queued_events
cargo test --test sparse_graph repeated_runs_produce_identical_event_traces
cargo test --test sparse_graph accepted_lif_spike_maps_to_integer_graph_step
~~~

Expected: each command reports its selected test as `ok` and exits with code 0.

### 5. Reproduce informational benchmarks

~~~bash
cargo bench --bench lif_baseline --locked
cargo bench --bench sparse_graph_baseline --locked
~~~

The LIF benchmark runs five repetitions of 1,000,000 steps. The sparse graph benchmark uses 1,000/5,000 and 10,000/50,000 neuron/synapse fixtures and five repetitions. Its correctness checks require exactly 5,750 and 57,500 events scheduled and delivered, with zero pending events after the final drain. Throughput and memory numbers vary by hardware; they are informational and have no pass/fail performance threshold.

### 6. M04 implementation-branch manual reproduction (PR #14; not yet accepted)

M04 code, tests, demo and benchmark are currently on `feat/M04-001-sparse-activation`, not yet merged into `main`. Current PR #14 head: `e40c241c3a42ff0c2c0076168afaf0c655788a4f`. Exact-head Windows/Linux CI, fresh-checkout repeat, AI Verifier and implementation Gate are pending.

The superseded head `b943d75d7e228b45579323c429d741ecfba9f7a2` failed compilation because of missing public domain re-exports and a shadowed test helper. Both fixes are in `e40c241c3a42ff0c2c0076168afaf0c655788a4f`; CI must rerun on this exact head before recording PASS.

Fetch and switch to the branch:

~~~bash
git fetch origin
git switch --track origin/feat/M04-001-sparse-activation
~~~

If the local branch already exists, use `git switch feat/M04-001-sparse-activation`.

Run formatting and the complete M04 integration suite:

~~~bash
cargo fmt --all -- --check
cargo test --test sparse_activation --locked -- --nocapture
~~~

The 15 current test cases cover active-frontier propagation and paths; Top-K ordering and ID tie-break; signed inhibition and strict threshold; InputGate rejection; duplicate seeds and non-quiescent graph validation; per-step event budget; depth, global activation and per-region budgets; invalid/duplicate policy output and policy-failure partial reports; continuation equivalence; 100-run determinism; Recall@K/False Activation Rate; and zero-step suspension / wrong-graph resume rejection. A continuation is single-use; the caller must keep the exact same region-map object alive and unchanged between `run` and `resume`.

Run the trace Demo:

~~~bash
cargo run --example sparse_activation_demo --locked
~~~

Expected final summary:

~~~text
summary activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2
~~~

Run the 100k/1M sparse-noise benchmark (five repetitions per fixture):

~~~bash
cargo bench --bench sparse_activation_baseline --locked
~~~

Expected correctness values for both fixtures: 100 visited nodes, 99 processed edges/events, 100 activated nodes, Recall@K = 1.0, False Activation Rate = 0.0 and full graph scans = 0. Runtime and memory results vary by host and are informational. These are frozen expected fixture values, not yet recorded PASS results.

## Build and CI details

The pinned toolchain and build matrix are documented in [`docs/BUILDING_AND_TESTING.md`](docs/BUILDING_AND_TESTING.md):
- Rust 1.100.1 stable, Edition 2024.
- Windows 2025 / `x86_64-pc-windows-msvc`.
- Ubuntu 24.04 / `x86_64-unknown-linux-gnu`.
- Locked Cargo commands; no third-party Rust dependencies in M00–M03.

CI runs formatting, all-target check, Clippy with warnings denied, tests, rustdoc, all-target build, CLI smoke, LIF demo/benchmark and sparse-graph demo/benchmark on both operating systems. PR #14 additionally adds the M04 activation Demo and 100k/1M benchmark to Rust CI; its exact-head results are pending. There is no deployment/CD pipeline at this stage.

## Repository governance and scope boundaries

- Repository: [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore), Private; `main` is the default branch.
- The owner has waived GitHub branch protection. AI changes only task branches, uses PRs, verifies exact-head CI, obtains an independent AI Verifier PASS and merges through the AI Integrator. No routine owner code review or merge approval is required.
- Repository Backup creates a Git bundle, verifies it, restores into a clean clone and validates the restored documentation. The artifact is hosted by GitHub Actions; it is not an independent offline/cross-provider backup.
- No license has been selected. Do not add a license or describe the repository as open source without the owner's explicit decision.
- The long-term modular hot-swap architecture is a design requirement, not an implemented runtime capability.
- NeuralCore does not yet implement learning/plasticity, persistence, knowledge, concept formation, recall, prediction, replay, multimodal input or autonomous cognition.

## Key documents

- [Project start and document order](00_START_HERE.md)
- [Current project status](01_PROJECT_STATUS.md)
- [Roadmap and acceptance gates](06_ROADMAP_AND_ACCEPTANCE.md)
- [Live project ledger](PROJECT_LEDGER.md)
- [Requirement traceability](23_REQUIREMENTS_TRACEABILITY_MATRIX.md)
- [M04 task brief](tasks/M04-001-sparse-activation.md)
- [M04 planning Gate](docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md)
- [Build and testing guide](docs/BUILDING_AND_TESTING.md)
