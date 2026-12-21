# ADR-019 — Snapshot Schema Migration Registry and Rollback

- Status: PROPOSED — planning decision; not accepted for implementation yet.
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

## 4. Proposed schema v2 representation

`SnapshotPayloadV2` retains `core_instance_name` and `graph`, and replaces the v1 `lif_neurons` array with a `model_states` array.

Each model-state record is tagged by a stable discriminator (initial value `lif`) and contains:
- neuron ID;
- model ID and model version;
- typed model parameters;
- typed dynamic state.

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

## 8. Open planning items before acceptance

- Freeze exact serde tag/field names and field order for schema v2.
- Produce the v2 golden payload length and SHA-256 from the frozen M05-SNAP-001 logical fixture.
- Freeze exact public method/report/error names and their lock/slot semantics.
- Freeze all migration/rollback test names, commands and expected outputs.
- Complete independent Planning Verifier and Planning Gate review.

No production implementation is authorized while this ADR remains PROPOSED.
