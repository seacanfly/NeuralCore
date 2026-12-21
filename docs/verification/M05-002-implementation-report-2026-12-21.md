# M05-002 Implementation Report — 2026-12-21

- Task: M05-002 — Atomic Two-Slot Durable Snapshot Store
- Repository: seacanfly/NeuralCore
- Implementation PR: https://github.com/seacanfly/NeuralCore/pull/53 (draft)
- Implementation branch: feat/M05-002-durable-store
- Main base: b2f4b1a9d6f806f3a928b284a410207e17c008aa
- Verified implementation head: 2b13e8fe6503cabee4a3f81c536767f39022553b
- Exact-head Rust CI: Run 50828517999 — PASS on Ubuntu 24.04 and Windows 2025.
- Exact-head Documentation CI: Run 50828518007 — PASS on Ubuntu and Windows.
- Implementation Gate: pending independent read-only verifier and final evidence synchronization.

## 1. Delivered implementation

- Public SnapshotStore::open/load/save API with existing-directory requirement and pre-open SnapshotLimits validation.
- Two-slot A/B rotation, generation increment/overflow guard, deterministic equal-generation duplicate handling and conflicting-generation rejection.
- Fail-closed handling for unsupported future format/schema versions.
- Bounded slot inspection using symlink_metadata, non-regular/symlink rejection and a bounded reader for files that grow after metadata inspection.
- Shared/exclusive non-blocking OS file locks with StoreBusy on contention.
- Exact-prefix stale temporary cleanup; same-directory tempfile creation; write and file sync before replacement.
- Linux same-filesystem rename plus parent-directory sync; Windows MoveFileExW REPLACE_EXISTING + WRITE_THROUGH in one narrowly scoped documented unsafe wrapper.
- Typed CommitDurabilityUncertain for Linux post-rename directory-sync failure.
- Exact envelope SHA-256 and structured load recovery / commit reports.
- SnapshotCodec v1, its envelope and M05-001 golden fingerprint remain unchanged.
- Test-only failpoints are compiled only under cfg(test); no production failpoint environment API.

## 2. Test evidence

Exact-head Rust CI #50828517999 passed all steps on both platforms, including fmt, check, Clippy with warnings denied, workspace tests, docs, build/demo and the disk benchmark.

M05-002 focused coverage includes:
- 18 store integration tests covering rotation, fallback, both-invalid fail-closed, unsupported format/schema, equal-generation conflict and deterministic duplicate selection, generation overflow, bounded sizes, symlink safety, missing-directory behavior, stale-temp cleanup and shared/exclusive lock contention.
- Private unit failpoint tests for returned write/create/sync/replace/cleanup failures, Linux uncertain commit, child-process crashes before/after temporary writes and file sync, lock release after process termination, and initial-save crash recovery.
- Windows-specific MoveFileExW failure injection.
- Bounded-read growth injection after metadata inspection.
- One fixed-seed test executing 100 small-network fixtures and eight deterministic continuation steps per fixture, comparing event delivery, graph state, full snapshot bytes and envelope hashes.
- Existing M05-001 snapshot/restore tests remain passing.

The CI test summary reports 56 library unit tests on Linux and 55 on Windows (platform-specific tests account for the difference), 18 store integration tests, the 100-fixture continuation test, and all pre-existing workspace integration suites.

## 3. Informational disk benchmark

Five warm-ups and 100 measured save/load cycles per size. Timings are runner-specific and have no pass/fail threshold.

| Platform / filesystem | Fixture | Envelope bytes | Save median / p95 | Load median / p95 | Peak working set |
|---|---:|---:|---:|---:|---:|
| Ubuntu 24.04 / ext4 | 1k neurons | 713,933 | 13.608 / 59.210 ms | 6.326 / 6.402 ms | 8.97 MB |
| Ubuntu 24.04 / ext4 | 10k neurons | 7,184,934 | 176.566 / 191.753 ms | 65.619 / 66.850 ms | 57.11 MB |
| Windows 2025 / NTFS | 1k neurons | 713,933 | 41.582 / 76.718 ms | 7.895 / 8.195 ms | 12.52 MB |
| Windows 2025 / NTFS | 10k neurons | 7,184,934 | 173.607 / 202.216 ms | 75.382 / 81.266 ms | 67.78 MB |

- Configured read ceiling: 536,870,976 bytes (512 MiB payload ceiling + 64-byte conservative envelope overhead).
- Maximum temp-file byte size equals the complete envelope size written before replacement.
- Linux 1k save p95 contains a runner outlier; report it rather than treating it as an SLA failure.
- Benchmark output records filesystem/mount and runner metadata. No numeric latency requirement exists in M05-002.

## 4. Scope and remaining work

- M05-002 implementation is in progress; PR #53 remains draft until the independent read-only Implementation Verifier and Implementation Gate review are recorded.
- The accepted Planning Gate and Planning Verifier were merged in PR #52. PR #52 is no longer an active PR.
- M05-003 schema migration and M05-004 runtime migration remain planned and out of scope.
- Physical power-loss behavior is not claimed as proven by hosted CI. Process-crash tests and conservative P-01..P-03 platform recovery expectations are separate evidence.
