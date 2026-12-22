# M05-003 — Schema Migration Verification and Operations

- Status: M05-003 implementation operations and verification reference; acceptance recorded in docs/gates/M05-003_IMPLEMENTATION_GATE_REVIEW_2026-12-22.md.
- Scope: deterministic schema-v1 to schema-v2 snapshot migration (M05-003).
- Out of scope: live runtime/module hot-swap (M05-004), kernel crash and physical power-loss guarantees.
- Canonical task: `tasks/M05-003-versioned-schema-migration.md`
- Frozen vectors: `docs/benchmarks/M05-003-schema-migration-vectors.md`
- ADR: `docs/decisions/ADR-019-versioned-snapshot-schema-migration.md`

## 1. Safety model and operator expectations

1. Loading a v1 snapshot is read-only. A normal load must not silently rewrite persisted bytes.
2. Migration is explicit. The caller invokes the store migration operation; it is not an implicit side effect of load.
3. The migration path is deterministic and bounded by the static registry. Unsupported/future schemas and invalid paths fail closed.
4. The destination is written through the existing two-slot durable-store protocol. The original source slot is retained; migration does not overwrite the only known-good source before the replacement is published.
5. A failure before publish must leave the source generation byte-for-byte intact. A failure after replacement but before durability confirmation is an uncertain commit, not a rollback guarantee. Inspect/reopen the store and report the selected generation; do not claim that the new generation was rolled back.
6. Process-crash tests do not establish kernel-crash or physical power-loss behavior. SHA-256 fingerprints establish byte identity, not authenticity.

## 2. Local verification commands

