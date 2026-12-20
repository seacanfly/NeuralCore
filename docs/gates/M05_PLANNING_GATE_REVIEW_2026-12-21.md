# M05 Planning Gate Review — 2026-12-21

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- First task: M05-001 — Versioned State Snapshot and Restore
- Planning Gate: **READY**
- Implementation status: NOT STARTED
- Baseline main SHA: `0fa305e9103385e0237c95b83ad73b6a57507ad2`
- Required artifacts:
  - `tasks/M05-001-versioned-state-persistence.md`
  - `docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md`
  - `docs/benchmarks/M05-001-persistence-reference-vectors.md`
  - `workstreams/M05-001.md`

## 1. Gate review

The planning artifacts define a bounded first implementation slice, explicit format, authoritative state inventory, restore validation, continuation consistency, two-slot crash-recovery strategy, schema migration path, platform-specific durability and deterministic fixtures.

M05 is the next eligible milestone after M04-001 was accepted and merged. M05 implementation is not started by this Planning Gate.

## 2. Scope and dependencies

### M05-001 first implementation slice

- Versioned envelope and deterministic JSON payload DTOs.
- SparseGraph state export/restore including allocator generations/free-list order and pending event queue.
- LIF model parameters and dynamic state.
- Full validation before publishing restored state.
- O(1) active-continuation lease guard; no M04 continuation serialization.
- In-memory round-trip, malformed-input and continuation-boundary tests.

### Subsequent planned slices

- M05-002: two-slot atomic store, Windows/Linux durability and crash fault injection.
- M05-003: schema migration registry, golden migration fixtures and rollback.
- M05-004: state-migration capability foundation for FR-017; runtime no-host-restart proof remains M13/M14.

Dependencies M02/M03/M04 are merged and accepted. No unresolved prerequisite blocks M05-001.

## 3. Architecture decisions reviewed

- Platform-neutral binary header plus UTF-8 JSON payload.
- Explicit format/schema versions, payload length and SHA-256 checksum.
- Authoritative graph records only; derived indexes rebuilt on restore.
- Preserve allocator generation and free-list state so future IDs remain deterministic and stale IDs remain invalid.
- Preserve pending event IDs, event source/synapse provenance, delivery steps and next_event_id.
- Restore into isolated new state; failure never partially mutates a live graph.
- M04 continuations remain in-memory only. A graph-level RAII lease makes snapshot capture fail while a continuation is outstanding; pending graph events remain snapshot-able.
- Two-slot generation store retains the last known-good snapshot during commit and provides fallback when the newest slot is corrupt.
- Migration is explicit and transactional; old schema is retained until the migrated generation is validated and committed.

## 4. Official platform documentation review

The persistence protocol is grounded in the official behavior documented by Rust, tempfile, Microsoft and Linux:

- tempfile documents atomic replacement through NamedTempFile::persist, but explicitly says it does not synchronize file contents or the containing directory. The implementation therefore must add explicit durability operations rather than treating persist alone as crash-safe.
- Rust File::sync_all attempts to synchronize file content and metadata.
- Rust std::fs::rename has platform-specific behavior on Windows; M05 uses a documented Windows commit path rather than assuming identical semantics on all filesystems.
- Microsoft MoveFileExW documents REPLACE_EXISTING and WRITE_THROUGH flags.
- Linux fsync(2) explicitly requires syncing the containing directory when directory-entry durability is needed.

References are recorded in ADR-017. The implementation Gate must verify the actual Windows and Linux behavior through exact CI and fault-injection tests; documentation alone is not treated as test evidence.

## 5. Reference fixture review

M05-SNAP-001 fixes:
- three generation-safe neurons and two synapses;
- a retired allocator slot and an ordered free-list;
- two pending events with stable event IDs and delivery steps;
- three LIF model states;
- expected post-restore event delivery order and allocator reuse.

Corruption vectors cover magic/version/length/checksum/trailing data, duplicate/stale IDs, allocator inconsistencies, pending event references, invalid LIF values, resource limits and active continuation.

The fixture is a logical v1.0.0 vector. Exact serialized bytes and payload digest are frozen only after the encoder is implemented and independently verified.

## 6. Resource, security and compatibility review

- Default payload limit is 512 MiB; entity/event/model count bounds are validated before allocation.
- SHA-256 detects accidental corruption, not malicious tampering; authentication/encryption are explicitly out of scope.
- No OS-specific raw structs, native pointers, usize, file paths or Arc identity enter the snapshot format.
- M00–M04 public behavior is unchanged except the planned M05 snapshot-readiness lease guard.
- Planned dependencies are limited to serde, serde_json, sha2, tempfile and Windows-only windows-sys API bindings; exact versions and license metadata must be checked in the implementation PR.
- Two-slot retention uses additional disk space but avoids overwriting the only known-good generation.
- No database, cloud storage, distributed writers, plasticity state or runtime hot-swap is included.

## 7. Planning Gate decision

**READY for M05-001 implementation.**

The implementation may begin on a dedicated M05 task branch. M05-002 and M05-003 remain planned and must not be silently pulled into the first slice. The M05 feature must remain IN_PROGRESS until all M05 tasks, exact Windows/Linux tests, crash-recovery evidence, migrations, Verifier and final implementation Gate are complete.
