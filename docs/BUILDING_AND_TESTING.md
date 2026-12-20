# Building and Testing NeuralCore

## M01–M03 accepted capabilities and M04 active implementation

The initial engineering baseline is pinned to Rust **1.100.1 stable** (Edition 2024, MSRV 1.100). The supported CI targets for M01 are:

- Windows 2025, `x86_64-pc-windows-msvc`
- Ubuntu 24.04, `x86_64-unknown-linux-gnu`

M01–M03 use no third-party Rust dependencies. M04 planning Gate is READY; implementation is being developed on PR #14 (`feat/M04-001-sparse-activation`) and is not accepted yet. Its branch contains `ActivationEngine`, policy/gate contracts, budgets, trace, continuation, integration tests, demo and benchmark; exact-head verification is pending. Run M04 commands only after switching to the PR branch. The repository commits `Cargo.lock` and CI uses locked builds. M02 adds deterministic single-neuron LIF dynamics; M03 adds generation-safe sparse graph IDs, adjacency and delayed event delivery.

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
# M04-001 implementation branch only; validation pending
cargo test --test sparse_activation --locked
cargo run --example sparse_activation_demo --locked
cargo bench --bench sparse_activation_baseline --locked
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

Owner-facing feature status and exact manual reproduction steps for the accepted M00–M03 capabilities are listed separately in [README.md](../README.md), under “Current feature status” and “Manual reproduction guide”. The README explicitly distinguishes a planning Gate from an implemented/accepted capability.

## Reproducible CI

GitHub Actions runs format, check, Clippy, test, documentation, build, CLI smoke, the LIF demonstration and the informational benchmark on both frozen OS targets. The exact Rust toolchain is selected through `rust-toolchain.toml`. CI is an automated evidence source; each PR must be checked against its exact head SHA because platform-required checks are waived under GOV-EXC-001.

## Scope boundary

A passing M02 build proves the isolated LIF numerical contract; M03 adds graph identity and delayed event delivery. M04 implementation is currently in PR #14 and has not passed exact-head CI or its implementation Gate. Even after acceptance, M04 does not prove learning, cognition, persistence, or runtime hot swapping.