Run from the repository root with the pinned Rust toolchain recorded by the repository:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features --locked
cargo doc --workspace --no-deps --locked
cargo bench --bench persistence_migration_baseline --locked
```

The migration benchmark is informational and has no pass/fail latency threshold. It runs deterministic 1k- and 10k-neuron ring fixtures, five warm-ups and 100 measured codec migrations per fixture. It verifies every migrated byte vector against the canonical current-schema encoding and reports median/p95 migration time and peak working set. Durable file/flush costs are measured separately by `persistence_store_baseline`.

## 3. CI verification record

Exact PR-head run:

- Latest exact-head implementation/test commit: `1acdf78773fdec7aa8f3ea5121eb9668b3e77d8c`
- Rust CI: [51082912125](https://github.com/seacanfly/NeuralCore/actions/runs/51082912125) — PASS
- Documentation CI: [51082912202](https://github.com/seacanfly/NeuralCore/actions/runs/51082912202) — PASS
- Rust CI matrix: `ubuntu-24.04` and `windows-2025`, both PASS.
- Both matrix jobs completed format check, workspace compilation, Clippy (including all-features), unit/integration tests, documentation build, CLI/demo smoke tests, snapshot benchmark, migration benchmark and durable-store benchmark.

### Dedicated migration benchmark observations

Toolchain on both runners: Rust/Cargo 1.100.1. Measurements are runner-specific and informational; do not treat them as production service-level guarantees.

| Runner | Fixture | Source → target bytes | Median | p95 | Peak working set |
|---|---:|---:|---:|---:|---:|
| Ubuntu 24.04, Xeon Platinum 8573C | 1k neurons | 713,936 → 751,938 | 14,600 µs | 16,351 µs | 8,323,072 B |
| Ubuntu 24.04, Xeon Platinum 8573C | 10k neurons | 7,184,937 → 7,564,939 | 157,546 µs | 160,332 µs | 59,752,448 B |
| Windows 2025, Xeon Platinum 8370C | 1k neurons | 713,936 → 751,938 | 17,680 µs | 19,325 µs | 12,201,984 B |
| Windows 2025, Xeon Platinum 8370C | 10k neurons | 7,184,937 → 7,564,939 | 174,380 µs | 183,087 µs | 65,839,104 B |

Each row used five warm-up cycles and 100 measured cycles. The benchmark isolates codec migration; it excludes durable slot replacement, filesystem flush and lock acquisition. See the exact workflow logs for raw environment and run output.

## 3.1 Latest regression added after the recorded CI

The subsequent MIG-016 test commit `86075a0ffb730366ad12c2897347b64ee80f39fe` strengthens pre-publish failure coverage: both snapshot slots are populated with valid generations before each injected temp-create/write/partial-write/file-sync/cleanup/replace failure, and the test asserts both original byte vectors remain unchanged and the newest source remains loadable. This strengthening passed the exact-head Rust/Docs CI recorded above.

## 3.2 Merge and post-merge verification

- Implementation PR #58 merged via squash at main commit 03423b5b425bb45f88c4110fab89053b10921fb0.
- Final exact-head Rust CI #51085507567 and Documentation CI #51085507551 PASS on reviewed head 8a2d5cf5461f999e9defa4d01df54bc961264d3c.
- Post-merge Rust CI #51086421879 and Documentation CI #51086421893 PASS on main merge commit 03423b5b425bb45f88c4110fab89053b10921fb0.
- Repository Backup #51086421858 PASS; artifact 17556709657 (901,562 bytes) was created, verified and restored.
- AI Implementation Verifier PASS and Implementation Gate ACCEPTED; the verifier report discloses that no separate second-agent runtime was available.

## 4. Migration and failure-case test inventory

The current implementation tests include:

- v1 golden input and frozen v2 output fingerprints.
- v1 migration restores the same semantic graph/configuration/model state.
- v2 migration is idempotent and does not rewrite bytes.
- Empty-network migration and deterministic repeated migration.
- Target-schema payload-limit enforcement and invalid migration-output rejection.
- Static registry validation: missing/duplicate/non-monotonic/skipped edges, invalid IDs and maximum chain length.
- Store migration preserving the source slot, read-only v1 load, newest-generation selection, already-current no-op and busy-store behavior.
- Pre-publish failure injection, post-replace durability uncertainty and process-crash recovery boundaries.
- Windows replacement-failure preservation.
- Frozen 100-fixture restore/continue equivalence coverage for the migration path.

The list above describes tests present in the source tree at the recorded exact-head CI run. Later test additions are called out explicitly below. It does not mean every MIG-001..MIG-023 vector has an individually materialized, separately named fixture. The vector manifest §9 is the authoritative implementation-side MIG-001..MIG-023 test map; independent verification and Gate acceptance remain separate.

## 5. Owner acceptance checklist

Before implementation acceptance:

- [x] Re-fetch live main, implementation branch, PR #58 and exact-head workflow runs.
- [x] Verify the Task Brief, ADR, vector catalog, workstream checkpoint, feature catalog and project ledger agree on status and commit SHA.
- [x] MIG-001..MIG-023 implementation-side vector-to-test mapping recorded in the vector manifest; independent verification remains separate.
- [x] Read-only Implementation Verifier reviewed generation overflow, durability uncertainty and the M05-002 failure-boundary matrix; see docs/gates/M05-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-22.md.
- [x] Read-only Implementation Verifier PASS recorded; limitation: same assistant execution environment, no separate second-agent runtime available.
- [x] Implementation Gate ACCEPTED recorded in docs/gates/M05-003_IMPLEMENTATION_GATE_REVIEW_2026-12-22.md, subject to final exact-head CI after the decision-doc commit.
- [x] PR #58 merged only after Implementation Verifier PASS, Gate ACCEPTED and final exact-head CI PASS; post-merge CI and backup PASS.

## 6. Reproduction and reporting template

Record at minimum:

- Commit SHA and workflow run IDs.
- OS/runner, architecture, CPU model and Rust/Cargo versions.
- Exact command, exit code and pass/fail result.
- For benchmarks: fixture size, warm-up count, measured cycles, source/target bytes, median/p95 and peak working set.
- For migration failures: source slot/generation fingerprint before and after, error classification, whether publish occurred, and whether durability confirmation is certain or uncertain.
- Do not report a process-crash test as proof of physical power-loss safety.
