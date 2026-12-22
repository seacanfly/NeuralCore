# M05-004 — Runtime Module State Migration Reference Vectors

- Version: 0.1.0
- Status: FROZEN; RSM-001..025 executable integration coverage passed on exact implementation head 60d6390867574b8b8bd57dc71a8b6ed7337e7ff9 (Ubuntu 24.04 / Windows 2025).
- Requirement: FR-017 runtime state migration foundation.
- Related ADR: docs/decisions/ADR-020-runtime-module-state-migration.md.
- Task Brief: tasks/M05-004-runtime-state-migration-foundation.md.
- Encoding: vectors are exact opaque byte strings; the migration API does not define a durable serialization format.

## 1. Global invariants

- A package belongs to one stable module ID and one module-instance ID.
- Implementation version, contract version, state-schema ID/version, logical state revision and runtime generation are separate identities.
- This primitive may migrate only state-schema version for the same module instance and exact same contract ID/major/minor.
- State-schema ID is stable across versions; only positive integer versions may advance.
- Source bytes are immutable; source digest is verified before the source validator or migration function runs.
- Every intermediate and final output is bounded and validated before it is used.
- Maximum accepted payload is 64 MiB per package; caller limits may lower but never raise it.
- Maximum path length is 8 one-version-forward edges.
- Migration functions are static trusted host code and deterministic pure transformations; no filesystem, environment, time, random, network or mutable-global inputs.
- Same-version migration is a validated byte-preserving no-op.
- No runtime registry, activation, routing, drain, generation assignment, persistence write or rollback orchestration is implemented by these vectors.

## 2. Canonical synthetic fixture

A synthetic module state is used to avoid claiming any real module has a production migration contract.

Common descriptor:
- module_id: org.neuralcore.test.counter
- module_instance_id: counter-instance-0001
- implementation_version: 1.0.0
- contract_id: org.neuralcore.test.counter.api
- contract_major/minor: 1/0
- state_schema_id: org.neuralcore.test.counter.state
- state_revision: 42
- source_runtime_generation: 7

Canonical payloads (exact UTF-8 bytes, no trailing newline):

| Schema version | Exact payload | Length | SHA-256 |
|---|---|---:|---|
| 1 | {"count":7,"label":"alpha"} | 27 | 215ffd877263ff17aae89c71699f06f20218087a5763833103f27ff0d57615b4 |
| 2 | {"label":"alpha","total":7} | 27 | 96d42d1f97edaa1ac32edbe29ff059138367f4c4145f2fe58f1e74c7fb25c408 |
| 3 | {"label":"alpha","total":7,"status":"ready"} | 44 | 659a53bd4b2e55c4b6a54ce57707be722cd3a088fb88bdfa4266c4e70494c33d |

Synthetic migration IDs:
- counter-state-v1-to-v2: rename count to total and retain label.
- counter-state-v2-to-v3: add the fixed schema-defined status field "ready".

These are test-only built-in functions. The schema validators must reject unknown fields, missing required fields, wrong types and trailing data. The exact source and target byte strings and hashes above must be independently recomputed by the Planning Verifier before Planning Gate acceptance.

## 3. Required vectors

