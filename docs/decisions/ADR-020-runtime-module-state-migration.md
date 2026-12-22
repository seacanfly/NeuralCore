# ADR-020 — Runtime Module State Migration Primitive

- Status: ACCEPTED by M05-004 Planning Gate; planning PR #60 merged at cee15c0e1b6c4b96240e43d459fafa1564f4101b. Implementation active on feat/M05-004-runtime-state-migration; exact-head Rust CI #51129191904 and Documentation CI #51129192105 PASS on 60d6390867574b8b8bd57dc71a8b6ed7337e7ff9; benchmark PASS on Ubuntu/Windows; Implementation Verifier PASS with same-model limitation disclosed; Implementation Gate ACCEPTED on evidence head 2955cb4103211a60cfd1b7755ccccfc6f044afc5; exact-head Rust CI #51130398816 and Documentation CI #51130398592 PASS. PR #61 remains Draft pending post-Gate exact-head checks.
- Date: 2026-12-23
- Decision owner: AI Technical Lead under GOV-AUTONOMY-001
- Related milestone / tasks: M05; M05-004; FR-017; FR-013 persistence foundation.
- Depends on: ADR-017 (versioned snapshots / two-slot store), ADR-019 (snapshot schema migration), and 21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md.

## Context

M05-003 solves a persisted snapshot schema evolution problem: a historical snapshot payload is decoded and transformed to the current snapshot schema. A replaceable runtime module has a separate state-schema lifecycle. Its implementation version, contract version, state-schema ID/version and active runtime generation must not be collapsed into one version field.

The current NeuralCore runtime is only a configuration/health context. The NeuronModel trait provides stepping/state observation but no generic module-state export/import contract. There is no runtime registry or active module routing implementation. A planning task must therefore create only the reusable state migration primitive and not claim end-to-end hot-swap.

## Decision drivers

1. Preserve FR-017: H0–H2 runtime replacement must eventually support compatible contracts, state migration, atomic activation, drain and rollback without a host restart where feasible.
2. Keep M05-003's snapshot wire format and v1/v2 golden fingerprints immutable.
3. Separate module implementation, contract, state-schema and runtime-generation versions.
4. Make migration deterministic, bounded, auditable and testable without filesystem or live-host side effects.
5. Preserve immutable source state until a later runtime host validates and activates a candidate.
6. Do not load untrusted dynamic code or assume a stable Rust plugin ABI.

## Considered options

### A. Reuse the M05-003 snapshot schema migration registry for every module

Rejected. Snapshot envelope/payload schema evolution and a module's private state-schema evolution have different identities, validation contracts and compatibility semantics. Reusing one registry would couple unrelated version lineages and could accidentally treat a file-format upgrade as proof that a module can consume the migrated state.

### B. Build a full runtime registry and hot-swap coordinator inside M05-004

Rejected. The current runtime is not a module host, and 21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md sequences full runtime switching and integration later (M13/M14). Doing registry, plugin loading, routing, activation, drain and rollback now would expand M05 beyond its persistence/migration foundation and risk an untested partial host.

### C. Add a pure, in-memory, module-scoped state migration primitive

Selected. It transforms one immutable state package along an explicit static schema-version path, validates every step and returns a metadata-only receipt. It does not persist, load code, register modules or activate a runtime generation.

## Decision

### 1. State package and independent version identities

The in-memory ModuleStatePackage carries:
- stable module_id and module_instance_id;
- implementation_version (opaque informational version; not a migration path key);
- stable contract_id, contract_major and contract_minor;
- stable state_schema_id and state_schema_version;
- logical state_revision;
- source_runtime_generation (the active source generation from which the package was exported; the target generation is allocated later by a runtime host);
- opaque payload bytes and exact SHA-256 digest.

It is an in-memory transfer DTO only. It is not a new persisted envelope, snapshot schema or serialization format. No M05-001/002/003 bytes or behavior change.

Descriptor validation is frozen as follows: module_id, module_instance_id, contract_id and state_schema_id must be non-empty ASCII identifiers of 1–128 bytes, beginning with an alphanumeric character and containing only alphanumeric characters, dot, underscore, colon, slash or hyphen. implementation_version must be non-empty printable ASCII of 1–64 bytes. contract_major and contract_minor are u16 values; state_schema_version is a positive u16; state_revision is u64 (zero is valid for a newly initialized state); source_runtime_generation is a positive u64. The payload digest is exactly 32 bytes. Constructors validate these constraints before a package can be migrated.

### 2. Allowed migration boundary

A migration request may change implementation version and state-schema version, but must preserve:
- module ID;
- module instance ID;
- contract ID;
- exact contract major/minor version;
- state-schema ID;
- logical state revision.

