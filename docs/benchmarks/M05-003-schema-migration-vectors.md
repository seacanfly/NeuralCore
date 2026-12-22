# M05-003 — Versioned Schema Migration Reference Vectors

- Version: 0.2.0 (pre-implementation golden freeze)
- Status: FROZEN FOR IMPLEMENTATION; Planning Gate ACCEPTED and merged via PR #55. Exact v1 control and v2 target payload/envelope fingerprints are recorded below.
- Related ADR: docs/decisions/ADR-019-versioned-snapshot-schema-migration.md
- Source baseline: M05-001 SnapshotCodec v1 golden fingerprint; M05-002 storage fault vectors v1.0.0.

## 1. Determinism and encoding contract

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

Golden test names to implement:
- canonical_m05_mig_001_v1_source_fixture_matches_frozen_envelope
- canonical_m05_mig_002_v2_target_fixture_matches_frozen_envelope
- canonical_m05_mig_003_v1_to_v2_migration_matches_frozen_target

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
| MIG-011 | Duplicate/cyclic/non-monotonic registry edges, duplicate/empty migration IDs, skipped-version edges or a chain longer than 8 steps | registry validation rejects | Deterministic path resolution; each edge advances exactly one schema version |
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


## Registry bounds and current implementation test map

- Every registry edge is exactly one version forward (target_schema = source_schema + 1).
- Migration IDs are non-empty and unique.
- MAX_MIGRATION_STEPS = 8.
- The canonical test canonical_m05_snap_001_fixture_round_trips_with_frozen_digest asserts v1/v2 payload and envelope fingerprints and that v1 migration output equals the frozen v2 envelope.
- Registry tests: migration_registry_resolves_only_explicit_monotonic_paths; migration_registry_rejects_missing_duplicate_and_non_monotonic_edges; migration_registry_rejects_skipped_edges_and_invalid_ids; migration_registry_enforces_maximum_chain_length.
- Store tests: new_store_saves_schema_v2_snapshots; store_migrates_v1_to_v2_and_preserves_the_source_slot; migration_failpoints_before_publish_preserve_exact_v1_source_slot; migration_post_replace_directory_sync_error_is_uncertain_and_keeps_source; migration_process_crash_before_publish_keeps_v1_and_after_publish_keeps_both_generations; load_of_v1_snapshot_is_read_only; mixed-schema generation, StoreBusy and Windows replace tests.
- Exact-head Documentation CI #50884640543 and Rust CI #50884640542 PASS on head d797c1bf4f44811dbb37e4ce4689e976bdc5dbbe (Ubuntu and Windows). This verifies the current implemented subset; remaining MIG-001..MIG-023 semantic/resource/restore-continuation cases are still pending.


## 7. Exact-head benchmark observation (2026-12-22)

