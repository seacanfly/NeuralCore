# M05-003 — Versioned Snapshot Schema Migration Foundation

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Execution status: **COMPLETE / IMPLEMENTATION GATE ACCEPTED / MERGED** via PR #58 at main commit 03423b5b425bb45f88c4110fab89053b10921fb0.
- Requirements: FR-013; FR-017 migration foundation; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008.
- Dependencies: M05-001 SnapshotCodec v1 ACCEPTED/MERGED; M05-002 two-slot durable store ACCEPTED/MERGED.
- Planning branch / PR: feat/M05-003-schema-migration / PR #55 (merged at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd).
- Implementation branch: feat/M05-003-schema-migration-impl-sync.
- Latest main baseline after PR #56 documentation merge: efe5391b189743a980bfbf430ff34443db1ebf9b.
- Unique checkpoint: workstreams/M05-003.md.
- Accepted ADR: docs/decisions/ADR-019-versioned-snapshot-schema-migration.md.
- Frozen vectors: docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0.
- Planning Verifier: PASS; Planning Gate: ACCEPTED / MERGED.
- This task is not M05-004 runtime migration and does not implement live module hot-swap.

## 1. Objective

Add a deterministic, bounded, auditable schema-migration layer for persisted NeuralCore snapshots. Existing schema versions must be explicitly recognized; supported historical schemas are migrated through a versioned path to the current schema; unsupported future versions fail closed. Migration must preserve the original recoverable state until a fully validated migrated generation has been durably committed.

The current SnapshotCodec v1 wire format and M05-001 golden fingerprint are immutable compatibility baselines. No existing v1 bytes, field semantics, or decode behavior may be silently changed.

## 2. Current baseline facts

- Envelope format version remains 1. The envelope contains magic, format version, schema version, generation, payload length, SHA-256 payload digest and JSON payload.
- Schema v1 remains a strict DTO with core_instance_name, SparseGraphSnapshot and lif_neurons.
- Schema v2 is the current write schema. It keeps core_instance_name and graph and replaces lif_neurons with neuron_models.
- Each v2 neuron_models entry contains neuron_id, model_id, model_version and model_state. The model_state uses kind and data; the only supported tag in M05-003 is lif, whose data contains parameters and state.
- SnapshotCodec::decode accepts strict v1 and v2 envelopes and restores the same runtime network representation.
- SnapshotCodec::encode remains the immutable v1 encoder for compatibility/golden tests. SnapshotCodec::encode_current writes v2.
- SnapshotStore::save writes v2; SnapshotStore::load reads v1 or v2 without writing to disk.
- SnapshotStore::migrate_to_current is explicit, uses the M05-002 exclusive lock and inactive-slot commit protocol, increments generation, and preserves the source slot.
- The implementation branch currently contains the codec v2 DTO/encode/decode path, a codec migration path resolver, store v2 save and explicit durable migration, and initial tests. See §9 for exact progress and remaining gaps.

## 3. Accepted scope

- Add strict schema-v2 DTOs and the LIF tagged model-state representation.
- Preserve the v1 decoder and v1 serialized bytes/fingerprint exactly.
- Add a private static migration registry and deterministic version-path resolver.
- Add pure bounded codec migration from supported historical schemas to the current schema.
- Integrate explicit migration with the existing two-slot SnapshotStore durability protocol.
- Preserve the original source slot/generation until the new current-schema generation is durably published.
- Record migration IDs, source/target schema, generations, slots and envelope hashes without logging payload contents.
- Cover semantic vectors MIG-001..MIG-023, exact golden fixtures, resource limits and store failure boundaries.

## 4. Frozen design decisions (Planning Gate ACCEPTED)

- Envelope format version stays 1; payload schema versions are independent.
- v1 wire format, strict decoder behavior and M05-SNAP-001 fingerprint are immutable.
- v2 uses top-level core_instance_name, graph and neuron_models. Model state is adjacent-tagged with kind and data; only lif is supported initially. Unknown fields/tags and model descriptor/tag mismatches fail closed.
- New SnapshotStore saves use v2. Ordinary load may decode v1 in memory but never rewrites a slot.
- Migration is explicit. The codec migration is pure and bounded; the store operation holds one exclusive lock for inspect, transform, validation and inactive-slot commit.
- Registry edges must advance exactly one schema version. Migration IDs are non-empty and unique. Duplicate edges, ambiguous outgoing edges, backward/skipped-version edges, cycles, missing paths and chains longer than MAX_MIGRATION_STEPS=8 are rejected.
- Every step validates the complete source and target envelope under SnapshotLimits before continuing.
- Store migration writes only to the inactive/older slot at generation N+1. The source slot remains byte-identical and recoverable until durable publication succeeds.
- Rollback means retaining and continuing to load the original source generation; no reverse migration or generation decrement is permitted.
- Determinism excludes wall-clock time, environment, filesystem paths, randomness, process identity and unordered map iteration.
- Migration reports may expose schema versions, stable migration IDs, generations, slots and hashes, but never payload contents.
- No schema-v2 LIF field defaults are permitted; every v1 field maps exactly to its v2 counterpart.

