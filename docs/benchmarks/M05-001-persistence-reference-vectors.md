# M05-001 Persistence Reference Fixtures v1.0.0

- Status: FROZEN v1.0.0 logical fixture and serialized payload fingerprint; enforced by the canonical M05-SNAP-001 golden test
- Task: M05-001
- ADR: docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md
- Purpose: deterministic logical fixtures for snapshot encode/decode, graph restore, allocator fidelity, pending-event continuation and corruption validation.
- These logical DTO vectors are paired with the frozen SnapshotCodec v1 serialized payload fingerprint in Section 1.6.

## 1. Canonical fixture M05-SNAP-001

### 1.1 Envelope inputs

| Field | Expected |
|---|---|
| format version | 1 |
| schema version | 1 |
| generation | 42 |
| core instance name | m05-roundtrip |
| graph current step | 5 |
| next event ID | 16 |

SnapshotCodec v1 serializes this fixture into a fixed 62-byte header followed by a deterministic JSON payload. The golden test freezes the exact payload length and SHA-256 below.

### 1.2 Neurons

| NeuronId | Last spike step |
|---|---:|
| slot=0, generation=1 | 4 |
| slot=2, generation=3 | 4 |
| slot=4, generation=2 | none |

Neuron allocator slot state:

| Slot | Generation | Occupied | Retired |
|---:|---:|---|---|
| 0 | 1 | yes | no |
| 1 | 2 | no | no |
| 2 | 3 | yes | no |
| 3 | 4294967295 | no | yes |
| 4 | 2 | yes | no |

- Free-list order: [1].
- Restored allocator must allocate the next new neuron as slot=1, generation=2.
- Retired slot 3 must never be reused.

### 1.3 Synapses

| SynapseId | Source | Target | Polarity | Weight (nA) | Delay |
|---|---|---|---|---:|---:|
| slot=0, generation=1 | N(0,1) | N(2,3) | Excitatory | 0.75 | 2 |
| slot=2, generation=2 | N(2,3) | N(4,2) | Inhibitory | 0.25 | 4 |

Synapse allocator state:

| Slot | Generation | Occupied | Retired |
|---:|---:|---|---|
| 0 | 1 | yes | no |
| 1 | 2 | no | no |
| 2 | 2 | yes | no |

- Free-list order: [1].
- Restored allocator must allocate the next new synapse as slot=1, generation=2.

### 1.4 Pending events

| Event ID | Source | Target | SynapseId | Emitted step | Delivery step | Signed current (nA) |
|---:|---|---|---|---:|---:|---:|
| 12 | N(0,1) | N(2,3) | S(0,1) | 4 | 6 | +0.75 |
| 15 | N(2,3) | N(4,2) | S(2,2) | 4 | 8 | -0.25 |

Expected event behavior after restore:

1. Draining step 6 delivers only event 12.
2. Draining step 7 delivers no events.
3. Draining step 8 delivers only event 15.
4. Event IDs remain 12 and 15; no renumbering.
5. The next scheduled event ID remains 16 before any new scheduling.

### 1.5 LIF model records

All three models use:

| Parameter | Value |
|---|---:|
| dt_ms | 0.1 |
| tau_ms | 20.0 |
| resting_voltage_mv | -65.0 |
| reset_voltage_mv | -70.0 |
| threshold_voltage_mv | -50.0 |
| resistance_mohm | 100.0 |
| refractory_period_ms | 2.0 |

| NeuronId | Membrane voltage (mV) | Simulation time (ms) | Refractory until (ms) | Spike count |
|---|---:|---:|---:|---:|
| N(0,1) | -62.0 | 5.0 | none | 3 |
| N(2,3) | -70.0 | 5.0 | 5.5 | 2 |
| N(4,2) | -65.0 | 5.0 | none | 0 |

All floating-point values must round-trip bit-for-bit through the selected JSON encoder/decoder and domain conversion. No NaN or Infinity is permitted.

### 1.6 Frozen serialized fingerprint

- Header length: **62 bytes**.
- Payload length: **2,660 bytes**.
- Total envelope length: **2,722 bytes**.
- SHA-256 of the exact payload bytes: `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`.
- Golden test: `graph::sparse::snapshot_tests::canonical_m05_snap_001_fixture_round_trips_with_frozen_digest`.
- The test asserts repeated encodes are byte-identical, then decodes and checks exact LIF values, allocator reuse/retirement, event order and next-event ID.

Do not change this fingerprint without ADR/change-control review and an explicit format/schema-version decision.

## 2. Required round-trip invariants

- Restored graph stats: 3 neurons, 2 synapses, 2 pending events.
- Neuron and Synapse IDs, slot generations, retired slots and free-list order match exactly.
- Outgoing/incoming adjacency and edge index are reconstructed exactly from authoritative synapse records.
- Pending queue grouping by delivery step and pending-event count are reconstructed exactly.
- LIF parameter and dynamic state values match bit-for-bit.
- Graph identity token is new; mutation revision is reset; old continuations are rejected.
- The restored state produces the same subsequent event delivery order as the uninterrupted fixture.
- Snapshot capture is rejected while an M04 continuation lease is active; after the continuation is completed or dropped, capture is allowed.

## 3. Corruption and validation vectors

| Fixture | Mutation | Expected result |
|---|---|---|
| M05-BAD-001 | Wrong magic | InvalidMagic |
| M05-BAD-002 | Unknown format version | UnsupportedFormatVersion |
| M05-BAD-003 | Unknown schema version | UnsupportedSchemaVersion |
| M05-BAD-004 | Truncated fixed header | TruncatedHeader |
| M05-BAD-005 | Payload shorter/longer than declared length | PayloadLengthMismatch |
| M05-BAD-006 | One payload byte changed without digest update | ChecksumMismatch |
| M05-BAD-007 | Trailing bytes after payload | TrailingData |
| M05-BAD-008 | Duplicate neuron/synapse/event ID | DuplicateEntity |
| M05-BAD-009 | Stale endpoint or pending event SynapseId | InvalidReference |
| M05-BAD-010 | Allocator slot/generation/free-list mismatch | InvalidAllocatorState |
| M05-BAD-011 | Pending delivery step not after current step | InvalidPendingEvent |
| M05-BAD-012 | NaN/Infinity LIF state or invalid parameter | InvalidNeuronState |
| M05-BAD-013 | Entity count or file size above configured limit | ResourceLimitExceeded |
| M05-BAD-014 | Active M04 continuation lease | ActiveContinuation |

## 4. Migration fixtures reserved for M05-003

- v1.0 fixture migrates to the next explicitly supported schema without changing graph identity values or event order.
- Missing migration edge fails closed.
- Unknown future schema fails closed; no automatic downgrade.
- Migration failure leaves both pre-migration slots unchanged.
- A successful migration commits to the inactive slot and preserves the prior valid generation for rollback.
