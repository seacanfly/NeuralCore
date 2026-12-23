# M06-003 — Homeostasis, Composition and Audit Verification Guide

- Status: PLANNING GUIDE — commands are reserved for the implementation deliverable and are NOT RUN until M06-003 implementation exists.
- Repository: https://github.com/seacanfly/NeuralCore
- Target CI: Ubuntu 24.04 and Windows Server 2025 / PowerShell 7.
- Toolchain: use the exact repository-pinned Rust toolchain in rust-toolchain.toml; use Cargo --locked.
- Required branch after implementation: feat/M06-003-homeostasis-composition-audit (branch name reserved; actual implementation branch may be updated in the catalog).

## 1. What this feature will verify

M06-003 is intended to add:
- fixed-window bounded multiplicative homeostasis over an explicit immutable neuron population;
- deterministic STDP → Hebbian → Homeostasis composition with one proposal/commit transaction;
- a bounded event log with typed reasons, deterministic FIFO eviction and checked counters;
- immutable StdpOnly, HebbianOnly, HomeostasisOnly and Combined modes;
- snapshot/restore of coordinator, homeostasis and log state in the same SnapshotCodec payload;
- SnapshotCodec schema v3 with v2→v3 migration that initializes plasticity state to None.

Current status: no production source implementation and no executable M06-003 tests exist. Do not run the commands below until the implementation PR has added the named targets and the catalog links to the exact accepted commit.

## 2. Prerequisites and safe checkout

Install Git, Rustup and the pinned toolchain. From a fresh shell:

```sh
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git fetch origin
git switch main
git pull --ff-only origin main
git status --short
rustc --version
cargo --version
```

The working tree must be clean before testing. Record `git rev-parse HEAD`; the final manual-test commit must be the accepted implementation merge or the exact implementation branch head specified in the catalog. Never reset or clean away user changes.

## 3. Planned automated test commands (NOT RUN)

The implementation is required to add these named integration-test targets:

```sh
cargo test --test homeostasis --locked
cargo test --test plasticity_coordinator --locked
cargo test --test plasticity_snapshot --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo bench --bench plasticity_composition_baseline --locked
```

Expected after implementation: every command exits 0. The integration targets must map HC-001..HC-028 to named tests; the benchmark must execute MB-001..MB-009 and emit the frozen digests/counters and environment metadata. These are reserved target names, not currently existing commands.

PowerShell 7 must check `$LASTEXITCODE` immediately after every native command; `$ErrorActionPreference = "Stop"` alone does not detect all Cargo exit failures.

## 4. What the tests protect

- HC-001..012: config, analytic rate/weight formula, weight bounds, inhibitory exclusion, exact 10-step boundary, counter reset, population validation, graph binding and step guards.
- HC-013..016: overlapping rule order, event chaining and full-step transaction behavior.
- HC-017..020: bounded FIFO retention, dropped count, sequence overflow and no-op event suppression.
- HC-021..023: mid-window restore equivalence, v2→v3 migration and invalid snapshot rejection.
- HC-024..028: four ablations, 10,000-step bounded stability, deterministic replay, boundary restore and zero-incoming-edge limitation.
- MB-001..009: deterministic sparse/dense workloads, overlapping rules, window boundaries, log overflow and scale observation.

## 5. Manual checks after implementation

No GUI, network service or external account is required. The feature is a Rust library capability. The owner should only need to run the automated commands above and inspect the summary:
- HC-001..028 all PASS;
- MB-001..009 complete on Ubuntu 24.04 and Windows Server 2025;
- event/topology/final-weight digests match cross-platform;
- SnapshotCodec v1/v2 migration fixtures remain valid;
- exact-head Rust and Documentation CI PASS on both platforms;
- post-merge Rust, Documentation and Repository Backup PASS.

If any command fails, preserve the complete output, exact commit SHA, OS, Rust/Cargo versions and exit code. Do not edit tests, fixtures or thresholds to make the failure disappear; open a repair commit and rerun the complete frozen suite.

## 6. Current limitation

This guide is a planning artifact. No commands specific to M06-003 are executable yet, no manual owner test is requested now, and no feature acceptance is claimed. The guide must be updated with actual outputs, exact commit IDs and final test names after implementation.