Only state-schema version may advance. A state schema version is a positive integer. No cross-module, cross-instance, cross-contract or cross-schema-ID migration is allowed. A contract version change requires a separately designed compatibility bridge and is outside this task.

A same-version request is a validated no-op: source and target payload bytes, byte length, digest and logical revision remain identical. The target implementation version may be updated in the returned descriptor only if all other compatibility identity fields match.

### 3. Registry and migration function contract

- Registry is static, built into the trusted host and immutable after construction.
- Every edge has a non-empty unique migration ID, module ID, state-schema ID, source version and target version.
- Each edge advances exactly one version; no downgrade, skipped version, duplicate edge, ambiguous path or cycle is permitted.
- A migration function is a deterministic, side-effect-free function of immutable input bytes only. It may not read wall-clock time, environment, filesystem, randomness, process identity, network or mutable global state.
- Dynamic/user-supplied migration functions and plugin loading are prohibited.
- The path resolver is deterministic and bounded to at most 8 steps.
- Every source and intermediate/target state is checked by its registered strict schema validator. Validators are deterministic, side-effect-free and version-specific; missing validators fail closed.
- Source checksum is verified before validation/conversion; the exact output digest is calculated after successful validation.
- A migration error never mutates the source package and never yields a success report.

### 4. Resource limits

- Hard maximum payload size: 64 MiB per module-state package.
- Caller-configured limits may be lower, never higher.
- Source size is checked before validation/conversion; every step's returned output is checked before validation and before the next step.
- Maximum migration chain length: 8.
- The implementation uses bounded sequential transformation and does not retain all intermediate payload buffers after a step is consumed.
- The limit bounds accepted input/output sizes; it does not sandbox a buggy in-process trusted migration function from allocating excessively before returning. No untrusted migration code is executed.

### 5. Result and audit receipt

The result contains the target descriptor, migrated payload and a report with source/target schema versions, ordered migration IDs, input/output byte lengths, source/output SHA-256 digests, logical state revision and source_runtime_generation. It does not allocate or predict a target runtime generation. The report must not include payload contents, raw secrets or arbitrary migration error payload dumps.

The source package is borrowed immutably. The migration primitive does not write files, update durable state, allocate target runtime generations, route requests or perform activation. Runtime-generation assignment, audit persistence, operation-ID idempotency, drain and rollback remain responsibilities of a later runtime host.

### 6. Error semantics

Typed errors must distinguish invalid limits, invalid descriptor, checksum mismatch, unsupported/unknown schema, missing path, invalid registry, path too long, source validation failure, migration-step failure, oversized intermediate output and target validation failure. Errors must be deterministic and must not include payload bytes.

## Consequences

### Positive
- M05-003 remains a snapshot-format migration layer; module state migration has a separate, explicit version lineage.
- Future runtime hosts can prepare candidate state without mutating the active module or requiring live activation code in M05.
- Tests can prove immutable source preservation, strict validation, deterministic output and bounded paths before a runtime host exists.

### Negative / trade-offs
- The primitive alone cannot replace a live module; a registry/host must later orchestrate prepare, validate, activate, drain and rollback.
- The first task uses synthetic migration functions; production model state migrations require real module-specific DTOs and independent conformance fixtures.
- The 64 MiB per-module cap may require evidence-backed revision for future large state packages; callers cannot raise it at runtime.

### Risks and mitigations
- Version confusion: independent typed fields and exact contract-version match; no implicit contract bridge.
- Nondeterministic migration: static pure functions, frozen golden fixtures, repeated exact-byte tests.
- Source corruption: verify source digest and strict source validator before transformation.
- Resource exhaustion: 64 MiB hard cap, 8-step cap, sequential buffers, no dynamic code.
- False hot-swap claims: no registry/activation/drain implementation; Catalog continues to mark live runtime registry/hot-swap as not implemented.
- Overlapping snapshot migration: separate module/schema identity from snapshot schema; M05-003 bytes unchanged.

## Evidence

- 21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md §§2, 4, 5, 5.2, 8, 10–15.
- 05_DATA_MODEL_AND_INTERFACES.md §§8, 10.
- docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md.
- docs/decisions/ADR-019-versioned-snapshot-schema-migration.md.
- Current src/runtime/core.rs and src/contracts/neuron.rs show the existing runtime context and replaceable neuron-model contract; neither provides a generic module state migrator.
- Frozen RSM-001..024 vectors and benchmark specification.

## Revisit conditions

Revisit this ADR only if:
1. a real module requires a larger per-state payload and measured resource evidence justifies a new limit version;
2. contract-version migration becomes necessary and a separately verified compatibility bridge is proposed;
3. a future runtime host needs durable migration receipts or operation-ID idempotency;
4. benchmark evidence shows the pure migration API adds unacceptable overhead or memory pressure.

Any revision requires a new ADR version and updated vectors before implementation results are observed.