## 5. Explicit non-goals

- No change to SnapshotCodec v1 wire format or golden fingerprint.
- No downgrade of a newer schema into an older one.
- No automatic deletion of the source generation or unrelated backups.
- No cloud sync, database, encryption, authentication or distributed/multi-host migration.
- No live runtime/module hot-swap, ABI replacement, host restart orchestration or plugin registry; these belong to M05-004 and later work.
- No arbitrary user-provided migration code or dynamic plugin loading.
- No claim of physical power-loss proof beyond the platform guarantees already documented by M05-002.
- No non-LIF model implementation in M05-003.

## 6. Planning deliverables and gate evidence

- Task Brief: this file.
- ADR-019: accepted by the M05-003 Planning Gate.
- Reference vectors: M05-003 vectors v0.2.0, including exact v1/v2 payload and envelope fingerprints.
- Planning Verifier: PASS in docs/gates/M05-003_PLANNING_VERIFIER_REVIEW_2026-12-22.md.
- Planning Gate: ACCEPTED / MERGED via PR #55 at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd.
- PR #55 exact-head Documentation CI #50878620935 and Rust CI #50878621148 PASS.
- PR #55 post-merge Documentation CI #50879100008, Rust CI #50879099886 and Repository Backup #50879099989 PASS.
- PR #56 merged the Public visibility and checkpoint documentation correction at efe5391b189743a980bfbf430ff34443db1ebf9b. Its automated Documentation CI did not start; changed-file manual verification was recorded in the PR body under the Owner-authorized docs-only exception.
- PR #54 duplicate/conflicting M05-003 planning proposal was closed without merging.

## 7. Implementation acceptance criteria

- Every supported historical schema has an explicit migration path to the current schema; missing paths fail closed.
- Each migration step is deterministic, bounded, exactly one schema version forward, uniquely identified and validated before the next step.
- v1 golden payload/envelope bytes and existing v1 decode semantics remain unchanged.
- The v2 canonical payload/envelope matches the frozen generation-42 fixture exactly.
- Migrated network state preserves all identity, allocator, graph, pending-event, neuron-model and scheduler semantics.
- Migrated snapshot can be committed as a new generation while preserving the original known-good generation until durable publication.
- Injected failures at conversion/commit boundaries never silently destroy the previous valid snapshot.
- Unsupported future schemas and downgrade attempts fail closed without modifying source slots.
- Migration followed by restore-and-continue matches the equivalent current-schema reference execution.
- Fixed-seed fixture suite, resource-limit tests, Windows/Ubuntu CI, independent Implementation Verifier and Implementation Gate all pass before merge.

## 8. Frozen golden fixture M05-MIG-GOLDEN-001

The fixture uses the accepted M05-SNAP-001 logical graph and LIF states, generation 42, envelope format version 1 and schema version 2. Exact field order and shape are frozen in docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0.

| Fingerprint | Payload / envelope bytes | SHA-256 |
|---|---:|---|
| v1 control payload | 2,660 | ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d |
| v1 source envelope | 2,722 | 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4 |
| v2 target payload | 2,776 | 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74 |
| v2 target envelope | 2,838 | 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb |

The v1 control fingerprint was reproduced before freezing the v2 target. Rust/Serde tests must reproduce all four values exactly; any mismatch blocks implementation acceptance.

## 9. Implementation progress at current checkpoint

| Slice | Current implementation | Status |
|---|---|---|
| v2 DTO and strict model-state tag | SnapshotPayloadV2, NeuronModelSnapshotV2 and LIF model_state kind/data in src/persistence/snapshot.rs | Implemented; exact-head CI PASS on Ubuntu/Windows |
| v1/v2 codec | v1 decode preserved; v2 decode and encode_current added | Implemented; exact-head golden tests PASS on Ubuntu/Windows |
| Codec migration | MigrationReport, MigratedSnapshot and static one-step MigrationRegistry; path validation covers missing, duplicate, ambiguous, backward/skipped, duplicate/empty IDs and max 8 steps | Implemented; registry tests PASS on Ubuntu/Windows |
| Store integration | SnapshotStore::save writes v2; explicit migrate_to_current commits to inactive slot and preserves source slot; migration pre/post-publish failpoint and crash tests added | Implemented; exact-head Rust CI PASS on Ubuntu/Windows |
| Exact golden verification | canonical M05-SNAP-001 test now asserts v1 and v2 payload/envelope lengths and SHA-256 | Added; exact-head CI PASS |
| Remaining | No remaining M05-003 implementation actions; M05-004 runtime migration is a separate planned task | COMPLETE |

