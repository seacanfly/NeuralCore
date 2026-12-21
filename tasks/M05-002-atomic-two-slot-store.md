# M05-002 — Atomic Two-Slot Durable Snapshot Store

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Status: IN_PROGRESS — M05-002 Planning Gate ACCEPTED/merged via PR #52; independent Implementation Verifier PASS and Implementation Gate ACCEPTED at head 36a30e9b94010dd7bb8ee4474889f54b455eea37. PR #53 remains draft pending one final exact-head CI run after the gate-decision documentation commit, then merge and post-merge checks.
- Requirements: FR-013; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008
- Dependencies: M05-001 ACCEPTED/MERGED at main 19221969a951dd88eefa6fd8519a6b1228259350; M03 sparse graph/event model; M04 continuation lease boundary
- Branch: feat/M05-002-durable-store
- Unique checkpoint: workstreams/M05-002.md
- Parent specification: 19_MILESTONE_EXECUTION_SPEC.md §M05; ADR-017; new ADR-018

## 1. Objective

Implement a local, crash-resilient two-slot snapshot store on top of the already accepted M05-001 SnapshotCodec v1. A failed or interrupted commit must never destroy the last known-good generation. Loading must validate both slots independently, select the newest supported valid generation, and report fallback when the newest slot is corrupt.

This task is M05-002 only. It does not implement schema migration (M05-003), runtime module migration (M05-004), cloud sync, databases, distributed storage or authentication/encryption.

## 2. Frozen planning decisions to record in ADR-018

1. Store exactly two generation slots in one caller-selected local directory: snapshot.a.ncs and snapshot.b.ncs. Use a fixed lock file and a narrowly scoped temporary-file prefix.
2. Initial save writes generation 1 to slot A. Every later save chooses only the inactive/older slot and increments the highest valid generation with checked arithmetic.
3. Never overwrite the only known-good slot. If both slots are missing, initialize generation 1 in slot A. If one slot is valid and the other is missing/corrupt, write only the missing/corrupt slot. If at least one slot exists but no valid supported slot remains, fail closed without replacing either.
4. A corrupt newest slot may fall back to the older supported valid slot with a structured RecoveryReport. A valid envelope with an unsupported future format/schema must fail closed; do not silently downgrade to an older schema.
5. If both slots have the same generation, compare their complete validated envelope bytes. Byte-identical duplicates select slot A deterministically and slot B is the next write target; any byte difference returns a typed generation-conflict error. This avoids parsing SnapshotCodec's private header or relying on a second checksum interpretation.
6. Save protocol: encode and decode-validate the complete next envelope before touching a slot; create a temp file in the same directory; write all bytes; File::sync_all; atomically replace only the inactive slot; on Linux sync the parent directory after rename; on Windows use MoveFileExW with MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH. Return success only after the required platform durability step. If directory durability fails after replacement, return a typed uncertain-commit error while preserving the other slot.
7. Use a persistent .neuralcore-snapshot.lock file with Rust std::fs::File::try_lock_shared / try_lock OS locks: load obtains a shared lock; save obtains an exclusive non-blocking lock and returns StoreBusy if held. OS releases locks when process handles close/crash; never delete the lock file. All cooperating writers must use SnapshotStore.
8. Read each slot with a hard envelope-size bound before allocating the file buffer; reject non-regular slot files. The storage directory must already exist, be durable, local and application-controlled; network filesystems and non-cooperating external writers are unsupported.
9. Ignore incomplete temp files during load. Under the exclusive writer lock, clean only files matching this store's exact temp prefix/suffix; never delete either slot or unrelated files.
10. Keep SnapshotCodec v1 byte format and canonical M05-SNAP-001 fingerprint unchanged. No schema migration in this task.

## 3. Planned API and implementation boundary

- Add SnapshotStore and typed store/report/error types under src/persistence/.
- Proposed API: SnapshotStore::open(directory, limits) -> Result<SnapshotStore> first validates `SnapshotLimits` using the existing validation helper, then requires an existing application-controlled directory, canonicalizes it and verifies it is a directory; it does not create the directory or modify either slot. The helper's visibility may be raised to `pub(crate)` so invalid limits are rejected before the store computes a read ceiling or reads files. The caller is responsible for creating and durably establishing the directory before opening the store; load() -> Result<Option<LoadedSnapshot>, SnapshotStoreError> returns None only when both slots are absent; save(config, graph, lif_neurons) -> Result<CommitReport, SnapshotStoreError>; arguments use the same CoreConfig, SparseGraph and BTreeMap<NeuronId, LifNeuron> types accepted by SnapshotCodec. LoadedSnapshot contains RestoredNetwork, SHA-256 of the exact selected envelope bytes and RecoveryReport. CommitReport contains generation, slot, envelope SHA-256 and durability outcome. The envelope hash includes the generation/header and is distinct from the payload checksum embedded by SnapshotCodec.
- Keep all slot-selection, lock, temp-write, replacement and recovery logic private to persistence.
- Use existing SnapshotCodec encode/decode and SnapshotLimits; do not duplicate serialization or validation logic. Save must inspect slots through an internal helper while holding its exclusive lock; it must not call public load() and attempt a nested shared lock.
- Use std::fs::File::try_lock_shared / try_lock (stable since Rust 1.89; project rust-version is 1.100) rather than adding a locking dependency. Record official platform behavior in ADR-018.
- Use tempfile for secure same-directory temp creation and a Windows-only windows-sys binding for MoveFileExW only after implementation preflight records exact selected versions, licenses, maintenance status, MSRV and platform/features. These crates are planned in ADR-017 but are not currently present in Cargo.lock; do not imply they are already installed or locked. No fs2 or other locking dependency is planned.
- Do not expose raw file paths or OS handles in the snapshot wire format.

