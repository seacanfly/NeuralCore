# ADR-015 — Sparse graph identity, synapse and event-delivery semantics

- Status: Accepted as the frozen design contract for M03-001
- Date: 2026-12-20
- Decision owner: AI Technical Lead under GOV-AUTONOMY-001
- Related task: `tasks/M03-001-sparse-graph-and-event-propagation.md`
- Frozen vectors: `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md` v1.0.0

## Context

M02 provides an accepted single-neuron LIF capability. M03 adds the first graph-level identity and delayed spike-event propagation layer. The graph must not depend on a concrete neuron implementation, and its ordering/lifecycle behavior must be independently reproducible across Windows and Linux.

## Decisions

### 1. Logical identity and slot lifecycle

- `NeuronId` and `SynapseId` are typed handles containing `slot: u32` and `generation: u32`.
- Initial generation is 1. Removing an entity invalidates its handle and advances the slot generation before reuse.
- If a slot's generation is already `u32::MAX`, retire the slot permanently; never wrap.
- Slot reuse is permitted and tested. Stale IDs must never resolve to a new entity.
- IDs and event IDs are scoped to one in-memory graph instance in M03. SparseGraph is intentionally not Clone so an identity namespace cannot be duplicated implicitly. Durable identity/revisions and snapshot compatibility are M05 scope.

### 2. Sparse directed graph

- Store nodes and synapses using sparse adjacency and ordered containers; do not allocate a dense adjacency matrix.
- A synapse is directed from one live source neuron to one live target neuron.
- At most one synapse exists for each ordered pair `(source, target)`. Duplicate insertion returns `DuplicateSynapse`; updating an existing synapse is a separate explicit operation and preserves its ID.
- Reverse direction is a distinct edge.
- Self-synapses are allowed to support recurrent connections.
- Removing a neuron removes all incoming/outgoing synapses and invalidates their IDs.

### 3. Synapse polarity, weight and delay

- Polarity is `Excitatory` or `Inhibitory`.
- Weight is a finite, non-negative magnitude expressed in nA. Zero is valid. Polarity supplies the sign, so the same synapse never encodes inhibition twice.
- Delay is a positive integer `delay_steps: u32`, not floating-point milliseconds. One step is the simulation interval used by the host; M03 supports no sub-step delay.
- A delivered event exposes signed current contribution: `+weight_na` for excitatory and `-weight_na` for inhibitory.

### 4. Simulation step and event timestamp

- `SimStep(u64)` counts completed integration steps; initial boundary is step 0.
- A spike emitted at the end of step n over a synapse with delay d is due at the start of step n+d.
- The scheduler advances sequentially, one step at a time. Draining step n is valid only if n is exactly the next step after the previously drained step.
- The graph receives the source neuron ID and completed step index from the host. Mapping a M02 `NeuronStep.time_ms` to a graph step is a host responsibility and must be checked by an integration fixture.
- The graph/scheduler does not own or step `NeuronModel` instances. It returns ordered `DeliveredSynapticEvent` records for the host to aggregate into the target model's next input interval. This keeps the graph independent of concrete model types and leaves neuron integration semantics in ADR-014.

### 5. Deterministic ordering

- Each scheduled delivery receives a monotonically increasing `event_id: u64`, starting at 1; IDs are never reused.
- A pending event snapshots its target, source, synapse ID, polarity-derived signed current and delivery step at scheduling time. Updating a synapse affects future emissions only; it does not rewrite already queued events.
- Events due at the same step are ordered by `(target_id, source_id, synapse_id, event_id)`.
- Ordered adjacency iteration and the event tie-break key are normative. Floating-point current aggregation, if performed by a later host, must use this event order.
- A source may schedule at most one spike emission per completed step. Duplicate scheduling is rejected.

### 6. Transactionality and deletion

- Scheduling one source spike is transactional across all outgoing synapses: validate source, duplicate-step rule, delivery-step arithmetic and the entire event-ID range before enqueuing any event.
- Event-ID or step-index overflow returns a typed error and leaves the queue and source emission marker unchanged.
- Removing a synapse cancels every pending event referencing it.
- Removing a neuron removes all incident synapses and cancels pending events where it is source or target.
- Draining a due step returns all and only events for that step, in deterministic order, and advances the scheduler exactly once. Invalid/out-of-order drain attempts do not mutate scheduler state.

### 7. Scope boundary

M03 implements graph identity, directed sparse adjacency, synapse metadata and deterministic delayed event delivery only. It does not implement learning, automatic structural growth/pruning, sparse activation policy, knowledge, memory, persistence, distributed scheduling or hot swap. M05 owns persistence; M06/M07 own learning/plasticity.

## Consequences

- The integer-step delay contract avoids floating-point heap ordering and ambiguous sub-step delivery.
- Returning delivery records rather than invoking neuron models keeps graph/scheduler independent of LIF and allows future neuron models to share the same graph.
- Ordered containers prioritize reproducibility; alternative storage backends require conformance tests and measured evidence.
