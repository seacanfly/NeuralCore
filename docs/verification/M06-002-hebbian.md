# M06-002 — Hebbian Association Verification Guide

## 1. 測試這項功能

M06-002 implements a deterministic binary Oja-style Hebbian rule for fixed-topology excitatory synapses.

- When pre- and postsynaptic neurons spike in the same SimStep, the existing directed excitatory synapse strengthens toward its configured maximum.
- When the postsynaptic neuron spikes but the presynaptic neuron does not, that incoming excitatory weight weakens through the Oja normalization term.
- Presynaptic-only activity does not change the weight.
- Inhibitory synapses are excluded and remain unchanged.
- The rule changes existing weight magnitudes only; it does not create or remove synapses.

This is a local numeric association rule. It does not establish semantic similarity, truth or causality.

**Current state: IMPLEMENTATION GATE ACCEPTED; PR #65 merge pending.** The engine, public API, 15 HB tests and deterministic nine-fixture benchmark are implemented. Exact-head Rust CI #51339882736 and Documentation CI #51339882976 pass on Ubuntu 24.04 and Windows 2025. The initial tests-only compile failure is historical TDD RED evidence, not the current status.

## 2. 前置條件和完整起點

### 作業系統

Target CI platforms:
- Ubuntu 24.04.
- Windows Server 2025 / PowerShell 7.

Other operating systems may work but are not the frozen CI acceptance platforms.

### 必要工具

- Git.
- Rustup.
- Rust toolchain pinned by the repository's `rust-toolchain.toml`: Rust/Cargo 1.100.1, minimal profile, rustfmt and clippy.
- Network access to GitHub for clone/fetch.

### Repository 根目錄與精確版本

Repository: `https://github.com/seacanfly/NeuralCore`

Working directory: the repository root, `NeuralCore/`, containing `Cargo.toml`, `Cargo.lock` and `rust-toolchain.toml`.

Implementation baseline main commit: `86eb3ee58b62f97d3bb755273738c9e159d4f438`. Reviewed implementation head: `0cff2d2857590c7ea1a9851fdff0ed405072608b`. PR #65 is still Draft pending final documentation-sync exact-head CI.

Always record the actual tested commit using:

```sh
git rev-parse HEAD
```

### Fresh clone

```sh
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git fetch origin feat/M06-002-hebbian-association:feat/M06-002-hebbian-association
git switch feat/M06-002-hebbian-association
git rev-parse HEAD
git status --short
```

Expected commit output at the initial red-test stage was `cc66fe794d92c6dc48bc4959671d12aa0b8adb46`; later commits change HEAD, so always record the exact current SHA with `git rev-parse HEAD`. `git status --short` should print nothing for a clean fresh checkout.

### Existing local clone — safe handling

Do not overwrite or discard local work. In the existing `NeuralCore` directory, first run:

```sh
git status --short
git rev-parse HEAD
git remote -v
```

If `git status --short` prints any changes, stop and preserve them; commit or back them up yourself before switching versions. Do not run `git reset --hard`, `git clean -fd`, or force checkout as a troubleshooting shortcut.

If the working tree is clean, update without rewriting local history:

```sh
git fetch origin
git fetch origin feat/M06-002-hebbian-association:feat/M06-002-hebbian-association
git switch feat/M06-002-hebbian-association
git rev-parse HEAD
```

## 3. 執行

Run from the repository root on `feat/M06-002-hebbian-association`. The initial TDD red stage is resolved. All commands below passed on exact head `0cff2d2` under Rust CI #51339882736 on Ubuntu 24.04 and Windows 2025; re-run after future source changes.

### Ubuntu 24.04

```bash
set -e
rustc --version
cargo --version
cargo fmt --all -- --check
cargo test --test hebbian --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo bench --bench hebbian_baseline --locked
```

### Windows PowerShell 7

