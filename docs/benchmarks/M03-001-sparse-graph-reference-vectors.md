# M03-001 Frozen Sparse Graph Reference Vectors and Benchmark Procedure

> Version: 1.0.0
> Status: FROZEN before implementation
> Task: M03-001
> Decision contract: `docs/decisions/ADR-015-sparse-graph-and-event-semantics.md`

## 1. Frozen conventions

- Initial graph step is `SimStep(0)`.
- Initial slot generation is 1.
- Neuron and synapse slot reuse increments generation; `u32::MAX` generation retires the slot.
- Directed edge uniqueness is per ordered `(source, target)`; reverse edges are independent; self-edges are valid.
- Weight is finite, non-negative nA; polarity supplies the sign; zero weight is valid.
- Delay is a positive integer number of steps.
- A spike emitted at completed step n with delay d is delivered at the start of step n+d.
- Event IDs start at 1 and increase monotonically without reuse.
- Same-step delivery order is `(target_id, source_id, synapse_id, event_id)`.
- A pending event retains the signed current and delivery step captured when it was scheduled; a later synapse update changes only future events.
- The scheduler starts with `last_drained_step = 0`; the first valid drain is step 1.
- The scheduler returns delivery records and signed current contributions; it does not step or mutate neuron models.

## 2. Frozen lifecycle vectors

| Operation sequence | Expected result |
|---|---|
| Add neuron A | `NeuronId(slot=0, generation=1)` |
| Add neuron B | `NeuronId(slot=1, generation=1)` |
| Remove neuron A | A becomes stale; slot 0 generation advances to 2 |
| Add neuron C | `NeuronId(slot=0, generation=2)` |
| Query old A | `StaleNeuronId` / not found; must not resolve to C |
| Add synapse A→B (after A removed) | `StaleNeuronId` |
| Add synapse C→B | `SynapseId(slot=0, generation=1)` |
| Remove synapse C→B | Synapse handle becomes stale; slot 0 generation advances to 2 |
| Add synapse B→C | `SynapseId(slot=0, generation=2)` |

Generation-overflow vector: a test-only allocator initialized at generation `u32::MAX` removes its entity; the slot is retired and never appears in the free list or is reissued.

## 3. Frozen graph structure vectors

- Nodes A, B, C receive IDs in insertion order.
- Add A→B excitatory, weight 0.5 nA, delay 2.
- Add A→C inhibitory, weight 0.25 nA, delay 1.
- Add B→C excitatory, weight 0.75 nA, delay 1.
- Add C→A excitatory, weight 0.1 nA, delay 3.
- Add A→A excitatory, weight 0.2 nA, delay 1 (self-edge is valid).
- Add A→B again returns `DuplicateSynapse`; graph stats and original SynapseId remain unchanged.
- Add B→A is valid and distinct from A→B.
- Outgoing A returns its edges in ascending SynapseId order; incoming C returns its edges in ascending SynapseId order.

Expected counts after the successful operations: 3 neurons, 6 synapses (including A→A and B→A).

## 4. Frozen event timing and propagation vectors

### 4.1 Single-edge delay

- Graph has A→B, excitatory, weight 0.5 nA, delay 2.
- Schedule A spike at completed step 1.
- Drain step 1: no event.
- Drain step 2: no event.
- Drain step 3: one event A→B, `signed_current_na = +0.5`.
- Drain step 4: no event.

### 4.2 Branch and fan-in

Nodes A, B, C, D. Synapses:
- A→B excitatory 0.5 nA, delay 2.
- A→C inhibitory 0.25 nA, delay 1.
- B→D excitatory 0.75 nA, delay 1.
- C→D inhibitory 0.125 nA, delay 2.

Sequence:
1. Schedule A spike at completed step 1.
2. Drain step 1: none.
3. Drain step 2: A→C, -0.25 nA. After the host records C's subsequent spike at completed step 2, schedule C's spike.
4. Drain step 3: A→B, +0.5 nA. After the host records B's subsequent spike at completed step 3, schedule B's spike.
5. Drain step 4: two fan-in events target D: B→D (+0.75 nA), then C→D (-0.125 nA). B sorts before C by `source_id`; insertion order must not affect delivery order.
6. Drain step 5: no event.
7. A multi-hop path A→B→D is therefore validated by scheduling B's spike only after the A→B delivery has been drained and the host has recorded B's subsequent emitted spike. No automatic neuron stepping is performed by the graph.

### 4.3 No early or wrong-target delivery

- Schedule a spike from A at step 1 on A→B delay 3.
- Drains at steps 1, 2 and 3 return no event.
- Drain at step 4 returns exactly one event whose source is A and target is B.
- No event is returned for any other target or step.

## 5. Frozen deletion and cancellation vectors

