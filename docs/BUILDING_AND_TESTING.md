# Building and Testing NeuralCore

## M01 engineering baseline, M02 LIF model, M03 sparse graph and M04 planning

The initial engineering baseline is pinned to Rust **1.100.1 stable** (Edition 2024, MSRV 1.100). The supported CI targets for M01 are:

- Windows 2025, `x86_64-pc-windows-msvc`
- Ubuntu 24.04, `x86_64-unknown-linux-gnu`

M01, M02 and M03 use no third-party Rust dependencies. M04-001 planning is READY, but there is no activation implementation, test, example or benchmark command on main yet; do not run or report M04 verification until those artifacts exist. The repository commits `Cargo.lock` and CI uses locked builds. M02 adds a deterministic single-neuron LIF model using f64 exact exponential integration. M03 adds generation-safe graph IDs, sparse directed adjacency and deterministic delayed event delivery; the graph returns delivery records and does not step concrete neuron models.

Install Rust using the [official rustup instructions](https://rustup.rs/), then clone the repository and run from the repository root. The repository's `rust-toolchain.toml` selects the pinned 1.100.1 toolchain automatically:

```bash
rustc --version --verbose
cargo --version
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
cargo run --locked -- health local-smoke
cargo run --example lif_demo --locked
cargo bench --bench lif_baseline --locked
cargo run --example sparse_graph_demo --locked
cargo bench --bench sparse_graph_baseline --locked
```

The CLI smoke command should print:

```text
status=ready instance=local-smoke version=0.1.0
```

The following command must return exit code 2 and print usage/error text:

```bash
cargo run --locked -- unknown-command
```

The CLI remains a smoke adapter over the public library. The LIF demonstration is a separate example and should report exactly one spike at 14.0 ms for its frozen 20-step input sequence. The M02 informational benchmark runs 1,000,000 steps with the frozen four-value current pattern for five repetitions and reports median throughput. The M03 graph demonstration prints a deterministic delayed-event trace; the M03 informational benchmark builds 1k/5k and 10k/50k neuron/synapse fixtures, schedules/delivers a frozen event pattern, and reports median construction/propagation throughput plus process peak working set where available. No performance threshold is claimed.

The sole function progress table is [FEATURE_VERIFICATION_CATALOG.md](FEATURE_VERIFICATION_CATALOG.md). Each function row links to a self-contained test operation guide containing prerequisites, versions, branch, commands, test purposes, expected output and exit codes. This build guide describes toolchain/CI only; it must not duplicate per-feature procedures. The mandatory single-source and TDD rules are in [FEATURE_VERIFICATION_STANDARD.md](FEATURE_VERIFICATION_STANDARD.md). A planning Gate, a passing test suite and an accepted capability are three different states.

## Reproducible CI

GitHub Actions runs format, check, Clippy, test, documentation, build, CLI smoke, the LIF demonstration and the informational benchmark on both frozen OS targets. The exact Rust toolchain is selected through `rust-toolchain.toml`. CI is an automated evidence source; each PR must be checked against its exact head SHA because platform-required checks are waived under GOV-EXC-001.

## Scope boundary

A passing M02 build proves the isolated LIF implementation and its numerical contract are reproducible. M03 adds only graph identity and delayed event delivery. M04 is planning-only on main until the activation engine, tests, demo, benchmark and Gate are merged; no M04 manual test command is available yet. These milestones do not prove learning, cognition, persistence, or runtime hot swapping.
