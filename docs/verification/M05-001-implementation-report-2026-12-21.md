# M05-001 Implementation Report — 2026-12-21

## 1. Outcome

- **Task:** M05-001 — Versioned in-memory snapshot codec and restore.
- **Result:** M05-001 task Gate ACCEPTED; PR #50 merged at 19221969a951dd88eefa6fd8519a6b1228259350; post-merge Documentation/Rust CI and Repository Backup all PASS.
- **Milestone state:** M05 remains **IN_PROGRESS**. M05-002 atomic disk storage, M05-003 schema migration and M05-004 runtime migration integration are not implemented by this report.
- **Scope boundary:** This slice serializes and restores CoreConfig, SparseGraph and supported LIF model state in memory. It does not claim crash-safe disk persistence.

## 2. Identifiers

| Field | Value |
|---|---|
| Repository | `seacanfly/NeuralCore` |
| PR | #50 |
| Branch | `feat/M05-001-snapshot-roundtrip-ready` |
| Base main SHA | `ea3c6eaf492ad471542caf514de52dd15b5a7a15` |
| Exact source/test baseline | `7e73936f2cd9778527bb16872a6d35c7662d8eb1` |
| Previous durable checkpoint | `7e73936f2cd9778527bb16872a6d35c7662d8eb1` |
| Task Brief | `tasks/M05-001-versioned-state-persistence.md` |
| Verification guide | `docs/verification/M05-001-versioned-snapshot.md` |
| Workstream checkpoint | `workstreams/M05-001.md` |

The report/checkpoint synchronization is documentation-only; the source/test baseline remains the exact SHA above.

## 3. Implemented behavior

- Versioned fixed binary envelope with magic, format version, schema version, generation, payload length and SHA-256.
- Deterministic UTF-8 JSON payload using explicit DTOs rather than serializing live runtime objects.
- SparseGraph authoritative state capture and restore, including neuron/synapse IDs, generations, retired slots, free-list order, pending event IDs, delivery steps, signed currents, current step and next-event ID.
- Rebuild of derived adjacency, incoming/outgoing indexes and event queue structures.
- LIF parameter and dynamic-state capture with domain validation on restore.
- New process-local graph identity and zero mutation revision after restore.
- RAII continuation lease prevents snapshot capture while an M04 ActivationContinuation is outstanding.
- Streaming preflight of JSON collection sizes before typed DTO vectors are materialized.
- Configurable resource limits with non-overridable absolute ceilings.
- Pending events preserve the current and delivery step captured at emission, even if the live synapse is subsequently modified.
- Frozen canonical M05-SNAP-001 fixture with deterministic encoding and exact payload fingerprint.

## 4. Exact changed paths in PR #50

- `.github/workflows/rust-ci.yml`
- `Cargo.lock`
- `Cargo.toml`
- `PROJECT_LEDGER.md`
- `benches/persistence_snapshot_baseline.rs`
- `docs/AI_INTERRUPTION_RECOVERY.md`
- `docs/FEATURE_VERIFICATION_CATALOG.md`
- `docs/benchmarks/M05-001-persistence-reference-vectors.md`
- `docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md`
- `docs/verification/M05-001-versioned-snapshot.md`
- `docs/gates/M05-001_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md`
- `docs/gates/M05-001_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md`
- `scripts/validate_docs.py`
- `src/activation/mod.rs`
- `src/graph/ids.rs`
- `src/graph/mod.rs`
- `src/graph/snapshot.rs`
- `src/graph/sparse.rs`
- `src/lib.rs`
- `src/neuron/lif.rs`
- `src/persistence/mod.rs`
- `src/persistence/snapshot.rs`
- `tasks/M05-001-versioned-state-persistence.md`
- `templates/WORKSTREAM_CHECKPOINT.md`
- `tests/persistence_snapshot.rs`
- `workstreams/M04-001.md`
- `workstreams/M05-001.md`

## 5. Verification evidence

Exact source/test SHA `7e73936f2cd9778527bb16872a6d35c7662d8eb1`:

- Documentation CI #50753403855: **PASS** on Windows 2025 and Ubuntu 24.04.
- Rust CI #50753403874: **PASS** on Windows 2025 and Ubuntu 24.04.
- Workspace test result: **100 tests passed on each platform**.
- Formatting, workspace check, both Clippy modes, documentation build, all-target build, demos and benchmark smoke steps passed on both platforms.
- No local test execution is claimed; the evidence above is from the exact-head GitHub Actions runs.

Commands executed by the CI workflows:

```bash
python scripts/validate_docs.py
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
cargo run --locked -- health ci-smoke
cargo run --example lif_demo --locked
cargo bench --bench lif_baseline --locked
cargo run --example sparse_graph_demo --locked
cargo bench --bench sparse_graph_baseline --locked
cargo run --example sparse_activation_demo --locked
cargo bench --bench sparse_activation_baseline --locked
cargo bench --bench persistence_snapshot_baseline --locked
```

Focused M05 evidence includes seven integration tests and unit tests for the canonical fixture fingerprint, malformed/truncated envelopes, checksum and version rejection, resource preflight, duplicate IDs/edges/events, invalid pending-event references/order, unknown mandatory fields, LIF restore validation, allocator fidelity, active continuation snapshot guard, stale continuation rejection against a restored graph with no target mutation, and original/restored LIF models applying identical delivered events and ending in exact equal states.

## 6. Frozen canonical snapshot fingerprint

