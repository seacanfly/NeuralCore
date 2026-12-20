# CP-M04-001-002 — Enforce continuation integrity across suspension and resume

- Task: M04-001
- Status: IMPLEMENTED AND VERIFIED by exact-head Windows/Ubuntu CI and M04 Verifier
- Date: 2026-12-21
- Scope: continuation safety hardening; no activation algorithm or scoring change
- Related: ADR-016 §7 and §10; `tasks/M04-001-sparse-activation.md`

## 1. Problem

ADR-016 requires the caller not to mutate the graph or region assignments between continuation suspension and resume. The existing continuation checks graph instance identity and region-map object identity, but object identity alone does not detect in-place mutation of either object. A caller can add/remove/update graph entities or change a touched neuron's region while retaining the same object, and resume would otherwise continue against changed inputs.

## 2. Decision

1. Add an internal monotonic graph mutation revision to `SparseGraph`. Advance it after each successful state-changing graph operation: neuron/synapse add, update or removal, spike scheduling, and step draining.
2. Capture the graph revision in `ActivationContinuation` at every successful engine mutation and at suspension/failure boundaries.
3. Reject resume with a dedicated `ContinuationGraphModified` error when the same graph instance has changed since the continuation's last engine-owned mutation.
4. Preserve the existing region-map identity requirement and additionally snapshot only the `RegionId` assignments for seeds/candidates actually touched by the episode. On resume, reject if any touched assignment differs. Do not scan or clone the full external region map.
5. Keep the continuation single-use, in-memory and bound to the original graph and region-map objects. The caller must still avoid concurrent/external mutation; the revision check makes sequential mutation detectable.
6. Keep M04 activation outputs, scheduling, scoring, ordering, budgets and frozen reference vectors unchanged.

## 3. Acceptance tests

- A suspended continuation rejects after the same graph instance receives a successful graph mutation (including a synapse update/add/remove).
- A suspended continuation rejects after a previously touched neuron's region assignment is changed in the same region-map object.
- An unchanged graph and region map still resume to a report identical to uninterrupted execution.
- Failed/invalid graph operations do not create false-positive revision changes.
- Existing M00–M03 and M04 tests, demo, benchmark, Windows/Ubuntu CI remain green.

## 4. Compatibility and performance

- No public M03 graph behavior changes; the revision accessor is crate-private.
- No new dependencies, serialization format, algorithm or public API.
- Revision increments are O(1) and do not enumerate graph nodes or adjacency.
- Region assignment snapshots are limited to touched episode nodes; resume validation cost is proportional to the active episode, not the full region map.
- M05 persistence remains out of scope; continuations remain non-serializable.

## 5. Rollback

Revert the scoped continuation-integrity commit(s). The existing activation behavior and M03 event scheduler semantics remain unchanged; only mutation-detection protection is removed.


## Implementation refinement

The graph mutation-revision portion remains implemented as approved. The initial touched-region snapshot approach was superseded before acceptance by CP-M04-001-003: it could not detect a changed assignment for a future candidate not yet touched at suspension. The current implementation uses an immutable shared `RegionAssignments` handle, retained by the continuation and checked by allocation identity. This preserves O(1) resume validation without scanning the full map.