## 4. Allowed paths

Planning phase:
- tasks/M05-002-atomic-two-slot-store.md
- workstreams/M05-002.md
- docs/decisions/ADR-018-m05-two-slot-store-locking-and-fault-injection.md
- docs/benchmarks/M05-002-storage-fault-vectors.md
- docs/gates/M05-002_PLANNING_GATE_REVIEW_2026-12-21.md
- docs/gates/M05-002_PLANNING_VERIFIER_REVIEW_2026-12-21.md
- PROJECT_LEDGER.md
- docs/FEATURE_VERIFICATION_CATALOG.md
- 23_REQUIREMENTS_TRACEABILITY_MATRIX.md
- closeout synchronization for M05-001 Task Brief/checkpoint/runbook/report/Gate records

Implementation phase after Planning Gate ACCEPTED:
- src/persistence/store.rs and src/persistence/mod.rs
- src/persistence/snapshot.rs only to change the existing `SnapshotLimits::validate` visibility from private to `pub(crate)`; its validation logic, SnapshotCodec behavior, wire format and golden fingerprint remain unchanged
- src/lib.rs only if required for public exports
- platform-specific persistence helper module(s)
- Cargo.toml / Cargo.lock for the exact dependency pins frozen in ADR-018 (`tempfile` 3.27.0 and Windows-only `windows-sys` 0.61.2); any other dependency requires a new ADR and independent verification
- tests/persistence_store.rs and narrowly scoped test helpers/fixtures
- benches/persistence_store_baseline.rs
- docs/verification/M05-002-atomic-two-slot-store.md
- docs/verification/M05-002-implementation-report-2026-12-21.md
- docs/gates/M05-002_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md
- docs/gates/M05-002_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md
- related ADR, Task Brief, checkpoint, Catalog, Ledger and Gate evidence

## 5. Required acceptance criteria

