# ADR-019 — Versioned Snapshot Schema Migration

- Status: ACCEPTED by M05-003 Planning Gate; merged to main via PR #55 at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd
- Date: 2026-12-22
- Scope: FR-013 schema migration foundation; FR-017 migration foundation only
- Depends on: ADR-017 (SnapshotCodec v1), ADR-018 (atomic two-slot store)

## 1. Context

M05-001 established a versioned snapshot envelope and strict schema-v1 payload. M05-002 established durable two-slot generation rotation and recovery. The current codec accepts schema version 1 only; unknown versions fail closed. Future evolution must not mutate the v1 wire representation or weaken its validation.

The next schema should also prepare the snapshot boundary for the project's replaceable neuron-model contract without implementing new neuron algorithms or live runtime hot-swap.

## 2. Decision

### 2.1 Preserve the envelope and v1

- Keep magic, format version, generation, payload length, digest layout and byte order unchanged.
- Keep the schema-v1 serializer byte-for-byte unchanged; the existing M05-001 golden fingerprint remains authoritative.
- Keep a dedicated strict v1 decoder with deny_unknown_fields and its current resource limits/semantic checks.
- Never reinterpret a future schema as v1 and never downgrade a newer schema.

### 2.2 Schema v2: model-neutral snapshot payload

Schema v2 replaces the LIF-specific top-level collection lif_neurons with a typed neuron_models collection. Each entry is { neuron_id, model_id, model_version, model_state }. model_state uses an internally tagged strict enum with kind and data fields; the only supported variant in this task is kind=lif, whose data contains parameters and state with the exact v1 meanings and validation constraints. The descriptor must agree with the tagged variant (model_id=lif for kind=lif). Every struct and enum variant remains strict; unknown mandatory fields/tags are rejected.

This is a justified structural evolution: persisted state becomes aligned with the already-existing model_id/model_version descriptor and replaceable NeuronModel contract, so later model implementations can add their own versioned state without changing the top-level snapshot shape. M05-003 does not add another neuron model.

The canonical v2 payload shape is: { core_instance_name, graph, neuron_models: [{ neuron_id, model_id, model_version, model_state: { kind: lif, data: { parameters, state } } }] }. The lif data field names and nested values preserve the v1 parameter/state semantics. Serialization order is struct declaration order; arrays retain deterministic source ordering; no unordered map is permitted in the canonical payload. All v2 payload structs and model-state variants deny unknown fields. This shape and policy are frozen in the versioned reference vectors before implementation.

### 2.3 Pure migration registry

- Migration functions are pure transformations: no filesystem access, wall-clock reads, environment reads, random values or global mutable state.
- Registry edges are explicit (source_schema, target_schema, migration_id) records.
- Only monotonic one-step upgrades are allowed; no downgrade edges.
- The initial supported path is exactly v1 to v2.
- Each edge is exactly one version forward (target_schema = source_schema + 1); no downgrade or skipped-version edges are permitted.
- Migration IDs must be non-empty and unique. Duplicate edges, ambiguous outgoing edges, cycles, missing paths and non-monotonic edges are rejected.
- MAX_MIGRATION_STEPS is frozen at 8; longer chains are rejected before any transformation.
- Every source payload is strictly decoded and bounded before transformation. Every migration output is validated against the target schema before another step or encoding.
- Migration reports contain versions, stable migration IDs, generation and envelope digests only; they never expose payload content.

### 2.4 Read and explicit durable migration

- Ordinary load may decode a supported historical schema through the pure registry into the current in-memory RestoredNetwork. It does not rewrite disk.
- An explicit SnapshotStore::migrate_to_current operation obtains the exclusive store lock, re-reads and validates both slots under that lock, selects the newest supported valid generation using M05-002 selection rules, and migrates that state to the current schema.
- The migrated envelope is written as highest_valid_generation + 1 to the inactive/older slot using the existing M05-002 temp-write, file-sync, atomic replacement and platform durability protocol.
- The original source generation remains in the other slot after successful migration. It is not deleted by the migration operation.
- A second invocation on an already-current newest generation is idempotent and performs no write.
- Migration must not perform a shared-to-exclusive lock upgrade. It must use one exclusive lock for slot inspection, conversion and commit.
- Concurrent cooperating readers/writers retain M05-002 lock semantics; a busy lock returns StoreBusy without mutation.

### 2.5 Failure and rollback semantics

