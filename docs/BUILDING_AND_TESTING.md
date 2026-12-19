# Building and Testing NeuralCore

## M01 baseline

The initial engineering baseline is pinned to Rust **1.100.1 stable** (Edition 2024, MSRV 1.100). The supported CI targets for M01 are:

- Windows 2025, `x86_64-pc-windows-msvc`
- Ubuntu 24.04, `x86_64-unknown-linux-gnu`

M01 has no third-party Rust dependencies. The repository commits `Cargo.lock` and CI uses locked builds.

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
```

The CLI smoke command should print:

```text
status=ready instance=local-smoke version=0.1.0
```

The following command must return exit code 2 and print usage/error text:

```bash
cargo run --locked -- unknown-command
```

The CLI is only a smoke adapter over the public library. It does not run a neural model.

## Reproducible CI

GitHub Actions runs the same format, check, Clippy, test, documentation, build and CLI smoke checks on both M01 OS targets. The exact Rust toolchain is selected through `rust-toolchain.toml`. CI is an automated evidence source; each PR must be checked against its exact head SHA because platform-required checks are waived under GOV-EXC-001.

## Scope boundary

A passing M01 build proves that the library/CLI engineering baseline is reproducible. It does not prove LIF dynamics, neural graph propagation, learning, cognition, persistence, or runtime hot swapping.
