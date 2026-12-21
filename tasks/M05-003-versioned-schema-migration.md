# M05-003 — Versioned Snapshot Schema Migration Foundation

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Execution status: PLANNING GATE ACCEPTED / MERGED — PR #55 merged at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd; exact-head Documentation/Rust CI and post-merge Documentation/Rust/Backup CI PASS. Source implementation is now authorized within the frozen scope.
- Requirements: FR-013; FR-017 migration foundation; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008.
- Dependencies: M05-001 SnapshotCodec v1 ACCEPTED/MERGED; M05-002 two-slot durable store ACCEPTED/MERGED.
- Planning branch / PR: feat/M05-003-schema-migration / PR #55 (merged at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd).
- Implementation branch: feat/M05-003-schema-migration-impl-sync (synchronized to main efe5391b189743a980bfbf430ff34443db1ebf9b).
- Unique checkpoint: workstreams/M05-003.md
- Existing implementation baseline: src/persistence/snapshot.rs and src/persistence/store.rs on main a5de16cb5c0ace9cda3d275be1445b0339751f2f.
- Related frozen specifications: ADR-017, ADR-018, M05-001 persistence vectors, M05-002 storage fault vectors.
- This task is not M05-004 runtime migration and does not implement live module hot-swap.

## 1. Objective

Add a deterministic, bounded, auditable schema-migration layer for persisted NeuralCore snapshots. Existing schema versions must be explicitly recognized; supported historical schemas are migrated through a versioned path to the current schema; unsupported future versions fail closed. Migration must preserve the original recoverable state until a fully validated migrated generation has been durably committed.

The current SnapshotCodec v1 wire format and M05-001 golden fingerprint are immutable compatibility baselines. No existing v1 bytes, field semantics, or decode behavior may be silently changed.

## 2. Current baseline facts

- Snapshot envelope currently contains magic, format version, schema version, generation, payload length, SHA-256 payload digest and JSON payload.
- FORMAT_VERSION and SCHEMA_VERSION are both 1.
- SnapshotPayloadV1 uses strict serde deny_unknown_fields and contains core_instance_name, SparseGraphSnapshot and lif_neurons.
- SnapshotCodec::decode currently rejects any schema version other than 1; this is deliberate fail-closed behavior.
- SnapshotStore owns two-slot generation rotation, bounded file reads, OS locks, durability and recovery.
- Schema conversion must not be implemented by weakening v1 validation or changing v1 serialization.

## 3. Proposed scope

Planning Gate must decide and freeze the exact public/internal API and concrete schema evolution before implementation. The implementation is expected to provide:

1. A version-dispatch layer that parses the envelope header safely, validates format/version/length/checksum and selects only explicitly registered source schema handlers.
2. Pure, deterministic migration steps with explicit source and target versions; no filesystem side effects inside transformation functions.
3. A bounded migration chain with cycle/gap detection, maximum step count, payload/resource limits and validation after every step.
4. A typed result/report recording source schema, target schema, applied steps, source generation, output generation and source/output envelope digests.
5. A fail-closed policy for unknown future schemas, unsupported format versions, missing migration paths, malformed payloads, resource exhaustion and downgrade attempts.
6. Integration with SnapshotStore that performs conversion and full target-schema validation before publishing a new generation to the inactive slot. The previous valid generation must remain recoverable until the migrated generation has completed the store's platform durability protocol.
7. Crash/fault tests at every migration/commit boundary. A failure before publication leaves the old valid snapshot loadable; an uncertain post-publication durability result is reported using the existing typed store semantics and must not be mislabeled as a clean rollback.
8. Deterministic fixtures, migration reference vectors, continuation-equivalence tests and an owner-facing self-contained operation guide.

## 4. Critical design decisions to freeze before coding

