# M01-001 Frozen Engineering Quality Baseline

> Version: 1.0.0
> Frozen before Rust implementation: 2026-12-20
> Status: FROZEN
> Task: M01-001
> This is an engineering reproducibility specification, not a neural performance benchmark.

## 1. Capability / hypothesis

A clean checkout of the NeuralCore repository can compile, lint, test, build documentation and run a minimal public-library/CLI smoke operation reproducibly on the initial Windows and Linux targets using the exact pinned Rust toolchain.

M01 validates engineering infrastructure only. It makes no claim about neural simulation, learning quality, hot-swap, throughput or scalability.

## 2. Frozen toolchain and platform matrix

| Setting | Frozen value |
|---|---|
| Rust channel | stable, exact version 1.100.0 |
| rustc / cargo | supplied by exact toolchain file |
| Rust edition | 2024 |
| Declared MSRV | 1.100 |
| Profile | minimal |
| Components | rustfmt, clippy |
| Windows runner | windows-2025 |
| Windows target | x86_64-pc-windows-msvc |
| Linux runner | ubuntu-24.04 |
| Linux target | x86_64-unknown-linux-gnu |
| Third-party Rust dependencies | none for M01 |
| Lockfile | committed Cargo.lock; all CI Cargo commands use --locked |

The exact toolchain is pinned in the repository's `rust-toolchain.toml`. The target triple is verified from `rustc -vV` on each runner. ARM, macOS and GPU targets are not part of this baseline.

## 3. Data and provenance

No external dataset is used. Tests use small deterministic in-repository fixtures and fixed literal configuration inputs. No random seed is required for the M01 smoke operation. Future neural tests must freeze their own datasets, splits, checksums and seeds in their capability-specific benchmark specifications.

## 4. Frozen procedure

On a fresh checkout of the exact task commit, on both OS targets:

1. Print `rustc --version --verbose` and `cargo --version`; confirm rustc is 1.100.0 and the expected host triple.
2. Run `cargo fmt --all -- --check`.
3. Run `cargo check --workspace --all-targets --locked`.
4. Run `cargo clippy --workspace --all-targets --locked -- -D warnings`.
5. Run `cargo test --workspace --locked`.
6. Run `cargo doc --workspace --no-deps --locked`.
7. Run `cargo build --workspace --all-targets --locked`.
8. Run the CLI smoke operation: `cargo run --locked -- health ci-smoke`.
9. Execute integration tests that launch the real CLI binary and assert an unsupported command exits non-zero.
10. Repeat from a clean clone to verify lock/toolchain reproducibility.

## 5. Metrics and pass criteria

| Metric | Formula / procedure | Threshold | Mandatory |
|---|---|---|---|
| Toolchain identity | Exact rustc version and target triple | 1.100.0 and expected target on each runner | YES |
| Format | cargo fmt exit code | 0 | YES |
| Compile | cargo check exit code | 0 | YES |
| Lint | cargo clippy with -D warnings exit code | 0 warnings/errors | YES |
| Unit/integration tests | cargo test exit code and counts | 0 failures | YES |
| Docs | cargo doc exit code | 0 | YES |
| Build | cargo build exit code | 0 | YES |
| CLI success | health command stdout + exit code | status=ready, code 0 | YES |
| CLI error | unsupported command exit code | non-zero (documented code 2) | YES |
| Dependencies | cargo tree / manifest review | no third-party dependencies in M01 | YES |
| Clean-clone reproducibility | repeat locked build and tests | all commands pass on both target OS | YES |

## 6. Baselines, repetitions and limitations

The baseline comparison is the same frozen source commit built on the two specified OS/target pairs. Repeat the workflow from a clean clone. No performance measurement or throughput comparison is meaningful for this empty neural baseline.

A passing result demonstrates engineering reproducibility and API/CLI wiring only. It does not demonstrate a functioning neural engine.

## 7. Failure conditions

Any wrong compiler/target, unformatted code, compile or Clippy failure, failed test, doc build failure, CLI zero exit for invalid input, dependency added without a reviewed rationale, or clean-clone mismatch blocks M01 acceptance. Do not weaken thresholds after observing results.

## 8. Evidence artifacts

Record exact PR head, main merge commit, rustc/cargo versions, OS/target, each command and exit code, test counts, CI run IDs/jobs, dependency tree, clean-clone results and known limitations in the M01 Gate Review and PROJECT_LEDGER.
