# M06-003 — Homeostasis, Composition and Audit Verification Guide

- Status: CLOSED / ACCEPTED / MERGED verification guide. PR #71 merged at `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`; final exact-head Rust/Documentation CI and post-merge Rust #51596954605, Docs #51596954513, Backup #51596954584 passed. Artifact 17773270655 was independently checksum-verified, bundle-verified and clean-restored. HC-001..039 and MB-001..009 pass on Ubuntu/Windows at tested implementation head `5bb4db56893bf9e4fd9e888f57c949491f844502`; all five deterministic digest families match. Verifier/Gate accepted with the disclosed same-model/no-second-agent limitation.
- Repository: https://github.com/seacanfly/NeuralCore
- Exact commit: record the checked-out implementation commit with `git rev-parse HEAD`; latest reviewed PR #71 head before verifier/Gate decision docs: `a5130969703956945d74c89d96bb6e3c4dffe2a1`; re-fetch live head and Actions before each run.
- Working directory: Repository 根目錄 `NeuralCore/`, containing Cargo.toml, Cargo.lock and rust-toolchain.toml.

## 1. 測試這項功能

M06-003 provides fixed-window activity homeostasis, deterministic STDP → Hebbian → Homeostasis composition, a bounded learning-event log, four immutable ablation modes and snapshot/restore of coordinator state. This feature is complete and merged; this guide is retained for repeatable verification.

Current status: homeostasis, bounded event log, coordinator/overlay, SnapshotCodec v3 and the MB-001..009 harness are implemented in PR #71. HC-001..039 and the full MB-001..009 matrix pass on Ubuntu/Windows at exact head 5bb4db56893bf9e4fd9e888f57c949491f844502. Full cross-platform measurements and deterministic digests are recorded in [M06-003 full benchmark results](../benchmarks/M06-003-full-results-2026-12-24.md). Implementation Verifier and Implementation Gate are ACCEPTED with the disclosed same-model/no-second-agent limitation. Final exact-head CI, post-merge CI and backup restoration are complete.

## 2. 前置條件和完整起點

### 作業系統

Frozen CI platforms:
- Ubuntu 24.04.
- Windows Server 2025 / PowerShell 7.

### 必要工具

- Git.
- Rustup and the repository-pinned Rust/Cargo toolchain in rust-toolchain.toml (currently Rust/Cargo 1.100.1, minimal profile, rustfmt and clippy).
- Network access to GitHub for clone/fetch.

### Repository 根目錄與完整起點

Fresh clone:

```sh
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git fetch origin
git switch main
git pull --ff-only origin main
git fetch origin feature/M06-003-homeostasis-composition
git switch --detach 5bb4db56893bf9e4fd9e888f57c949491f844502
git status --short
rustc --version
cargo --version
git rev-parse HEAD
```

The working tree must be clean before testing. Record the exact commit. Never reset or clean away user changes.

Existing local clone: first run `git status --short`, `git rev-parse HEAD` and `git remote -v`. If any changes exist, stop and preserve them. Do not run reset --hard or clean -fd. Only update a clean tree with `git fetch origin` and `git pull --ff-only origin main`.

## 3. 執行

### Automated commands

The implementation is required to add these named integration-test targets:

```sh
cargo test --test homeostasis --locked
cargo test --test plasticity_coordinator --locked
cargo test --test snapshot_plasticity --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo bench --bench plasticity_composition_baseline --locked
```

These targets now exist in the implementation branch. Expected exit code: 0 for every command. Run the full benchmark matrix only after workspace tests and Clippy pass.

PowerShell 7 must check `$LASTEXITCODE` immediately after every native command; `$ErrorActionPreference = "Stop"` alone does not detect every Cargo failure. The implementation verification guide must include the PowerShell equivalents.

### PowerShell 7 — exact commands with immediate exit-code checks

Run from the repository root after switching to the implementation branch and recording the exact commit:

