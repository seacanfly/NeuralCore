# M05-003 Planning Gate Review — 2026-12-22

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Task: M05-003 Schema Migration Registry and Rollback
- Review date: 2026-12-22
- Baseline main: a5de16cb5c0ace9cda3d275be1445b0339751f2f
- Task branch: docs/M05-002-closeout-sync
- Requirements: FR-013; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008
- Dependencies: M05-001 ACCEPTED/MERGED; M05-002 ACCEPTED/MERGED
- Task Brief: tasks/M05-003-schema-migration-and-rollback.md
- ADR: docs/decisions/ADR-019-schema-migration-registry-and-rollback.md
- Frozen vectors: docs/benchmarks/M05-003-schema-migration-vectors.md v0.2.0
- Independent Planning Verifier: docs/gates/M05-003_PLANNING_VERIFIER_REVIEW_2026-12-22.md

## 1. Scope confirmation

- [x] Work is limited to schema migration registry, v1->v2 migration, explicit store migration and rollback.
- [x] M05-001 v1 format and golden fingerprint are preserved.
- [x] M05-002 two-slot store and platform durability protocol are reused.
- [x] M05-004 runtime migration/hot-swap is excluded.
- [x] No new dependency or external migration framework is proposed.
- [x] No production source implementation has been started under this planning decision.

## 2. Acceptance criteria

| Criterion | Required result | Evidence | Result |
|---|---|---|---|
| Dependency readiness | M05-001 and M05-002 accepted and merged | PR #50 / PR #53; post-merge CI and backup evidence | PASS |
| Schema compatibility | v1 remains readable and byte fingerprint unchanged | ADR-019; M05-SNAP-001 fixture | PASS |
| Target schema | v2 typed tagged DTO and exact field order frozen | ADR-019 §4 | PASS |
| Golden vectors | v1 control and v2 target length/hash recorded and independently reproduced | M05-003 vectors v0.2.0; Planning Verifier §3 | PASS |
| Migration safety | bounded detached transform, strict registry, fail-closed unknown versions | Task Brief §3; ADR-019 §§2-6 | PASS |
| Store atomicity | inactive-slot commit preserves prior valid generation | Task Brief MIG-008..MIG-010; ADR-019 §6 | PASS |
| Rollback | prior state restored as new current-schema generation; no downgrade | Task Brief MIG-012..MIG-013; ADR-019 §6 | PASS |
| Test coverage | MIG-001..MIG-015 and golden tests have exact names/commands | Task Brief §4; vectors §6 | PASS |
| Platform/benchmark plan | Windows 2025 / Ubuntu 24.04; deterministic 1k/10k informational benchmark | Task Brief §4; vectors §5 | PASS |
| Independent verification | read-only Planning Verifier PASS | M05-003 Planning Verifier Review | PASS |

## 3. Test execution boundary

- Planning reference calculation: PASS for v1/v2 expected payload lengths and digests.
- M05-003 Rust unit/integration tests: NOT RUN — no source implementation exists.
- M05-003 disk migration benchmark: NOT RUN — no implementation exists.
- Exact-head CI for this documentation PR: must pass before merge; these checks validate project documentation and existing Rust workspace, not M05-003 implementation behavior.

## 4. Known limitations

- Schema v2's first supported model-state variant is LIF only.
- Migration is forward-only; rollback restores prior network state by re-encoding in the current schema.
- The v2 digest is a frozen expected value and must be reproduced by Rust/Serde tests before implementation Gate acceptance.
- M05-004 runtime module migration remains separate.
- This decision does not accept the overall M05 milestone.

## 5. AI Verifier decision

**PASS** — all planning criteria are met with explicit dependencies, a typed schema target, frozen golden vectors, migration/rollback semantics, test names and commands. See the read-only verifier record.

## 6. AI Gate Manager decision

**ACCEPTED**

Decision: ACCEPTED — unlock M05-003 source implementation only after this Planning Gate record and the associated planning artifacts are merged into main.

Implementation must:
1. Start from the latest live main after this planning PR merges.
2. Create a dedicated branch feat/M05-003-schema-migration.
3. Follow TDD and the frozen MIG-001..MIG-015 matrix.
4. Reproduce both v1 and v2 golden fingerprints exactly.
5. Run exact-head Rust and Documentation CI on Windows 2025 and Ubuntu 24.04.
6. Obtain a separate read-only Implementation Verifier PASS and Implementation Gate ACCEPTED before merging implementation.

No Owner signature is required under the existing delegated AI governance policy. No M05-004 work is unlocked by this decision.

- Decision commit: pending merge of PR #54.
- Date: 2026-12-22.
