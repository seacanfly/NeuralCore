# CP-M04-001-003 — Make continuation region assignments immutable

- Task: M04-001
- Status: IMPLEMENTED AND VERIFIED by exact-head Windows/Ubuntu CI and M04 Verifier
- Date: 2026-12-21
- Scope: M04 pre-acceptance API hardening
- Related: ADR-016 §5 and §7; CP-M04-001-002

## 1. Problem

CP-M04-001-002 detects changes to region assignments already touched by an episode, but a plain borrowed `BTreeMap` can still be mutated in place for a not-yet-reached candidate while the continuation is suspended. That future assignment can then affect resumed execution. Scanning or cloning the entire map to detect this would undermine sparse execution.

## 2. Decision

1. Replace the M04 public `&BTreeMap<NeuronId, RegionId>` input with an immutable, cloneable `RegionAssignments` value backed by `Arc<BTreeMap<NeuronId, RegionId>>`.
2. Expose construction from an owned map and read-only lookup; do not expose in-place mutation.
3. Store a clone of the same `RegionAssignments` handle in `ActivationContinuation`. Resume requires the same shared backing allocation, checked with `Arc::ptr_eq`.
4. A caller that needs different assignments must construct a new value; that value cannot resume the old continuation. Safe Rust prevents in-place mutation of the shared backing map.
5. Remove the per-node assignment snapshot introduced by CP-M04-001-002; the immutable shared map identity enforces the whole-map no-change contract in O(1), without scanning or cloning the map.
6. Keep graph mutation revision checks from CP-M04-001-002.

## 3. Acceptance tests

- An unchanged cloned `RegionAssignments` handle resumes successfully.
- A newly constructed map with changed assignments is rejected even when the changed neuron has not yet been reached before suspension.
- Existing graph mutation, failed graph operation and uninterrupted/resumed equivalence tests pass.
- No full graph or full region-map scan is added.

## 4. Compatibility and performance

- This adjusts only the not-yet-accepted M04 public API; M00–M03 APIs remain unchanged.
- Construction takes ownership of the caller's map; cloning the handle is O(1).
- Region lookup remains O(log R); continuation binding and resume identity validation are O(1).
- No new dependencies, serialization, persistence or activation algorithm changes.

## 5. Rollback

Revert this M04 API adjustment and its tests. Do not restore mutable map semantics without a versioned alternative that preserves continuation integrity.