1. First save creates generation 1 in slot A; load restores exact M05-001 graph/model state and reports selected slot/generation.
2. Repeated saves alternate slots, increment generation with checked arithmetic, and never overwrite the active known-good generation before the new inactive slot is durably committed.
3. Load validates both slots independently. If newest is corrupt and older is valid, it returns older state plus a structured fallback report. If both slots are missing, it returns None; if at least one slot exists but no valid supported slot remains, it fails closed. A valid but unsupported future format/schema must not silently fall back.
4. A failed save before replacement leaves both prior slots unchanged and loadable. A failure after replacement but before confirmed platform completion/durability returns a typed uncertain-commit error; the untouched previous slot remains valid.
5. Linux commit performs same-directory atomic rename followed by parent-directory sync. Windows commit uses MoveFileExW with REPLACE_EXISTING and WRITE_THROUGH. Exact behavior is tested on Ubuntu 24.04 and Windows 2025. Linux success requires parent-directory sync. Windows success reports MoveFileExW write-through API completion; it does not claim a universal hardware power-loss guarantee beyond documented API semantics. Other operating systems are unsupported until added to CI.
6. Temporary/incomplete files are never treated as valid slots; stale temp cleanup is restricted to the exact store-owned name pattern.
7. Concurrent store writers are serialized by an OS-backed exclusive lock; concurrent load uses a shared lock; a contending non-blocking writer receives StoreBusy. Lock is released after process termination.
8. Invalid SnapshotLimits are rejected by open before any slot inspection or allocation. File size and payload bounds are checked before large allocations. The store read ceiling is configured max_payload_bytes + 64 bytes of conservative envelope overhead (SnapshotCodec v1's actual header is 62 bytes); a bounded reader also caps bytes if a file grows after metadata inspection. Slot inspection must use symlink_metadata and never follow a symlink. Symlink/non-regular slot entries are rejected as invalid candidates; if the other slot is valid, it is returned with a recovery warning, otherwise the store fails closed. Invalid/corrupt stores are never overwritten automatically when no known-good generation exists.
9. At least 100 deterministic fixed-seed small-network fixtures save/load and continue with exact graph/event/LIF state equivalence. For each fixture, capture the exact snapshot-envelope SHA-256 and core graph statistics before save; after load and continuation, require the same envelope hash and exact state/statistics as the uninterrupted reference.
10. Fault-injection/subprocess tests cover temp-file creation failure, initial-save interruption, update interruption before write completion, after temp write, file-sync failure, replace failure, crash immediately after replace, and directory-sync failure. For updates, every pre-replace failure leaves the prior active slot valid; post-replace uncertain state always retains the prior slot. For an initial save with no prior generation, failure before replace leaves an empty store that can be retried. A subprocess-only exit after successful replace must load generation 1; physical power-loss outcomes are specified separately in P-01..P-03 and are not simulated by process-exit tests.
11. Windows MoveFileExW is isolated to one narrowly scoped wrapper with a documented Safety argument; no other unsafe block is introduced. The verifier checks pointer lifetime, NUL-terminated UTF-16 paths, flag values and immediate OS error capture (NFR-001).
12. Full workspace regression, fmt, check, Clippy, docs, build/demo and persistence benchmark pass on Windows 2025 and Ubuntu 24.04.
13. Independent read-only Verifier PASS and M05-002 Implementation Gate ACCEPTED before the task is marked complete.
14. SnapshotStore::open rejects invalid SnapshotLimits before any slot read or allocation, using the existing SnapshotLimits validator without changing codec behavior.

## 6. Planned verification

- Unit tests for slot selection, generation overflow/conflict, corruption classification, recovery reports, lock contention and typed errors.
- Integration tests using temp directories for initial save, alternating writes, fallback, both-invalid fail-closed, unsupported-version fail-closed and size bounds.
- Deterministic 100-fixture round-trip/continuation matrix with a frozen seed and generator.
- Fault injection at each write/sync/replace/cleanup boundary; subprocess termination for crash windows that cannot be represented by a returned error. Keep injection private to a `#[cfg(test)]` unit-test harness in the persistence module; no public failpoint API or production environment-variable hook. Include both empty-store first-save and update-over-existing-generation cases.
- Platform-specific exact CI on Ubuntu 24.04 and Windows 2025.
- Informational disk benchmark at the existing 1k and 10k neuron/synapse/LIF fixture shapes; run 5 warm-up cycles and at least 100 measured save/load cycles per size. Report encoded bytes, configured read ceiling, maximum temp-file size, save/load median and nearest-rank p95, filesystem and runner metadata; peak working set is reported when available. No unsupported universal latency threshold.
- Self-contained operation guide with exact commands, expected output, exit codes and failure triage.

## 7. Explicit non-goals and risks

- No migration registry, schema transformation, rollback chain or downgrade (M05-003).
- No host no-restart runtime migration or hot swap (M05-004 / later M13/M14 integration).
- No cloud sync, database, distributed consensus or multi-host/network-filesystem guarantee.
- No encryption/authentication; SHA-256 detects accidental corruption only.
- No cleanup or deletion of either generation slot beyond replacing the inactive slot.
- Physical power-loss behavior cannot be fully proven by hosted CI. Subprocess tests prove process-crash behavior only; P-01..P-03 explicitly state the conservative OS/power-loss recovery model and platform-specific limits.
- The store lock is cooperative/advisory; direct external writers that ignore the lock are unsupported. Slot symlinks/non-regular files are rejected as invalid slot candidates; if the other slot is valid, return it with a recovery warning, otherwise fail closed.

## 7. Implementation progress

- Implementation PR: #53, draft; branch `feat/M05-002-durable-store`.
- Implemented API: `SnapshotStore::open/load/save`, A/B generation selection, bounded slot inspection, SHA-256 identity, shared/exclusive OS locks, tempfile + sync + atomic replacement, Linux directory sync and Windows MoveFileExW wrapper.
- Verification: 56 Linux / 55 Windows library unit tests, 18 store integration tests and 100 deterministic continuation fixtures passed on exact-head CI #50828517999 (Windows 2025 / Ubuntu 24.04). Documentation CI #50828518007 passed.
- Benchmark: 5 warm-ups + 100 measured save/load cycles at 1k/10k fixture sizes; results recorded in `docs/verification/M05-002-implementation-report-2026-12-21.md`.
- Independent read-only Implementation Verifier: PASS.
- M05-002 Implementation Gate: ACCEPTED at head 36a30e9b94010dd7bb8ee4474889f54b455eea37; exact-head Rust CI #50831407203 and Documentation CI #50831407063 PASS on Windows 2025 / Ubuntu 24.04.
- PR #53 remains draft until final exact-head CI passes after this gate-decision documentation commit; then mark ready, merge and verify post-merge checks.

## 8. Planning Gate rule

Planning Gate ACCEPTED and its Planning Verifier PASS were merged into main through PR #52 (merge commit `b2f4b1a9d6f806f3a928b284a410207e17c008aa`). Source implementation is active in PR #53; the separate M05-002 Implementation Verifier is PASS and Implementation Gate is ACCEPTED; PR #53 merge and post-merge CI/backup remain before this task is marked complete.
