# M05-002 Planning Gate Review — 2026-12-21

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Task: M05-002 — Atomic Two-Slot Durable Snapshot Store
- Prerequisite: M05-001 ACCEPTED/MERGED at 19221969a951dd88eefa6fd8519a6b1228259350
- Planning Gate: ACCEPTED — read-only Planning Verifier PASS; exact-head Documentation CI and Rust CI PASS
- Implementation status: NOT STARTED; source implementation is authorized after planning PR #52 is merged. M05-002 Implementation Gate remains pending.
- Branch: feat/M05-002-atomic-two-slot-store
- Required artifacts: Task Brief, ADR-018, M05-002 storage/fault vectors, separate read-only Verifier review and unique workstream checkpoint

## 1. Scope reviewed

M05-002 adds local durable disk storage over the accepted M05-001 SnapshotCodec v1. Requirement scope: FR-013; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008. It implements exactly two generation slots, bounded slot reads, fallback/recovery reporting, shared/exclusive OS file locks, same-directory temporary files, file sync, atomic replacement and platform-specific durability confirmation.

M05-003 migration registry/rollback and M05-004 runtime migration are excluded. SnapshotCodec v1 and M05-SNAP-001 fingerprint remain frozen.

## 2. Prerequisite evidence

- M05-001 merge: 19221969a951dd88eefa6fd8519a6b1228259350; PR #50 merged.
- Post-merge Documentation CI #50754702903 PASS.
- Post-merge Rust CI #50754703040 PASS on Windows 2025 and Ubuntu 24.04; 100 workspace tests per OS.
- Repository Backup #50754702923 PASS; artifact 17417133500 verified and uploaded.
- M05-001 task Verifier PASS and task Gate ACCEPTED; full M05 remains IN_PROGRESS.

## 3. Frozen planning decisions

- Exactly two slots: snapshot.a.ncs and snapshot.b.ncs.
- Initial generation is 1 in slot A; subsequent writes target only the inactive/older slot.
- Never overwrite the only valid generation. Both missing means empty store; existing but no valid supported slot means fail closed.
- Corrupt newest supported slot may fall back with a RecoveryReport; unsupported future format/schema must fail closed and never silently downgrade.
- Same generation with byte-identical validated envelope contents selects A deterministically; any byte difference is a conflict. Comparison uses the already-read buffers and does not duplicate SnapshotCodec header parsing.
- Save sequence: encode/decode-validate, same-directory temp, write_all, File::sync_all, atomic replace inactive slot, Linux parent-directory sync or Windows MoveFileExW WRITE_THROUGH.
- A post-replace Linux directory-sync failure returns CommitDurabilityUncertain; previous slot remains untouched.
- Persistent lock file uses File::try_lock_shared for load and File::try_lock for save; contention returns StoreBusy. No third-party locking dependency.
- Temp files are ignored during load and only exact-prefix regular temp files may be cleaned under the exclusive lock.
- Reads are bounded before allocation; caller supplies an existing, durable, local, application-controlled directory; network filesystems and non-cooperating writers are unsupported.

## 4. Official platform documentation

The design is tied to:
- Rust File::try_lock / try_lock_shared (stable since 1.89): https://doc.rust-lang.org/std/fs/struct.File.html
- Rust File::sync_all: https://doc.rust-lang.org/std/fs/struct.File.html#method.sync_all
- tempfile NamedTempFile: https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html
- Microsoft MoveFileExW: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw
- Rust SnapshotLimits validator is private today; the implementation may raise only its visibility to `pub(crate)` so open rejects invalid limits before reading; no codec behavior or wire format change.
- Linux fsync(2): https://www.man7.org/linux/man-pages/man2/fsync.2.html

Documentation is not implementation proof. Exact Windows/Linux CI and fault-injection evidence are mandatory.

## 5. Frozen test and benchmark plan

