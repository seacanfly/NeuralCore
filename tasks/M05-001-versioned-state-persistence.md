# M05-001 — Versioned State Snapshot and Restore

- Milestone: M05 — Persistence, Snapshot, Recovery and Migration
- Status: ACCEPTED / MERGED — M05-001 task Gate accepted and PR #50 merged as 19221969a951dd88eefa6fd8519a6b1228259350. Post-merge Documentation CI, Rust CI and Repository Backup all passed. M05 overall remains IN_PROGRESS because M05-002/003/004 are not implemented.
- Requirements: FR-013; FR-017 foundation; NFR-002; NFR-005; NFR-006; NFR-008
- Dependencies: M02-001 LIF dynamics; M03-001 sparse graph/event propagation; M04-001 accepted selective activation
- Parent: `06_ROADMAP_AND_ACCEPTANCE.md`; `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`

## 1. Objective

Define and implement a portable, versioned snapshot of a NeuralCore simulation state that can be validated and restored into a fresh in-memory state without changing a live graph on partial failure. M05 establishes the persistence foundation needed by later runtime-module migration; it does not implement live host switching.

## 2. M05 work breakdown

### M05-001 — Snapshot model and in-memory round trip (first implementation slice)

- Define a versioned snapshot envelope with a fixed magic value, format/schema versions, payload length and SHA-256 payload checksum.
- Use a platform-neutral, deterministic payload representation. The planning decision selects UTF-8 JSON with ordered arrays/records; the exact wire header is frozen in ADR-017 and the reference fixture.
- Snapshot and restore the authoritative `SparseGraph` state:
  - current simulation step and next event ID;
  - live neuron IDs and last-spike steps;
  - live synapse IDs, endpoints, polarity, weight and delay;
  - pending scheduled events, preserving event IDs and all delivery/provenance fields;
  - neuron and synapse slot allocator generations, occupied/retired flags and free-list order.
- Rebuild derived adjacency, edge index, pending-event counters from validated authoritative records; do not serialize redundant indexes.
- Snapshot and restore supported `LifNeuron` parameters and dynamic state keyed by `NeuronId`.
- Reject malformed IDs, duplicate entities, stale references, invalid allocator state, invalid event references/order, non-finite values, invalid LIF parameters/state, unknown schema and payload bounds before exposing restored state.
- Preserve pending graph events. Do not serialize raw pointers, graph identity, mutation revision, Arc identity, active M04 continuation, locks or OS-specific paths.
- Add an active-continuation lease guard so snapshot capture fails while an M04 `ActivationContinuation` is outstanding. A snapshot is taken at a completed/quiescent activation boundary; pending graph events are still representable.
- Construct the entire restored graph/model set off to the side and return it only after all validation succeeds.

### M05-002 — Atomic two-slot persistence and recovery

- Implement two generation slots. Write to the inactive slot; keep the previously valid slot untouched until the new slot is committed.
- Write a same-directory temporary file, sync its contents, then perform platform-specific atomic replacement:
  - Linux: same-filesystem rename followed by parent-directory sync.
  - Windows: `MoveFileExW` with replace-existing and write-through flags after the temporary file is flushed.
- Load both slots, validate each independently, choose the highest valid generation, and report fallback if the newest slot is corrupt.
- Fault-inject failure before write completion, after file sync, before replacement, after replacement and before durability confirmation. Recovery must yield the old or new complete snapshot, never a partial snapshot.
- Retain two valid generations. Cleanup must never remove the only known-good generation.

### M05-003 — Schema migration and rollback

- Introduce a migration registry keyed by explicit schema version.
- Migrate in memory, validate the migrated state, then commit to the inactive slot; preserve the old slot until the new schema is durably committed.
- Unknown future versions fail closed; missing migration paths do not guess.
- Include golden fixtures for each supported schema and tests for migration success, migration failure, rollback and old-snapshot preservation.

### M05-004 — Future runtime migration foundation

- Define a model-state migration contract usable by later module registry/runtime host work.
- Prove migration of a state payload without restarting a host only when M13/M14 runtime integration exists.
- M05 does not implement H0–H2 live module switching, host lifecycle, drain orchestration or hot-swap itself.

## 3. Snapshot consistency contract

- The caller must stop mutating the simulation while capturing a snapshot.
- No active M04 `ActivationContinuation` may exist. The graph's continuation lease guard enforces this precondition.
- Pending graph events are part of the authoritative snapshot and must be restored in deterministic order.
- M04 continuation objects and their partial activation report/trace are in-memory only. A suspended activation episode must be completed or explicitly abandoned before snapshot capture.
- Restore always creates a new graph identity and resets in-memory mutation revision; stale pre-restore continuations cannot be applied to the restored graph.
- A failed decode, validation, migration or restore returns an error and never partially mutates an existing live graph.

## 4. Format and resource limits

