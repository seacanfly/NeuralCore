# M05-001 Versioned Snapshot and Restore — Verification Guide

> **Status: M05-001 task Gate ACCEPTED and PR #50 merged at 19221969a951dd88eefa6fd8519a6b1228259350. Post-merge Documentation/Rust CI and Repository Backup passed. This guide verifies the in-memory M05-001 slice only.**
> Passing these commands does not mean M05 as a whole is accepted. Atomic disk storage (M05-002) and schema migration (M05-003) are not implemented in this slice.

## 1. 測試這個切片

What this slice verifies

M05-001 adds a versioned in-memory snapshot codec for CoreConfig, SparseGraph and supported LIF model state.

- Fixed binary envelope: magic, format version, schema version, generation, payload length and SHA-256.
- UTF-8 JSON payload with explicit DTOs; live runtime objects are not serialized directly.
- SparseGraph restore preserves neuron/synapse IDs, slot generations, retired slots, free-list order, pending event IDs, delivery steps, signed currents, current step and next event ID.
- Derived adjacency, incoming/outgoing indexes and event queue structures are rebuilt from authoritative records.
- LIF parameters and dynamic state are validated and restored.
- An outstanding M04 ActivationContinuation lease blocks snapshot capture. Pending graph events remain snapshot-able after the continuation is completed or dropped.
- Restore builds a new state and never mutates an existing live graph on decode/validation failure.

Disk I/O, atomic two-slot storage, file-system durability, corruption fallback and schema migration are explicitly deferred.

## 2. 前置條件和完整起點

Preconditions and exact source revision

- **作業系統：**Windows 2025 (x86_64-pc-windows-msvc) and Ubuntu 24.04 (x86_64-unknown-linux-gnu).
- **必要工具：**Git; Rustup; Rust 1.100.1 stable; Cargo; rustfmt; Clippy. The repository rust-toolchain.toml selects the toolchain and components.
- Public repository read access: https://github.com/seacanfly/NeuralCore.
- No GPU, API key, external dataset or environment variable is required.
- M05-001 source/test baseline: `7e73936f2cd9778527bb16872a6d35c7662d8eb1` (source/test changes are pinned; documentation-only commits may follow).
- **工作目錄：Repository 根目錄** (`NeuralCore/`). All commands run from the repository root.

Fresh clone (PowerShell or Bash):

```bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git fetch origin
git switch --detach 7e73936f2cd9778527bb16872a6d35c7662d8eb1
git status --short
git rev-parse HEAD
rustc --version --verbose
cargo --version
```

The git rev-parse HEAD output must equal the exact source/test SHA above. If the code changes, update this guide's SHA and rerun all exact-head checks; do not reuse old test results.

For an existing clone, run git status --short first. If it prints anything, save/commit your own work and stop. Do not switch branches, reset, clean or overwrite a dirty working tree. Only when the output is empty, fetch origin and checkout the pinned SHA.

**Absolute resource ceilings** (callers may lower these values for constrained environments, but cannot raise them):

| Resource | Maximum |
|---|---:|
| Encoded payload | 512 MiB |
| Neurons | 10,000,000 |
| Synapses | 100,000,000 |
| Pending events | 100,000,000 |
| LIF models | 10,000,000 |

Both encode and decode reject caller-supplied limits above these ceilings before processing the snapshot.

**Frozen M05-SNAP-001 reference fingerprint:** 62-byte header; 2,660-byte payload; 2,722-byte total envelope; payload SHA-256 `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`. The canonical golden test asserts this fingerprint.

## 3. 執行

M05-001 focused tests