```powershell
cargo test --test homeostasis --locked
if ($LASTEXITCODE -ne 0) { throw "homeostasis failed: $LASTEXITCODE" }

cargo test --test plasticity_coordinator --locked
if ($LASTEXITCODE -ne 0) { throw "plasticity_coordinator failed: $LASTEXITCODE" }

cargo test --test snapshot_plasticity --locked
if ($LASTEXITCODE -ne 0) { throw "plasticity_snapshot failed: $LASTEXITCODE" }

cargo test --workspace --locked
if ($LASTEXITCODE -ne 0) { throw "workspace tests failed: $LASTEXITCODE" }

cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed: $LASTEXITCODE" }

cargo clippy --workspace --all-targets --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "clippy failed: $LASTEXITCODE" }

cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "all-features clippy failed: $LASTEXITCODE" }

cargo bench --bench plasticity_composition_baseline --locked
if ($LASTEXITCODE -ne 0) { throw "plasticity benchmark failed: $LASTEXITCODE" }
```

Run these commands from PR #71 or a branch containing the implementation. Do not run them against main until PR #71 is merged.

## 4. 每項測試在驗證什麼

- HC-001..012: config validation, analytic formula, bounds, inhibitory exclusion, window boundary/reset, population and step validation.
- HC-013..016: exact overlapping-rule arithmetic, deterministic event order and full-step transaction failure semantics.
- HC-017..020: FIFO retention, dropped count, checked sequence overflow and no-op event suppression.
- HC-021..023: mid-window restore, v2→v3 migration and invalid snapshot rejection.
- HC-024..030: four ablations, 10,000-step bounded stability, deterministic replay, boundary restore, no-incoming-edge limitation, incompatible bounds and non-consecutive-step rejection.
- HC-031..039: same-graph stale-generation reuse, zero-weight scaling limitation, neutral-factor bounds, call-count window alignment, v1/v2/v3 codec compatibility, streaming preflight limits, exact Combined bounds, zero-delta event filtering and maximum-capacity snapshot resource limits.
- MB-001..009: deterministic sparse/dense activity, overlapping rules, window boundaries, log overflow and scale observation.

Every HC-001..039 ID has a canonical Rust test name frozen in the vector catalogue; every MB-001..009 ID is a named fixture in the benchmark matrix. The implementation must use these mappings. The benchmark generator and MB-006 exact sequence are frozen in the proposal. See `docs/planning/M06-003-reference-vectors.md` and `docs/planning/M06-003-benchmark-spec.md`.

## 5. 預期結果與錯誤回報

Acceptance results are HC-001..039 PASS; MB-001..009 complete on Ubuntu 24.04 and Windows Server 2025; identical deterministic output digests; valid v1/v2/v3 snapshot compatibility; exact-head Rust and Documentation CI PASS; and post-merge Rust, Documentation and Repository Backup PASS. Current state: HC-001..039 PASS on both platforms; MB-001..009 full matrix PASS on both platforms; all five deterministic digest families match across platforms.

If a command fails, preserve complete output, exact commit SHA, OS, Rust/Cargo versions and exit code. Do not edit frozen tests, fixtures or thresholds to hide a failure. Repair the implementation and rerun the complete suite.

No GUI, network service or external account is required. No owner manual test is requested now. Append actual test names, command outputs, benchmark digests and exact commit IDs as each verification stage completes.


## 6. Planning invariants clarified by read-only contract review

- Homeostasis windows count ten consecutive successful process calls beginning at the first graph.current_step; they are not aligned to SimStep modulo 10.
- Combined mode requires the exact common weight interval [0,w_max] because the frozen Hebbian API has no positive lower bound.
- Population IDs are revalidated each step; a same-graph neuron removal/slot reuse must fail closed.
- Multiplicative scaling cannot revive zero-weight edges; this limitation has an explicit vector.
- SnapshotCodec v3 must preserve the legacy v1 encoder and both v1→v2→v3 migration steps, and preflight all new variable-length DTO arrays before typed allocation.
- The commands in this document are executable on PR #71. Full MB-001..009 matrix and final exact-head test outputs remain pending; record their actual exit codes and logs in the task brief.


