# M05-002 Implementation Report — 2026-12-21

- Task: M05-002 — Atomic Two-Slot Durable Snapshot Store
- Repository: seacanfly/NeuralCore
- Implementation PR: https://github.com/seacanfly/NeuralCore/pull/53 (draft)
- Implementation branch: feat/M05-002-durable-store
- Main base: b2f4b1a9d6f806f3a928b284a410207e17c008aa
- Verified implementation head: 36a30e9b94010dd7bb8ee4474889f54b455eea37
- Exact-head Rust CI: Run 50831407203 — PASS on Ubuntu 24.04 and Windows 2025.
- Exact-head Documentation CI: Run 50831407063 — PASS on Ubuntu and Windows.
- Implementation Verifier: PASS at source-review head 9a9e5e2300d5967fb39788c55b9362334bcc6bdc; docs-only follow-up through 36a30e9b94010dd7bb8ee4474889f54b455eea37 changed no source. Implementation Gate: ACCEPTED at 36a30e9b94010dd7bb8ee4474889f54b455eea37. Final gate-decision-doc commit requires one more exact-head CI run before PR #53 is marked ready.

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
| Ubuntu 24.04 / ext4 | 1k neurons | 713,933 | 11.237 / 61.843 ms | 5.027 / 5.171 ms | 9.00 MB |
| Ubuntu 24.04 / ext4 | 10k neurons | 7,184,934 | 123.331 / 150.502 ms | 50.371 / 53.706 ms | 56.89 MB |
| Windows 2025 / NTFS | 1k neurons | 713,933 | 37.712 / 49.004 ms | 9.011 / 10.053 ms | 11.96 MB |
| Windows 2025 / NTFS | 10k neurons | 7,184,934 | 211.881 / 228.301 ms | 99.762 / 110.242 ms | 66.98 MB |

- Configured read ceiling: 536,870,976 bytes (512 MiB payload ceiling + 64-byte conservative envelope overhead).
- Maximum temp-file byte size equals the complete envelope size written before replacement.
- Linux 1k save p95 contains a runner outlier (61.843 ms); report it rather than treating it as an SLA failure.
- Benchmark output records filesystem/mount and runner metadata. No numeric latency requirement exists in M05-002.

## 4. Scope and remaining work

- M05-002 Implementation Verifier PASS and Implementation Gate ACCEPTED; PR #53 remains draft only until the final gate-documentation-head exact CI passes, then it can be marked ready and merged.
- The accepted Planning Gate and Planning Verifier were merged in PR #52. PR #52 is no longer an active PR.
- M05-003 schema migration and M05-004 runtime migration remain planned and out of scope.
- Physical power-loss behavior is not claimed as proven by hosted CI. Process-crash tests and conservative P-01..P-03 platform recovery expectations are separate evidence.
