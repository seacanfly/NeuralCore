# ADR-018 — M05-002 Local Two-Slot Durable Snapshot Store

- Status: ACCEPTED by M05-002 Planning Gate at spec head 0e77a6ff452490f35b680e7b5798e679258f3dc8; implementation design frozen. This does not accept M05 overall or the M05-002 implementation.
- Date: 2026-12-21
- Parent: ADR-017 — Versioned Snapshots, Atomic Two-Slot Persistence and Recovery
- Scope: M05-002 only; requirements FR-013, NFR-001, NFR-002, NFR-003, NFR-005, NFR-006 and NFR-008; M05-001 SnapshotCodec v1 is accepted and merged at 19221969a951dd88eefa6fd8519a6b1228259350

## 1. Context

M05-001 provides a deterministic, bounded, versioned in-memory SnapshotCodec. It does not write files. M05-002 must persist successive generations without destroying the only known-good snapshot when a process crashes, a write fails, or the platform cannot confirm durability.

This ADR freezes a local two-slot store protocol. It does not change the M05-001 wire format, canonical fixture fingerprint, or schema version.

## 2. Files and API

Within one application-controlled local directory:

- Slot A: snapshot.a.ncs
- Slot B: snapshot.b.ncs
- Persistent lock file: .neuralcore-snapshot.lock
- Temporary files: .neuralcore-snapshot-<random>.tmp, created in the same directory/filesystem as the destination slot

Proposed API:

- SnapshotStore::open(directory, limits) -> Result<SnapshotStore>; first validates SnapshotLimits using the existing codec validator, then requires an existing application-controlled directory, canonicalizes it and verifies it is a directory. It does not create the directory. The existing validator may be made `pub(crate)` so invalid limits are rejected before the store computes a read ceiling or reads files. The caller is responsible for creating and durably establishing the directory before opening the store.
- SnapshotStore::load() -> Result<Option<LoadedSnapshot>, SnapshotStoreError>
- SnapshotStore::save(config, graph, lif_neurons) -> Result<CommitReport, SnapshotStoreError>

LoadedSnapshot contains RestoredNetwork, SHA-256 of the exact selected envelope bytes and RecoveryReport. CommitReport identifies the committed generation, slot, envelope SHA-256 and durability outcome. This file hash includes generation/header and is distinct from the payload checksum embedded by SnapshotCodec. Store errors are typed and distinguish InvalidLimits, NoValidSnapshot, UnsupportedFormat/UnsupportedSchema, corrupt slot, ConflictingGeneration, GenerationExhausted, StoreBusy, I/O failure, TempCleanupFailed and CommitDurabilityUncertain.

The store delegates all serialization and payload validation to SnapshotCodec v1. It must not duplicate or reinterpret graph/model serialization.

## 3. Slot selection and generation rules

1. If both slots are absent, load returns None. The first save writes generation 1 to slot A.
2. If both slots are valid and have different generations, the higher generation is active; the lower-generation slot is the next write target.
3. If one slot is valid and the other is absent or corrupt, preserve the valid slot and target only the absent/corrupt slot.
4. If both slots are absent, initialize. If at least one slot exists but neither contains a valid supported snapshot, fail closed and do not overwrite either.
5. Generation increments with checked u64 arithmetic. Overflow returns GenerationExhausted and performs no write.
6. If both slots have the same generation and byte-identical validated envelope contents, select A deterministically and use B as the next write target. If generations match but envelope bytes differ, return ConflictingGeneration and do not write. Compare the two already-read byte buffers directly; do not parse SnapshotCodec's private header or reinterpret its payload checksum.
7. A corrupt newest slot may fall back to an older supported valid slot, returning a RecoveryReport identifying the rejected slot and reason.
8. A structurally valid envelope with an unsupported format/schema version is not classified as ordinary corruption. It fails closed even if the other slot is older and supported; no silent downgrade from a future version is allowed.

## 4. Read and recovery protocol