- Header: **62 bytes**.
- Payload: **2,660 bytes**.
- Total envelope: **2,722 bytes**.
- Payload SHA-256: `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`.
- Golden test: `graph::sparse::snapshot_tests::canonical_m05_snap_001_fixture_round_trips_with_frozen_digest`.

The digest covers the exact payload bytes, not the header. The test checks byte-identical repeated encoding, bit-exact LIF values, allocator reuse/retirement, pending-event order and next-event ID.

## 7. Informational in-memory snapshot benchmark

The benchmark is an in-memory encode/decode smoke benchmark, not a disk-persistence benchmark. No performance threshold is defined.

| OS / CPU | Neurons / synapses / LIF models | Encoded bytes | Median encode | Median decode | Peak working set |
|---|---:|---:|---:|---:|---:|
| Ubuntu 24.04 / Intel Xeon 6975P-C | 1,000 / 1,000 / 1,000 | 713,928 | 1,992 µs | 2,572 µs | 5,550,080 B |
| Ubuntu 24.04 / Intel Xeon 6975P-C | 10,000 / 10,000 / 10,000 | 7,184,929 | 23,488 µs | 26,387 µs | 29,159,424 B |
| Windows 2025 / AMD EPYC 9V45 96-Core | 1,000 / 1,000 / 1,000 | 713,928 | 3,648 µs | 3,409 µs | 7,933,952 B |
| Windows 2025 / AMD EPYC 9V45 96-Core | 10,000 / 10,000 / 10,000 | 7,184,929 | 32,137 µs | 35,600 µs | 32,460,800 B |

Different runner CPUs mean cross-OS timing comparisons are not controlled performance comparisons. Treat these values as first implementation reference data only.

## 8. Resource and security properties

Absolute ceilings enforced by encode and decode:

| Resource | Maximum |
|---|---:|
| Encoded payload | 512 MiB |
| Neurons | 10,000,000 |
| Synapses | 100,000,000 |
| Pending events | 100,000,000 |
| LIF models | 10,000,000 |

SHA-256 provides corruption detection, not authenticity or protection against a malicious party able to rewrite both payload and digest. No external provider credentials or network endpoints are used by M05-001.

## 9. Verifier and task Gate

- The separate read-only Verifier pass checked the frozen M05-001 Task Brief/ADR, complete source/test baseline, exact CI jobs and logs, canonical fixture fingerprint, allocator and event invariants, LIF restore validation, continuation lease behavior, bounded encode/decode paths and the updated allocator-slot encode preflight regression.
- Verifier result: PASS for M05-001 only. No mandatory M05-001 criterion remains untested or failing.
- Limitation: no separate second-model/agent runtime is available. The review was performed as a distinct read-only pass by the same assistant, consistent with the disclosed M00/M04 fallback precedent; it is not represented as an external provider review.
- AI Gate Manager result: ACCEPTED for the M05-001 task slice only. PR #50 remains open pending final documentation-sync CI and merge.

## 10. Deferred work and limitations

- No disk writes, atomic rename/fsync, two-slot storage or crash recovery; these belong to M05-002.
- No schema migration framework or old-version migration fixtures; these belong to M05-003.
- No runtime migration integration; this belongs to M05-004.
- No disk-store benchmark or filesystem fault-injection campaign in this slice.
- No post-merge main-branch CI has run because PR #50 remains open.
- Independent read-only Verifier: PASS — see docs/gates/M05-001_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md.
- M05-001 task Implementation Gate: ACCEPTED — see docs/gates/M05-001_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md.

## 11. Process notes

- The canonical golden test was first run with a deliberate `TODO` expected fingerprint. Its expected failure yielded the actual digest and payload length; the value was then frozen and the exact source/test head passed on both platforms.
- The pending-event schedule-time semantics regression test was added with its production fix; a separate pre-fix RED CI run was not captured. The allocator-slot encode-preflight regression was also added with its implementation fix in one commit; no separate pre-fix RED run is claimed. These are recorded as TDD evidence limitations rather than claiming RED runs that did not occur.
- Additional malformed-input tests were added to close explicit acceptance-criteria coverage gaps.
- No test was removed or weakened to obtain a green result.

## 11. Gate state and next action

- Implementation: **complete for M05-001 scope**.
- Exact-source/test CI: **PASS** on Windows and Ubuntu.
- Independent read-only Verifier: **PASS** (same-assistant read-only fallback; no second-model runtime available, disclosed).
- M05-001 Implementation Gate: **ACCEPTED** for the M05-001 task slice only.
- PR #50: **OPEN / NOT MERGED**.
- M05 overall: **IN_PROGRESS**.

Read-only Verifier: PASS — docs/gates/M05-001_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md. M05-001 task Implementation Gate: ACCEPTED — docs/gates/M05-001_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md. PR #50 merged at 19221969a951dd88eefa6fd8519a6b1228259350; post-merge CI and Repository Backup passed.


## 12. Post-merge evidence

- Merge commit: 19221969a951dd88eefa6fd8519a6b1228259350.
- Documentation CI #50754702903: PASS.
- Rust CI #50754703040: PASS on Windows 2025 and Ubuntu 24.04; 100 workspace tests per OS.
- Repository Backup #50754702923: PASS; verified artifact 17417133500; upload digest SHA-256 990528562a95c9f56e3dd9ca44604e9917cd1d3389a6600c2311bd70d8dc4f10.
- M05-001 is COMPLETE. M05 overall remains IN_PROGRESS; M05-002/003/004 remain outstanding.
