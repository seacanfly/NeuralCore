# M05-003 — Versioned Schema Migration Reference Vectors

- Version: 0.2.0 (pre-implementation golden freeze)
- Status: FROZEN FOR IMPLEMENTATION; Planning Gate ACCEPTED and merged via PR #55. Exact v1 control and v2 target payload/envelope fingerprints are recorded below.
- Related ADR: docs/decisions/ADR-019-versioned-snapshot-schema-migration.md
- Source baseline: M05-001 SnapshotCodec v1 golden fingerprint; M05-002 storage fault vectors v1.0.0.

## 1. Determinism and encoding contract

- The migration registry permits only one-step forward edges and has MAX_MIGRATION_STEPS = 8.
- Migration IDs are non-empty and unique across the registry.

- All vectors use fixed inputs and deterministic serialization.
- Migration functions must not read time, environment, filesystem paths, randomness or process identity.
- The v1 source envelope and golden fingerprint are immutable.
- v2 serialization has a separately frozen canonical fixture and exact payload/envelope SHA-256 digest.
- Hashes are over exact envelope bytes, not reserialized semantic values.

## 2. Canonical v2 payload shape

The v2 payload keeps core_instance_name and graph, and replaces lif_neurons with neuron_models. Each neuron_models entry contains neuron_id, model_id, model_version and model_state. The model_state object is internally tagged with kind and data; the only supported tag is lif. Its data object contains parameters and state with the exact schema-v1 LIF semantics. The model_id must match the tag. Struct field declaration order defines canonical object serialization; vectors must not rely on unordered maps. Unknown fields and tags are rejected.

## 3. Canonical golden fixture M05-MIG-GOLDEN-001

The fixture uses the accepted M05-SNAP-001 logical graph and LIF states, generation 42, envelope format version 1 and schema version 2. The v2 payload shape is the ADR-019 neuron_models structure; all arrays are ordered by stable NeuronId and all object fields follow the declared Rust struct order.

| Fingerprint | Payload / envelope bytes | SHA-256 |
|---|---:|---|
| v1 control payload | 2,660 | ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d |
| v1 source envelope | 2,722 | 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4 |
| v2 target payload | 2,776 | 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74 |
| v2 target envelope | 2,838 | 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb |

The v1 control was independently reconstructed first and matched the already accepted M05-SNAP-001 payload fingerprint exactly. The v2 payload uses top-level fields core_instance_name, graph, neuron_models; each neuron_models record has neuron_id, model_id, model_version, model_state; model_state has kind then data; data has parameters then state. The only initial kind is lif. This is the frozen canonical byte layout. Rust/Serde implementation tests must reproduce both v1 and v2 payload/envelope fingerprints exactly; any mismatch blocks implementation acceptance.

Golden and codec test names:
- canonical_m05_snap_001_fixture_round_trips_with_frozen_digest — asserts exact v1 and v2 payload/envelope fingerprints and restored-state equivalence.
- schema_v1_migrates_to_v2_without_changing_restored_state
- schema_v2_migration_is_idempotent_and_does_not_rewrite_bytes
- schema_v2_rejects_unknown_model_state_tags

Migration-registry test names:
- migration_registry_resolves_a_unique_monotonic_path
- migration_registry_rejects_a_missing_path
- migration_registry_rejects_duplicate_and_ambiguous_edges
- migration_registry_rejects_nonconsecutive_edges_and_duplicate_ids
- migration_registry_rejects_backward_edges_and_cycles
- migration_registry_enforces_the_maximum_chain_length

Store integration/failure test names:
- new_store_saves_schema_v2_snapshots
- store_migrates_v1_to_v2_and_preserves_the_source_slot
- load_of_v1_snapshot_is_read_only
- migration_uses_newest_generation_when_older_slot_is_already_v2
- migration_noops_when_newest_generation_is_already_v2
- migration_returns_store_busy_without_modifying_the_source_generation
- migration_returned_failpoints_preserve_the_source_generation
- migration_post_replace_sync_error_keeps_source_and_reports_complete_target
- migration_process_crash_after_replace_keeps_source_and_complete_target
- migration_windows_replace_failure_preserves_the_source_generation
- migration_rejects_future_schema_without_modifying_source

