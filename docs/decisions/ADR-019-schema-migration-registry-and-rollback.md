# ADR-019 — Snapshot Schema Migration Registry and Rollback

- Status: ACCEPTED by M05-003 Planning Gate in PR #54; effective for implementation only after the planning artifacts merge into main.
- Date: 2026-12-22
- Parent: ADR-017 — Versioned Snapshots, Atomic Two-Slot Persistence and Recovery
- Scope: M05-003 only; FR-013 and NFR-001/002/003/005/006/008.
- Dependencies: M05-001 and M05-002 ACCEPTED/MERGED.

## 1. Context

M05-001 introduced SnapshotCodec schema v1 and froze the M05-SNAP-001 payload fingerprint. M05-002 added a crash-resilient two-slot durable store. ADR-017 §7 requires explicit, ordered, bounded schema migration and rollback, but no migration registry is implemented yet.

## 2. Proposed decision

1. Keep envelope format version 1. Advance the payload schema from v1 to v2; crate version and schema version remain independent.
2. Keep schema-v1 decoding supported. The existing v1 bytes, header and M05-SNAP-001 payload SHA-256 must not change.
3. Define a typed schema-v2 payload whose top-level model-state collection is `model_states`, containing internally tagged, typed records. The first and only v2 variant is LIF; it retains the exact v1 neuron ID, model descriptor/version, parameters and dynamic state.
4. Implement a private deterministic registry of explicit `from_version -> to_version` functions. The initial edge is v1 -> v2. No external plugin registration, dynamic code loading or vendor schema is introduced.
5. Each migration function accepts bounded source bytes and produces bounded target DTO bytes. Preflight resource limits before large allocations; fully validate the current-schema result before returning it.
6. `SnapshotCodec::encode` writes the current schema v2. Decode of schema v1 runs the explicit migration chain in memory and then uses the normal current-schema validation path. Decode of v2 validates directly.
7. Ordinary `SnapshotStore::load` remains read-only. A dedicated `migrate_to_current` operation performs a durable migration only when requested.
8. `migrate_to_current` obtains the exclusive store lock, migrates detached state, validates it, then commits generation N+1 to the inactive slot through the existing M05-002 protocol. The previous valid slot remains untouched until durability is confirmed.
9. `rollback_to_previous_generation` restores the previous generation's authoritative network state as a new generation encoded with the current schema. This is a state rollback, never a schema downgrade.
10. Unknown future versions, unsupported older versions, missing edges, ambiguous/cyclic/backward paths, invalid migrated state and resource-limit violations fail closed without partial graph mutation or premature slot writes.

## 3. Required migration invariants

- Preserve all graph topology, neuron/synapse IDs and allocator history.
- Preserve pending event IDs, ordering, delivery steps and signed currents.
- Preserve every LIF descriptor, parameter and dynamic-state float bit-for-bit.
- Migration is deterministic: same source bytes and registry version produce the same target bytes.
- Migration never modifies the source buffer or the live graph.
- No disk write occurs until migration and full target-schema validation pass.
- A successful migration writes only the inactive slot and increments the store generation exactly once.
- A failed pre-commit migration leaves both slots byte-for-byte unchanged.
- A post-replacement durability failure is reported as uncertain; the untouched slot remains independently recoverable.
- Repeated migration of an already-current snapshot is a no-op.
- Rollback re-encodes the previous state in the current schema and commits it as a new generation; it does not restore an obsolete schema version.

## 4. Frozen schema v2 representation

`SnapshotPayloadV2` serializes fields in this exact order: `core_instance_name`, `graph`, `model_states`. It retains `core_instance_name` and the complete v1 `graph` DTO, and replaces the v1 `lif_neurons` array with a `model_states` array.

Each model-state record is a Serde internally tagged enum serialized in this exact field order: `kind`, `neuron_id`, `model_id`, `model_version`, `parameters`, `state`. The first and only variant is `kind = \"lif\"`. Parameter and state subfield order is byte-for-byte the existing v1 order.

