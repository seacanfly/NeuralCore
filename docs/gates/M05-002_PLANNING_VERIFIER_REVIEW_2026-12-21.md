# M05-002 Planning Verifier Review — 2026-12-21

> **Superseded in part:** this review accepted the original MoveFileExW/unsafe-wrapper design. The crate-level #![forbid(unsafe_code)] conflict was discovered after the planning PR merged. The Windows replacement choice is now governed by docs/decisions/R2-CP-M05-002-safe-windows-replacement.md and must receive its own read-only Verifier PASS before source coding.

- Task: M05-002 — Atomic Two-Slot Durable Snapshot Store
- Review target: frozen planning specification commit `0e77a6ff452490f35b680e7b5798e679258f3dc8`
- Exact-head Documentation CI: #50802294986 — PASS
- Exact-head Rust CI: #50802294975 — PASS on Ubuntu 24.04 and Windows 2025
- PR: #52, planning-only draft; 26 commits ahead / 0 behind main at review time; mergeable
- Review mode: separate read-only pass after implementation/specification work; same-assistant fallback because a separate second-model runtime is not available. This limitation is explicit and follows the documented M05-001 precedent.

## 1. Review scope

Read-only inspection of:
- `tasks/M05-002-atomic-two-slot-store.md`
- `docs/decisions/ADR-018-m05-two-slot-store-locking-and-fault-injection.md`
- `docs/benchmarks/M05-002-storage-fault-vectors.md`
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`
- `docs/FEATURE_VERIFICATION_CATALOG.md`
- `PROJECT_LEDGER.md`
- `workstreams/M05-002.md`
- accepted M05-001 SnapshotCodec source, tests, limits and closeout evidence
- repository governance, branch/PR workflow and exact-head CI state

## 2. Verification results

| Area | Result | Evidence / conclusion |
|---|---|---|
| M05-001 compatibility | PASS | SnapshotCodec v1, canonical fixture fingerprint and in-memory model contract remain unchanged. The only permitted `snapshot.rs` change is visibility of the existing SnapshotLimits validator to `pub(crate)`. |
| Slot/generation protocol | PASS | Exactly two slots; generation 1 starts in A; later writes target only the inactive/older slot; overflow is checked; equal-generation copies require byte-identical validated envelopes or fail closed. |
| Recovery policy | PASS | Corrupt newest supported slot may fall back with a RecoveryReport; unsupported future format/schema blocks load and save; no silent downgrade or automatic repair when no valid generation exists. |
| Bounded input/path safety | PASS | SnapshotLimits are validated before reads; envelope cap is payload limit + 64; bounded reader caps growth; slot inspection uses symlink_metadata; symlink/non-regular entries are never followed. |
| Commit protocol | PASS | Same-directory temp, complete encode/decode validation, write, file sync, inactive-slot replacement; Linux parent-directory sync; typed uncertain commit on post-replace sync failure. |
| Windows boundary | PASS WITH LIMITATION | MoveFileExW is isolated to one documented unsafe wrapper; Windows API completion is not overstated as a universal hardware power-loss guarantee; the untouched prior slot is the recovery floor. |
| Locking | PASS | Standard-library shared/exclusive OS file locks, non-blocking StoreBusy behavior, persistent lock file, no third-party lock crate. |
| Temp cleanup | PASS | Temp files are ignored by load; cleanup is exclusive-lock-only and exact-pattern/regular-file-only; no unrelated files or slots are removed. |
| Fault/crash model | PASS | S-01..S-18, F-01..F-23 and O-01 cover selection, bounds, failures, locks and cleanup. P-01..P-03 distinguish OS/power-loss expectations from subprocess-only process-crash tests. |
| Deterministic fixtures | PASS | Frozen SplitMix64 manifest defines 100 fixtures and exact continuation equivalence checks across graph, events and LIF state. |
| Benchmark / NFR-003 | PASS | 1k/10k existing fixture shapes; 5 warm-ups + 100 measured save/load cycles; nearest-rank p95; encoded bytes, read ceiling and temp-file size; no invented latency SLA. |
| Dependencies | PASS | Exact pins: tempfile 3.27.0 and Windows-only windows-sys 0.61.2; permissive MIT OR Apache-2.0 licenses and MSRVs below project Rust 1.100. Full resolved Cargo.lock transitive license review remains an implementation-PR check. |
| Requirements traceability | PASS | FR-013; NFR-001, NFR-002, NFR-003, NFR-005, NFR-006 and NFR-008 are explicitly mapped. |
| Scope control | PASS | M05-003 migration, M05-004 runtime migration, cloud/distributed storage and authentication/encryption remain excluded. No source implementation has started in this planning PR. |

## 3. Findings resolved before this review

1. Added NFR-001 coverage for the Windows unsafe FFI boundary.
2. Added NFR-003 coverage and measurable storage resource metrics.
3. Allowed only a visibility change to the existing SnapshotLimits validator so invalid limits are rejected before file reads.
4. Replaced ambiguous same-generation payload-digest language with byte-identical validated-envelope comparison.
5. Made unsupported future format/schema fail-closed behavior explicit for both load and save.
6. Separated process termination tests from OS/power-loss recovery expectations.
7. Froze benchmark sample count and nearest-rank p95 calculation.
8. Aligned API naming with the existing `lif_neurons` SnapshotCodec contract and reconciled checkpoint/traceability records.

No unresolved planning blocker was found.

## 4. Limitations

- This is a same-assistant read-only fallback, not an independent second-model review; no separate second-model runtime was available.
- Hosted CI and subprocess termination cannot prove physical power-loss behavior. The platform-specific recovery floor and Windows API limitation are explicitly documented.
- The full dependency tree in Cargo.lock and actual runtime durability behavior must be verified during implementation on Windows 2025 and Ubuntu 24.04.

## 5. Verifier decision

**PASS — M05-002 planning specification is sufficiently complete and internally consistent to unlock source implementation after planning PR #52 is merged.**

This is a Planning Verifier decision only. It does not accept the M05-002 implementation or the overall M05 milestone. The M05-002 Implementation Gate, exact-head source/test CI, verification guide and post-merge evidence remain mandatory.
