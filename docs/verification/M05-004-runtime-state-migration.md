# M05-004 Runtime Module State Migration — Test and Verification Manual

## 1. 測試這個功能

本手冊用於驗證 M05-004 Runtime Module State Migration Foundation。

- Repository: https://github.com/seacanfly/NeuralCore
- Exact commit tested: b02eee08a83837b05a284e48dd337e01cd3fe708
- Branch: main
- Feature scope: pure in-memory module-state schema migration only.
- Supported CI operating systems: Ubuntu 24.04 and Windows 2025.
- This test does not activate a runtime, load plugins, route traffic, drain requests or perform live hot-swap.

## 2. 前置條件和完整起點

支援作業系統：Ubuntu 24.04 LTS 與 Windows Server 2025（正式 CI 驗證環境）。

必要工具：Git 2.4x+、rustc/Cargo 1.100.1（20ddd0171）、PowerShell 7 或 Windows PowerShell 5.1；M05-004 沒有新增第三方依賴。

工作目錄：Repository 根目錄，即包含 Cargo.toml 的 NeuralCore checkout 根目錄。

### 2.1 Supported operating systems

- Ubuntu 24.04 LTS (CI reference environment).
- Windows Server 2025 (CI reference environment).

Other recent Linux/Windows versions may work, but are not part of the recorded acceptance matrix.

### 2.2 Required tools and versions

- Git 2.4x or later.
- Rust toolchain: rustc 1.100.1 (20ddd0171 2026-11-25), Cargo from the same toolchain.
- PowerShell 7 or Windows PowerShell 5.1 on Windows.
- No new third-party dependency was introduced by M05-004.
- Network access is required only to clone/fetch the GitHub repository and Cargo dependencies.

### 2.3 Complete repository starting point

For a new test checkout:

~~~sh
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git checkout --detach b02eee08a83837b05a284e48dd337e01cd3fe708
~~~

The working directory for every command below is the repository root (the directory containing Cargo.toml).

### 2.4 Safe handling of an existing local clone

Do not copy this checkout over an existing local repository and do not run reset/clean commands to make it match.

First inspect the existing clone:

~~~sh
git status --short --branch
git rev-parse --show-toplevel
git rev-parse HEAD
~~~

If the working tree is clean and you want the accepted main branch:

~~~sh
git fetch origin
git switch main
git pull --ff-only origin main
~~~

If the working tree has uncommitted changes, keep them intact. Commit or stash them deliberately before switching branches. Do not use git reset --hard, git clean -fd, force-push or overwrite an existing project directory as part of this verification procedure.

To reproduce the exact accepted build without moving the local branch:

~~~sh
git fetch origin
git worktree add --detach ../NeuralCore-M05-004 b02eee08a83837b05a284e48dd337e01cd3fe708
~~~

Run the commands from the new worktree root.

## 3. 執行

### 3.1 Linux / Ubuntu

Run from the repository root:

~~~sh
git rev-parse HEAD
rustc --version
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo bench --bench runtime_state_migration_baseline --locked
~~~

### 3.2 Windows / PowerShell

Run from the repository root:

~~~powershell
$ErrorActionPreference = "Stop"
git rev-parse HEAD
rustc --version
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check --workspace --all-targets --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo clippy --workspace --all-targets --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --workspace --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo bench --bench runtime_state_migration_baseline --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
~~~

PowerShell does not automatically stop on a native program's non-zero exit code. Check $LASTEXITCODE immediately after each native command as shown. The final process exit code must be zero for a successful run.

## 4. 每項測試在驗證什麼

The runtime state migration integration target has 26 tests covering RSM-001..025:

- descriptor and identity validation;
- same-schema validated no-op and frozen v1/v2/v3 golden bytes/hashes;
- deterministic one-step and multi-step path execution;
- source/intermediate/target validator ordering;
- duplicate migration IDs, duplicate edges and duplicate validators;
- unknown source schemas, missing paths, downgrade and invalid version edges;
- maximum 8-step path and 64 MiB hard payload cap;
- checksum verification before any callback;
- immutable source bytes after success and failure;
- typed error behavior and callback-error redaction;
- same-instance and concurrent different-instance isolation;
- registry freeze after successful validation;
- source runtime-generation provenance and target-generation non-allocation;
- deterministic metadata-only report without payload bytes.

The existing M05-001/002/003 workspace tests also run in the same CI workflow. They protect snapshot round trips, two-slot recovery, failpoints, v1 snapshot compatibility and migrated restore/continue equivalence. No M05 snapshot wire bytes or golden fingerprints are changed by M05-004.

The dedicated benchmark uses deterministic payloads of 1 KiB, 64 KiB and 1 MiB with 0, 1, 4 and 8 migration steps. It performs 5 warm-ups and 100 measured iterations per case, checks frozen input/output SHA-256 values and verifies source immutability. It emits CSV timing rows to stdout and performs no filesystem I/O.

## 5. 預期結果與錯誤回報

Expected successful result:

- Every command exits with code 0.
- Runtime state migration tests report 26 passed and 0 failed.
- All existing workspace test targets pass.
- The benchmark completes all 12 cases on each supported operating system.
- Each benchmark case matches the frozen input/output hashes.
- Source package bytes remain unchanged.
- The benchmark emits p50/p95 values; timings are informational only and have no acceptance SLA.

Recorded CI evidence for the exact merged main commit:

- Rust CI #51132366042: PASS on Ubuntu 24.04 and Windows 2025.
- Documentation CI #51132366337: PASS on Ubuntu and Windows.
- Repository Backup #51132366210: PASS; backup artifact 17577114148 (986,691 bytes), ZIP SHA-256 3157902a7ee531334b3b9b98c74d7b3e0e0ed34a77ade64be856a219237b5009. Bundle verification, clean restore at the exact commit and restored documentation validation all passed.
- Exact p50/p95, CPU/RAM and Rust toolchain observations are recorded in docs/benchmarks/M05-004-runtime-state-migration-benchmark.md.

If any command exits non-zero, treat the run as failed. Record the exact command, OS, rustc --version, git rev-parse HEAD, complete stdout/stderr and exit code. Do not omit failures or replace them with a manually inferred PASS.

## 6. API and operational boundary

The public API is exported from neuralcore::runtime::migration and the crate root:

- ModuleStateDescriptor: validated module/instance/implementation/contract/schema/revision/source-generation metadata.
- ModuleStatePackage: immutable payload plus SHA-256 digest.
- ModuleStateMigrationTarget: requested module/instance/implementation/contract/schema identity.
- RuntimeStateMigrationLimits: caller limits can only lower the hard 64 MiB payload and 8-step path limits.
- RuntimeStateMigrationDefinition: trusted compiled host transformation.
- RuntimeStateMigrationRegistry: strict validators and unique one-version-forward migration edges; successful validation freezes registration.
- RuntimeStateMigrationPlan and MigratedModuleState: deterministic plan and migration output.
- RuntimeStateMigrationError: typed fail-closed error categories.

Callback error strings are discarded; errors contain only schema/migration metadata and never echo payload-derived details. The report contains IDs, versions, lengths and hashes only, never payload bytes.

Do not register a production neuron/module migration until that module has a real versioned state DTO, strict schema validators and module-specific conformance fixtures. Do not treat successful migration as approval to activate a new runtime generation. A later runtime host must separately own candidate validation, target generation allocation, atomic activation, in-flight request pinning, drain, durable audit and rollback.
