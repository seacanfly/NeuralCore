# M05-003 — Versioned Snapshot Schema Migration Registry and Rollback

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Status: IN_PROGRESS — Planning Verifier PASS and Planning Gate ACCEPTED are recorded in PR #54; source implementation is authorized only after these planning artifacts merge into main.
- Requirements: FR-013; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008
- Dependencies: M05-001 SnapshotCodec v1 ACCEPTED/MERGED; M05-002 Atomic Two-Slot Store ACCEPTED/MERGED.
- Planning branch / PR: `docs/M05-002-closeout-sync` / PR #54 (planning artifacts are being established on this isolated documentation branch).
- Unique checkpoint: `workstreams/M05-003.md`
- Parent specification: `docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md` §7; `19_MILESTONE_EXECUTION_SPEC.md` §M05; `23_REQUIREMENTS_TRACEABILITY_MATRIX.md` FR-013.

## 1. Problem and objective

M05-001 can encode and restore SnapshotCodec schema v1. M05-002 can persist two durable generations, but schema v1 cannot yet be upgraded through an explicit, auditable migration chain. A future schema change must not silently reinterpret old data, partially mutate a live network, or overwrite the only known-good generation.

Objective: introduce a deterministic, bounded, version-keyed migration path from schema v1 to the current schema, validate the complete migrated state before disk mutation, commit only to the inactive slot, and provide a safe rollback to the previous network state without silently downgrading the schema.

## 2. Scope

### Included
- A private, deterministic migration registry keyed by explicit `from_version -> to_version` edges.
- Initial supported migration path v1 -> v2.
- A typed schema v2 DTO that separates model-state records into tagged variants; the first supported variant remains LIF only.
- Read-only decode of schema v1 through the migration chain and direct decode of schema v2.
- Explicit store operation to migrate the newest supported snapshot to the current schema; ordinary load remains read-only.
- Explicit rollback-to-previous-generation operation that restores the prior network state by committing it as a new current-schema generation.
- Golden v1/v2 fixtures, deterministic migration tests, validation/resource-limit tests, rollback tests and fault injection.
- Self-contained operation guide, benchmark report, verifier and Implementation Gate.

### Explicitly excluded
- M05-004 state-migration capability contract and runtime/module hot-swap.
- New neuron model implementations; v2's tagged model-state representation initially supports only LIF.
- Cloud sync, database, distributed writers, encryption, authentication, lossy migration, silent downgrade or third-party migration frameworks.
- Changing the SnapshotCodec v1 wire format or M05-SNAP-001 v1 golden payload fingerprint.

## 3. Proposed schema and migration contract (Planning Gate decision required)

- Envelope format version remains 1; payload schema version advances from 1 to 2.
- Schema v1 remains readable forever while its migration path is supported; the existing v1 fixture and payload digest remain unchanged.
- Schema v2 replaces the v1 top-level `lif_neurons` array with a sorted `model_states` array of internally tagged, typed model-state records. Initial tag: `lif`; record retains neuron ID, model ID/version, parameters and dynamic state.
- v1 -> v2 migration is a typed DTO transformation. It preserves core name, every graph/allocator/event field, LIF descriptors, parameters and dynamic state exactly; it must not reconstruct or approximate network state.
- Registry paths must be explicit, strictly forward, deterministic and unambiguous. Missing edges, cycles, duplicate/ambiguous outgoing edges, unsupported older versions and unknown future versions fail closed.
- Migration executes on detached, bounded data. Full current-schema validation must pass before any slot is touched.
- `SnapshotStore::load` remains read-only and reports the source schema / whether migration is available or required.
- `SnapshotStore::migrate_to_current` is explicit and idempotent. It writes generation N+1 to the inactive slot only after complete migration and validation; the prior valid slot remains untouched until the platform durability step succeeds.
- `SnapshotStore::rollback_to_previous_generation` restores the previous generation's network state by committing that state as a new generation in the current schema. It never writes an older schema version and never destroys the previous valid slot before the new commit is durable.
- A failure before replacement leaves both pre-operation slot byte sequences unchanged. A failure after replacement but before durability confirmation is reported as uncertain; the other slot remains a known-good recovery candidate.

The v2 canonical fixture is now frozen in the vector manifest: payload 2,700 bytes, envelope 2,762 bytes, SHA-256 0ba99594ecd67b94475ef7e599e20d12a3b755c3d85d0346563b76d03eaa4451. The v1 control serializer reproduced the already accepted M05-SNAP-001 digest exactly; implementation tests must reproduce both frozen fingerprints before any Gate can pass. Public API names are frozen below and in ADR-019.

## 4. Test-first acceptance matrix (freeze before implementation)