- Acquire a shared OS lock on the persistent lock file before inspecting slots.
- Use symlink_metadata (not metadata) to inspect each slot without following links; reject symlinks and all non-regular entries. Enforce a maximum envelope size of configured max_payload_bytes + 64 bytes before allocating a read buffer (SnapshotCodec v1's actual header is 62 bytes); use a bounded reader capped at max+1 as defense against file growth between metadata inspection and read.
- Decode each present regular slot independently with SnapshotCodec v1 and the configured limits. A symlink/non-regular slot entry is an invalid candidate: fall back with a RecoveryReport if the other slot is valid; otherwise fail closed without following or modifying that path.
- Select the highest supported valid generation under the rules above.
- Expose SHA-256 of the exact selected envelope bytes in LoadedSnapshot/RecoveryReport so callers and tests can compare the stored file identity. This includes the generation/header; no SnapshotCodec header parsing or wire-format/API change is required.
- Ignore temporary files; they are never candidates for loading.
- If both slots are missing, return Ok(None). If one or more slot files exist but no supported valid snapshot remains, return a typed no-valid-snapshot/unsupported-version error.

## 5. Writer locking

Use the standard library file-lock APIs; do not add an fs2-style lock dependency.

- Open .neuralcore-snapshot.lock with read and write access (not append).
- load obtains File::try_lock_shared; save obtains File::try_lock.
- A WouldBlock result maps to StoreBusy; operations do not wait indefinitely.
- Each operation opens its own lock-file handle and retains it for the entire operation. Never attempt to re-lock the same handle.
- save must inspect slots through an internal helper while holding the exclusive lock; it must not call public load() and attempt a nested shared lock.
- Keep the lock file permanently; do not unlink it during normal operation. OS releases the lock when the handle/process closes, including process termination.
- All cooperating writers must use SnapshotStore. Non-cooperating external writers and network filesystems are unsupported.
- The locks are OS-backed but may be advisory depending on platform/filesystem; the application-controlled directory is part of the contract. SnapshotStore::open requires that directory to already exist and be durable; it does not create directory components, avoiding an untracked parent-directory durability step.

Rust File::try_lock and try_lock_shared are stable since Rust 1.89 and map to OS file-lock primitives on supported platforms. Project rust-version 1.100 satisfies this baseline.

Official reference: https://doc.rust-lang.org/std/fs/struct.File.html

## 6. Commit protocol and durability

Before touching either slot:

1. Acquire the exclusive lock.
2. Inspect both slots and determine the next generation and inactive target.
3. Encode the complete envelope with SnapshotCodec v1 and decode-validate those exact bytes.
4. Create a unique temporary file in the same directory as the target.
5. Write all envelope bytes and call sync_all on the temporary file.

Then atomically replace only the inactive slot:

- Linux: same-filesystem atomic rename of the synced temporary file to the inactive slot, followed by opening and sync_all on the containing directory.
- Windows: call MoveFileExW with MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH. The temp file handle must be closed before the move. Capture and return the platform error immediately if the operation fails. A successful return is recorded as Windows API-reported completion, not as a universal hardware power-loss guarantee: Microsoft's documentation says WRITE_THROUGH waits for the move to complete and explicitly describes a flush guarantee for copy/delete moves, but does not define a stronger same-volume namespace persistence guarantee for every filesystem/device. The previous active slot remains untouched; after an OS/power failure, recovery must yield a complete prior or new generation, and the newest generation may roll back. Windows CI validates the supported local runner/filesystem behavior only.

NFR-001 safety boundary: the Windows MoveFileExW call must live in one small private wrapper. It is the only new unsafe block in this task. Build source/destination strings as NUL-terminated UTF-16 using the standard OsStrExt conversion, keep both buffers alive and immutable for the synchronous call, pass only the documented flags, and call `io::Error::last_os_error()` immediately on failure. Add a precise `// SAFETY:` comment explaining pointer validity/lifetime and the API contract. No raw pointer escapes the wrapper; no other unsafe code is permitted.

Return success only after the required platform durability operation succeeds. If Linux rename succeeds but parent-directory sync fails, return CommitDurabilityUncertain with the attempted generation/slot. The untouched previous slot remains the known-good fallback. Never delete, truncate or rewrite the previous active slot during this transaction.

Implementation selection is now frozen and recorded in Cargo.toml/Cargo.lock: tempfile = 3.27.0 and Windows-only windows-sys = 0.61.2 with Win32_Foundation and Win32_Storage_FileSystem. Exact license, MSRV, features and platform scope are recorded below and in ADR-017 §8.1. No fs2, database, async runtime, cloud SDK or third-party locking dependency is used.

Official references:
- Windows MoveFileExW: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw
- tempfile NamedTempFile::persist: https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html
- Rust File::sync_all: https://doc.rust-lang.org/std/fs/struct.File.html#method.sync_all
- Rust std::fs::rename: https://doc.rust-lang.org/std/fs/fn.rename.html
- Microsoft MoveFileExW: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw
- Linux fsync(2): https://www.man7.org/linux/man-pages/man2/fsync.2.html

## 7. Temporary files

- Temporary files use only the exact .neuralcore-snapshot-*.tmp pattern.
- They are never treated as slots, even if their contents decode successfully.
- After acquiring the exclusive lock, save may remove stale regular files matching this exact pattern. It must not follow symlinks, delete unrelated files or touch either slot.
- If stale-temp cleanup fails, return a typed cleanup error before touching either slot. The previous valid generations remain untouched.

## 8. Fault model and error classification

The implementation must distinguish:
- write/partial-write failure before replacement: no slot changes; temp is cleaned on ordinary error, or ignored after process crash;
- file sync failure: no slot changes;
- atomic replace failure: no success; old active slot remains;
- Linux parent-directory sync failure after rename: CommitDurabilityUncertain; previous slot remains untouched and load must accept whichever complete supported generation is visible;
- newest-slot corruption: fallback to older supported valid generation with a RecoveryReport;
- both slots invalid: fail closed;
- unsupported future format/schema: fail closed without fallback;
- equal generation with non-identical validated envelope bytes: ConflictingGeneration;
- generation overflow: GenerationExhausted;
- lock contention: StoreBusy.

No error path may delete or overwrite the only known-good slot.

## 9. Test and benchmark strategy

- At least 100 deterministic fixed-seed network fixtures, generated from the frozen M05-002 vector manifest.
- Real temp-directory integration tests for first save, alternating slots, load, fallback, both-invalid behavior, unsupported-version behavior, generation conflicts and bounded reads.
- Fault injection at write, file-sync, replace and directory-sync boundaries, plus subprocess termination at crash windows. For updates, at least one previously committed valid generation must remain loadable. For an initial save with no prior generation, process exit after replace must leave a complete generation 1; the separate P-01..P-03 power-loss model permits the documented empty/prior-or-new complete outcomes.
- Lock tests cover shared-reader compatibility, exclusive-writer contention, StoreBusy and OS lock release after child-process termination.
- Exact durability/locking CI on Windows 2025 and Ubuntu 24.04. Other operating systems are not claimed as supported for M05-002 until added to the CI matrix.
- Linux success requires parent-directory sync. Windows MoveFileExW WRITE_THROUGH success is reported as API completion; no universal hardware power-loss guarantee is claimed. Subprocess termination is not a power-loss simulation; P-01..P-03 define conservative reboot outcomes. The untouched previous slot must remain recoverable if the newest target entry is lost after an OS/power failure.
- Disk benchmark uses the existing 1k/10k neuron ring fixtures, 5 warm-up cycles and at least 100 measured save/load cycles per size; p95 uses nearest-rank selection. Report filesystem, runner metadata, encoded bytes, configured read ceiling and maximum temp-file size; report peak working set when available. No universal latency threshold is claimed.

## 10. Non-goals

No M05-003 migration registry/rollback, M05-004 runtime migration, cloud sync, distributed consensus, multi-host/network filesystem guarantee, encryption or authentication. Physical power-loss behavior cannot be fully proven by hosted CI; subprocess tests prove process-crash behavior only. The P-01..P-03 model states the conservative OS/power-loss recovery floor and Windows API limitation.

## 11. Dependency preflight and implementation status

The minimal direct dependency set is frozen for implementation:

- `tempfile = \"=3.27.0\"` — MIT OR Apache-2.0; declared MSRV Rust 1.63. It is used only for secure randomized same-directory temporary-file creation and cleanup. Its Windows dependency range permits `windows-sys >=0.52, <0.62`.
- Windows-only `windows-sys = \"=0.61.2\"`, features `Win32_Foundation` and `Win32_Storage_FileSystem` — MIT OR Apache-2.0; declared MSRV Rust 1.71. This is the latest 0.61 line and unifies with tempfile's `<0.62` range; do not use 0.101.0 here because it would introduce a second incompatible windows-sys line.
- Both declared MSRVs are below NeuralCore's Rust 1.100. The complete resolved transitive dependency/license tree must still be reviewed from Cargo.lock after implementation adds the dependencies. No fs2 dependency is allowed.

Sources: https://docs.rs/crate/tempfile/3.27.0/source/Cargo.toml; https://crates.io/crates/windows-sys/versions; https://docs.rs/crate/windows-sys/0.61.2/source/Cargo.toml.orig.

Implementation evidence (PR #53): the selected pins are present in Cargo.lock; the only new unsafe block is the documented Windows MoveFileExW wrapper. Linux and Windows exact-head CI #50831407203 and Documentation CI #50831407063 passed, including the 100-fixture continuation suite, crash/failpoint tests and informational 1k/10k disk benchmark. Independent Implementation Verifier PASS and Implementation Gate ACCEPTED are recorded in docs/gates/. A final exact-head CI run is required after the gate-decision documentation commit; this ADR's Planning Gate acceptance alone did not accept implementation.


## 12. Resolved transitive dependency/license review

Cargo.lock at implementation head 9a9e5e2300d5967fb39788c55b9362334bcc6bdc resolves the tempfile / Windows FFI dependency closure to the following packages. License expressions were checked against the crates.io package manifests / docs.rs source metadata on 2026-12-21.

| Package | Locked version | Declared license |
|---|---:|---|
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| errno | 0.3.15 | MIT OR Apache-2.0 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT |
| getrandom | 0.4.4 | MIT OR Apache-2.0 |
| libc | 0.2.192 | MIT OR Apache-2.0 |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| once_cell | 1.21.4 | MIT OR Apache-2.0 |
| r-efi | 7.2.0 | MIT OR Apache-2.0 |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| tempfile | 3.27.0 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |

No GPL, LGPL, AGPL, SSPL or other copyleft license was found in this newly resolved dependency closure. The two LLVM-exception expressions are permissive alternatives; they do not add a copyleft dependency. This review is limited to the new M05-002 dependency closure; existing workspace dependencies retain their prior review state.

Manifest/source references:
- https://docs.rs/crate/tempfile/3.27.0/source/Cargo.toml
- https://docs.rs/crate/windows-link/0.2.1/source/Cargo.toml
- https://docs.rs/crate/getrandom/0.4.4/source/Cargo.toml.orig
- https://docs.rs/crate/rustix/1.1.6/source/Cargo.toml.orig
- https://docs.rs/crate/linux-raw-sys/0.12.1/source/Cargo.toml.orig
- https://docs.rs/crate/bitflags/2.13.2/source/Cargo.toml
- https://docs.rs/crate/cfg-if/1.0.5/source/Cargo.toml
- https://docs.rs/crate/errno/0.3.15/source/Cargo.toml
- https://docs.rs/crate/fastrand/2.5.0/source/Cargo.toml
- https://docs.rs/crate/libc/0.2.192/source/Cargo.toml
- https://docs.rs/crate/once_cell/1.21.4/source/Cargo.toml
- https://docs.rs/crate/r-efi/7.2.0/source/Cargo.toml
- https://docs.rs/crate/windows-sys/0.61.2/source/Cargo.toml

## 13. Independent implementation review status

The read-only implementation verifier is recorded in `docs/gates/M05-002_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md`. The separate Implementation Gate decision is recorded in `docs/gates/M05-002_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md`. Planning Gate acceptance alone is not implementation acceptance.