The dedicated `benches/persistence_migration_baseline.rs` was executed by Rust CI run [50887084786](https://github.com/seacanfly/NeuralCore/actions/runs/50887084786) on both Ubuntu 24.04 and Windows 2025, exact implementation head `cfa51c50ec745bdc52416a6ca07ee4c7c4c37a25`. Both jobs passed the complete Rust CI workflow, including this benchmark.

| Runner | Fixture | Source → target bytes | Median migration | p95 migration | Peak working set |
|---|---:|---:|---:|---:|---:|
| Ubuntu 24.04 / Xeon Platinum 8573C | 1k neurons | 713,936 → 751,938 | 14,600 µs | 16,351 µs | 8,323,072 B |
| Ubuntu 24.04 / Xeon Platinum 8573C | 10k neurons | 7,184,937 → 7,564,939 | 157,546 µs | 160,332 µs | 59,752,448 B |
| Windows 2025 / Xeon Platinum 8370C | 1k neurons | 713,936 → 751,938 | 17,680 µs | 19,325 µs | 12,201,984 B |
| Windows 2025 / Xeon Platinum 8370C | 10k neurons | 7,184,937 → 7,564,939 | 174,380 µs | 183,087 µs | 65,839,104 B |

Each fixture used five warm-up and 100 measured cycles. Rust/Cargo 1.100.1. These are hosted-runner observations, not production SLOs or acceptance thresholds. The benchmark measures pure codec migration; durable replacement/flush costs are separate.


## 8. Additional migration vector coverage (exact-head CI 2026-12-22)

The following executable checks were added after the initial benchmark run and passed in exact-head Rust CI #51029877171 on Ubuntu 24.04 and Windows 2025 (commit `6c677dc4a774721a2081b5dc38cda740090e45f4`):

| Vector | Test | Verified behavior |
|---|---|---|
| MIG-002 | `migration_preserves_reused_neuron_ids_and_pending_graph_state` | Deleted neuron slot reuse increments its generation; migrated graph retains active/stale identity, delayed edge and pending event state exactly. |
| MIG-006 | `migration_rejects_unknown_v1_fields_after_checksum_passes` | A recomputed valid envelope checksum does not bypass strict v1 unknown-field rejection; the original valid source remains decodable. |
| MIG-008 / MIG-009 | `migration_fails_closed_for_unsupported_format_and_future_schema` | Unsupported envelope format and future schema are rejected before migration. |
| MIG-012 | `migration_enforces_neuron_and_model_count_limits_before_conversion` plus payload-limit test | Neuron, synapse, pending-event, LIF-model and payload ceilings are enforced on migration input/target. |
| MIG-013 | `migration_rejects_invalid_output_without_mutating_both_source_slots` | Invalid generated target output is rejected before temporary-file creation; both source slots remain byte-identical and the newest source remains loadable. |
| MIG-015 | `migration_selects_newest_v1_generation_and_preserves_it_in_the_other_slot` | Newest v1 generation is migrated into the inactive slot; original source bytes remain unchanged. |
| Generation overflow | `migration_generation_overflow_preserves_both_source_slots` | A max-generation source returns GenerationExhausted without modifying either slot. |

The exact-head CI run also passed the full existing unit/integration suite, including the reused-ID allocator-state test, and both platform benchmark operations. This table records implemented checks; it does not assert that every MIG vector has a unique standalone test. Remaining vector-level traceability still requires independent review.

## 9. Implementation vector-to-test traceability

This is the implementation-side test map for the frozen MIG-001..MIG-023 vectors above. A test may cover more than one vector where the assertions are inseparable; this table does not replace the independent Implementation Verifier.

| Vector | Executable test evidence | Coverage note |
|---|---|---|
| MIG-001 | `schema_v1_empty_network_migrates_to_v2`; `schema_v1_migrates_to_v2_without_changing_restored_state` | Empty and populated v1 snapshots migrate to v2 while preserving core/graph/model semantics. |
| MIG-002 | `migration_preserves_reused_neuron_ids_and_pending_graph_state`; `migration_preserves_retired_neuron_and_synapse_allocator_slots` | Reused generation-safe IDs and free-list order, plus retired maximum-generation slots in both neuron and synapse allocators, survive migration. |
| MIG-003 | `migration_preserves_weighted_delayed_events_and_distinct_lif_states` | Explicit excitatory/inhibitory weights, distinct delays, pending event IDs/order/due steps, and scheduler step are compared before/after migration and drained through subsequent steps. |
| MIG-004 | `migration_preserves_weighted_delayed_events_and_distinct_lif_states` | Four LIF models use distinct parameters and time/voltage states; spike count and refractory deadlines are asserted and all model descriptors/parameters/states are compared. Non-integral membrane potential values are checked through exact migrated-envelope equality; serde_json `float_roundtrip` prevents one-ULP parse drift. |
| MIG-005 | `migration_repeats_the_same_v1_input_deterministically`; `schema_v2_migration_is_idempotent_and_does_not_rewrite_bytes` | Repeated conversion of the same v1 bytes is byte-identical; current-schema migration is a no-op. |
| MIG-006 | `migration_rejects_unknown_v1_fields_after_checksum_passes` | Recomputed checksum does not bypass strict v1 DTO validation. |
| MIG-007 | `schema_v2_rejects_unknown_model_state_tags`; `schema_v2_rejects_unknown_nested_fields_and_model_descriptor_mismatch` | Unknown tag, nested mandatory field and mismatched model descriptor are rejected. |
| MIG-008 | `migration_fails_closed_for_unsupported_format_and_future_schema`; `migration_rejects_future_schema_without_modifying_source` | Future schema fails closed in codec and durable store paths. |
| MIG-009 | `migration_fails_closed_for_unsupported_format_and_future_schema` | Unsupported envelope format is rejected before conversion. |
| MIG-010 | `migration_registry_rejects_missing_duplicate_and_non_monotonic_edges` | Missing source-to-target migration path is rejected. |
| MIG-011 | `migration_registry_rejects_missing_duplicate_and_non_monotonic_edges`; `migration_registry_rejects_skipped_edges_and_invalid_ids`; `migration_registry_enforces_maximum_chain_length` | Duplicate/ambiguous edges, non-monotonic or skipped edges, invalid IDs and overlong chains are rejected. A cycle cannot satisfy the strictly increasing edge invariant. |
| MIG-012 | `migration_enforces_payload_limit_on_the_target_schema`; `migration_enforces_neuron_and_model_count_limits_before_conversion`; `decoder_enforces_collection_limits_before_typed_vector_materialization` | Payload, neuron, synapse, pending-event, model and allocator collection ceilings are checked before conversion/materialization. |
| MIG-013 | `migration_output_validation_rejects_wrong_schema_and_invalid_model_state`; `migration_rejects_invalid_output_without_mutating_both_source_slots` | Wrong target schema and invalid target model state fail output validation; a durable-store regression injects a v2-payload/v1-envelope mismatch and proves both source slots remain byte-identical and loadable. |
| MIG-014 | `migration_noops_when_newest_generation_is_already_v2` | Explicit migration is a no-op when the newest valid generation is already current; both slots remain byte-identical. |
| MIG-015 | `migration_selects_newest_v1_generation_and_preserves_it_in_the_other_slot` | Newest v1 source is migrated to generation N+1 in the inactive slot; source bytes remain unchanged. |
| MIG-016 | `migration_failpoints_before_publish_preserve_exact_v1_source_slot` | Temp creation, write, partial write, file sync, cleanup and pre-replace failures preserve both existing slots byte-for-byte; newest source remains loadable. |
| MIG-017 | `migration_failpoints_before_publish_preserve_exact_v1_source_slot`; `migration_windows_replace_failure_preserves_source_generation` | Atomic replace failures preserve the prior valid generation. |
| MIG-018 | `migration_post_replace_directory_sync_error_is_uncertain_and_keeps_source` | Linux post-replace directory-sync uncertainty reports an uncertain commit while retaining the original source generation. |
| MIG-019 | `migration_process_crash_before_publish_keeps_v1_and_after_publish_keeps_both_generations` | Child-process crashes before publication recover the original v1 generation. |
| MIG-020 | `migration_process_crash_before_publish_keeps_v1_and_after_publish_keeps_both_generations` | Linux child-process crash after replacement recovers a complete published generation, never partial bytes. This is process-crash evidence, not power-loss evidence. |
| MIG-021 | `migration_returns_store_busy_without_mutating_source` | A cooperating exclusive lock makes migration return StoreBusy without writing. |
| MIG-022 | `one_hundred_frozen_seed_fixtures_round_trip_and_continue_identically` | 100 fixed-seed fixtures each compare eight continuation steps, delivered events and authoritative current-schema bytes against both direct and migrated references. |
| MIG-023 | `migration_uses_newest_generation_when_other_slot_is_already_v2`; `migration_noops_when_newest_generation_is_already_v2` | Newest generation wins across mixed v1/v2 slots; schema age does not override generation ordering. |

The new focused MIG-003/MIG-004 test and the retired neuron/synapse allocator MIG-002 test were added after the previous exact-head CI. The non-integral membrane-potential fixture exposed a one-ULP JSON float parse difference; the implementation now enables serde_json `float_roundtrip` so v1→v2 migration preserves the original f64 value exactly. The expanded tests and reconciled documentation passed exact-head Rust CI [#51056909885](https://github.com/seacanfly/NeuralCore/actions/runs/51056909885) and Documentation CI [#51056910029](https://github.com/seacanfly/NeuralCore/actions/runs/51056910029) on commit `0986fd861d79ec7d3bcc627d6ad410a3bc51a3f5`, on Ubuntu 24.04 and Windows 2025. Exact-head Rust CI #51059659123 and Documentation CI #51059659370 PASS on commit `f39d3a2b1b77337b1d5de42993067c3877a40394` (Ubuntu 24.04/Windows 2025), including the MIG-013 invalid-output/both-slot-preservation regression. Exact-head Rust CI #51082912125 and Documentation CI #51082912202 PASS on 1acdf78773fdec7aa8f3ea5121eb9668b3e77d8c (Ubuntu 24.04/Windows 2025), including the MIG-016 two-slot pre-publish failure strengthening. Read-only Implementation Verifier PASS and Implementation Gate ACCEPTED are recorded in docs/gates; the verifier's same-agent/no-second-agent limitation and the Linux-only post-replace crash simulation are explicit. Final exact-head Rust CI #51085507567 and Documentation CI #51085507551 PASS on 8a2d5cf5461f999e9defa4d01df54bc961264d3c after the gate-decision documentation commit. PR #58 merged at 03423b5b425bb45f88c4110fab89053b10921fb0; post-merge Rust CI #51086421879, Documentation CI #51086421893 and Repository Backup #51086421858 all PASS (verified artifact 17556709657). M05-003 is COMPLETE/ACCEPTED/MERGED.
