# M05-002 Implementation Gate Review — 2026-12-21

- Task: M05-002 — Atomic Two-Slot Durable Snapshot Store
- Repository: seacanfly/NeuralCore
- Implementation PR: #53 — feat(M05-002): implement atomic two-slot durable snapshot store
- Reviewed head: 36a30e9b94010dd7bb8ee4474889f54b455eea37
- Base main: b2f4b1a9d6f806f3a928b284a410207e17c008aa
- Independent read-only Implementation Verifier: PASS
- Rust CI: #50831407203 — PASS (Ubuntu 24.04 and Windows 2025)
- Documentation CI: #50831407063 — PASS
- Decision: **ACCEPTED**

## 1. Requirement coverage

| Requirement | Evidence | Result |
|---|---|---|
| FR-013 — save and restore authoritative network state | SnapshotCodec v1 integration; A/B store; 100 deterministic continuation fixtures | PASS |
| NFR-001 — unsafe boundary and platform API safety | crate-level deny(unsafe_code); one function-scoped allow for Windows MoveFileExW wrapper; documented Safety comment | PASS |
| NFR-002 — deterministic and bounded behavior | deterministic slot selection, generation checks, bounded reads, exact SHA-256 and 100-fixture continuation | PASS |
| NFR-003 — error/recovery observability | typed errors, RecoveryReport, CommitReport and explicit CommitDurabilityUncertain | PASS |
| NFR-005 — corruption detection and recovery | envelope validation, checksum, alternate-slot fallback, both-invalid fail-closed | PASS |
| NFR-006 — reproducible verification | pinned Rust toolchain, Cargo.lock, 18 store tests, fault injection, child-process crash tests and exact CI | PASS |
| NFR-008 — performance evidence | 1k/10k disk benchmark, 5 warm-ups + 100 measured cycles, median/p95, filesystem and memory metadata | PASS |

## 2. Acceptance checklist

- [x] Planning Gate ACCEPTED and merged in PR #52; M05-001 prerequisite merged.
- [x] SnapshotCodec v1 wire format and M05-001 golden fingerprint unchanged.
- [x] A/B generation rotation; active known-good slot is never the commit target.
- [x] Equal-generation byte-identical duplicate and differing-byte conflict behavior deterministic.
- [x] Generation overflow and unsupported future format/schema fail closed.
- [x] SnapshotLimits validated before path/slot inspection; bounded reads reject post-metadata growth.
- [x] Symlink/non-regular slot entries rejected; no-valid-slot state does not auto-repair.
- [x] Shared/exclusive non-blocking OS locks and StoreBusy contention behavior.
- [x] Same-directory tempfile, write, file sync, close-before-replace and atomic inactive-slot replacement.
- [x] Linux parent-directory sync and typed uncertain-commit error.
- [x] Windows MoveFileExW REPLACE_EXISTING + WRITE_THROUGH wrapper and injected API failure test.
- [x] Private cfg(test) failpoints and subprocess crash/recovery tests; no production failpoint environment API.
- [x] 100 deterministic fixtures × eight continuation steps pass on both platforms.
- [x] 56 Linux / 55 Windows library unit tests; 18 store integration tests; all existing workspace suites pass.
- [x] Cargo.toml/Cargo.lock exact dependency pins and resolved transitive license review recorded in ADR-018.
- [x] Informational 1k/10k benchmark completes on Ubuntu ext4 and Windows NTFS; no unsupported latency SLA claimed.
- [x] Operation guide, implementation report, fault-vector mapping, Task Brief, ledger, catalog and requirements traceability synchronized.
- [x] Independent read-only Implementation Verifier PASS.
- [x] Exact-head Rust and Documentation CI PASS on reviewed head 36a30e9b94010dd7bb8ee4474889f54b455eea37.

## 3. Explicit non-claims

- Hosted subprocess termination is not a kernel-crash or physical-power-loss simulation.
- Windows WRITE_THROUGH success is API-reported completion, not a universal hardware/controller guarantee.
- Network filesystems, multi-host writers and non-cooperating external writers are unsupported.
- SHA-256 is an integrity checksum, not authentication.
- No performance SLA is inferred from hosted benchmark timings.
- M05-003 schema migration and M05-004 runtime migration are outside this task.

## 4. Gate decision

**M05-002 Implementation Gate: ACCEPTED** at reviewed head 36a30e9b94010dd7bb8ee4474889f54b455eea37.

The source implementation, requirement mapping, fault/recovery behavior, tests, benchmark, dependency review, documentation and independent verifier satisfy the frozen M05-002 acceptance criteria. PR #53 may proceed to final exact-head CI after the gate-decision documentation commit. If that final exact-head Rust or Documentation CI fails, the PR must remain draft and the Gate decision must be revisited before merge.

After the final exact-head checks pass: mark PR #53 ready, squash-merge, verify post-merge Rust CI, Documentation CI and Repository Backup, then update main's task/ledger/catalog/checkpoint state. M05 overall remains IN_PROGRESS because M05-003 and M05-004 are still planned.