```bash
cargo test --test persistence_snapshot --locked
cargo test --test persistence_snapshot snapshot_encode_enforces_allocator_slot_limits_before_capture --locked
cargo test --lib graph::ids::tests::snapshot_round_trip_preserves_free_list_order_and_retired_slots --locked
cargo test --lib graph::ids::tests::snapshot_rejects_duplicate_or_invalid_free_slots --locked
cargo test --lib graph::sparse::tests::graph_snapshot_rejects_stale_synapse_endpoint_and_invalid_weight --locked
cargo test --lib graph::sparse::tests::restored_graph_has_new_identity_and_zero_mutation_revision --locked
cargo test --lib graph::sparse::snapshot_tests::graph_snapshot_rejects_duplicate_ids_edges_events_and_invalid_pending_values --locked
cargo test --lib persistence::snapshot::tests --locked
cargo test --lib graph::sparse::snapshot_tests::canonical_m05_snap_001_fixture_round_trips_with_frozen_digest --locked
cargo test --lib neuron::lif::tests::snapshot_restore_rejects_non_finite_dynamic_state --locked
cargo test --lib persistence::snapshot::tests::decoder_rejects_unknown_mandatory_fields_after_checksum_passes --locked
cargo test --lib persistence::snapshot::tests::decoder_rejects_non_numeric_lif_state_after_checksum_passes --locked
```

Every command must exit 0. The integration target contains seven M05 snapshot tests. Unit tests additionally cover the frozen canonical fingerprint, allocator free-list/retired-slot fidelity, invalid event references/order/IDs, unknown mandatory fields, non-numeric and non-finite LIF restore state, identity reset, unsupported model descriptors, and pre-allocation collection-limit rejection.

## 4. 每項測試在驗證什麼

What each focused test checks

| Test | Purpose |
|---|---|
| snapshot_preserves_pending_event_values_after_synapse_update | A queued event retains the signed current and delivery step captured at emission even if the live synapse polarity, weight and delay change before delivery; snapshot round-trip must preserve that original event. |
| snapshot_decode_enforces_synapse_and_pending_event_preflight_limits | Rejects oversized synapse and pending-event arrays during the streaming preflight pass, before typed DTO vectors are materialized. |
| snapshot_encode_enforces_allocator_slot_limits_before_capture | Rejects oversized neuron/synapse allocator slot histories before cloning allocator arrays into the snapshot DTO, even when the number of live entities is zero. |
| configured_limits_cannot_exceed_documented_safety_ceilings | Rejects caller-supplied limits above the documented absolute payload/entity ceilings on both encode and decode paths. |
| snapshot_round_trip_preserves_graph_allocators_events_and_lif_state | Compare original and restored graph/model state, drain due events at the same steps and assert identical delivery order; apply each delivered current to both LIF model maps and assert exact subsequent model states, then compare the next scheduled event. |
| snapshot_rejects_active_activation_continuation_but_allows_dropped_one | An outstanding continuation blocks capture; dropping it releases the lease and the pending event queue remains snapshot-able. A continuation created on a different graph instance is rejected against the restored graph with `ContinuationGraphMismatch`; the restored graph's stats and current step remain unchanged. |
| snapshot_rejects_checksum_magic_length_and_trailing_data_corruption | Reject wrong magic, truncated header and payload, checksum mismatch, declared payload length mismatch and trailing bytes. |
| snapshot_rejects_unsupported_versions_and_resource_limits | Reject unsupported format/schema versions and configured payload-size overflow. |
| snapshot_round_trip_preserves_free_list_order_and_retired_slots | Preserve allocator LIFO reuse order, incremented generations and retired slots across restore. |
| snapshot_rejects_duplicate_or_invalid_free_slots | Reject duplicate free-list entries and allocator inconsistencies. |
| graph_snapshot_rejects_stale_synapse_endpoint_and_invalid_weight | Reject stale graph references and NaN/invalid synapse weights before restore. |
| graph_snapshot_rejects_duplicate_ids_edges_events_and_invalid_pending_values | Reject duplicate neuron/synapse IDs, duplicate directed edges/events, mismatched pending-event references, non-future delivery order, zero event ID, zero delay and non-finite queued current before returning a restored graph. |
| restored_graph_has_new_identity_and_zero_mutation_revision | Restored graph receives a new process-local identity and zero mutation revision; old continuations cannot be reused. |
| decoder_rejects_non_finite_or_invalid_lif_state_after_checksum_passes | Recompute a valid checksum around an invalid finite LIF voltage and ensure domain validation still rejects it. |
| decoder_rejects_unknown_mandatory_fields_after_checksum_passes | Reject an unknown mandatory top-level payload field even when the checksum is recomputed correctly. |
| decoder_rejects_non_numeric_lif_state_after_checksum_passes | Reject a non-numeric LIF state field after a valid checksum is recomputed. |
| snapshot_restore_rejects_non_finite_dynamic_state | Reject NaN/infinite membrane voltage, simulation time and refractory deadline through the LIF snapshot-restore validator. |
| canonical_m05_snap_001_fixture_round_trips_with_frozen_digest | Freeze the canonical v1 fixture at 2,660 payload bytes and SHA-256 `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`; verify bit-exact LIF state, allocator reuse/retirement, pending event order and deterministic repeated encoding. |
| decoder_rejects_unsupported_neuron_model_descriptor | Reject unsupported model IDs even when the envelope checksum is valid. |
| decoder_enforces_collection_limits_before_typed_vector_materialization | Run a streaming preflight over JSON arrays before typed DTO vectors are allocated; reject oversized neuron, allocator-slot and LIF-model collections even when their entries are malformed. |

