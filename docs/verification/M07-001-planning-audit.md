# M07-001 Planning Gate Audit Guide

- Status: DRAFT / PLANNING ONLY
- Task: tasks/M07-001-structural-plasticity-planning.md
- Checkpoint: workstreams/M07-001.md

## 1. Purpose

This guide is for read-only verification of the proposed M07 structural-plasticity contract. It does not authorize source implementation. The Planning Gate may accept only when every M07 roadmap requirement maps to a frozen decision, vector and future implementation test.

## 2. Required review inputs

1. 19_MILESTONE_EXECUTION_SPEC.md §M07.
2. 23_REQUIREMENTS_TRACEABILITY_MATRIX.md FR-006 and FTS-003, plus relevant NFR rows.
3. docs/decisions/ADR-015-sparse-graph-and-event-semantics.md.
4. docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md and ADR-019.
5. M06-001..003 ADRs, tests and public interfaces.
6. src/graph/sparse.rs, src/graph/ids.rs, src/graph/snapshot.rs, and src/persistence/snapshot.rs.

## 3. Planning acceptance checklist

- [ ] Candidate evidence API, provenance, time window, decay, threshold, expiry and contradictory evidence are specified.
- [ ] Single co-activation cannot create a permanent edge; negative controls and false-connection denominator are frozen.
- [ ] Edge polarity, initial weight, delay, duplicate handling and cooldown are specified.
- [ ] Global, per-neuron and regional budget ownership is explicit; region membership is not assumed.
- [ ] Pruning score, grace period, hysteresis, protection and deterministic tie-break are specified.
- [ ] Structural command ordering, complete preflight, allocator handling, atomicity and rollback are specified.
- [ ] Pending-event cancellation and active-continuation commit boundary preserve ADR-015 semantics.
- [ ] Bounded candidate state and bounded structural audit schema are specified.
- [ ] Snapshot schema evolution and explicit v1→v2→v3→v4 migration are specified without changing historical v1 bytes.
- [ ] 100,000-update stress definition, 20 replay topology hashes and cross-platform determinism are operationalized.
- [ ] Every FR-006/FTS-003 criterion maps to named vectors/tests.
- [ ] Neuron ceilings are covered at global and regional levels over a fixed population; region mapping completeness and stale mapping behavior are testable.
- [ ] Self-loop and cycle policies preserve M03 compatibility by explicit defaults; any rejection traversal has a deterministic work budget.
- [ ] STDP trace cleanup on pruning, zero-trace initialization on growth, historical M06 event-log retention and generation reuse are specified.
- [ ] Structural commit is blocked/retryable while activation continuation leases are outstanding.
- [ ] Growth/potentiation/depression/pruning counts have reason codes and do not duplicate M06 weight-event records.
- [ ] NFR-007 trace completeness: structural events include policy/source provenance, graph revision, monotonic sequence, step, affected IDs, reason codes and cancellation counts; bounded export/replay is deterministic.
- [ ] Snapshot v4 resource ceilings include candidate/evidence and structural audit arrays, with preflight before allocation.
- [ ] Multi-edge pruning scans pending events once per batch, preserves unrelated events, emits stable cancellation records and keeps cancellation memory bounded.
- [ ] Graph mutation revision increments exactly once on successful batch commit and remains unchanged on rejection.
- [ ] Enabled STDP trace-ID set matches live synapses after topology change and snapshot/restore; disabled/re-enabled behavior is explicit.
- [ ] An immediate snapshot after growth, before the next STDP call, restores with the exact live trace-ID set and zero trace for the new synapse.
- [ ] Candidate/evidence/region-map state is bound to graph identity; coincident IDs from another graph are rejected and snapshot restore rebinds safely.
- [ ] Planning Verifier and Planning Gate report all limitations and exact-head CI evidence.

## 4. Exit

Planning Gate remains NOT ACCEPTED until all checklist items have frozen evidence and the exact planning PR head passes Documentation and Rust CI on Ubuntu and Windows. No Owner manual test is needed for this planning-only review.
