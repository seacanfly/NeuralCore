# Building and Testing NeuralCore

## Toolchain and supported targets

The workspace is pinned to Rust **1.100.1 stable** (Edition 2024; MSRV 1.100) via `rust-toolchain.toml`.

- Windows 2025: `x86_64-pc-windows-msvc`
- Ubuntu 24.04: `x86_64-unknown-linux-gnu`

The repository uses locked Cargo builds. The accepted M01–M03 baseline has no third-party Rust dependencies. M04 adds no third-party dependency.

Install Rust through [official rustup instructions](https://rustup.rs/), clone the repository, and run commands from its root.

## Complete quality and test suite

```bash
rustc --version --verbose
cargo --version
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
```

All commands must exit with code 0. Clippy runs with warnings denied.

## CLI and capability demonstrations

```bash
cargo run --locked -- health local-smoke
cargo run --example lif_demo --locked
cargo bench --bench lif_baseline --locked
cargo run --example sparse_graph_demo --locked
cargo bench --bench sparse_graph_baseline --locked
cargo run --example sparse_activation_demo --locked
cargo bench --bench sparse_activation_baseline --locked
```

CLI smoke expected output:

```text
status=ready instance=local-smoke version=0.1.0
```

M02 LIF Demo must report exactly one spike at 14.0 ms for its frozen input sequence. M03 graph Demo ends with:

```text
summary neurons=4 synapses=4 pending_events=0 current_step=4
```

M04 activation Demo's deterministic fixture ends with:

```text
summary activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2
```

The M04 benchmark runs five repetitions for each frozen fixture: 100,000 total neurons with 100 reachable nodes, and 1,000,000 total neurons with the same 100 reachable nodes. Both must report 100 visited nodes, 99 processed edges, Recall@K 1.0, False Activation Rate 0.0 and zero graph scans. Runtime measurements are informational; no absolute throughput threshold is claimed.

## Targeted M04 tests

```bash
cargo test --test sparse_activation --locked
cargo test --test sparse_activation active_frontier_propagates_and_records_auditable_paths -- --exact
cargo test --test sparse_activation top_k_uses_score_then_neuron_id_and_seed_counts_in_global_budget -- --exact
cargo test --test sparse_activation signed_inhibition_and_strict_threshold_match_reference_vectors -- --exact
cargo test --test sparse_activation input_gate_rejection_is_traced_with_stable_reason -- --exact
cargo test --test sparse_activation per_step_event_budget_traces_discarded_due_events -- --exact
cargo test --test sparse_activation depth_limit_and_region_budget_are_enforced -- --exact
cargo test --test sparse_activation continuation_resume_matches_uninterrupted_episode -- --exact
cargo test --test sparse_activation one_hundred_fresh_runs_have_identical_activation_reports -- --exact
cargo test --test sparse_activation quality_metrics_report_recall_and_false_activation_rate -- --exact
```

The README contains the user-facing manual sequence and expected output. M04 tests and benchmarks must not be described as PASS until their exact-head Windows/Linux CI results and the required Verifier/Gate evidence exist.

## Reproducible CI

Rust CI checks the pinned toolchain and target, formatting, workspace compilation, Clippy, tests, docs, all-target build, CLI smoke, all capability demos and informational benchmarks on both supported OS targets. Every PR must be checked against its exact current head SHA; branch protection is waived under GOV-EXC-001, so the AI Integrator performs manual exact-head verification before merge.

Documentation CI validates required governance files, milestone planning headings, FR/FTS/NFR IDs, AI operating policy, CI/backup safeguards and local Markdown links.

## Scope boundaries

- M01 verifies engineering workspace and CLI baseline.
- M02 verifies isolated LIF neuron dynamics and batch contract.
- M03 verifies graph identity, sparse adjacency and delayed event scheduling.
- M04 verifies selective activation over M03 graph events; it does not implement plasticity, persistence, knowledge semantics, memory, distributed scheduling or hot swap.
- A passing build or Demo is not a substitute for a capability's frozen acceptance suite and Gate.
- The hot-swap runtime remains a design requirement until dedicated implementation and live-switch tests are accepted.