Current added/updated test names:
- migration_preserves_reused_neuron_ids_and_pending_graph_state
- migration_preserves_retired_neuron_and_synapse_allocator_slots
- migration_preserves_weighted_delayed_events_and_distinct_lif_states
- migration_rejects_unknown_v1_fields_after_checksum_passes
- migration_fails_closed_for_unsupported_format_and_future_schema
- migration_enforces_neuron_and_model_count_limits_before_conversion
- migration_selects_newest_v1_generation_and_preserves_it_in_the_other_slot
- migration_generation_overflow_preserves_both_source_slots
- migration_output_validation_rejects_wrong_schema_and_invalid_model_state
- migration_rejects_invalid_output_without_mutating_both_source_slots
- canonical_m05_snap_001_fixture_round_trips_with_frozen_digest
- schema_v1_migrates_to_v2_without_changing_restored_state
- schema_v2_migration_is_idempotent_and_does_not_rewrite_bytes
- schema_v2_rejects_unknown_model_state_tags
- migration_registry_resolves_only_explicit_monotonic_paths
- migration_registry_rejects_missing_duplicate_and_non_monotonic_edges
- migration_registry_rejects_skipped_edges_and_invalid_ids
- migration_registry_enforces_maximum_chain_length
- new_store_saves_schema_v2_snapshots
- store_migrates_v1_to_v2_and_preserves_the_source_slot
- migration_rejects_future_schema_without_modifying_source
- migration_failpoints_before_publish_preserve_exact_v1_source_slot
- migration_post_replace_directory_sync_error_is_uncertain_and_keeps_source
- migration_process_crash_before_publish_keeps_v1_and_after_publish_keeps_both_generations
- load_of_v1_snapshot_is_read_only
- migration_uses_newest_generation_when_other_slot_is_already_v2
- migration_noops_when_newest_generation_is_already_v2
- migration_returns_store_busy_without_mutating_source
- migration_windows_replace_failure_preserves_source_generation
- schema_v2_rejects_unknown_nested_fields_and_model_descriptor_mismatch
- canonical_m05_snap_001_fixture_round_trips_with_frozen_digest (includes the v1->v2 migrated-envelope equality assertion)

Exact-head Documentation CI #51031593887 and Rust CI #51031593989 PASS on Ubuntu 24.04 and Windows 2025 for head 6cb8e09d848af89072fa84e2463290647772a987. Rust CI includes the dedicated 1k/10k migration benchmark (5 warm-ups, 100 measured cycles) on both OS; observations are recorded in docs/benchmarks/M05-003-schema-migration-vectors.md and docs/operations/M05-003-schema-migration-verification.md. The suite includes 100-fixture migrated restore/continue equivalence, reused/deleted neuron-slot identity and pending graph-state preservation, strict v1 unknown-field rejection, unsupported format/future-schema rejection, all configured resource limits, newest-v1 source-slot preservation and generation-overflow preservation. Expanded exact-head Rust CI #51057916668 and Documentation CI #51057916558 PASS on commit 85fb406eb64185368a5c64a5396b10b93bf5e856 (Ubuntu 24.04 and Windows 2025), including `float_roundtrip`, retired neuron/synapse allocator fixture, weighted delayed events and distinct LIF state. MIG-013 durable-store invalid-output preservation regression passed exact-head Rust CI #51059659123 and Documentation CI #51059659370 on f39d3a2b1b77337b1d5de42993067c3877a40394 (Ubuntu/Windows). MIG-016 strengthening verifies both populated source slots remain byte-identical across every pre-publish failpoint and passed exact-head Rust CI #51082912125 / Documentation CI #51082912202 on 1acdf78773fdec7aa8f3ea5121eb9668b3e77d8c. Read-only Implementation Verifier review: PASS with the execution-independence limitation recorded in docs/gates/M05-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-22.md. Implementation Gate: ACCEPTED in docs/gates/M05-003_IMPLEMENTATION_GATE_REVIEW_2026-12-22.md, subject to final exact-head CI after the gate-decision documentation commit. Rust CI included formatting, workspace compilation, Clippy, unit/integration tests, documentation build and smoke/benchmark operations. Earlier runs found formatting and a missing test import; both were corrected before this passing head. Read-only AI Implementation Verifier PASS and Implementation Gate ACCEPTED are recorded in docs/gates; the same-agent/no-second-agent execution limitation is explicitly disclosed. Final exact-head Rust CI #51085507567 and Documentation CI #51085507551 PASS on 8a2d5cf5461f999e9defa4d01df54bc961264d3c. PR #58 merged at 03423b5b425bb45f88c4110fab89053b10921fb0. Post-merge Rust CI #51086421879, Documentation CI #51086421893 and Repository Backup #51086421858 all PASS; verified backup artifact 17556709657 (901,562 bytes).

## 10. Next implementation work

1. M05-003 is complete and merged. Keep its operations guide and evidence records synchronized.
2. M05-004 runtime migration remains a separate planned task; do not treat M05-003 acceptance as M05 milestone acceptance. `docs/operations/M05-003-schema-migration-verification.md` records exact commands, safety boundaries, CI evidence and measured benchmark observations.
