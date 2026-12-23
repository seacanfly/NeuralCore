# ADR-021 — Deterministic Pair-Based STDP Trace Semantics

- Status: ACCEPTED by M06-001 Planning Gate on reviewed planning head e277a8fe1e2a3d17ae5be987fa07fcd5eb66ddf8; exact-head Documentation CI #51136774886 and Rust CI #51136774850 PASS. Planning PR #62 merged as 104500b2188c30b5e1b4a10811fedecca4645ecc; implementation proceeds on feat/M06-001-stdp-trace-engine.
- Date: 2026-12-23.
- Task: M06-001.
- Dependencies: M03 fixed-topology graph/synapse/event scheduler ACCEPTED; M05 Aggregate Gate ACCEPTED.
- Scope: pair-based STDP foundation only. Hebbian, homeostasis, rule composition and bounded learning audit log are separate M06 tasks.

## Context

M03 provides generation-safe directed synapses, non-negative weight magnitude, independent polarity, integer delay steps and a deterministic simulation-step scheduler. M05 provides accepted snapshot/recovery and module-state migration foundations. The system has no learning rule that adjusts synaptic weights from pre/post spike timing.

M06 requires STDP but must avoid ambiguous event ordering, zero-lag behavior, partial graph mutation, unbounded state, or accidental topology/polarity/delay changes.

## Decision

### 1. Time base and trace state

- Use discrete SimStep; do not use wall-clock timestamps.
- Each live synapse has independent pre_trace, post_trace and last_trace_step.
- The engine processes one complete, unique neuron-spike set per strictly increasing simulation step.
- A process call must match SparseGraph::current_step().
- Each neuron ID may appear at most once in one step's spike set.

### 2. Exponential trace equations

For current step t and previous trace step t0:

\[
x_{pre}(t^-) = x_{pre}(t_0)\exp(-(t-t_0)/\tau_{pre})
\]

\[
x_{post}(t^-) = x_{post}(t_0)\exp(-(t-t_0)/\tau_{post})
\]

Parameters:
- a_plus_na and a_minus_na: finite, non-negative weight-magnitude increments.
- tau_pre_steps and tau_post_steps: finite, strictly positive simulation-step constants.
- All traces are finite and non-negative.

### 3. Pair-based update and same-step ordering

The host integration order for simulation step t is:
1. graph.current_step() is t;
2. schedule all neuron spikes for t via SparseGraph::schedule_spike (the scheduler captures the signed current using the weight as it exists at scheduling time);
3. call StdpEngine::process_step for the complete spike set at t;
4. call drain_due(t+1) to advance the graph.

STDP requires step == graph.current_step(). Updated weights affect only future schedule_spike calls; pending events already queued retain the signed current captured when scheduled.

For a presynaptic spike at step t:

\[
\Delta w_{pre}(t) = -a_{minus}x_{post}(t^-)
\]

For a postsynaptic spike at step t:

\[
\Delta w_{post}(t) = +a_{plus}x_{pre}(t^-)
\]

The complete step's weight delta is calculated from traces decayed to t-minus, before any current-step trace increments. After all contributions have been computed:
- increment pre_trace by one if the source neuron spiked;
- increment post_trace by one if the target neuron spiked.

Therefore:
- pre-before-post produces potentiation;
- post-before-pre produces depression;
- a same-step pre/post pair contributes zero for that pair;
- earlier traces may still contribute to a step that also contains both pre and post events;
- self-loop synapses are valid and use the same rule; the first same-step self-loop spike has zero delta and increments both traces.

### 4. Weight bounds and immutable synapse properties

- new_weight_na = clamp(old_weight_na + total_delta_na, w_min_na, w_max_na).
- w_min_na >= 0; w_max_na >= w_min_na; all weights and bounds finite.
- A touched synapse's current weight must already be within configured bounds; otherwise the step fails before mutation.
- Computed non-finite deltas/weights fail before any mutation; they are not silently clamped.
- The rule adjusts non-negative weight magnitude only.
- Synapse polarity, delay, endpoints, ID, generation and topology are immutable under STDP.
- The same magnitude rule is applied to excitatory and inhibitory synapses; this is a computational baseline, not a claim that biological inhibitory plasticity is identical.

### 5. Complete-step transaction

- Iterate all live synapses in stable SynapseId order so every trace is advanced to the current step; only synapses incident to a spiking neuron produce weight-update records.
- Compute candidate trace state and weight updates in temporary memory.
- Validate every target ID, duplicate, finite weight and configured bound before graph mutation.
- SparseGraph receives one atomic batch weight update; it validates all entries before applying any and increments graph mutation revision once if at least one weight actually changes. Empty or all-no-op batches do not advance the revision.
- Commit the engine's new trace state only after the graph batch succeeds.
- On any error, graph weights and engine traces remain unchanged.
- Already scheduled delayed events retain the signed current captured when scheduled; STDP affects future scheduling only.

### 6. Enable/disable semantics

- Disabling plasticity clears all accumulated traces and emits no weight updates.
- While disabled, simulation steps may advance but no trace is accumulated.
- Re-enabling begins with empty traces; no pre-disable spike can cause a post-enable update.
- This behavior is explicit to avoid hidden latent learning.

### 7. Snapshot DTO

- Provide a deterministic, versioned StdpEngineSnapshot DTO.
- It contains schema version 2, config, enabled state, traces_initialized state, last processed step and sorted trace entries keyed by SynapseId slot+generation.
- Restore validates config, finite/non-negative traces, monotonic step relationships, sorted/unique IDs and exact live SynapseId generation in the target graph.
- After the first processed step, the snapshot must contain exactly one trace entry for every live synapse; a missing or extra entry is invalid. A never-processed engine or an engine disabled/re-enabled but not yet processed in enabled mode may have no entries; traces_initialized distinguishes this state from a fully initialized empty graph.
- Runtime engine state is bound to the graph instance on first successful process; restore binds to the target graph instance, preventing accidental reuse with another graph that happens to have matching local IDs.
- This DTO is suitable as a module-state package payload but M06-001 does not change M05 SnapshotCodec bytes or claim durable host integration.

### 8. Numeric determinism

- Use f64 exponential decay with finite checks.
- Same-platform repeated runs must be deterministic.
- Cross-platform golden comparisons use absolute tolerance 1e-12 for the frozen small reference cases because libm implementations may differ at the final floating-point bits.
- Benchmark timings are informational; no absolute SLA is implied.

## Alternatives considered

1. **Explicit pair queue:** stores every pre/post event and compares all pairs. Rejected due to potentially unbounded pair history and higher memory/time cost.
2. **Trace-based exponential STDP:** selected; bounded per-synapse state and O(touched synapses) updates.
3. **Wall-clock timestamps:** rejected; simulation steps are deterministic and already defined by M03.
4. **Sequential pre-then-post mutation within a step:** rejected; would make zero-lag results depend on event ordering.
5. **Mutate graph one synapse at a time:** rejected; a later failure could leave a partially updated graph.
6. **Modify polarity or delay with weight:** rejected; STDP changes weight magnitude only.

## Consequences and boundaries

- Adds per-synapse trace state and a deterministic STDP engine.
- Requires an atomic batch weight-update method in SparseGraph.
- The DTO can later be carried through the accepted M05 module-state migration foundation; actual durable host wiring is not part of this task.
- Hebbian learning, homeostasis, combined rule order and bounded learning event audit remain M06-002/M06-003.
- This ADR does not accept structural plasticity or live hot-swap.
