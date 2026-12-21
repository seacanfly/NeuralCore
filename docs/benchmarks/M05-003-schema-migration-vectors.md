# M05-003 Schema Migration and Rollback Reference Vectors

- Version: 0.2.0 FROZEN; M05-003 Planning Gate ACCEPTED in PR #54; source implementation remains locked until merge to main.
- Task: M05-003
- Parent fixture: `docs/benchmarks/M05-001-persistence-reference-vectors.md` v1.0.0
- Parent ADR: ADR-017 §7
- Proposed ADR: ADR-019
- Purpose: define deterministic migration inputs, state invariants, failure cases and rollback outcomes before production implementation.

## 1. Source golden fixture — M05-SNAP-001 schema v1

The source fixture is immutable and already accepted:

| Field | Frozen value |
|---|---|
| Envelope format version | 1 |
| Payload schema version | 1 |
| Generation | 42 |
| Header length | 62 bytes |
| Payload length | 2,660 bytes |
| Total envelope length | 2,722 bytes |
| Payload SHA-256 | `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d` |
| Graph | 3 neurons, 2 synapses, 2 pending events |
| LIF records | 3 |

The source bytes and digest must remain unchanged. The canonical source test remains `graph::sparse::snapshot_tests::canonical_m05_snap_001_fixture_round_trips_with_frozen_digest`.

## 2. Proposed schema v2 transform

- Keep envelope format version 1 and the 62-byte header.
- Change only the payload schema version to 2.
- Preserve `core_instance_name` and the complete `graph` DTO unchanged.
- Transform the sorted v1 `lif_neurons` records into sorted v2 `model_states` tagged records of kind `lif`.
- Preserve neuron ID, model ID/version, all seven LIF parameters and all four dynamic-state fields bit-for-bit.
- No defaulting, clamping, lossy conversion, inferred values, dropped records or reordering by anything other than stable neuron ID.

### 2.1 Exact serialized v2 golden fingerprint

- Top-level JSON field order: `core_instance_name`, `graph`, `model_states`.
- Model-state object field order: `kind`, `neuron_id`, `model_id`, `model_version`, `parameters`, `state`; the only initial tag is `kind = \"lif\"`.
- Payload length: **2,700 bytes**.
- Total envelope length: **2,762 bytes** (62-byte header).
- Payload SHA-256: `0ba99594ecd67b94475ef7e599e20d12a3b755c3d85d0346563b76d03eaa4451`.
- The reference canonical JSON field-order calculation first reproduced the existing v1 control fixture exactly: 2,660 bytes and SHA-256 `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`. The implementation and independent Planning Verifier must reproduce both hashes; any mismatch is a blocker, not permission to edit the expected digest.

## 3. Required deterministic invariants

| Vector ID | Input | Expected result |
|---|---|---|
| MIG-V-001 | M05-SNAP-001 v1 bytes | Decode via exactly one v1->v2 edge; preserve all graph and LIF state |
| MIG-V-002 | Same v1 bytes migrated repeatedly | Byte-identical v2 payload and frozen v2 SHA-256 |
| MIG-V-003 | v2 golden fixture | Direct decode and encode round-trip to identical authoritative state |
| MIG-V-004 | Pending events 12 and 15 | Preserve event IDs, source/target/synapse IDs and delivery order at steps 6 and 8 |
| MIG-V-005 | Neuron/synapse allocator free-list [1] | Next allocated IDs remain slot 1, generation 2 |
| MIG-V-006 | LIF values -62.0, -70.0, -65.0 mV and times | Preserve exact IEEE-754 bit patterns |
| MIG-V-007 | Registry missing edge / duplicate edge / cycle / backward edge | Typed fail-closed error; no migration output |
| MIG-V-008 | Schema version newer than current | UnsupportedFutureSchema; never downgrade |
| MIG-V-009 | Invalid reference / unsupported model descriptor / oversized DTO | Reject before store mutation |
| MIG-V-010 | Store has valid generation N in slot A and a corrupt/missing inactive slot B | Successful migration commits N+1 to B; A bytes unchanged |
| MIG-V-011 | Failure before atomic replacement | A and B bytes unchanged |
| MIG-V-012 | Failure after replacement before durability confirmation | CommitDurabilityUncertain; untouched old slot remains readable |
| MIG-V-013 | Already-current v2 generation | Migration is a no-op; generation and bytes unchanged |
| MIG-V-014 | Previous generation exists in old schema | Rollback migrates prior state to v2 and commits it as new generation N+1 |
| MIG-V-015 | No previous valid generation | Typed error; no slot bytes changed |

## 4. Store-generation examples

### Successful migration
- Before: slot A = valid schema-v1 generation 42; slot B absent or invalid.
- Operation: explicit migrate-to-current.
- Expected: slot A remains byte-identical; slot B becomes schema-v2 generation 43; load selects B; recovery report identifies schema migration.

### Failed migration before replacement
- Before: slot A = valid schema-v1 generation 42; slot B absent/invalid.
- Operation: inject migration or validation failure before slot replacement.
- Expected: both slot paths and all pre-existing bytes remain unchanged; load still restores generation 42.

### Uncertain durability after replacement
- Before: slot A = valid generation 42.
- Operation: schema-v2 generation 43 is atomically replaced into B, then parent-directory durability confirmation is injected to fail.
- Expected: return typed uncertain-commit result; A remains untouched and independently decodable; do not claim either commit outcome as fully durable.

### Rollback
- Before: generation 42 contains state S1; generation 43 contains state S2.
- Operation: rollback-to-previous-generation.
- Expected: commit state S1 as generation 44 using schema v2; do not decrement generation or write schema v1; preserve generation 42 until generation 44 is durable.

## 5. Benchmark protocol

- Fixtures: deterministic 1k and 10k network snapshots derived from the M05-002 fixture generator.
- Warm-up: 5 migrations per size.
- Measurement: at least 100 measured migrations per size.
- Report median and nearest-rank p95; report source/target payload bytes, peak working set when available, OS, filesystem, CPU/runner, Rust and Cargo versions.
- No latency threshold is defined. The benchmark is descriptive and cannot substitute for correctness tests.

## 6. Exact golden test names and commands

- `canonical_m05_mig_001_v1_to_v2_fixture_matches_frozen_digest`: assert the existing schema-v1 control bytes and digest, then assert the migrated schema-v2 payload length and digest.
- `canonical_m05_mig_002_v2_fixture_round_trips_with_frozen_digest`: encode/decode the schema-v2 fixture and assert the frozen payload length, SHA-256 and authoritative-state equality.

Repository-root commands:
- `cargo test --locked --test persistence_migration`
- `cargo test --locked --test persistence_migration_fixtures`
- `cargo test --locked canonical_m05_snap_001_fixture_round_trips_with_frozen_digest`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --locked --workspace`
- `cargo doc --workspace --no-deps`
- `cargo bench --bench persistence_migration_baseline` (informational only).

## 7. Freeze checklist

- [x] Exact v2 DTO/tag/field order recorded in proposed ADR-019.
- [x] v2 golden payload byte length and SHA-256 calculated and recorded; independent reproduction remains a Planning Verifier requirement.
- [ ] MIG-V-001..MIG-V-015 expected outputs frozen.
- [ ] Store migration and rollback error/report contracts frozen.
- [ ] Exact test names and commands frozen in Task Brief / operation guide.
- [ ] Independent Planning Verifier independently reproduces both hashes and returns PASS.
- [ ] Planning Gate ACCEPTED.