| ID | Source / request | Expected result | Required assertions |
|---|---|---|---|
| RSM-001 | Source and target state schema both version 1 | Validated no-op | Payload bytes/hash/length and state revision identical; migration IDs empty |
| RSM-002 | Canonical v1 counter state to v2 | One-step migration | Exact v2 target bytes/hash; migration ID counter-state-v1-to-v2 |
| RSM-003 | Canonical v1 state through v2 to v3 | Multi-step migration | Ordered IDs and exact v3 bytes/hash; every intermediate validator called |
| RSM-004 | Same input/request repeated 100 times | Determinism | Identical output bytes, hashes, target descriptor and receipt |
| RSM-005 | Different module ID | Invalid request | Reject before migration |
| RSM-006 | Different module-instance ID | Invalid request | Reject before migration |
| RSM-007 | Contract ID mismatch | Invalid request | Reject; no contract bridge |
| RSM-008 | Contract major or minor mismatch | Invalid request | Reject; exact contract version required |
| RSM-009 | State-schema ID mismatch | Invalid request | Reject; no unrelated schema lineage |
| RSM-010 | Missing edge or unknown source/target version | Fail closed | No guessed path or fallback |
| RSM-011 | Duplicate migration ID / edge / ambiguous outgoing edge | Invalid registry | Registry rejected independent of registration order |
| RSM-012 | Backward, skipped-version or cyclic edge | Invalid registry | Only one-step forward edges accepted |
| RSM-013 | Path length 9 | Path too long | Reject; no migration function called |
| RSM-014 | Source digest differs from payload bytes | Checksum mismatch | Reject before source validator/converter; source unchanged |
| RSM-015 | Source payload rejected by strict validator | Source validation error | Converter not called |
| RSM-016 | Intermediate or target output rejected by strict validator | Output validation error | Source remains byte-identical; no success receipt |
| RSM-017 | Migration function returns typed failure | Migration failure | No source mutation or partial success |
| RSM-018 | Input payload exceeds caller or hard 64 MiB cap | Resource limit | Reject before validation/conversion |
| RSM-019 | Intermediate output exceeds cap | Resource limit | Reject before next step/validator |
| RSM-020 | Duplicate validator for one schema version | Invalid registry | Registry rejects duplicate registration |
| RSM-021 | Empty/invalid IDs, invalid identifier characters/lengths, empty/oversized implementation version or zero state-schema version | Invalid descriptor | Reject before path resolution |
| RSM-022 | Two module instances migrated concurrently/sequentially | Isolation | No state or metadata cross-contamination |
| RSM-023 | Audit receipt inspection | Redaction | Contains IDs, versions, source runtime generation, ordered migration IDs, sizes and hashes; never payload |
| RSM-024 | Target implementation version changes while state schema advances | Descriptor transition | Target implementation metadata is applied; module/instance/contract/state revision preserved |
| RSM-025 | Source package came from runtime generation 7 | Migration receipt | source_runtime_generation=7 is retained; no target runtime generation is allocated |

## 4. Golden fixture freeze

The exact fixture bytes, lengths and SHA-256 values are frozen above. The planning verifier must independently recompute the values from the literal UTF-8 bytes. The implementation tests must assert byte equality, not merely JSON semantic equality. No placeholder, guessed digest or hash copied from an unverified source is acceptable.

## 5. Executable test mapping

| Vector(s) | Executable integration test |
|---|---|
| RSM-001 | runtime_state_migration_same_schema_is_validated_byte_preserving_noop |
| RSM-002 | runtime_state_migration_one_step_matches_frozen_golden; runtime_state_migration_checks_canonical_v1_hash_and_length |
| RSM-003 | runtime_state_migration_multistep_uses_ordered_validated_path; runtime_state_migration_runs_each_intermediate_validator |
| RSM-004 | runtime_state_migration_is_deterministic_across_repeated_runs |
| RSM-005–006 | runtime_state_migration_rejects_module_identity_mismatches |
| RSM-007–008 | runtime_state_migration_rejects_contract_identity_and_version_mismatches |
| RSM-009 | runtime_state_migration_rejects_unrelated_schema_lineage |
| RSM-010 | runtime_state_migration_fails_closed_for_missing_paths_and_unknown_versions |
| RSM-011 | runtime_state_migration_registry_rejects_duplicate_ids_edges_and_validators |
| RSM-012 | runtime_state_migration_registry_rejects_backward_and_skipped_edges |
| RSM-013 | runtime_state_migration_rejects_paths_longer_than_eight_steps |
| RSM-014 | runtime_state_migration_rejects_source_checksum_mismatch_before_callbacks; runtime_state_migration_checksum_failure_precedes_all_callbacks |
| RSM-015 | runtime_state_migration_validates_source_before_conversion |
| RSM-016 | runtime_state_migration_validates_every_output_and_preserves_source |
| RSM-017 | runtime_state_migration_propagates_step_error_without_mutating_source |
| RSM-018–019 | runtime_state_migration_enforces_input_and_intermediate_size_limits |
| RSM-020–021 | runtime_state_migration_registry_rejects_duplicate_ids_edges_and_validators; runtime_state_migration_rejects_invalid_descriptors_and_limits |
| RSM-022 | runtime_state_migration_isolates_module_instances; runtime_state_migration_isolates_concurrent_module_instances |
| RSM-023 | runtime_state_migration_report_never_contains_payload |
| RSM-024 | runtime_state_migration_updates_only_target_implementation_metadata |
| RSM-025 | runtime_state_migration_report_preserves_source_runtime_generation_without_allocating_target_generation |

