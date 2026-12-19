# ADR-013 — Minimal Rust workspace layout and pinned M01 toolchain

- Status: Accepted for M01 under GOV-AUTONOMY-001
- Date: 2026-12-20
- Scope: M01 engineering baseline only; no neural computation behavior

## Context

NeuralCore needs a reproducible Rust baseline that can be built and tested on Windows and Linux. The architecture requires logical separation of contracts, domain, runtime and adapters, but M01 must avoid creating empty crates or premature plugin/runtime abstractions.

## Decision

### Toolchain and target matrix

- Rust stable toolchain: **1.100.0**, pinned in `rust-toolchain.toml`.
- Edition: **2024**.
- Declared minimum Rust version: **1.100** for this initial package; dependencies must not require a newer compiler without a separately verified decision.
- Toolchain profile: `minimal`, with `rustfmt` and `clippy` components.
- CI target A: GitHub Actions `ubuntu-24.04`, `x86_64-unknown-linux-gnu`.
- CI target B: GitHub Actions `windows-2025`, `x86_64-pc-windows-msvc`.
- M01 makes no ARM, macOS, GPU or cross-compilation support claim.

### Workspace and source layout

Use one root package that is also the Cargo workspace (`members = ["."]`, resolver 3). Build a single library and a small CLI binary in the same package. Keep source responsibilities logically separate:

- `contracts/`: stable capability/API contracts used by callers;
- `domain/`: configuration, domain errors and value/report types;
- `runtime/`: core context and lifecycle orchestration;
- `adapters/`: external entry points; M01 implements only the CLI adapter.

Do not create separate crates until a real independent compilation/dependency/security boundary exists. This keeps the baseline minimal without losing the architectural direction.

### Dependencies and quality policy

- M01 has **zero third-party Rust dependencies**. Use the standard library for this smoke API.
- Commit `Cargo.lock` even though the dependency graph is empty, so the workspace and future dependency changes follow locked-build practice.
- Prefer safe Rust and use `#![forbid(unsafe_code)]` in the package.
- Do not add a logging/tracing framework before the first runtime behavior needs it; use explicit typed errors and standard I/O for the M01 CLI.
- The CLI must call the library API; it must not duplicate domain/runtime logic.

### CI and verification

On both target runners run:
- `cargo fmt --all -- --check`
- `cargo check --workspace --all-targets --locked`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`
- `cargo doc --workspace --no-deps --locked`
- a CLI success smoke command and integration tests proving invalid input returns a non-zero exit status.

The exact environment and acceptance procedure are frozen in `docs/benchmarks/M01-001-frozen-quality-baseline.md`.

## Alternatives considered

1. **Many small crates from day one:** rejected; empty crate boundaries increase build and maintenance complexity without independent release/security ownership yet.
2. **Floating stable channel only:** rejected for the M01 acceptance baseline because identical commits could be built with different compiler versions. Use an exact stable patch release and update it through a separate tested task.
3. **Nightly compiler:** rejected; M01 requires a reproducible stable baseline and no nightly-only feature.
4. **Third-party CLI/config/logging dependencies:** rejected until actual requirements justify them.

## Consequences

The crate layout is intentionally small. Later milestones may split modules into independent crates after a task-specific ADR and evidence show a real benefit. The Rust baseline proves build/test portability and API boundaries only; it does not implement a neural model, graph, learning algorithm or runtime plugin system.

## References

- Rust 1.100.0 stable release (2026-11-12): https://blog.rust-lang.org/releases/latest/
- Rust and GitHub Actions build/test guidance: https://docs.github.com/en/actions/tutorials/build-and-test-code/rust
- Cargo workspace and lockfile concepts: https://doc.rust-lang.org/stable/cargo/appendix/glossary.html and https://doc.rust-lang.org/stable/cargo/faq.html
