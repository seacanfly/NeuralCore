# Workstream Checkpoint — M07-Planning

> 唯一持久化執行檢查點。功能狀態只在 `docs/FEATURE_VERIFICATION_CATALOG.md` 維護。

## Current authoritative status

- Task ID: M07-Planning.
- Execution status: ACTIVE — structural-plasticity planning only; production implementation is NOT AUTHORIZED.
- Task Brief: `tasks/M07-structural-plasticity-planning.md`.
- Unique checkpoint: `workstreams/M07-Planning.md`.
- Baseline main observed before PR #74: `5f44e1b68ef651188bcf3da5c49b98db6e22f622`; re-fetch live refs before the next operation.
- Current documentation handoff PR: #74, `docs/M06-003-closeout-M07-handoff`; PR #74 exists to synchronize M06 closeout and establish the M07 planning checkpoint.
- M06-003 is COMPLETE / ACCEPTED / MERGED at `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`; post-merge Rust #51596954605, Docs #51596954513, Backup #51596954584 PASS; artifact 17773270655 independently verified and restored.
- FR-005 fixed-topology plasticity is ACCEPTED. FR-006 structural formation/pruning remains PLANNED / M07.
- No M07 source implementation is authorized until the M07 Planning Gate is ACCEPTED and a separate implementation task is opened.
- Owner local clone/worktree remains UNKNOWN.

## 1. Goal and scope

Plan deterministic, bounded, auditable structural plasticity: automatic directed synapse formation and pruning while preserving M03 generation-safe IDs, sparse graph invariants and event semantics; M05 persistence; and M06 learning-state compatibility.

This checkpoint covers planning, investigation, ADRs, frozen vectors, benchmark design, verification guide, Verifier and Planning Gate only. No production code changes are allowed.

## 2. Baseline contracts to inspect

- FR-006: `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`.
- M03 graph identity/event contract: `docs/decisions/ADR-015-sparse-graph-and-event-semantics.md`.
- M03 implementation: `src/graph/sparse.rs`, `src/graph/ids.rs`, `src/graph/snapshot.rs`, `src/domain/graph.rs`.
- M03 vectors and task: `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md`, `tasks/M03-001-sparse-graph-and-event-propagation.md`.
- M05 snapshot codec/store and schema migration: inspect live tree and current main before deciding persistence.
- M06 structural boundary and state: `src/plasticity/**`, `tests/plasticity_coordinator.rs`, `tests/snapshot_plasticity.rs`, accepted ADR-023 and M06-003 Task Brief.
- Governance: `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`, `docs/AI_INTERRUPTION_RECOVERY.md`.

## 3. Initial technical observations (not frozen decisions)

- M03 already exposes single-edge add/update/remove operations, unique directed-pair indexing, generation-safe SynapseId allocation and pending-event cancellation when an edge is removed.
- M03 allocator increments generation on release and retires a slot at `u32::MAX`; this behavior must remain invariant under structural batches.
- M03 graph snapshot includes live synapses, pending events and allocator free/retired state. Structural evidence/candidate queues would need an explicit persistence decision.
- M06 is fixed-topology by design. Its STDP trace maps and coordinator state may refer to SynapseIds; removal/reuse must not allow stale traces to affect a new edge occupying the same slot with a newer generation.
- M06's bounded FIFO learning-event log is lossy by design and must not silently become the authoritative structural-evidence source.
- These are investigation prompts, not approved API or algorithm decisions.

## 4. Required planning questions

1. Which evidence source drives edge formation and pruning, and how is its bias/retention behavior bounded?
2. How are candidate directed pairs generated sparsely without dense (V^2) scans or unbounded queues?
3. What are formation thresholds, initial parameters, eligibility windows and duplicate semantics?
4. What are prune criteria, protected-edge rules, grace periods and hysteresis?
5. What are global/per-neuron capacities and deterministic per-step work budgets?
6. What is the atomic transaction boundary for a multi-edge batch, including ID allocation, rollback and event cancellation?
7. At which simulation boundary does structural mutation occur relative to M06 rules and event delivery?
8. How are STDP traces/coordinator state reconciled with removed and reused SynapseIds?
9. What structural evidence must survive snapshot/restore, and how are historical snapshot schemas migrated?
10. Which deterministic vectors and benchmarks prove correctness, safety, replay and sparse scaling?

## 5. Planning outputs

- ADR(s) for evidence, candidate generation, formation/pruning, deterministic batch semantics and persistence.
- Frozen `SP-001..` reference vectors with canonical test mapping.
- Frozen benchmark spec with deterministic fixture generation, workload sizes, metrics, hashes and bounded complexity/memory claims.
- FR-006 traceability mapping and compatibility analysis for M03/M05/M06.
- Self-contained planning verification guide.
- Read-only Planning Verifier report and Planning Gate review.
- Exact-head Rust/Documentation CI on Ubuntu and Windows, then post-merge CI/backup verification.

## 6. Current progress

- [x] Re-fetched current main/PR context and confirmed M06-003 closeout evidence.
- [x] Inspected FR-006, M03 ADR/API/allocator/snapshot structures, and M06 coordinator entry points.
- [ ] Inspect complete M05 codec/store migration and all M06 trace lifecycle paths.
- [ ] Complete evidence/candidate/formation/pruning/capacity/atomicity/persistence design investigation.
- [ ] Draft ADR(s), SP reference vectors, benchmark spec and verification guide.
- [ ] Run read-only Planning Verifier and resolve findings.
- [ ] Pass exact-head Documentation CI and Rust CI on Ubuntu/Windows.
- [ ] Obtain accepted M07 Planning Gate; until then no implementation.

## 7. Risks and constraints

- Structural mutation may invalidate pending deliveries and per-synapse M06 traces.
- A dense candidate search can turn a sparse graph into quadratic work or memory.
- Greedy pruning and growth can oscillate without hysteresis and grace periods.
- Partial multi-edge mutation can leave graph, allocator, pending-event queue and learning state inconsistent.
- Persistence changes can break M05/M06 historical snapshots if versioned migration is not explicit.
- Random candidate selection can break cross-platform replay unless its seed/state and ordering are fully specified.

## 8. Next safe action

Continue read-only inspection of M05 persistence and M06 trace cleanup on the live main commit after PR #74 merges. Then complete the planning investigation and propose frozen decisions. No production source edits.