- Before atomic replacement, any conversion, validation, resource, temp-write or file-sync failure leaves both original slots unchanged and loadable.
- If replacement succeeds but required platform durability confirmation fails, return CommitDurabilityUncertain with the new generation/slot, preserve the other slot and do not claim rollback.
- On process crash, recovery follows M05-002 slot validation and generation selection. A complete new generation may be selected; otherwise the retained old generation remains recoverable.
- Rollback means selecting/loading the retained old generation under an explicit recovery policy, not executing a reverse schema transform.
- Unknown future versions, unsupported format versions and malformed higher-generation snapshots fail closed as specified by M05-002; migration must not silently fall back to stale state.

## 3. Alternatives considered

1. Mutate schema v1 in place: rejected because it breaks the frozen wire format and golden fingerprint.
2. Loosen v1 deserialization to ignore unknown fields: rejected because it weakens strict validation and cannot define semantics for unknown data.
3. Store a generic opaque JSON blob without typed validation: rejected because it weakens resource limits, semantic validation and deterministic recovery.
4. Automatically rewrite during ordinary load: rejected because a read operation should not unexpectedly perform durable writes or require an exclusive lock.
5. Reverse-migrate on rollback: rejected because newly introduced fields may not be representable in the older schema; preserving the original slot is safer and exact.
6. Introduce a synthetic v0 or a no-op version bump: rejected because there is no evidence such a historical schema existed and a dummy migration would not prove a meaningful compatibility contract.

## 4. Consequences

- v1 remains a stable historical format and migration source.
- New model-specific persisted state can be versioned without reshaping the entire payload.
- Migration is deterministic, testable without disk I/O and separately auditable from durable commit.
- The two-slot store provides a transactional safety boundary and preserves exact source bytes.
- The codec must maintain version-specific decoders and typed migration steps.
- The store needs a narrow explicit migration orchestration method.
- Current in-memory loading and durable schema migration have distinct semantics and reports.
- Every future schema change must add a versioned migration edge and fixtures; deleting old edges is a compatibility break.

## 5. Required tests before implementation acceptance

- v1 golden bytes/fingerprint unchanged.
- Exact v1-to-v2 reference transformation and exact v2 envelope fixtures.
- Semantic equivalence of neuron IDs/generations, graph edges/weights/delays, allocator state, pending events, simulation step and LIF parameters/dynamic state.
- Deterministic migration output across repeated runs.
- Strict rejection of unknown v1 fields, unknown v2 tags/fields, unsupported future schemas, unsupported format versions and malformed payloads.
- Missing/duplicate/cyclic/non-monotonic migration registry edge rejection.
- Resource limits enforced before unbounded allocation and at every migration step.
- Explicit migration is idempotent, generation-monotonic and preserves the source slot.
- Fault injection before/after every temp-write, sync, replace and durability boundary.
- Crash-recovery and restore-and-continue equivalence on Ubuntu 24.04 and Windows 2025.

## 6. Canonical fixture freeze addendum

Before source implementation, the canonical M05-SNAP-001 logical fixture is fixed at generation 42. The v1 control payload is 2,660 bytes with SHA-256 ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d; its full envelope is 2,722 bytes with SHA-256 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4. The schema-v2 neuron_models payload is 2,776 bytes with SHA-256 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74; the full 2,838-byte envelope SHA-256 is 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb. The v1 control fingerprint was reproduced before calculating the v2 target. The exact field/tag order and fixture IDs are frozen in docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0. Rust/Serde tests must reproduce both exact envelopes before Implementation Gate acceptance.

## 7. Boundaries

This ADR does not implement runtime module migration, live hot-swap, plugin loading, ABI replacement, host restart orchestration, distributed migration or data authentication. Those require separate M05-004 planning and Gate evidence.


## Implementation freeze addendum — 2026-12-22

The accepted registry constraints are now concrete:
- Every edge must be exactly one schema version forward: target_schema = source_schema + 1.
- Migration IDs must be non-empty and globally unique within the static registry.
- The maximum resolved path length is MAX_MIGRATION_STEPS = 8.
- Duplicate edges, ambiguous outgoing edges, backward/skipped-version edges, cycles, missing paths and overlong paths fail closed before any transform or disk write.

The canonical M05-SNAP-001 generation-42 fixture is frozen as follows:

| Fingerprint | Payload / envelope bytes | SHA-256 |
|---|---:|---|
| v1 control payload | 2,660 | ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d |
| v1 source envelope | 2,722 | 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4 |
| v2 target payload | 2,776 | 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74 |
| v2 target envelope | 2,838 | 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb |

These exact values are also frozen in docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0. The v1 control matched the accepted M05-SNAP-001 payload fingerprint before the v2 target was calculated. Rust/Serde tests must reproduce all four fingerprints exactly.