These are the current implementation branch test names; all remain NOT RUN until exact-head Rust CI is available.

## 4. Required semantic vectors

| ID | Source | Expected result | Required assertions |
|---|---|---|---|
| MIG-001 | Valid v1 minimal empty network | v2 | Same core name and empty graph/model semantics; model-neutral collection |
| MIG-002 | Valid v1 graph with reused/deleted ID slots | v2 | Neuron/synapse IDs, generations, free-list and retired state preserved exactly |
| MIG-003 | Valid v1 graph with weighted/delayed edges and pending events | v2 | Edge direction, weight, delay, event IDs/order/due steps and scheduler step unchanged |
| MIG-004 | Valid v1 with multiple LIF models | v2 | Every neuron ID, model_id/model_version, parameters, membrane potential, simulation time, refractory deadline and spike count preserved |
| MIG-005 | Same v1 input migrated repeatedly | identical v2 semantic payload and envelope when generation is held fixed | Determinism; no timestamps or nondeterministic map order |
| MIG-006 | v1 with unknown field and valid recomputed checksum | reject | Strict v1 deny_unknown_fields remains active |
| MIG-007 | v2 with unknown model tag or unknown mandatory field | reject | Strict target-schema validation |
| MIG-008 | Unsupported future schema version | fail closed | No downgrade, no slot modification |
| MIG-009 | Unsupported format version | fail closed | No migration attempt |
| MIG-010 | Missing migration edge | reject | No partial conversion or write |
| MIG-011 | Duplicate/cyclic/non-monotonic registry edges, duplicate/empty migration IDs, skipped-version edges or a chain longer than 8 steps | registry validation rejects | Deterministic path resolution; every edge advances exactly one schema version; stable IDs are unique |
| MIG-012 | Payload exceeds byte/entity/event limits | reject before excessive allocation | Resource ceilings preserved at every step |
| MIG-013 | Migration output violates v2 semantic invariant | reject | Source envelope and both slots unchanged |
| MIG-014 | Explicit migration called on already-current newest slot | no-op | No generation increment or disk write |
| MIG-015 | v1 newest generation migrated while older slot is valid | v2 at generation +1 in inactive slot | Source generation remains byte-identical in other slot |
| MIG-016 | Temp creation/write/file sync fails | error | Both source slots remain unchanged and loadable |
| MIG-017 | Atomic replace fails | error | Previous valid generation remains loadable |
| MIG-018 | Required post-replace durability confirmation fails | CommitDurabilityUncertain | Report exact target generation/slot; never claim rollback |
| MIG-019 | Process crash before replacement | restart/recovery | Old source generation selected |
| MIG-020 | Process crash after replacement | restart/recovery | Either complete new generation or retained old generation selected according to M05-002 rules; never partial bytes |
| MIG-021 | Concurrent cooperating writer holds exclusive lock | StoreBusy | Migration performs no write |
| MIG-022 | Migrated snapshot restored and same continuation input applied | matches current-schema reference | State hash and deterministic output match exactly |
| MIG-023 | v1 and v2 slots with different generations | newest supported valid generation governs | No preference for schema age over generation; future-version fail-closed rule retained |

## 5. Required fixture metadata

Each executable fixture must record vector ID/version, source schema/generation, exact source envelope bytes or stable fixture reference, source envelope SHA-256, expected target schema/migration IDs, expected target semantic state and exact target digest where canonical bytes are frozen, SnapshotLimits, expected error type for negative vectors, OS/toolchain for integration/fault vectors, command, exit code and actual result.

## 6. Explicitly excluded claims

- Process-crash vectors do not prove kernel-crash or physical power-loss behavior.
- SHA-256 is not authentication.
- A successful v1-to-v2 migration does not prove arbitrary future migration chains.
- M05-003 does not prove live runtime module hot-swap.
