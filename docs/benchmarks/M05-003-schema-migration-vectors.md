# M05-003 — Versioned Schema Migration Reference Vectors

- Version: 0.1.0 (planning baseline)
- Status: FROZEN FOR PLANNING GATE; implementation fixtures must be generated from these semantic cases without changing expected outcomes.
- Related ADR: docs/decisions/ADR-019-versioned-snapshot-schema-migration.md
- Source baseline: M05-001 SnapshotCodec v1 golden fingerprint; M05-002 storage fault vectors v1.0.0.

## 1. Determinism and encoding contract

- All vectors use fixed inputs and deterministic serialization.
- Migration functions must not read time, environment, filesystem paths, randomness or process identity.
- The v1 source envelope and golden fingerprint are immutable.
- v2 serialization must have a separately frozen exact byte fixture and SHA-256 digest before implementation.
- Hashes are over exact envelope bytes, not reserialized semantic values.

## 2. Canonical v2 payload shape

The v2 payload keeps core_instance_name and graph, and replaces lif_neurons with neuron_models. Each neuron_models entry contains neuron_id, model_id, model_version and model_state. The model_state object is internally tagged with kind and data; the only supported tag is lif. Its data object contains parameters and state with the exact schema-v1 LIF semantics. The model_id must match the tag. Struct field declaration order defines canonical object serialization; vectors must not rely on unordered maps. Unknown fields and tags are rejected.

## 3. Required semantic vectors

| ID | Source | Expected result | Required assertions |
|---|---|---|---|
| MIG-001 | Valid v1 minimal empty network | v2 | Same core name and empty graph/model semantics; model-neutral collection |
| MIG-002 | Valid v1 graph with reused/deleted ID slots | v2 | Neuron/synapse IDs, generations, free-list and retired state preserved exactly |
| MIG-003 | Valid v1 graph with weighted/delayed edges and pending events | v2 | Edge direction, weight, delay, event IDs/order/due steps and scheduler step unchanged |
| MIG-004 | Valid v1 with multiple LIF models | v2 | Every neuron ID, model_id/model_version, parameters, membrane potential, simulation time, refractory deadline and spike count preserved |
| MIG-005 | Same v1 input migrated repeatedly | identical v2 semantic payload and envelope when generation is held fixed | Determinism; no timestamps or nondeterministic map order |
| MIG-006 | v1 with unknown field and valid recomputed checksum | reject | Strict v1 deny_unknown_fields remains active |
| MIG-007 | v2 with unknown model tag or unknown mandatory field | reject | Strict target-schema validation |
| MIG-008 | Unsupported future schema version | fail closed | No downgrade, no slot modification |
| MIG-009 | Unsupported format version | fail closed | No migration attempt |
| MIG-010 | Missing migration edge | reject | No partial conversion or write |
| MIG-011 | Duplicate/cyclic/non-monotonic registry edges | registry validation rejects | Deterministic path resolution |
| MIG-012 | Payload exceeds byte/entity/event limits | reject before excessive allocation | Resource ceilings preserved at every step |
| MIG-013 | Migration output violates v2 semantic invariant | reject | Source envelope and both slots unchanged |
| MIG-014 | Explicit migration called on already-current newest slot | no-op | No generation increment or disk write |
| MIG-015 | v1 newest generation migrated while older slot is valid | v2 at generation +1 in inactive slot | Source generation remains byte-identical in other slot |
| MIG-016 | Temp creation/write/file sync fails | error | Both source slots remain unchanged and loadable |
| MIG-017 | Atomic replace fails | error | Previous valid generation remains loadable |
| MIG-018 | Required post-replace durability confirmation fails | CommitDurabilityUncertain | Report exact target generation/slot; never claim rollback |
| MIG-019 | Process crash before replacement | restart/recovery | Old source generation selected |
| MIG-020 | Process crash after replacement | restart/recovery | Either complete new generation or retained old generation selected according to M05-002 rules; never partial bytes |
| MIG-021 | Concurrent cooperating writer holds exclusive lock | StoreBusy | Migration performs no write |
| MIG-022 | Migrated snapshot restored and same continuation input applied | matches current-schema reference | State hash and deterministic output match exactly |
| MIG-023 | v1 and v2 slots with different generations | newest supported valid generation governs | No preference for schema age over generation; future-version fail-closed rule retained |

## 4. Required fixture metadata

Each executable fixture must record vector ID/version, source schema/generation, exact source envelope bytes or stable fixture reference, source envelope SHA-256, expected target schema/migration IDs, expected target semantic state and exact target digest where canonical bytes are frozen, SnapshotLimits, expected error type for negative vectors, OS/toolchain for integration/fault vectors, command, exit code and actual result.

## 5. Explicitly excluded claims

- Process-crash vectors do not prove kernel-crash or physical power-loss behavior.
- SHA-256 is not authentication.
- A successful v1-to-v2 migration does not prove arbitrary future migration chains.
- M05-003 does not prove live runtime module hot-swap.