- Envelope: magic `NCORE\0SNAP`, format version, schema version, payload byte length, SHA-256 digest, then UTF-8 JSON payload.
- Payload records use explicit numeric slot/generation fields and sorted arrays; no platform-sized `usize`, pointers or native-endian raw structs.
- Hard resource ceilings (callers may lower limits, never raise them): payload 512 MiB; neurons 10,000,000; synapses 100,000,000; pending events 100,000,000; LIF models 10,000,000. Encode and decode enforce these ceilings before large allocations.
- Reject trailing bytes, length mismatch, checksum mismatch, unknown mandatory fields/version and unsupported model descriptors.
- SHA-256 provides corruption detection, not authenticity or protection against a maliciously replaced file.

## 5. Acceptance criteria

- [ ] A deterministic fixture round-trips graph IDs/generations, allocator free-list order, synapses, pending events, step counters and LIF parameters/state.
- [ ] Restored graph produces the same subsequent event delivery order and graph/model state as uninterrupted execution.
- [ ] A snapshot request with an outstanding M04 continuation is rejected; dropping/completing it allows capture.
- [ ] Corrupt magic, unsupported version, truncated header/payload, length mismatch, checksum mismatch, trailing bytes and invalid references are rejected with typed errors.
- [ ] Allocator inconsistencies, duplicate IDs/edges/events, stale references, invalid weights/delays and non-finite model values are rejected before restore.
- [ ] Restore failure does not mutate the destination/live state.
- [ ] Atomic two-slot save recovers either the old or new complete generation under every injected failure point; never a partial snapshot.
- [ ] Corrupt newest slot falls back to the previous valid slot and reports the recovery decision; both corrupt slots fail closed.
- [ ] Schema migration success, unknown future version, missing migration, migration failure and rollback are tested against frozen fixtures.
- [ ] Windows 2025 and Ubuntu 24.04 clean-checkout CI, tests, demo and persistence benchmark pass.
- [ ] Verifier and the final M05 implementation Gate pass before the complete M05 milestone is marked ACCEPTED.

## 6. Explicit exclusions

- No persistence of M04 `ActivationContinuation` or partial activation trace.
- No plasticity, STDP, Hebbian learning, synapse growth/pruning, concepts, recall, prediction or replay state; later milestones add their own snapshot extensions.
- No database, cloud storage, network replication, encryption, authentication or multi-writer distributed coordination.
- No H0–H2 runtime module switching or host restart avoidance implementation.
- No silent schema downgrade or lossy migration.

## 7. Verification plan

- M05-001: golden snapshot fixture, deterministic encode/decode, graph/model round-trip, malformed input and continuation lease tests.
- M05-002: two-slot save/load, file-sync/rename/directory-sync fault injection, old/new generation recovery and Windows/Linux matrix.
- M05-003: golden schema migration fixtures, migration chain validation, rollback and old-slot preservation.
- M05-004: contract-level state migration tests only; runtime no-host-restart proof is deferred to M13/M14.
- Every command, expected output and exact commit will be recorded in a self-contained M05 verification guide before implementation acceptance.


## 8. Current implementation checkpoint — 2026-12-21

Implemented in the M05-001 branch and merged by PR #50 at 19221969a951dd88eefa6fd8519a6b1228259350. Post-merge Documentation CI #50754702903, Rust CI #50754703040 (100 tests per OS) and Repository Backup #50754702923 all passed. The separate read-only Verifier passed and the M05-001 task Implementation Gate is ACCEPTED:
- Versioned envelope and bounded deterministic JSON payload encoder/decoder.
- SHA-256 checksum, magic/version/generation/length validation and typed errors.
- SparseGraph authoritative state capture/restore, allocator generation/free-list validation, pending-event preservation, derived-index rebuild and new graph identity.
- LIF model parameter/state capture and domain-validated restore.
- RAII continuation lease prevents capture while M04 ActivationContinuation is outstanding.
- Seven integration tests plus focused unit tests for round-trip, event continuation, corruption, resource limits (including allocator slot history before encode allocation), allocator fidelity, graph references, identity reset, model validation, rejection of stale pre-restore continuations without mutating the restored graph, and exact subsequent LIF model-state equality after applying the same delivered events to original and restored executions.
- Cargo.lock generated with serde, serde_json and sha2; the temporary lockfile workflow was removed from the final candidate branch.
- Verification guide: docs/verification/M05-001-versioned-snapshot.md, pinned to source/test revision `7e73936f2cd9778527bb16872a6d35c7662d8eb1`.
- Golden reference fixture: payload SHA-256 `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`, 2,660-byte payload / 2,722-byte envelope.
- Exact-head CI: Documentation #50753403855 and Rust #50753403874 PASS on Windows and Ubuntu; 100 tests passed on each platform.
- Implementation report: `docs/verification/M05-001-implementation-report-2026-12-21.md`.
- AI Verifier: PASS — `docs/gates/M05-001_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md` (separate read-only fallback; no second-model runtime available, disclosed).
- AI Gate Manager: ACCEPTED for M05-001 only — `docs/gates/M05-001_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md`; PR #50 merged at 19221969a951dd88eefa6fd8519a6b1228259350.

Implemented in this slice: an informational in-memory snapshot benchmark (`benches/persistence_snapshot_baseline.rs`) with CI smoke execution. Not yet implemented: atomic disk writes/two-slot recovery (M05-002), schema migration (M05-003), runtime migration integration (M05-004), disk-persistence benchmarks, final M05 Gate.
