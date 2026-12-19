# Building and Testing NeuralCore

## M01 engineering baseline and M02 single-neuron model

The initial engineering baseline is pinned to Rust **1.100.1 stable** (Edition 2024, MSRV 1.100). The supported CI targets for M01 are:

- Windows 2025, `x86_64-pc-windows-msvc`
- Ubuntu 24.04, `x86_64-unknown-linux-gnu`

M01 and M02 use no third-party Rust dependencies. The repository commits `Cargo.lock` and CI uses locked builds. M02 adds a deterministic single-neuron LIF model using f64 exact exponential integration; it does not add synapses or graph processing.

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
```

The CLI smoke command should print:

```text
status=ready instance=local-smoke version=0.1.0
```

The following command must return exit code 2 and print usage/error text:

```bash
cargo run --locked -- unknown-command
```

The CLI remains a smoke adapter over the public library. The LIF demonstration is a separate example and should report exactly one spike at 14.0 ms for its frozen 20-step input sequence. The informational benchmark runs 1,000,000 steps with the frozen four-value current pattern for five repetitions and reports median throughput; no performance threshold is claimed.

## Reproducible CI

GitHub Actions runs format, check, Clippy, test, documentation, build, CLI smoke, the LIF demonstration and the informational benchmark on both frozen OS targets. The exact Rust toolchain is selected through `rust-toolchain.toml`. CI is an automated evidence source; each PR must be checked against its exact head SHA because platform-required checks are waived under GOV-EXC-001.

## Scope boundary

A passing M02 build proves the isolated LIF implementation and its numerical contract are reproducible. It does not prove synaptic behavior, neural graph propagation, learning, cognition, persistence, or runtime hot swapping.
