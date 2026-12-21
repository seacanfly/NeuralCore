# M05-003 Planning Gate Review — Versioned Snapshot Schema Migration Foundation

- Date: 2026-12-22
- Task: M05-003
- Repository: seacanfly/NeuralCore
- Base main: a5de16cb5c0ace9cda3d275be1445b0339751f2f
- Planning Verifier: docs/gates/M05-003_PLANNING_VERIFIER_REVIEW_2026-12-22.md — PASS
- Decision: **PLANNING GATE ACCEPTED / MERGED**
- Planning PR: #55, merged at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd.
- Exact-head CI: Documentation #50878620935 PASS; Rust #50878621148 PASS.
- Post-merge main CI: Documentation #50879100008 PASS; Rust #50879099886 PASS; Repository Backup #50879099989 PASS.
- Scope: planning/specification only; implementation Gate remains separate.

## 1. Dependency gate

- M05-001 SnapshotCodec v1: ACCEPTED / MERGED at main 19221969a951dd88eefa6fd8519a6b1228259350.
- M05-002 Atomic Two-Slot Store: ACCEPTED / MERGED at main a5de16cb5c0ace9cda3d275be1445b0339751f2f.
- M05-002 post-merge Rust CI #50834958665, Documentation CI #50834958729 and Repository Backup #50834958608 all PASS.
- Required dependencies are satisfied.

## 2. Frozen objective and scope

M05-003 adds a deterministic, bounded and auditable schema migration foundation for persisted snapshots. It preserves schema-v1 bytes and semantics, supports a typed model-neutral schema-v2 payload with the LIF variant, migrates v1→v2 through a pure explicit registry, and durably publishes migration output through M05-002's two-slot store.

Included:
- strict version-specific v1 and v2 payload decoders;
- explicit monotonic migration registry and v1→v2 transformation;
- typed migration report and bounded deterministic path validation;
- in-memory historical-schema decode without disk writes;
- explicit idempotent durable migrate_to_current under one exclusive lock;
- retention of the exact source generation in the other slot;
- fault injection, crash recovery, resource-limit, deterministic fixture and continuation tests;
- owner-facing operation guide, implementation report, verifier and implementation Gate.

Excluded:
- any change to v1 bytes, strict decoder behavior or M05-001 golden fingerprint;
- downgrade migration, unknown-future fallback, cloud/database/distributed migration;
- arbitrary dynamic migration plugins;
- new neuron model implementation;
- M05-004 runtime migration/live hot-swap/ABI replacement;
- M06 plasticity work.

## 3. Frozen design decisions

1. The envelope header and v1 serialization remain byte-for-byte unchanged.
2. Schema v2 replaces the top-level LIF-only collection with neuron_models. Each item contains neuron_id, model_id, model_version and model_state.
3. model_state is a strict internally tagged kind/data representation. Only kind=lif is supported in M05-003; its data contains parameters and state with v1 semantics. model_id must agree with kind.
4. All v1 and v2 structs/variants remain strict; unknown fields/tags fail closed.
5. Migration registry edges are explicit source→target one-step upgrades with stable IDs; reject duplicate, cyclic, missing, non-monotonic and downgrade paths.
6. Pure migration functions perform no filesystem, time, environment, random or global-state access.
7. Ordinary load may migrate supported historical data in memory but never writes. Durable migration is an explicit operation.
8. migrate_to_current obtains one exclusive lock, re-reads both slots, validates source and target, increments generation with checked arithmetic, writes only the inactive slot through the M05-002 durability protocol, and preserves the source slot.
9. A second migration call on an already-current newest generation is a no-op.
10. CommitDurabilityUncertain remains an uncertain outcome, not a successful rollback. The retained source slot is the rollback/recovery point; no reverse transform is attempted.
11. Unknown future schema/format remains fail-closed and cannot be bypassed by silently selecting stale data.
12. Deterministic canonical encoding must not depend on wall-clock values, machine identity, file paths or unordered maps.

## 4. Mandatory implementation acceptance

- M05-001 v1 golden fingerprint and byte fixtures unchanged.
- Exact v1→v2 canonical fixtures and deterministic migration report.
- All graph, allocator, ID-generation, pending-event, scheduler and LIF state semantics preserved.
- Strict invalid input, model tag mismatch, unknown field, future schema, missing path, registry cycle/duplicate/downgrade and resource-limit rejection.
- Explicit migration idempotence, generation monotonicity, source-slot preservation and lock contention behavior.
- Fault injection around temp creation/write/sync/replace/platform durability and subprocess crash recovery.
- Migration plus restore-and-continue equals current-schema reference state and output.
- Ubuntu 24.04 and Windows 2025 exact-head Rust CI and Documentation CI pass.
- Independent Implementation Verifier PASS and Implementation Gate ACCEPTED before merge.

## 5. Verification and Gate decision

The independent Planning Verifier reviewed the actual M05-001 codec and M05-002 store, FR-013/FR-017 traceability, milestone scope, compatibility constraints, transaction boundary and fault vectors. It found no remaining blocking planning omission after the v2 shape and transactional migration semantics were frozen.

**Decision: M05-003 Planning Gate ACCEPTED.** The implementation task may begin on its isolated branch after the exact planning PR head passes Documentation CI. This acceptance does not imply source implementation, test completion or M05 milestone completion.


## 6. Pre-implementation golden freeze addendum — 2026-12-22

Before any source changes, the canonical M05-SNAP-001 generation-42 fixture has been frozen for both schemas in M05-003 vectors v0.2.0. v1 control payload/envelope: 2,660 / 2,722 bytes; payload SHA-256 ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d; envelope SHA-256 5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4. v2 target payload/envelope: 2,776 / 2,838 bytes; payload SHA-256 1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74; envelope SHA-256 0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb. The v1 control matched the accepted fixture before the v2 target was frozen. This addendum does not change the accepted schema shape or scope; exact Rust/Serde reproduction remains mandatory before Implementation Gate acceptance.


## Pre-implementation freeze addendum — 2026-12-22

The schema and migration constraints remain unchanged from the accepted Planning Gate. Before source implementation acceptance, the registry is concretely bounded to one-step-forward edges, non-empty unique migration IDs and MAX_MIGRATION_STEPS = 8. The canonical M05-SNAP-001 generation-42 v1/v2 payload and envelope lengths/SHA-256 are frozen in docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0 and ADR-019. Rust/Serde tests must reproduce the four exact fingerprints; the v1 control must match before the v2 target is trusted.

Repository documentation reconciliation PR #56 merged at efe5391b189743a980bfbf430ff34443db1ebf9b. It changed documentation/governance only. Automated PR #56 Documentation CI did not start; the Owner-authorized docs-only manual verification exception is recorded in PR #56. This does not count as M05-003 implementation CI or implementation acceptance.