## 5. 預期結果與錯誤回報

Full workspace regression

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
```

Every command must exit 0. The exact source/test SHA 7e73936f2cd9778527bb16872a6d35c7662d8eb1 passed Documentation CI #50753403855 and Rust CI #50753403874 on Windows 2025 and Ubuntu 24.04; the workspace reported 100 tests passed per platform. The full workspace test protects M00–M04 behavior as well as M05-001.

## 6. Demo and existing benchmark regression

```bash
cargo run --example sparse_activation_demo --locked
cargo bench --bench sparse_activation_baseline --locked
cargo bench --bench persistence_snapshot_baseline --locked
```

The M04 demo and benchmark are regression checks. `persistence_snapshot_baseline` is an informational in-memory encode/decode benchmark (1k and 10k neuron fixtures); it has no performance threshold and performs no disk I/O. A disk-store benchmark belongs to M05-002.

## 7. Exit codes and failure reporting

In **PowerShell**, inspect `$LASTEXITCODE` immediately after each command. In Bash, run `echo $?` immediately after each command.

Check the exit code immediately after every command. In PowerShell inspect $LASTEXITCODE; in Bash run echo $?. Zero means pass; non-zero means fail. Do not hide an earlier failure behind a later successful command.

For a failure, preserve:
1. exact git rev-parse HEAD;
2. OS version, CPU model, rustc --version --verbose and cargo --version;
3. full command and full output;
4. exact test name and assertion;
5. whether the failure occurred on Windows, Ubuntu or both.

Do not remove tests, change frozen expected values or weaken validation to make CI green. M05-001 is only the in-memory snapshot/restore slice; M05-002 and M05-003 still require their own tests, Verifier and Gate.


## 8. Verification and Gate status

- Exact source/test SHA: 7e73936f2cd9778527bb16872a6d35c7662d8eb1.
- Documentation CI: https://github.com/seacanfly/NeuralCore/actions/runs/50753403855 — Windows/Ubuntu PASS.
- Rust CI: https://github.com/seacanfly/NeuralCore/actions/runs/50753403874 — Windows/Ubuntu PASS; 100 workspace tests per platform, fmt/check/Clippy/docs/build/demo/benchmark steps all PASS.
- Read-only Verifier: PASS; see ../gates/M05-001_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md. Same-assistant fallback and absence of a second-model runtime are disclosed.
- M05-001 task Implementation Gate: ACCEPTED; see ../gates/M05-001_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md.
- PR #50 is still open pending integration. This does not accept M05 as a whole; M05-002/003/004 remain outstanding.


## 9. Post-merge verification

- Merge commit: 19221969a951dd88eefa6fd8519a6b1228259350.
- Post-merge Documentation CI: https://github.com/seacanfly/NeuralCore/actions/runs/50754702903 — PASS.
- Post-merge Rust CI: https://github.com/seacanfly/NeuralCore/actions/runs/50754703040 — PASS; Windows 2025 and Ubuntu 24.04 each report 100 workspace tests passed.
- Repository Backup: https://github.com/seacanfly/NeuralCore/actions/runs/50754702923 — PASS; verified bundle artifact 17417133500, uploaded digest SHA-256 990528562a95c9f56e3dd9ca44604e9917cd1d3389a6600c2311bd70d8dc4f10.
- M05-001 remains an in-memory codec only; M05-002 is the next task for atomic two-slot disk persistence.