```powershell
$ErrorActionPreference = "Stop"
rustc --version
if ($LASTEXITCODE -ne 0) { throw "rustc failed: exit code $LASTEXITCODE" }
cargo --version
if ($LASTEXITCODE -ne 0) { throw "cargo failed: exit code $LASTEXITCODE" }
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { throw "fmt failed: exit code $LASTEXITCODE" }
cargo test --test hebbian --locked
if ($LASTEXITCODE -ne 0) { throw "Hebbian tests failed: exit code $LASTEXITCODE" }
cargo test --workspace --locked
if ($LASTEXITCODE -ne 0) { throw "workspace tests failed: exit code $LASTEXITCODE" }
cargo clippy --workspace --all-targets --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "clippy failed: exit code $LASTEXITCODE" }
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "all-features clippy failed: exit code $LASTEXITCODE" }
cargo bench --bench hebbian_baseline --locked
if ($LASTEXITCODE -ne 0) { throw "Hebbian benchmark failed: exit code $LASTEXITCODE" }
```

Every command is expected to return exit code 0 after implementation. In PowerShell, check `$LASTEXITCODE` immediately after every external command; do not rely on `$ErrorActionPreference` alone to detect native executable failures.

Historical TDD evidence only: the first tests-only commit intentionally failed to compile because the API had not yet been implemented. The current implementation exports HebbianConfig, HebbianEngine, HebbianError, HebbianUpdateReason, HebbianWeightUpdate and HebbianStepReport; HB-001..015 now pass.

## 4. 每項測試在驗證什麼

The planned HB-001..015 vectors map to executable tests as follows:

- HB-001: finite config values, learning-rate bounds and maximum-weight validation.
- HB-002: same-step source/target co-activity potentiation.
- HB-003: source-only and unrelated no-op; target-only postsynaptic depression.
- HB-004: only existing directed edges are updated; reciprocal edges independently qualify when both endpoints spike; no edge is synthesized.
- HB-005: repeated co-activity follows the analytic soft-saturation recurrence.
- HB-006: co-active input potentiation and inactive incoming input depression match the Oja reference.
- HB-007: zero/maximum bounds and invalid pre-existing weights.
- HB-008: non-finite/out-of-range values and invalid/stale IDs fail transactionally.
- HB-009: topology, IDs, endpoints, polarity and delay remain unchanged; inhibitory and self-loop behavior are explicit.
- HB-010: duplicate spike IDs and wrong/repeated/decreasing SimStep are rejected.
- HB-011: disable/re-enable has no latent activity.
- HB-012: fixed input replay produces identical same-platform state/report digest.
- HB-013: engine is memoryless apart from graph binding and step guards; no per-synapse trace DTO.
- HB-014: Hebbian-only, STDP-only and no-learning controls isolate effects.
- HB-015: at least 10,000 deterministic updates remain finite and bounded.

The nine frozen benchmark fixtures cover 1k/10k/100k synapses, fan-in 10/10/100 and 1%/10%/50% activity density. Their canonical input hashes and event counts are recorded in `docs/benchmarks/M06-002-hebbian-benchmark.md`; the implementation benchmark reproduces them exactly on both platforms. Observed results are in `docs/benchmarks/M06-002-hebbian-results-2026-12-23.md`.

## 5. 預期結果與錯誤回報

After implementation and acceptance:
- Every frozen HB vector passes.
- Workspace tests, formatting and Clippy pass.
- The nine benchmark input hashes, event counts and replay digests match the frozen specification.
- All updated weights remain finite and within [0, w_max].
- Only incoming excitatory edges of active targets are visited; no global all-graph scan is introduced.
- Graph topology, synapse IDs, endpoints, polarity and delay remain unchanged.
- Exact-head Rust and Documentation CI pass on Ubuntu and Windows.

During the initial red stage, the expected test compile failure exits non-zero (Rust CI #51333757947 observed exit 101 on Ubuntu and exit 1 on Windows); after implementation, every successful command must exit with code 0. On failure, preserve the exact command, exit code, full output, OS, `rustc --version`, `cargo --version`, and `git rev-parse HEAD`. Do not edit reference vectors or reduce tolerances merely to make tests pass.