- Define a real, justified next schema version and exact v1→v2 field transformation. Do not invent a dummy version bump solely to exercise a framework.
- Preserve v1 encoding byte-for-byte and preserve its golden fingerprint.
- Specify whether the migration layer returns an in-memory current-schema snapshot or commits directly through SnapshotStore; the preferred boundary is a pure migration engine plus a narrow store orchestration method.
- Define rollback as preservation and continued loadability of the original slot/generation, not an unsafe reverse migration that may lose newly introduced fields.
- Define behavior when the newest slot has a supported old schema and the older slot has current schema; migration must not accidentally replace the only current or recoverable copy.
- Define how migration interacts with generation monotonicity, concurrent readers/writers, StoreBusy, equal-generation conflict and CommitDurabilityUncertain.
- Define validation order: envelope integrity and resource bounds before allocation; source schema validation; one migration step; target schema validation; final envelope encoding; durable inactive-slot commit.
- Decide whether unknown optional fields can ever be preserved; current v1 strict decoding rejects unknown fields, and this behavior cannot be relaxed retroactively.
- Define migration determinism independent of wall-clock time, filesystem paths, machine identity and nondeterministic map iteration.
- Define observability and privacy: reports may expose versions, step IDs, generations and hashes, but not payload contents or sensitive data.

## 5. Explicit non-goals

- No change to SnapshotCodec v1 wire format or golden fingerprint.
- No downgrade of a newer schema into an older one.
- No automatic deletion of the source generation or unrelated backups.
- No cloud sync, database, encryption, authentication or distributed/multi-host migration.
- No live runtime/module hot-swap, ABI replacement, host restart orchestration or plugin registry; these belong to M05-004 and later work.
- No arbitrary user-provided migration code or dynamic plugin loading.
- No claim of physical power-loss proof beyond the platform guarantees already documented by M05-002.

## 6. Planning deliverables

- This Task Brief with frozen scope and acceptance criteria.
- ADR-019 covering schema versioning, migration chain, validation, transaction/rollback and compatibility policy.
- Versioned deterministic migration reference vectors, including valid, invalid, missing-path, future-version and interrupted-commit cases.
- A read-only Planning Verifier review.
- A Planning Gate review with explicit PASS/ACCEPTED decision.
- Updated workstream checkpoint, PROJECT_LEDGER, FEATURE_VERIFICATION_CATALOG and requirement traceability.
- Documentation CI PASS on the exact planning PR head.

## 7. Acceptance criteria for implementation (to be finalized by Planning Gate)

- Every supported historical schema has an explicit migration path to the current schema; missing paths fail closed.
- Each migration step is deterministic, bounded, version-checked and validated before the next step.
- v1 golden bytes/fingerprint and existing v1 decode semantics remain unchanged.
- Migrated network state preserves all identity, allocator, graph, pending-event, neuron-model and scheduler semantics; any intentional field default is documented and reference-tested.
- Migrated snapshot can be committed as a new generation while preserving the original known-good generation until durable publication.
- Injected failures at every conversion/commit boundary never silently destroy the previous valid snapshot.
- Unsupported future schemas and downgrade attempts fail closed without modifying source slots.
- Migration followed by restore-and-continue matches the equivalent current-schema reference execution.
- Fixed-seed fixture suite, resource-limit tests, Windows/Ubuntu CI, independent Verifier and Gate all pass.

## 8. Frozen v2 shape and planning decision

Schema v2 payload keeps core_instance_name and graph and replaces lif_neurons with neuron_models. Each neuron_models entry contains neuron_id, model_id, model_version and model_state. model_state is internally tagged with kind and data; only kind=lif is supported here, and its data contains parameters and state with exact v1 semantics. model_id must agree with the tag. All v1/v2 structures remain strict. The exact shape is frozen in ADR-019 and M05-003 vectors.

Planning Verifier PASS: docs/gates/M05-003_PLANNING_VERIFIER_REVIEW_2026-12-22.md.
Planning Gate ACCEPTED: docs/gates/M05-003_PLANNING_GATE_REVIEW_2026-12-22.md.

## 9. Pre-implementation golden freeze

The canonical M05-SNAP-001 generation-42 fixture is now frozen for schema v1 and schema v2. See docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0 for exact payload and envelope lengths/SHA-256. The v1 control payload and envelope are 2,660 / 2,722 bytes; the v2 target payload and envelope are 2,776 / 2,838 bytes. The first implementation tests must reproduce all four exact fingerprints before adding migration behavior.

## 10. Implementation status and first slice

Implementation is active on feat/M05-003-schema-migration-impl-sync. Initial source work adds strict v2 DTOs, current-schema encoding, pure in-memory v1→v2 conversion, v2 decoding, preflight model-array bounds, store save-to-v2 behavior, explicit durable migration, and initial semantic/idempotence/source-slot tests. The canonical M05-MIG-GOLDEN-001 v1/v2 payload and envelope fingerprints must be reproduced exactly before expanding the migration registry or store fault matrix.