## 7. Exact-head verification evidence — 2026-12-24

Benchmark-tested implementation head: `5bb4db56893bf9e4fd9e888f57c949491f844502`. Latest verifier-reviewed head: `a5130969703956945d74c89d96bb6e3c4dffe2a1` (PR #71, OPEN / DRAFT).

| Verification | Ubuntu 24.04 | Windows Server 2025 | Evidence |
|---|---:|---:|---|
| Rust CI | PASS | PASS | Run #51448472726 |
| Documentation CI | PASS | PASS | Run #51448472742 |
| Workspace tests | 299 passed, 0 failed | 297 passed, 0 failed | Rust CI #51446283752 |
| HC-001..039 canonical tests | PASS | PASS | Included in workspace tests |
| MB-006 composition smoke | PASS | PASS | Identical deterministic digests; report linked below |
| Snapshot v1→v3 migration benchmark | PASS | PASS | 1k and 10k neurons; 5 warm-ups + 100 measured cycles |
| Full MB-001..009 matrix | PASS | PASS | Full outputs and digests: [benchmark report](../benchmarks/M06-003-full-results-2026-12-24.md) |

The MB-006 smoke and full MB-001..009 measurements are informational and do not establish a hardware-independent throughput threshold. The full report records p50/p95, throughput, peak RSS, overflow counts and all deterministic SHA-256 digests.

### Current gate state

- Planning Gate: ACCEPTED; PR #70 merged.
- Implementation Gate: NOT STARTED.
- Independent implementation verifier: NOT STARTED. A same-model source audit is not independent verification; disclose this limitation and do not claim an independent execution.
- Historical pre-merge instruction: PR #71 was Draft pending MB-001..009, verifier, Implementation Gate and post-merge checks. All conditions are now complete; see the final status at the top of this guide.


## 8. Gate and verifier status — 2026-12-24

- Implementation Verifier: PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION. Read-only source review report: [M06-003 verifier review](../gates/M06-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-24.md).
- Implementation Gate: ACCEPTED WITH THE SAME DISCLOSED LIMITATION. This follows the explicit repository precedent in M06-002 and M05-004; it does not claim a separate second-agent review.
- Exact reviewed head: `a5130969703956945d74c89d96bb6e3c4dffe2a1`; Rust CI #51582355582 and Documentation CI #51582355700 PASS on both platforms.
- The verifier and Gate decision documents advance the branch after that reviewed head. Final exact-head Rust and Documentation CI must pass on the latest live PR head before Ready / merge.


## 9. Final merged-main verification — 2026-12-24

Merged implementation: PR #71, commit `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`.

| Check | Result | Evidence |
|---|---|---|
| Final PR exact-head Rust CI | PASS (Ubuntu / Windows) | #51588769857 |
| Final PR exact-head Documentation CI | PASS (Ubuntu / Windows) | #51588769893 |
| Post-merge main Rust CI | PASS (Ubuntu / Windows) | #51596954605 |
| Post-merge main Documentation CI | PASS | #51596954513 |
| Post-merge Repository Backup | PASS | #51596954584; artifact 17773270655 |
| Artifact SHA-256 | PASS | `6053e210484ec3c850388f8456e8009e4aa9879afdd2d3228c0a5a0f79ec6e56` |
| Git bundle integrity / clean restore | PASS | Restored exact merge commit in a clean repository |
| Restored documentation validation | PASS | 79 required files, M00–M17 sequence and internal Markdown links |

HC-001..039 and MB-001..009 passed on both CI platforms; all five deterministic digest families match per fixture. The verifier / Gate limitation (same model, no separate second agent) remains explicitly disclosed. No Owner manual test is required.
