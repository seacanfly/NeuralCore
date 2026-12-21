# M05-002 Atomic Two-Slot Snapshot Store — Operation and Verification Guide

- Task: M05-002
- Status: implementation in progress; PR #53 is draft
- Supported CI platforms: Ubuntu 24.04 (Linux) and Windows 2025
- Required toolchain: Rust 1.100.1 from rust-toolchain.toml
- Parent format: M05-001 SnapshotCodec v1; its wire format and golden fingerprint are unchanged

## 1. What the store guarantees

The store keeps exactly two candidate files in an existing application-controlled directory:

- snapshot.a.ncs
- snapshot.b.ncs

Each save encodes and validates the complete next generation before touching the inactive/older slot. It writes a randomized same-directory temporary file, syncs the file, closes it, and atomically replaces only the inactive slot. Linux then syncs the parent directory. Windows uses MoveFileExW with MOVEFILE_REPLACE_EXISTING and MOVEFILE_WRITE_THROUGH.

The previously active slot is never the replacement target. A corrupt slot may be used as the next target only when the other slot is a validated known-good generation. Unknown future format/schema versions fail closed; the store never silently downgrades.

The store uses a persistent OS file lock. Loads request a non-blocking shared lock; saves request a non-blocking exclusive lock. Contention returns StoreBusy. The lock is released by the OS when a process exits.

The directory must already exist. SnapshotStore::open validates all SnapshotLimits before inspecting the path and does not create the directory. The lock file is created lazily by the first load/save.

## 2. Minimal API shape

~~~rust
let store = SnapshotStore::open(existing_directory, SnapshotLimits::default())?;

match store.load()? {
    None => {
        // The two slot paths are both missing; initialize from application state.
    }
    Some(loaded) => {
        // loaded.network contains the restored graph and LIF models.
        // loaded.slot and loaded.envelope_sha256 identify the selected envelope.
        // loaded.recovery reports a rejected/corrupt alternate slot, if any.
    }
}

let committed = store.save(&config, &graph, &lif_neurons)?;
// committed.generation, committed.slot, committed.envelope_sha256 and
// committed.durability describe the completed commit.
~~~

Treat CommitDurabilityUncertain differently from a normal pre-publish I/O failure: the new slot may already be visible, but the platform durability confirmation did not complete. Re-open/load the store and inspect the selected generation before deciding whether to retry.

## 3. Exact verification commands

Run from a clean checkout of the implementation PR head with Rust 1.100.1:

~~~powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --locked
cargo bench --bench persistence_store_baseline --locked
~~~

Focused M05-002 tests:

~~~powershell
cargo test --lib persistence::store::tests --locked
cargo test --test persistence_store --locked
cargo test --test persistence_store_fixtures --locked
~~~

The unit failpoint suite starts child copies of the unit-test executable. Child exit code 86 is intentional for crash vectors; the parent test verifies the store after the child exits. All failpoint controls are compiled only under cfg(test); production builds have no environment-variable failpoint API.

The deterministic fixture test runs 100 SplitMix64 fixtures with eight continuation steps each. It compares delivered event order, graph statistics/current step, full SnapshotCodec bytes after each continuation step, exact envelope SHA-256, and the next committed generation.

## 4. Expected behavior

| Situation | Expected result |
|---|---|
| Both slots missing | load returns None; first save commits generation 1 to A |
| A gen 1, B gen 2 | load selects B; next save targets A |
| Newest slot corrupt, other slot valid | load returns older valid generation and a RecoveryReport |
| Both slots invalid | NoValidSnapshot; save does not repair or overwrite either slot |
| Future format/schema encountered | UnsupportedFormatVersion / UnsupportedSchemaVersion; no downgrade |
| Same generation, byte-identical envelopes | select A deterministically |
| Same generation, different valid envelope bytes | ConflictingGeneration |
| Generation is u64::MAX | GenerationExhausted; no slot is changed |
| Caller limits exceed hard ceilings | InvalidLimits before path/slot inspection |
| Oversized, symlink or non-regular slot | reject candidate without unbounded read or symlink traversal |
| Another writer/reader holds an incompatible lock | StoreBusy; no slot is touched |
| Linux rename succeeded but directory sync failed | CommitDurabilityUncertain; previous slot remains untouched |
| Windows MoveFileExW reports failure | typed pre-publish I/O error; previous slot remains untouched |

## 5. Benchmark interpretation

persistence_store_baseline uses the existing 1,000- and 10,000-neuron ring fixture shapes. Each size has five warm-ups and 100 measured save/load cycles. It reports encoded bytes, configured read ceiling, temp-file byte size, filesystem/mount, median, nearest-rank p95 and peak working set where available.

The benchmark is informational. No latency SLA is defined by M05-002; do not convert observed runner timings into a pass/fail threshold. Compare only results with the same fixture, runner class and filesystem.

## 6. Platform and safety limits

- Supported and CI-verified: Linux on Ubuntu 24.04 and Windows on Windows 2025.
- Linux success requires file sync, atomic same-filesystem rename and parent-directory sync.
- Windows success reports MoveFileExW WRITE_THROUGH API completion. It is not a universal hardware/controller power-loss guarantee.
- Hosted subprocess termination tests prove process-crash behavior only; they do not simulate kernel crash or physical power loss. The conservative reboot model is recorded as P-01..P-03 in the fault-vector manifest.
- Network filesystems, multiple hosts and non-cooperating external writers are unsupported. OS locks are cooperative/advisory.
- SHA-256 detects accidental corruption; it does not authenticate snapshots against an attacker able to replace both payload and digest.
- M05-003 schema migration, M05-004 runtime migration, cloud sync, encryption and distributed consensus are out of scope.

## 7. Failure triage

1. StoreBusy — another process/handle holds an incompatible lock. Retry after the other operation completes; do not bypass the lock.
2. NoValidSnapshot — at least one slot exists but no supported valid generation remains. Preserve both files for diagnosis; do not auto-delete or auto-repair.
3. UnsupportedFormatVersion / UnsupportedSchemaVersion — a future/unsupported snapshot is present. Do not load an older generation as a silent downgrade.
4. CommitDurabilityUncertain — replacement was published but Linux parent-directory sync failed. Reload and inspect the selected generation before retrying.
5. I/O error before replacement — the inactive slot was not published by this attempt; the active slot remains the recovery source.
6. RecoveryReport contains rejected_slot — a valid generation was recovered from the alternate slot. Preserve the report in application logs and allow a subsequent save to replace only the rejected slot.

## 8. Current implementation evidence

The implementation PR is #53. Exact-head Windows 2025 and Ubuntu 24.04 Rust CI and Documentation CI must be rechecked at the final PR head before the Implementation Gate is accepted. The benchmark evidence and test counts are recorded in docs/verification/M05-002-implementation-report-2026-12-21.md.
