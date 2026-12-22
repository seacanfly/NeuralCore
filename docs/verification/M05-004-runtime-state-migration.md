# M05-004 Runtime Module State Migration — Verification Guide

## 1. Scope

M05-004 provides an in-memory, module-instance-scoped state-schema migration primitive. It is separate from M05-003 snapshot-envelope/schema migration.

The implementation does not persist module state, load plugins, discover modules, route traffic, allocate a target runtime generation, activate a replacement, drain requests or perform live rollback.

## 2. Public API

The public API is exported from neuralcore::runtime::migration and the crate root:

- ModuleStateDescriptor: validated module/instance/implementation/contract/schema/revision/source-generation metadata.
- ModuleStatePackage: immutable payload plus SHA-256 digest; from_parts supports trusted deserialization boundaries where the declared digest must be verified.
- ModuleStateMigrationTarget: requested module/instance/implementation/contract/schema identity. It intentionally contains no target runtime generation or state revision.
- RuntimeStateMigrationLimits: caller limits can only lower the hard 64 MiB payload and 8-step path limits.
- RuntimeStateMigrationDefinition: one trusted, compiled, deterministic, side-effect-free one-version-forward transformation.
- RuntimeStateMigrationRegistry: validators and transformations are registered before first successful validation. A successful validate, plan or migrate freezes the registry; later registrations fail.
- RuntimeStateMigrationPlan: ordered migration IDs for a resolved path.
- MigratedModuleState: migrated payload, target descriptor and metadata-only report.
- RuntimeStateMigrationError: typed fail-closed error categories.

The host is responsible for ensuring registered validators and migration functions are trusted, deterministic, side-effect-free and version-specific. No dynamic plugin loader or untrusted code sandbox is included.

## 3. Migration sequence

1. Construct the source descriptor and immutable state package.
2. Register validators for every supported module/schema version.
3. Register unique one-version-forward migration definitions.
4. Call validate() to verify the complete registry and freeze it.
5. Construct a target request with the same module ID, instance ID, exact contract ID/major/minor and state-schema ID.
6. Call migrate(source, target, limits).
7. The migrator verifies source size and SHA-256, validates the source, resolves the bounded path, transforms sequentially, checks every output size, validates each intermediate/target state, and calculates the final digest.
8. Persist or activate the returned state only in a future host/coordinator. M05-004 itself does not perform those operations.

A same-version request is a validated byte-preserving no-op. It may update target implementation-version metadata while preserving logical state revision and source runtime generation.

## 4. Error behavior

| Error category | Meaning |
|---|---|
| InvalidLimits | Caller attempted zero payload capacity or a limit above a hard cap |
| InvalidDescriptor | Invalid identifier, implementation version, schema version or source generation |
| IdentityMismatch | Module, instance, contract or schema lineage differs |
| DowngradeNotAllowed | Requested schema version is older than source |
| ChecksumMismatch | Declared source digest does not match source bytes |
| UnknownSchemaVersion | No source validator is registered |
| MissingMigrationPath | No exact one-step path reaches the target |
| InvalidRegistry | Duplicate ID/edge/validator, incomplete registry or mutation after freeze |
| PathTooLong | More than caller/hard maximum number of edges |
| PayloadTooLarge | Source or intermediate output exceeds the configured cap |
| SourceValidationFailed | Strict source validator rejects input |
| MigrationStepFailed | Trusted migration function returns failure |
| TargetValidationFailed | Intermediate or target validator rejects output |

Callback error strings are discarded; errors contain only schema/migration metadata and never echo payload-derived details.

## 5. Test and benchmark commands

Run from the repository root using the pinned toolchain:

~~~sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo bench --bench runtime_state_migration_baseline --locked
~~~

The benchmark emits CSV rows to stdout. It verifies frozen input and output SHA-256 values and source immutability for 1 KiB, 64 KiB and 1 MiB fixtures at path lengths 0, 1, 4 and 8. It uses 5 warm-ups and 100 measured iterations per case. It performs no file I/O.

## 6. Exact-head verification evidence

- Implementation PR: #61.
- Exact implementation head: 60d6390867574b8b8bd57dc71a8b6ed7337e7ff9.
- Rust CI #51129191904: PASS on Ubuntu 24.04 and Windows 2025.
- Documentation CI #51129192105: PASS on Ubuntu and Windows.
- Runtime state migration integration tests: 26 passed, 0 failed.
- All other workspace unit/integration test targets passed in the same Rust CI run.
- Cross-platform benchmark: PASS; all 24 platform/case runs matched frozen hashes and preserved source bytes.
- Rust toolchain: rustc 1.100.1 (20ddd0171 2026-11-25).
- Exact p50/p95 observations and runner CPU/RAM metadata: docs/benchmarks/M05-004-runtime-state-migration-benchmark.md.

Benchmark timings are informational only; no SLA is asserted. They are not evidence of runtime activation or live hot-swap performance.

## 7. Operational boundary

Do not register a production neuron/module migration until that module has a real versioned state DTO, strict schema validators and module-specific conformance fixtures. Do not treat a successful migration as approval to activate a new runtime generation. A later runtime host must separately own candidate validation, target generation allocation, atomic activation, in-flight request pinning, drain, durable audit and rollback.
