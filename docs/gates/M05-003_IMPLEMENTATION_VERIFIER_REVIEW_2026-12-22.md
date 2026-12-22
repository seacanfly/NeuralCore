# M05-003 Implementation Verifier Review — 2026-12-22

- Task: M05-003 — Versioned Snapshot Schema Migration Foundation
- Repository: seacanfly/NeuralCore
- PR: #58 — feat/M05-003: versioned snapshot schema migration
- Reviewed implementation/test head: 1acdf78773fdec7aa8f3ea5121eb9668b3e77d8c
- Base main: efe5391b189743a980bfbf430ff34443db1ebf9b
- Rust CI: #51082912125 — PASS, Ubuntu 24.04 and Windows 2025
- Documentation CI: #51082912202 — PASS, Ubuntu and Windows
- Review type: read-only implementation verification against the frozen ADR, vectors, full PR file list/diff, source, tests, benchmark and CI evidence.
- Verdict: **PASS**

## 1. Review scope

Read-only review covered:
- src/persistence/snapshot.rs: strict v1/v2 DTOs, version dispatch, envelope validation, preflight limits, migration registry, transformation and target validation.
- src/persistence/store.rs: lock boundary, source selection, checked generation increment, inactive-slot commit, temporary-file durability sequence, platform replace behavior, error reporting and failure-injection tests.
- src/graph/sparse.rs: allocator snapshot invariants and canonical fixture assertions.
- src/persistence/mod.rs, Cargo.toml, .github/workflows/rust-ci.yml.
- tests/persistence_snapshot.rs, tests/persistence_store_fixtures.rs, migration/store unit tests and benches/persistence_migration_baseline.rs.
- ADR-019, Task Brief, MIG-001..MIG-023 vector manifest, operations guide, feature catalog, requirements matrix, workstream checkpoint and project ledger.

No source or workflow changes were made during this verifier pass.

## 2. Correctness and safety findings

1. **v1 compatibility boundary:** v1 DTOs remain separately decoded with strict unknown-field rejection. The canonical v1 payload/envelope fingerprints remain asserted. The migration adds a separate v2 DTO and does not mutate the v1 wire layout.
2. **v2 model contract:** neuron_models and internally tagged model_state { kind, data } are strict. Only neuralcore.lif version 0.1.0 is accepted, and descriptor/tag mismatch, unknown tags and unknown nested fields fail closed.
3. **Migration registry:** edges must advance exactly one schema version, IDs are non-empty/unique, outgoing edges are unambiguous, missing paths fail closed, and the chain is bounded by MAX_MIGRATION_STEPS = 8. The current registry contains the single explicit v1→v2 edge.
4. **Transformation validation:** source bytes are decoded/validated before path execution. Each edge consumes the previous edge's output. Every generated target is checked against the registered target schema and decoded with configured limits before the next edge. Migration code has no filesystem write path.
5. **Determinism and numeric fidelity:** BTreeMap-backed model records and frozen canonical v1/v2 payload/envelope digests establish deterministic encoding. serde_json float_roundtrip is enabled because a non-integral fixture exposed one-ULP parse drift; the test proves migrated v2 bytes exactly equal direct v2 encoding. The v1 wire bytes remain unchanged.
6. **Resource ceilings:** payload bytes are bounded before payload processing. A custom IgnoredAny preflight counts graph entities, pending events, model records and allocator slots/free lists before typed DTO vector materialization; typed validation checks counts again. Encoder output uses a bounded writer.
7. **State preservation:** tests cover empty/populated networks, reused and retired neuron/synapse allocator slots, free-list ordering, weighted excitatory/inhibitory edges, delayed events and scheduler state, and multiple LIF records with distinct parameters, membrane potentials, simulation times, spike counts and refractory deadlines.
8. **Durable migration transaction:** migrate_to_current acquires the exclusive store lock, cleans stale temporary files, re-reads both slots while locked, chooses the newest valid generation, checks generation overflow, writes only the inactive slot, validates output before temp creation, writes/syncs a same-directory temporary file, and atomically replaces the inactive slot. The original newest source slot remains untouched.
9. **Failure boundaries:** MIG-013 injects invalid generated output and proves both slots remain byte-identical and loadable. MIG-016 seeds both slots with valid generations and proves both remain byte-identical across temp creation, write, partial write, file sync, cleanup and pre-replace failures. Replace failure, generation overflow, StoreBusy, process-crash boundaries and Windows replace failure are separately covered.
10. **Durability semantics:** Linux parent-directory sync failure after rename is reported as CommitDurabilityUncertain, not rollback success. Windows uses MoveFileExW with replace-existing/write-through and immediate OS error capture. Tests do not claim kernel crash or physical power-loss guarantees.
11. **Continuation equivalence:** 100 fixed-seed fixtures each compare direct current-schema, store-restored and migrated states across eight continuation steps, including delivered events and authoritative encoded state bytes.
12. **Scope discipline:** no live runtime hot-swap, new neuron algorithm, cloud/distributed migration or M06 work was introduced. Those remain outside M05-003.
13. **Executable evidence:** exact-head Rust CI ran formatting, workspace compilation, Clippy and all-features Clippy with warnings denied, unit/integration tests, documentation, builds, CLI/demo smoke operations, and LIF/sparse/snapshot/schema-migration/durable-store benchmarks on Ubuntu 24.04 and Windows 2025. Documentation validation passed on Ubuntu and Windows.

## 3. Explicit limitations and non-claims

- The verifier pass was performed as a separate read-only evidence role in the same assistant execution environment. A separate second-model/agent runtime was not available; this limitation is disclosed rather than represented as external-agent independence.
- The after-replace process-crash vector is exercised on Linux. Windows replacement failure and write-through behavior are tested, but Windows post-replace process termination is not claimed as an equivalent simulation.
- Process termination is not a kernel-crash or physical power-loss test.
- Windows MOVEFILE_WRITE_THROUGH success is API-reported completion, not a universal storage-controller guarantee.
- Network filesystems, multi-host writers and non-cooperating external writers remain unsupported.
- SHA-256 provides integrity checking, not authenticity.
- Benchmark results are informational and do not establish a production latency SLA.
- M05-004 live runtime migration/hot-swap is out of scope.

## 4. Verifier conclusion

No blocking defect was found in the reviewed implementation against ADR-019, the 23 migration vectors, store durability boundaries, test evidence or scope restrictions. The implementation-side vector map is complete and the exact-head Rust/Documentation CI passes on both supported CI platforms.

**AI Implementation Verifier: PASS**, with the execution-independence limitation above explicitly retained. The Implementation Gate considered that limitation and the documented platform-specific non-claims. Final exact-head Rust CI #51085507567 and Documentation CI #51085507551 PASS after the verifier/Gate decision-document commit on 8a2d5cf5461f999e9defa4d01df54bc961264d3c. PR #58 merged at 03423b5b425bb45f88c4110fab89053b10921fb0; post-merge Rust CI #51086421879, Documentation CI #51086421893 and Repository Backup #51086421858 all PASS.
