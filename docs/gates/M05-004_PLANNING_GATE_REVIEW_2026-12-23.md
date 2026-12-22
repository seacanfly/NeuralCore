# M05-004 Planning Gate Review — Runtime Module State Migration Foundation

- Date: 2026-12-23
- Task: M05-004
- Repository: seacanfly/NeuralCore
- Base main: d3ea813d9a7003e329cf86d30c532c871f5ad775
- Planning branch: plan/M05-004-runtime-state-migration
- Task Brief: tasks/M05-004-runtime-state-migration-foundation.md
- ADR-020: docs/decisions/ADR-020-runtime-module-state-migration.md — ACCEPTED
- Frozen vectors: docs/benchmarks/M05-004-runtime-state-migration-vectors.md v0.1.0
- Benchmark specification: docs/benchmarks/M05-004-runtime-state-migration-benchmark.md v0.1.0
- Planning Verifier: docs/gates/M05-004_PLANNING_VERIFIER_REVIEW_2026-12-23.md — PASS WITH EXECUTION-INDEPENDENCE LIMITATION
- Decision: **PLANNING GATE ACCEPTED** (planning scope only).
- Planning PR: #60 — https://github.com/seacanfly/NeuralCore/pull/60 (Draft at time of Gate decision).
- Reviewed planning head: 03e17c8452be14df8679b90d485a89344a97b5a0.
- Exact-head Documentation CI #51109648786: PASS (Windows and Ubuntu).
- Exact-head Rust CI #51109648804: PASS (Ubuntu 24.04 and Windows 2025).

## 1. Dependency Gate

- M05-001 SnapshotCodec v1: ACCEPTED / MERGED.
- M05-002 Atomic Two-Slot Store: ACCEPTED / MERGED.
- M05-003 Versioned Snapshot Schema Migration: ACCEPTED / MERGED.
- Required dependencies are satisfied.

## 2. Scope reviewed

M05-004 proposes a pure in-memory, module-scoped state-schema migration primitive. It does not implement a module registry, plugin loading, runtime routing, atomic activation, drain, live rollback or host restart orchestration. M05-003 snapshot-envelope migration remains unchanged. No M05-001/002/003 persistence bytes, schema versions or golden fingerprints are changed.

## 3. Frozen planning decisions

- A module-state package has stable module and instance IDs, implementation version, exact contract ID/major/minor, stable state-schema ID/version, logical state revision, source runtime generation, payload bytes and SHA-256.
- Migration is same-module, same-instance, same-contract and same-state-schema-lineage only.
- Only one-version-forward static migration edges are permitted; maximum path length is 8.
- Each source/intermediate/target state is checked by a strict deterministic validator.
- Maximum payload is 64 MiB; callers may lower but never raise the hard limit.
- Source state is immutable; migration is pure and produces a payload-free metadata/hash receipt.
- Target runtime generation is not assigned by this primitive.
- The benchmark has deterministic synthetic fixtures and informational latency metrics; no unsupported SLA is claimed.

## 4. Planning acceptance checklist

- [x] M05-001/002/003 dependency Gates accepted.
- [x] Task Brief separates snapshot schema migration from module state-schema migration and later runtime activation.
- [x] ADR-020 records alternatives, selected scope, invariants, risks and revisit conditions.
- [x] RSM-001..025 test vectors are defined.
- [x] Golden fixture lengths and SHA-256 values were independently cross-checked by Python hashlib and system sha256sum.
- [x] Benchmark fixture generator, seed, migration transform, OS matrix and statistics are specified.
- [x] Read-only Planning Verifier PASS; same-model/no-second-agent limitation explicitly disclosed.
- [x] Exact-head Documentation CI #51109648786 PASS on 03e17c8452be14df8679b90d485a89344a97b5a0.
- [x] Exact-head Rust CI #51109648804 PASS on the same planning head (additional confidence; planning Gate requires Docs CI).
- [x] AI Planning Gate Manager decision recorded as ACCEPTED with the same-model/no-second-agent limitation explicitly considered.

## 5. Known limitations and non-claims

- No independent second-agent runtime was available; the verifier is a separate read-only pass by the same model/runtime. The Gate must consider this limitation.
- Synthetic counter fixtures do not establish a production neuron, graph, memory or encoder migration contract.
- No source implementation or runtime migration benchmark has run.
- This planning Gate does not accept FR-017, M05-004 implementation or M05 milestone completion.

## 6. Final decision

**PLANNING GATE: ACCEPTED.** The accepted planning scope is the pure in-memory module-state migration primitive described above. This does not accept M05-004 implementation, FR-017 live hot-swap, or the M05 milestone. The verifier execution-independence limitation is accepted as an explicitly disclosed process constraint because a separate second-agent runtime is unavailable; it is not misrepresented as independent second-agent review. Source implementation may begin only after PR #60 is merged and the final exact-head CI for the Gate-decision/checkpoint commits passes.
