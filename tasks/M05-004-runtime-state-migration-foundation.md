# M05-004 — Runtime Module State Migration Foundation

- Task ID: M05-004
- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Risk level: R2
- Implementation status: COMPLETE / IMPLEMENTATION GATE ACCEPTED / MERGED via PR #61 at b02eee08a83837b05a284e48dd337e01cd3fe708. Post-merge Rust CI #51132366042, Documentation CI #51132366337 and Repository Backup #51132366210 all PASS.
- Requirements: FR-017 (runtime state migration foundation); FR-013 (reuse accepted persistence guarantees only).
- Dependencies: M05-001 SnapshotCodec v1 ACCEPTED/MERGED; M05-002 Atomic Two-Slot Store ACCEPTED/MERGED; M05-003 Snapshot Schema Migration Foundation ACCEPTED/MERGED.
- Baseline main: d3ea813d9a7003e329cf86d30c532c871f5ad775.
- Planning branch: plan/M05-004-runtime-state-migration (merged PR #60).
- Unique checkpoint: workstreams/M05-004.md.
- Accepted ADR: docs/decisions/ADR-020-runtime-module-state-migration.md.
- Frozen vectors: docs/benchmarks/M05-004-runtime-state-migration-vectors.md v0.1.0.
- Benchmark specification: docs/benchmarks/M05-004-runtime-state-migration-benchmark.md.
- Planning Verifier / Gate records: docs/gates/M05-004_PLANNING_VERIFIER_REVIEW_2026-12-23.md and docs/gates/M05-004_PLANNING_GATE_REVIEW_2026-12-23.md. Implementation Verifier / Gate records: docs/gates/M05-004_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-23.md and docs/gates/M05-004_IMPLEMENTATION_GATE_REVIEW_2026-12-23.md.

## 1. Problem

M05-003 migrates the persisted snapshot envelope/payload schema (v1→v2). That is not the same operation as migrating one replaceable module's private state from one module state-schema version to another. FR-017 and the normative runtime standard require stateful replacements to export versioned state, migrate an immutable source revision, validate the candidate, and retain a recoverable source. No reusable runtime module-state migration contract currently exists.

The current NeuralCore runtime context is only a minimal configuration/health context; it is not a module host, registry or live network router. The existing NeuronModel trait identifies an implementation but does not define a general module state export/import or state migration contract. M05-004 must not pretend those later lifecycle capabilities already exist.

## 2. Objective

Provide a deterministic, bounded, in-memory primitive for transforming an immutable state package belonging to one stable module instance from a supported state-schema version to a declared target state-schema version. The primitive must validate source metadata and payload, resolve an explicit migration path, validate every intermediate output, preserve the source package byte-for-byte, and return a payload-free audit receipt with exact hashes and migration IDs.

This is a migration foundation only. It does not activate or route a runtime generation.

## 3. Scope

### Allowed paths after Planning Gate ACCEPTED and planning PR merge

- src/runtime/migration/mod.rs — runtime module-state migration contracts, descriptors, registry, resolver, executor and typed errors.
- src/runtime/mod.rs — expose the migration module and public types.
- src/lib.rs — re-export only the accepted public API if needed.
- tests/runtime_state_migration.rs — frozen vector and invariant tests.
- benches/runtime_state_migration_baseline.rs — deterministic informational benchmark.
- Cargo.toml only if a necessary dependency is justified by ADR and verifier; default plan is no new dependency (reuse sha2).
- docs/benchmarks/M05-004-runtime-state-migration-vectors.md.
- docs/benchmarks/M05-004-runtime-state-migration-benchmark.md.
- docs/verification/M05-004-runtime-state-migration.md.
- docs/FEATURE_VERIFICATION_CATALOG.md, 23_REQUIREMENTS_TRACEABILITY_MATRIX.md, PROJECT_LEDGER.md, and workstreams/M05-004.md for evidence synchronization.

### Explicitly out of scope

- Runtime module discovery, artifact loading, trust/signature verification, plugin installation or dynamic code execution.
- A module registry, dependency graph resolver, routing table or active implementation selector.
- Atomic activation, H0/H1/H2 live hot-swap, in-flight request pinning, drain, generation retirement or live rollback.
- Host/process restart orchestration, WASM/WASI runtime, isolated workers, IPC protocol or C ABI.
- Cross-contract or cross-module state conversion; cross-major contract compatibility bridges.
- Persisting runtime-state packages as a new on-disk format or changing M05-001/002/003 snapshot bytes, envelope, schema or golden fingerprints.
- New neuron models, network simulation behavior, plasticity, knowledge, memory or encoder implementations.
- Claims that FR-017 or M05 as a whole is ACCEPTED.

## 4. Proposed contract and invariants (freeze in ADR-020)

A runtime state package is an in-memory transfer value, not a new durable file format. It carries:
- stable module_id and module_instance_id;
- implementation version (metadata only);
- stable contract ID and exact contract major/minor version;
- stable state-schema ID and state-schema version;
- logical state revision;
- source_runtime_generation (positive u64, identifying the active source instance generation; target generation is allocated by a later host);
- opaque payload bytes and their SHA-256 digest.

A migration request names the target implementation version and target state-schema version. The following must hold:
- source and target identify the same module and module instance;
- contract ID and exact contract version match; the migrator does not approve API compatibility;
- state-schema ID remains the same; only monotonically increasing schema versions are migrated;
- a same-version request is a validated no-op preserving exact payload bytes and digest;
- registry edges are static, uniquely identified, one version forward, and have deterministic pure transformations;
- path resolution is bounded to at most 8 steps and rejects missing, duplicate, ambiguous, cyclic, skipped, backward and downgrade paths;
- source bytes are immutable; every source/intermediate/target payload is validated by its registered strict validator;
- default hard payload cap is 64 MiB per module-state package; caller limits may lower but never raise it; every step's output must satisfy the same cap before another step runs;
- each migration function is built into the trusted host. Dynamic/user-provided migration code is prohibited;
- report contains descriptors, source runtime generation, versions, migration IDs, lengths and SHA-256 hashes only; it never contains payload bytes or secrets;
- migration preserves logical state revision. Runtime generation allocation belongs to a later activation coordinator and is not changed here.
- identifiers module_id, module_instance_id, contract_id and state_schema_id use 1–128 ASCII bytes with the grammar [A-Za-z0-9][A-Za-z0-9._:/-]*; implementation_version is 1–64 printable ASCII bytes; contract major/minor are u16; state_schema_version is positive u16; state_revision is u64 (zero allowed); source_runtime_generation is positive u64.

## 5. First implementation slice

Implement the pure migration API and a small synthetic built-in migration registry used only by tests/benchmark. Do not register production neuron-module migrations without a real, versioned state DTO and conformance fixture. The first public API must make invalid transitions unrepresentable or fail closed with typed errors.

Proposed public types:
- ModuleStateDescriptor
- ModuleStatePackage
- RuntimeStateMigrationLimits
- RuntimeStateMigrationRegistry
- RuntimeStateMigrationPlan
- RuntimeStateMigrationReport
- RuntimeStateMigrationError

Exact field visibility, constructors and function signatures are to be frozen by ADR-020 and vectors before implementation. Prefer private fields plus validated constructors.

## 6. Test-first plan (frozen before implementation)

| Vector | Test intent | Failure prevented | Expected result |
|---|---|---|---|
| RSM-001 | Same schema version | Accidental rewrite on no-op | Exact source payload/hash preserved |
| RSM-002 | One-step migration | Incorrect source→target transformation | Exact frozen target bytes |
| RSM-003 | Multi-step chain | Skipped or reordered migration | Exact ordered migration IDs and final bytes |
| RSM-004 | Repeat identical migration | Nondeterministic output | Identical output bytes and report hashes |
| RSM-005 | Wrong module/instance | State applied to another component | Reject before migration |
| RSM-006 | Contract ID/version mismatch | State migration mistaken for API compatibility | Reject |
| RSM-007 | State-schema ID mismatch | Unrelated schemas treated as one lineage | Reject |
| RSM-008 | Missing path / unknown schema | Guessing or silent fallback | Fail closed |
| RSM-009 | Duplicate IDs/edges/ambiguous outgoing edges | Nondeterministic registry resolution | Registry validation rejects |
| RSM-010 | Backward/skipped/cyclic edges | Unsafe or unbounded graph traversal | Registry validation rejects |
| RSM-011 | More than 8 steps | Unbounded migration chain | Reject |
| RSM-012 | Source digest mismatch | Corrupt source accepted | Reject; source unchanged |
| RSM-013 | Source validator failure | Malformed source passed to converter | Reject before converter invocation |
| RSM-014 | Intermediate/target validator failure | Invalid converted state accepted | Reject; source unchanged |
| RSM-015 | Migration function error | Partial mutation or false success | Typed error; source unchanged |
| RSM-016 | Input/output payload over limit | Oversized state accepted | Reject before accepting oversized payload |
| RSM-017 | State revision preservation | Logical state revision accidentally reset | Preserve source revision exactly |
| RSM-018 | Two module instances | Cross-instance state leakage | Independent results, no alias |
| RSM-019 | Duplicate schema validator | Validation behavior depends on registration order | Registry validation rejects |
| RSM-020 | Empty/invalid identifiers or versions | Ambiguous identity metadata | Reject |
| RSM-021 | Report redaction | Payload/secret leakage in audit receipt | Receipt has metadata/hashes only |
| RSM-022 | Canonical golden state package | Serialization/hash drift | Exact byte/hash fixture matches |
| RSM-023 | Output expansion boundary | Converter bypasses output cap | Reject output above cap |
| RSM-024 | Target implementation metadata | Output retains stale implementation descriptor | Target descriptor is applied; logical identity/revision preserved |
| RSM-025 | Source runtime generation trace | Migrated state loses the generation it came from | Report preserves source_runtime_generation; target generation remains unassigned |

Exact names, fixture bytes, expected hashes and commands are frozen in the vector document.

## 7. Benchmark plan

Use deterministic synthetic opaque-state payloads of 1 KiB, 64 KiB and 1 MiB and migration path lengths 0, 1, 4 and 8. Generate fixtures from a fixed seed and freeze SHA-256. Run 5 warm-ups and 100 measured iterations per case in release mode on Ubuntu 24.04 and Windows 2025. Report p50/p95 latency, payload sizes, path length, output digest and toolchain/platform. The benchmark is informational: no absolute latency SLA is asserted before real module-state workloads exist. Correctness of output digest and source immutability is mandatory.

## 8. Acceptance criteria (implementation Gate)

- [ ] API separates implementation, contract and state-schema versions.
- [ ] State migration is same-module/same-instance/same-contract only; no cross-module or contract-version bridge.
- [ ] Static deterministic one-step migration registry and bounded path resolver.
- [ ] Strict source/intermediate/target validation and checksum verification.
- [ ] Immutable source and exact same-version no-op semantics.
- [ ] 64 MiB hard payload limit and 8-step hard path limit; callers can only lower limits.
- [ ] Source runtime generation is preserved in the receipt; target runtime generation is never assigned by the migrator.
- [ ] Typed fail-closed errors for all negative vectors.
- [ ] RSM-001..025 pass with frozen golden bytes/hashes.
- [ ] No new dynamic plugin execution, runtime registry or live activation behavior.
- [x] Existing M05-001/002/003 tests and frozen v1/v2 snapshot fingerprints remain unchanged.
- [ ] Informational benchmark runs on Ubuntu 24.04 and Windows 2025; results are reported without unsupported SLA claims.
- [ ] Self-contained owner-facing verification guide and feature/requirement traceability updated.
- [ ] Exact-head Rust and Documentation CI pass on Ubuntu/Windows.
- [ ] Read-only AI Implementation Verifier PASS and Implementation Gate ACCEPTED before merge.
- [ ] Post-merge Rust/Docs CI and Repository Backup pass.

## 9. Baseline and planning evidence

- Live main at planning start: d3ea813d9a7003e329cf86d30c532c871f5ad775.
- Rust CI #51088182478: PASS (Ubuntu 24.04 / Windows 2025).
- Documentation CI #51088182465: FAIL; validator reports zero active/blocked workstreams.
- Repository Backup #51088182521: FAIL during clean-restore documentation validation for the same Ledger invariant.
- M05-001/002/003 dependency Gates: ACCEPTED/MERGED; M05-003 post-merge Rust/Docs/Backup #51086421879/#51086421893/#51086421858 PASS.
- Open unrelated PR #51 has mergeable=false; it is not part of this task and must not be modified.

## 10. Decision and authorization

- AI Technical Lead planning decision: ACCEPTED under ADR-020 and M05-004 Planning Gate review.
- AI Planning Verifier: PASS WITH EXECUTION-INDEPENDENCE LIMITATION; see docs/gates/M05-004_PLANNING_VERIFIER_REVIEW_2026-12-23.md.
- Owner authorization required: NO for this routine R2 planning and implementation within the stated scope under GOV-AUTONOMY-001. Any future change to repository visibility, secrets, credentials, billing, ownership or external release remains reserved.
- Planning Gate ACCEPTED; PR #60 merged after exact-head Rust/Documentation CI PASS. Implementation is now authorized within the allowed paths.

## 9. Implementation progress

- [x] Planning Gate accepted and planning PR #60 merged.
- [x] Add private-field descriptors, immutable package and payload digest verification.
- [x] Add bounded registry/path planner, strict validator hooks, typed errors and redacted receipt.
- [x] Add RSM-001..RSM-025 integration test cases.
- [x] Add deterministic benchmark harness and CI invocation.
- [x] Exact-head Rust CI #51129191904 passes on Ubuntu 24.04 and Windows 2025 at 60d6390867574b8b8bd57dc71a8b6ed7337e7ff9.
- [x] Exact-head Documentation CI #51129192105 passes at the same head.
- [x] Benchmark completed on both platforms; all 24 cases matched frozen hashes and preserved source bytes.
- [x] Read-only Implementation Verifier PASS with same-model/no-second-agent limitation disclosed.
- [x] Implementation Gate ACCEPTED; exact evidence head 2955cb4103211a60cfd1b7755ccccfc6f044afc5 passed Rust CI #51130398816 and Documentation CI #51130398592. PR #61 remains Draft pending post-Gate exact-head checks.

## 10. Final M05 Aggregate Acceptance

- M05 Aggregate Verifier: PASS WITH EXECUTION-INDEPENDENCE LIMITATION; docs/gates/M05_AGGREGATE_VERIFIER_REVIEW_2026-12-23.md.
- M05 Aggregate Gate: ACCEPTED; docs/gates/M05_AGGREGATE_GATE_REVIEW_2026-12-23.md.
- Main merge commit: b02eee08a83837b05a284e48dd337e01cd3fe708.
- Post-merge Rust CI #51132366042 PASS (Ubuntu 24.04 / Windows 2025).
- Post-merge Documentation CI #51132366337 PASS (Ubuntu / Windows).
- Post-merge Repository Backup #51132366210 PASS; artifact 17577114148 (986,691 bytes), uploaded ZIP SHA-256 3157902a7ee531334b3b9b98c74d7b3e0e0ed34a77ade64be856a219237b5009; bundle verification, clean restore and restored docs validation PASS.
- M05 is COMPLETE / ACCEPTED / MERGED at its defined scope. Live hot-swap and M13/M14 runtime activation remain out of scope.