- 100 deterministic fixed-seed fixtures using SplitMix64; manifest identity SHA-256: b1ab58ef80acab1ea00d05955271ba5d989f1f10efae133e522734de0716f5e7.
- Slot-selection matrix S-01 through S-18.
- Fault-injection matrix F-01 through F-23, including temp creation failure, initial-save interruption, update crash boundaries, temp cleanup failure, shared/exclusive lock contention, non-regular slot entries and bounded-read growth. Directory-open behavior O-01 and slot vectors S-01 through S-18 are also frozen. Power-loss model P-01..P-03 is explicitly distinguished from subprocess-only crash tests.
- Bounded read/path safety vectors; no symlink-following for slot files.
- Disk benchmark at 1k and 10k network sizes; report save/load median and p95 plus OS/filesystem/CPU metadata. Baseline: no existing disk implementation; M05-001 in-memory numbers are not comparable. Threshold: N/A because M05 specifies no disk-latency SLA; any future numeric target requires a pre-implementation R2 Change Proposal.
- Exact Windows 2025 and Ubuntu 24.04 CI; other operating systems are not claimed until included in the CI matrix.
- Windows MoveFileExW is the only planned unsafe boundary; a single private wrapper must carry a pointer-lifetime/API Safety comment and no other unsafe code is allowed (NFR-001).
- Dependency preflight freezes tempfile 3.27.0 (MIT OR Apache-2.0; MSRV 1.63) and Windows-only windows-sys 0.61.2 (MIT OR Apache-2.0; MSRV 1.71); the resolved Cargo.lock transitive license tree is reviewed in implementation.
- SnapshotLimits are validated before any file inspection; the only permitted snapshot.rs change is `fn validate` visibility to `pub(crate)`.
- Process-termination tests do not simulate power loss; P-01..P-03 specify the conservative platform recovery model.
- Benchmark sampling is frozen at 5 warm-up plus at least 100 measured save/load cycles per size; p95 uses nearest-rank selection. Resource metrics include encoded bytes, configured read ceiling and maximum temp-file size (NFR-003).

## 5. M05 overall acceptance mapping

| M05 requirement | Existing/next task coverage |
|---|---|
| Preserve IDs, parameters, weights, delays, event queue and version | M05-001 SnapshotCodec v1 authoritative DTO/restore tests; M05-002 store round-trip compares the full restored state and exact snapshot-envelope SHA-256. |
| Continue the same input sequence with identical results | M05-001 continuation semantics; M05-002 100 fixed-seed fixtures run the same 8-step continuation on uninterrupted and restored state. |
| Reject truncation/corruption/unknown schema/invalid references without overwriting source | M05-001 decoder validation; M05-002 two-slot fallback for corruption, fail-closed unsupported-version behavior and no-write vectors. |
| Simulated interruption/disk errors preserve an older valid snapshot; incomplete files are ignored | M05-002 F-01..F-23 fault/subprocess matrix, inactive-slot replacement and temp-file isolation. |
| At least 100 legal fixed-seed small-network fixtures | M05-002 deterministic SplitMix64 v1 manifest (100 fixtures; manifest identity SHA-256 b1ab58ef80acab1ea00d05955271ba5d989f1f10efae133e522734de0716f5e7). |
| Snapshot-before/after state hash and core statistics | M05-002 records snapshot-envelope SHA-256 (exact stored bytes, including generation/header) and graph core statistics before save and verifies them after load/continuation. This avoids adding or duplicating SnapshotCodec wire-format parsing. |

## 6. Exact-head CI evidence

- Frozen planning specification commit `0e77a6ff452490f35b680e7b5798e679258f3dc8` — Documentation CI #50802294986 PASS.
- Same exact commit — Rust CI #50802294975 PASS; Ubuntu 24.04 and Windows 2025 jobs completed successfully.
- These CI results validate repository/documentation/workspace integrity only; they do not replace the read-only Planning Verifier or Gate decision.

## 7. Planning Gate decision

**ACCEPTED — M05-002 planning only.** The read-only Planning Verifier PASS is recorded in `docs/gates/M05-002_PLANNING_VERIFIER_REVIEW_2026-12-21.md`. Exact-head Documentation and Rust CI passed on the reviewed spec commit. All planning blockers were resolved: unsupported-version fail-closed behavior, byte-identical same-generation selection, bounded reads and pre-read limit validation, fallback/uncertain-commit semantics, OS locking, temp cleanup, Windows unsafe boundary, process-crash versus power-loss expectations, benchmark sample size/resource metrics and requirement traceability.

This ACCEPTED decision unlocks source implementation after planning PR #52 merges. It does not accept the M05-002 implementation, M05 overall, M05-003 or M05-004.