The DTO remains private to persistence. No arbitrary `serde_json::Value`, raw runtime object, pointer, trait object or OS-specific value is serialized. This representation does not add non-LIF runtime support; later model variants require their own explicit schema and compatibility tests.

## 5. Registry rules

- Registry edges are keyed by source schema version and have one explicit target version.
- Every edge must advance the version; cycles and backward edges are invalid.
- A requested path must be unique and terminate at the current schema.
- Missing paths and unsupported versions fail closed.
- The initial registry contains exactly one supported edge: 1 -> 2.
- Migration functions are pure with respect to external state: no file I/O, network access, time-dependent values or random generation.

## 6. Store migration and rollback

- Loading is read-only and may report that a stored generation is an older supported schema.
- Migration is an explicit write operation under the exclusive store lock.
- Validate the complete migrated DTO before creating or replacing a slot.
- Commit to the inactive slot using M05-002's temp-write, file sync, atomic replacement and platform durability confirmation.
- Do not delete, rename or rewrite the prior valid slot as part of migration.
- If migration/validation fails before replacement, preserve both slot byte sequences.
- Rollback selects the previous valid generation, migrates it in memory to the current schema if needed, and commits its authoritative state as a new generation.
- If no previous generation exists, return a typed error and perform no write.

## 7. Non-goals

No M05-004 runtime module-state migration, host no-restart switching, dynamic plugin loader, cloud sync, distributed store, database, encryption/authentication, schema downgrade, lossy conversion or third-party migration framework.

## 8. Frozen v2 golden fixture

Using the unchanged M05-SNAP-001 logical fixture, compact UTF-8 JSON and the exact field order in §4:

- v1 control payload: 2,660 bytes; SHA-256 `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d` (matches the already accepted v1 golden fingerprint).
- v2 payload: **2,700 bytes**; SHA-256 `0ba99594ecd67b94475ef7e599e20d12a3b755c3d85d0346563b76d03eaa4451`.
- v2 envelope: **2,762 bytes** (62-byte header + payload).

The Planning Verifier must independently reproduce the v1 control and v2 target digests. Any mismatch blocks the Planning Gate; do not update expected values to match an implementation without change control.

## 9. Frozen API and operation semantics

- `LoadedSnapshot` adds `source_schema_version: u16` and `migration_required: bool`; `load` remains read-only.
- `SnapshotStore::migrate_to_current() -> Result<MigrationReport, SnapshotStoreError>` performs explicit forward migration under the exclusive lock. It is a no-op for the current schema and does not increment generation.
- `MigrationReport` fields: `source_schema_version`, `target_schema_version`, `source_generation`, `source_slot`, `migrated`, `committed_generation: Option<u64>`, `committed_slot: Option<SnapshotSlot>`, `envelope_sha256: Option<[u8; 32]>`.
- `SnapshotStore::rollback_to_previous_generation() -> Result<RollbackReport, SnapshotStoreError>` restores the previous generation's network state as a new current-schema generation; it never decrements generation or writes an older schema.
- `RollbackReport` fields: `previous_generation`, `committed_generation`, `source_slot`, `target_slot` and exact `envelope_sha256: [u8; 32]`.
- Missing previous generation returns typed `SnapshotStoreError::NoPreviousGeneration` without touching either slot.
- Registry validation errors use typed `MigrationPathMissing`, `InvalidMigrationRegistry` and `MigrationFailed` variants; the source/target versions are retained in diagnostics.
- Migration registry and DTO types remain private; no runtime registration API is added.

## 10. Remaining Planning Gate work

- Freeze exact test function names and complete operation-guide commands/expected output.
- Independently reproduce the v1/v2 golden digests.
- Complete read-only Planning Verifier and Planning Gate review.

No production implementation is authorized while this ADR remains PROPOSED.
