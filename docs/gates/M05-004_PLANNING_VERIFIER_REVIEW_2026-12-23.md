# M05-004 Planning Verifier Review — Runtime Module State Migration Foundation

- Task: M05-004
- Reviewed base: main d3ea813d9a7003e329cf86d30c532c871f5ad775
- Reviewed branch: plan/M05-004-runtime-state-migration
- Review date: 2026-12-23
- Review mode: read-only second-pass specification review; no implementation/source files changed.
- Independence limitation: a separate second-model/agent runtime is not available in this session. This is a fresh read-only verification pass by the same model/runtime and is not represented as an independent second-agent review.
- Verdict: **PASS WITH EXPLICIT EXECUTION-INDEPENDENCE LIMITATION**, subject to exact-head Documentation CI and the Planning Gate decision.

## 1. Inputs inspected

- AGENTS.md and 00_START_HERE.md.
- PROJECT_LEDGER.md and workstreams/M05-004.md.
- tasks/M05-004-runtime-state-migration-foundation.md.
- docs/decisions/ADR-020-runtime-module-state-migration.md.
- docs/benchmarks/M05-004-runtime-state-migration-vectors.md v0.1.0.
- docs/benchmarks/M05-004-runtime-state-migration-benchmark.md v0.1.0.
- 21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md §§2, 4, 5, 5.1, 5.2, 8, 10–15.
- 05_DATA_MODEL_AND_INTERFACES.md §§8 and 10.
- 23_REQUIREMENTS_TRACEABILITY_MATRIX.md FR-013 / FR-017.
- ADR-017 and ADR-019.
- Current src/runtime/core.rs, src/runtime/mod.rs, src/contracts/neuron.rs and persistence module public API.
- Current main CI logs for Rust, Documentation and Repository Backup.

## 2. Findings

1. **Scope is correctly separated.** M05-003 snapshot envelope/schema migration and M05-004 per-module state-schema migration are different version lineages. The proposed API does not reuse the snapshot migration registry or change the M05-003 on-disk bytes.
2. **The existing runtime is not overstated.** The inspected NeuralCore runtime is only a configuration/health context; the NeuronModel contract has no generic module state export/import. The task explicitly excludes module registry, dynamic loading, routing, activation, drain, live rollback and host orchestration.
3. **Version identities are separate.** The package distinguishes module implementation version, contract ID/major/minor, state-schema ID/version, logical state revision and source runtime generation. The migration is restricted to the same module instance and exact contract version; target runtime generation remains the later host's responsibility.
4. **The transformation boundary is bounded and deterministic.** Static built-in one-step-forward edges, unique IDs, a maximum of 8 steps, 64 MiB payload cap, immutable source bytes and strict source/intermediate/target validators are specified. The in-process allocation limitation of trusted migration functions is explicitly disclosed; no untrusted dynamic code is executed.
5. **Failure behavior is fail-closed.** Checksum mismatch, invalid source, missing/ambiguous path, invalid registry, step failure, invalid output and resource overflow produce typed errors; no success receipt is returned and source bytes remain unchanged.
6. **The report is appropriately limited.** It contains identity/version metadata, ordered migration IDs, sizes and digests, but no payload bytes. It records source runtime generation without inventing a target generation or claiming durable audit persistence.
7. **The vector set is actionable.** RSM-001..025 cover no-op, exact one-step/multi-step golden bytes, repeat determinism, identity/contract mismatches, registry errors, bounded paths, checksum and validators, immutable source, resource caps, revision/generation provenance and report redaction.
8. **The benchmark is reproducible and does not invent an SLA.** Synthetic fixtures, seed, byte generator, step transform, OS/toolchain, warm-up/repetition count, correctness checks and reported latency statistics are frozen. Timing remains informational until real module workloads exist.
9. **Dependency gates are satisfied.** M05-001, M05-002 and M05-003 are accepted/merged. The task does not consume any unaccepted capability.
10. **Current main CI failure is identified rather than hidden.** Rust CI passes; Documentation CI and Repository Backup fail because the Ledger has no active/blocked workstream. The M05-004 branch adds the unique active task/checkpoint pointer; exact branch Documentation CI must confirm the correction.

## 3. Golden fixture recomputation

Exact UTF-8 bytes (no trailing newline) were independently checked using Python hashlib and system sha256sum:

| Schema | Bytes | Length | SHA-256 | Result |
|---|---|---:|---|---|
| v1 | {"count":7,"label":"alpha"} | 27 | 215ffd877263ff17aae89c71699f06f20218087a5763833103f27ff0d57615b4 | PASS |
| v2 | {"label":"alpha","total":7} | 27 | 96d42d1f97edaa1ac32edbe29ff059138367f4c4145f2fe58f1e74c7fb25c408 | PASS |
| v3 | {"label":"alpha","total":7,"status":"ready"} | 44 | 659a53bd4b2e55c4b6a54ce57707be722cd3a088fb88bdfa4266c4e70494c33d | PASS |

The three values and byte lengths match the frozen vector document. The v1→v2 and v2→v3 test-only transforms are deterministic and have explicit IDs.

## 4. Required clarifications frozen before implementation

- Descriptor identifier grammar and maximum lengths are explicit.
- Implementation version is metadata, not a migration path key.
- Exact contract major/minor match is required; no compatibility bridge is implied.
- State-schema ID is stable; only positive state-schema versions advance.
- State revision is preserved; source runtime generation is recorded; target runtime generation is not allocated.
- The 64 MiB limit bounds accepted payloads but does not sandbox an in-process trusted function before it returns.
- The migration API is in-memory only; no persistence write, registry, activation, drain or rollback behavior is included.

## 5. Non-blocking limitations

- This verifier pass uses the same model/runtime because a separate second agent is unavailable. The limitation is explicit and must be considered by the Planning Gate.
- Synthetic counter fixtures do not prove a production neuron/graph/memory module migration. Production migrations require module-specific state DTOs and conformance vectors later.
- No runtime-state migration benchmark has run; it is frozen for implementation and must not be reported as PASS before execution.
- No source implementation has started.

## 6. Final assessment

No blocking planning omission was found in the current M05-004 scope. It creates a narrow, deterministic module-state migration primitive while preserving the distinction between snapshot schema migration and runtime activation. It does not weaken FR-017 or claim live hot-swap.

**Planning Verifier: PASS WITH EXECUTION-INDEPENDENCE LIMITATION.** This verdict authorizes the Planning Gate review only after the exact planning PR head passes Documentation CI. It does not authorize source changes or implementation acceptance.
