# Building and CI for NeuralCore

## Purpose and scope

This document covers the shared Rust toolchain and repository-wide build-quality checks only. It is **not** a feature test manual.

The only feature progress table is [FEATURE_VERIFICATION_CATALOG.md](FEATURE_VERIFICATION_CATALOG.md). For a feature's purpose, prerequisites, exact test commands, per-test rationale, expected results and failure reporting, open the standalone operation guide linked from that feature's row. Do not copy those commands into this build guide.

## Supported toolchain

The Rust engineering baseline is pinned to **Rust 1.100.1 stable** (Edition 2024, MSRV 1.100). The repository commits Cargo.lock and uses locked dependency resolution.

Supported CI targets:

- Windows 2025, x86_64-pc-windows-msvc
- Ubuntu 24.04, x86_64-unknown-linux-gnu

Install Git and Rustup using the [official Rust installation instructions](https://rustup.rs/). The repository's rust-toolchain.toml selects Rust 1.100.1 automatically and requests rustfmt and Clippy components.

For a clean checkout, start at the repository root:

~~~bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git switch main
git pull --ff-only origin main
rustc --version --verbose
cargo --version
~~~

The Rust version should report 1.100.1. On first use, rustup may download the pinned toolchain and requested components.

## Repository-wide build-quality checks

Run these from the repository root when changing shared build configuration or before submitting a Rust implementation:

~~~bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
~~~

These checks cover formatting, type-checking/compilation, Clippy warnings, documentation compilation and buildability. They do not replace feature-specific correctness tests, manual smoke checks or performance benchmarks.

## Feature tests, demos and benchmarks

Feature-specific procedures are deliberately kept out of this document:

- Automated tests and each test's purpose.
- Manual smoke operations and expected output.
- Demo commands and output interpretation.
- Benchmark fixtures, metrics and environment requirements.
- Feature-specific prerequisites, branch selection and failure-report instructions.

All of those belong in the self-contained guide linked from the relevant row of [FEATURE_VERIFICATION_CATALOG.md](FEATURE_VERIFICATION_CATALOG.md). Each linked guide must be runnable without consulting this document or another file for missing prerequisites.

M04 selective activation has passed its implementation Gate; PR #45 carries the accepted implementation and Gate record for final exact-head integration. PR #14 and superseded recovery PRs are preserved as historical work and must not be merged as-is. The standalone M04 guide pins the code/test revision; exact-head CI and Verifier/Gate reports are linked from the M04 checkpoint.

## Reproducible CI

GitHub Actions runs formatting, compilation, Clippy, automated tests, documentation build, workspace build, smoke operations, demonstrations and informational benchmarks on the supported Windows and Ubuntu targets. The workflow checks out the exact PR head SHA. A CI result only proves the commit that was actually tested; after a new commit, the new head requires its own CI.

CI is engineering evidence, not a substitute for the feature status and Gate recorded in the canonical catalog.

## Scope boundary

A successful workspace build proves that the current source tree compiles for the CI targets. It does not prove that every planned capability exists or is accepted. Learning, persistence, knowledge, recall, prediction, multimodal processing and runtime hot-swap must be described according to their actual status in the canonical feature catalog.
