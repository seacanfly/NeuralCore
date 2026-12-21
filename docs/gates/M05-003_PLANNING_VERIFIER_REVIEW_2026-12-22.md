# M05-003 Planning Verifier Review

- Task: M05-003 — Versioned Snapshot Schema Migration Foundation
- Reviewed base: main a5de16cb5c0ace9cda3d275be1445b0339751f2f
- Reviewed planning branch: feat/M05-003-schema-migration
- Review date: 2026-12-22
- Review type: read-only independent planning review; no source implementation changed.
- Verdict: **PASS WITH THE DECISIONS BELOW FROZEN IN ADR-019 AND REFERENCE VECTORS.**

## 1. Inputs inspected

- tasks/M05-003-versioned-schema-migration.md
- docs/decisions/ADR-019-versioned-snapshot-schema-migration.md
- docs/benchmarks/M05-003-schema-migration-vectors.md
- src/persistence/snapshot.rs at main a5de16c
- src/persistence/store.rs at main a5de16c
- ADR-017, ADR-018
- docs/FEATURE_VERIFICATION_CATALOG.md
- 19_MILESTONE_EXECUTION_SPEC.md M05 scope
- 23_REQUIREMENTS_TRACEABILITY_MATRIX.md FR-013 / FR-017

## 2. Findings

1. **Compatibility boundary is sound.** The v1 envelope and strict SnapshotPayloadV1 decoder can remain isolated. Schema version dispatch can be added without changing v1 bytes or relaxing deny_unknown_fields.
2. **The v2 change has a real architectural purpose.** Replacing the LIF-only payload collection with a tagged model-neutral collection aligns persisted state with existing model_id/model_version descriptors and the replaceable NeuronModel contract. Only LIF is implemented in this task; no unimplemented model is advertised as supported.
3. **Migration must be pure and bounded.** A registry of explicit monotonic one-step migrations is testable independently from storage. Resource limits must be applied before and after each conversion.
4. **Durable migration belongs under one exclusive store lock.** It must not upgrade a shared lock. Slot inspection, source selection, conversion and target commit must be serialized against cooperating writers.
5. **Two-slot preservation gives a safe rollback point.** The old valid source generation remains in the other slot after the new generation is durably published. Reverse transformation is neither required nor safe as a general rollback strategy.
6. **Ordinary load and explicit durable migration must be distinct.** Loading a legacy schema may decode/migrate in memory, but must not unexpectedly write. Durable rewrite is explicit and idempotent.
7. **Future schema handling must remain fail-closed.** A higher-generation future schema cannot be bypassed by silently loading an older supported generation.
8. **The vectors cover the important boundaries.** Semantic preservation, deterministic output, registry errors, unknown fields/tags, resource limits, idempotence, concurrent lock behavior, crash windows and continuation equivalence are enumerated.

## 3. Required implementation clarifications

- Keep the v1 decoder and v1 serializer isolated and unchanged.
- v2 uses a strict internally tagged model-state representation: kind + data; only the LIF variant is supported.
- Require model_id and model-state tag agreement; reject mismatches.
- Canonical serialization must not depend on unordered maps or wall-clock metadata.
- Migration registry validation must reject duplicate edges, cycles, gaps and downgrades.
- The migration orchestration method must re-read both slots after acquiring the exclusive lock and compute the new generation with checked arithmetic.
- CommitDurabilityUncertain is not a rollback success; preserve the old slot and report uncertainty exactly.
- No schema migration path may discard or overwrite the only valid source generation before target durability completes.

## 4. Scope and dependency review

- M05-001 and M05-002 are both merged and post-merge verified.
- M05-003 covers FR-013 and the migration foundation portion of FR-017 only.
- M05-004 live runtime migration, module registry, ABI replacement, live hot-swap and host restart policy remain out of scope.
- M06 must not be started as if M05 were complete; the M05 milestone Gate remains pending until its required tasks are accepted.

## 5. Final assessment

No blocking planning omission remains after the above clarifications are frozen in ADR-019 and the M05-003 reference vectors. The plan preserves existing compatibility guarantees, defines a real v1→v2 schema evolution, gives migration a deterministic and bounded contract, and uses M05-002's two-slot commit protocol as the transactional boundary.

**Planning Verifier: PASS.** This verdict authorizes the Planning Gate review only; it does not authorize source changes until the Planning Gate is ACCEPTED and the exact planning documentation PR passes Documentation CI.


## 6. Pre-implementation golden fixture addendum — 2026-12-22

The canonical M05-SNAP-001 generation-42 fixture was independently reconstructed. The v1 control payload fingerprint matched the accepted 2,660-byte v1 payload SHA-256 ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d; the full v1 envelope is 2,722 bytes with SHA-256 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4. Under the accepted ADR-019 neuron_models/model_state kind+data layout, the v2 target payload is 2,776 bytes with SHA-256 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74; the full 2,838-byte v2 envelope SHA-256 is 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb. The v1 control matched before the v2 value was accepted. These values are now frozen in M05-003 vectors v0.2.0; implementation tests must reproduce them exactly.


## Pre-implementation golden fixture addendum — 2026-12-22

The canonical M05-SNAP-001 generation-42 fixture was independently reconstructed using compact UTF-8 JSON in declared struct field order. The v1 control payload is 2,660 bytes with SHA-256 ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d; the full 2,722-byte v1 envelope SHA-256 is 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4. Under the accepted v2 neuron_models/model_state kind+data shape, the target payload is 2,776 bytes with SHA-256 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74; the full 2,838-byte v2 envelope SHA-256 is 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb. The v1 control matched the already accepted fixture before the v2 target was frozen. These values are frozen in vectors v0.2.0. This addendum verifies the planning fixture only; Rust implementation reproduction and the separate Implementation Verifier/Gate remain mandatory.