| Test ID | Exact Rust test name | Required behavior | Why this test exists |
|---|---|---|
| MIG-001 | `schema_v1_migrates_to_v2_without_state_loss` | Decode the frozen M05-SNAP-001 schema-v1 fixture through v1->v2 and restore exact graph/LIF state | Prevent losing or changing existing persisted user data |
| MIG-002 | `schema_v1_migration_preserves_allocator_events_and_lif_bits` | Verify every neuron/synapse ID, allocator generation/free-list order, pending event ID/order and LIF float bit pattern is unchanged | Catch subtle state corruption that graph counts alone miss |
| MIG-003 | `schema_v1_migration_is_byte_deterministic_and_matches_v2_golden` | Repeated migration of the same v1 bytes produces byte-identical v2 payload bytes and the frozen v2 digest | Guarantee deterministic migration and reproducible backups |
| MIG-004 | `schema_v2_round_trips_canonical_fixture_with_frozen_digest` | Encode/decode current schema v2 round-trips to identical authoritative state | Verify the new current format independently of migration |
| MIG-005 | `migration_registry_rejects_missing_duplicate_cyclic_and_backward_edges` | Registry resolves only the exact supported forward chain; missing edge, cycle, duplicate edge and backward edge are rejected | Prevent ambiguous or unsafe migration paths |
| MIG-006 | `unsupported_future_or_older_schema_fails_closed_without_downgrade` | Unknown future schema and unsupported older schema fail closed, even when another older slot is valid | Prevent silent downgrade or misinterpretation |
| MIG-007 | `migration_rejects_invalid_reference_model_and_resource_limits_before_write` | Invalid migrated DTO, stale reference, invalid model descriptor and resource-limit overflow are rejected before disk writes | Prevent partial or unbounded migration |
| MIG-008 | `store_migration_commits_to_inactive_slot_and_preserves_old_generation` | Successful store migration writes only the inactive slot at generation N+1 and preserves the prior slot byte-for-byte | Preserve the previous known-good generation |
| MIG-009 | `migration_failure_before_replace_preserves_both_slots` | Migration failure before replacement leaves both slots byte-for-byte unchanged | Prove failure atomicity |
| MIG-010 | `post_replace_durability_failure_reports_uncertain_and_preserves_previous_slot` | Post-replacement durability failure returns CommitDurabilityUncertain while the untouched previous slot remains recoverable | Make ambiguous commit outcomes explicit |
| MIG-011 | `migrating_current_schema_is_noop_without_generation_increment` | Migration of an already-current schema is a no-op with no generation increment or disk write | Make the operation safely repeatable |
| MIG-012 | `rollback_restores_previous_state_as_new_current_schema_generation` | Rollback restores the previous generation's authoritative state as a new current-schema generation | Provide a deterministic recovery path after a bad migration/state update |
| MIG-013 | `rollback_without_previous_generation_is_non_destructive` | Rollback with only one valid generation returns a typed no-previous-generation error and changes no bytes | Prevent accidental destructive rollback |
| MIG-014 | `failed_migration_does_not_mutate_live_network` | A failed migration/rollback does not mutate an already-live graph or model map | Preserve all-or-nothing restore semantics |
| MIG-015 | `migration_and_rollback_contracts_pass_on_supported_platforms` | Windows 2025 and Ubuntu 24.04 execute the same frozen migration/rollback cases | Prevent platform-specific persistence regressions |

### Benchmark
- Reuse deterministic 1k and 10k network fixtures.
- Five warm-ups and at least 100 measured v1->v2 migration cycles per fixture size.
- Report OS, filesystem, CPU/runner, Rust/Cargo versions, payload bytes, median/p95 time and peak working set where available.
- No latency SLA is defined; this is an informational baseline, not a pass threshold.

### Exact test commands (Repository root)

- `cargo test --locked --test persistence_migration` — run MIG-001..MIG-015 integration tests.
- `cargo test --locked --test persistence_migration_fixtures` — run the v1/v2 golden fixture tests.
- `cargo test --locked canonical_m05_snap_001_fixture_round_trips_with_frozen_digest` — prove the existing v1 fingerprint is unchanged.
- `cargo fmt --all -- --check`.
- `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- `cargo test --locked --workspace`.
- `cargo doc --workspace --no-deps`.
- Benchmark: `cargo bench --bench persistence_migration_baseline` (informational only).

These commands are frozen for implementation; exact test names above must be used verbatim. If Rust test module placement requires a different command, change it before Planning Gate acceptance, not after observing implementation results.

## 5. Acceptance criteria

- [ ] Planning Gate freezes the v2 DTO, registry graph, v1->v2 transform, explicit store migration API and rollback semantics.
- [ ] M05-SNAP-001 v1 payload fingerprint remains exactly unchanged.
- [ ] A new v2 golden fixture has a frozen payload length and SHA-256 before implementation starts.
- [ ] All MIG-001..MIG-015 cases have exact test names, inputs, expected outcomes and reproducible commands.
- [ ] Every migration path is bounded, typed, deterministic and fail-closed; no lossy or implicit downgrade.
- [ ] Migration validates the complete detached result before touching either slot.
- [ ] Successful migration/rollback commits only to the inactive slot and preserves the previous generation until durable commit.
- [ ] Failure injection covers pre-replacement and post-replacement durability boundaries on Windows/Linux.
- [ ] Benchmark procedure and output schema are frozen; no unsupported latency SLA is claimed.
- [ ] Self-contained operation guide, read-only Planning Verifier and Planning Gate are accepted before source implementation.
- [ ] Implementation later passes exact-head Windows/Ubuntu Rust and Documentation CI, independent Implementation Verifier and Implementation Gate.

## 6. TDD and implementation boundary

Planning only. Do not edit `src/**`, `tests/**`, Cargo manifests or production code until the Planning Gate is ACCEPTED and merged. Once unlocked, implement one migration behavior at a time using RED -> GREEN -> REFACTOR and update the unique checkpoint after each complete slice.

## 7. Risks and rollback

- Highest risk: changing the v1 golden fingerprint or silently altering authoritative graph/model state. Both are prohibited.
- The v2 tagged model-state container is a serialization representation only; it does not claim arbitrary model support or implement M05-004.
- Migration and rollback use the existing M05-002 two-slot protocol; no third slot or backup deletion is allowed.
- The rollback operation restores prior network state as a new current-schema generation; it is not a schema downgrade.
- No new dependencies are planned. Any dependency proposal requires a separate preflight and ADR amendment.

## 8. Planning completion

- Planning Verifier: NOT RUN.
- Planning Gate: NOT DECIDED.
- Implementation authorization: LOCKED until both planning decisions are recorded and merged.