- Schedule A→B for delivery at step 5; remove that synapse before step 5; drain step 5 returns no event.
- Schedule A→B and A→C; remove neuron B; A→B and all other edges incident to B are removed; pending A→B events are cancelled; A→C remains.
- Remove source A; all its outgoing/incoming synapses and pending source/target events are removed.
- Recreate a neuron in the freed slot; the old ID remains stale and cannot receive any event.
- After any deletion fixture, graph stats and adjacency contain no dangling IDs.

## 6. Frozen synapse-update snapshot vector

- Create A→B excitatory 0.5 nA, delay 2; advance/drain to step 1 and schedule A's spike.
- Update the same SynapseId to inhibitory 0.25 nA, delay 1.
- Step 2 has no delivery; step 3 delivers the previously scheduled event with the original +0.5 nA contribution and original delivery step 3.
- A subsequent A spike uses the updated -0.25 nA contribution and delay 1.

## 7. Frozen invalid-input and transactionality vectors

- Unknown/stale source ID: scheduling returns `StaleNeuronId`; queue unchanged.
- Duplicate source spike at the same completed step: returns `DuplicateSpikeEmission`; queue unchanged.
- Delay zero: rejected at synapse creation.
- Negative, NaN or infinite weight: rejected; graph unchanged.
- Delivery-step overflow: scheduling returns `StepOverflow`; no outgoing event is enqueued.
- Event-ID counter overflow while scheduling multiple outgoing synapses: returns `EventIdOverflow`; no partial fan-out is enqueued and source emission marker remains unchanged.
- Drain step out of sequence: returns `OutOfOrderStep`; scheduler state and queued events unchanged.
- Generation overflow: slot is retired rather than wrapping.

## 8. Determinism fixture

Repeat the same graph construction and schedule/drain sequence 100 times. Compare:
- allocated NeuronId and SynapseId values;
- each scheduled event ID and delivery step;
- every delivered event field and order;
- cancellation records;
- final graph counts and pending queue count.

All results must be exactly equal across repetitions on the same toolchain/target.

## 9. Benchmark procedure (informational; no pass threshold)

Implement a dependency-free custom Cargo bench target (`harness = false`) and run:

```text
cargo bench --bench sparse_graph_baseline --locked
```

Use two deterministic ring-offset graphs:

| Fixture | Neurons | Synapses | Construction |
|---|---:|---:|---|
| Small | 1,000 | 5,000 | each node has outgoing offsets +1 through +5 modulo N; 5,750 scheduled and delivered events |
| Medium | 10,000 | 50,000 | each node has outgoing offsets +1 through +5 modulo N; 57,500 scheduled and delivered events |

For each graph:
- weight for source s and offset k: `(((s * 7 + k * 3) % 100) + 1) / 100.0` nA;
- polarity alternates by `(s + k) % 2`;
- delay steps: `1 + ((s + k) % 8)`;
- deterministic spike sources: node IDs divisible by 20; after each drain at completed steps 4, 8, 12, …, 92, schedule one spike from each such source; then drain steps through 100 so every delay (maximum 8 steps) is delivered;
- drain every step from 1 through 100 and count scheduled/delivered/cancelled events;
- run five repetitions and report median graph-build time, scheduling/delivery throughput and event counts.

Record OS, CPU model, architecture, Rust/Cargo version, graph sizes, event counts, elapsed time and steps/events per second. Record peak working set using the native OS process metric where available, label it as an informational process-level observation, and do not compare it as a strict threshold. No performance threshold or large-scale capability claim is made in M03.


## 10. First CI benchmark observation (not a threshold)

Collected from exact implementation head `33694931c38721119b4d3c644a785a591dc62933`, five repetitions per fixture, Rust/Cargo 1.100.1. These are runner observations only; they are not performance guarantees or pass/fail thresholds.

| OS / CPU | Fixture | Median build (ms) | Median propagation (ms) | Delivered events/s | Peak working set (bytes) |
|---|---|---:|---:|---:|---:|
| Ubuntu 24.04 / Intel Xeon 6975P-C | 1k neurons / 5k synapses | 1.690 | 1.039 | 5,533,427 | 3,817,472 |
| Ubuntu 24.04 / Intel Xeon 6975P-C | 10k neurons / 50k synapses | 19.336 | 17.902 | 3,211,884 | 15,077,376 |
| Windows 2025 / AMD EPYC 9V45 96-Core | 1k neurons / 5k synapses | 1.699 | 0.512 | 11,221,702 | 6,037,504 |
| Windows 2025 / AMD EPYC 9V45 96-Core | 10k neurons / 50k synapses | 18.646 | 14.192 | 4,051,664 | 18,280,448 |

All fixtures scheduled and delivered exactly 5,750 events (small) and 57,500 events (medium), with zero pending events after the final drain. Peak working set is a process-level high-water mark and is sensitive to runner conditions.
