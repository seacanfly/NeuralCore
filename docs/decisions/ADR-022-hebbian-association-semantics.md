# ADR-022 — Deterministic Hebbian Association Semantics

- Status: ACCEPTED for M06-002 planning and implementation; implementation remains gated on PR #64 merge and post-merge CI.
- Date: 2026-12-23.
- Task: M06-002.
- Dependencies: M03 fixed-topology graph/scheduler ACCEPTED; M05 Aggregate Gate ACCEPTED; M06-001 STDP merged to main at 327d6e275e76b714b71babdeb57d242da101ca01.
- Scope: independent, same-step, binary co-activity Hebbian association only. No STDP, homeostasis, rule composition or learning-event audit.

## Context

M06-001 provides temporal pre/post traces and timing-dependent potentiation/depression. M06-002 must provide a distinct local association rule. The current graph stores directed synapses with non-negative weight magnitude and separate excitatory/inhibitory polarity. The scheduler processes a complete spike set at a discrete SimStep and captures signed current when events are scheduled.

The M06 roadmap requires a distinct Hebbian rule and control experiments. The current feature catalog also calls out weight direction, normalization, saturation and repeated-input behavior. This ADR records a candidate design for review; it is not yet accepted.

## Candidate decision under review

### 1. Activity and timing

- Use discrete SimStep only.
- The host submits the complete unique neuron-spike set for the current graph step.
- A directed excitatory synapse source -> target is eligible only when both source and target are present in the same step's spike set.
- Source-only and unrelated activity do not update the directed synapse; target-only activity weakens its incoming excitatory weights through the Oja normalization term.
- There is no temporal trace and no cross-step pairing in this rule. Delayed STDP association remains M06-001's separate responsibility.
- Each neuron may appear at most once in the step input.
- The rule is memoryless apart from enabled state, last processed step and graph-instance binding; no per-synapse learning trace or snapshot DTO is required.

### 2. Candidate binary Oja-normalized Hebbian update

Represent each eligible excitatory weight as a normalized scalar:

\[
u_{ij}=w_{ij}/w_{\max},\qquad u_{ij}\in[0,1]
\]

For a presynaptic binary activity \(x_i\) and postsynaptic binary activity \(y_j\) at the same SimStep:

\[
u'_{ij}=u_{ij}+\eta y_j(x_i-y_j u_{ij})
\]

Convert back to physical weight:

\[
w'_{ij}=w_{\max}u'_{ij}
\]

Candidate constraints:
- \(x_i\) and \(y_j\) are binary spike indicators for the same completed simulation step.
- \(0<\eta\leq1\); \(w_{\max}\) is finite and strictly positive.
- Existing and resulting weights must be finite and in \([0,w_{\max}]\).
- When both source and target spike, the weight increases toward \(w_{\max}\): \(u'=u+\eta(1-u)\).
- When only the target spikes, the weight decays by factor \((1-\eta)\): \(u'=(1-\eta)u\). This is the Oja-style normalization/competition term; it is intentional and must be explicit in tests and reports.
- When the target does not spike, there is no update, even if the source spikes.
- Inhibitory synapses are ineligible and unchanged by this initial excitatory association rule.
- A target spike causes the engine to inspect its incoming excitatory synapses; no global all-graph scan is required. Work is proportional to the incoming degree of active targets.
- Every candidate value is checked for finiteness and bounds before mutation. Invalid pre-existing weights or overflow reject the entire step.
- No population-level L1 budget is imposed in this task. Such a budget would interact with STDP weight changes and is not part of this local rule.

This is a candidate, not a frozen formula. Planning Verifier must confirm that the binary Oja-normalized update is the best balance of interpretable association, boundedness, deterministic execution and independence from M06-001.


### 3. Host integration order

1. graph.current_step() equals t;
2. host schedules all spikes for t via SparseGraph::schedule_spike;
3. host calls HebbianEngine::process_step with the complete spike set for t;
4. host advances graph via drain_due(t+1).

Weight changes affect only future schedule_spike calls. Already queued events retain the signed current captured when scheduled. M06-002 must not change M03 scheduler semantics or M06-001's API.

### 4. Transaction and graph invariants

- Validate graph identity, exact current step, strictly increasing rule step, unique live neuron IDs and all candidate numeric values before mutation.
- Compute candidate updates in temporary memory.
- Use one atomic graph weight batch; do not mutate one synapse at a time.
- Commit rule bookkeeping only after graph batch success.
- On any error, graph weights and rule bookkeeping remain unchanged.
- Preserve synapse ID/generation, endpoints, polarity, delay and topology.
- A successful no-op must not increment graph mutation revision.
- Do not change M05 snapshot wire bytes.

### 5. Enable/disable

- Disabled mode performs no weight changes and does not retain activity for later use.
- Re-enable has no latent learning because the rule has no traces.
- Step bookkeeping remains strictly increasing while enabled or disabled.
- Exact disabled reporting behavior will be frozen in the vectors.


### 6. Public API and report contract

Candidate public API names and signatures:
- `HebbianConfig { eta: f64, w_max_na: f64 }`.
- `HebbianEngine::new(config) -> Result<HebbianEngine, HebbianError>`.
- `HebbianEngine::set_enabled(enabled: bool)`.
- `HebbianEngine::process_step(&mut self, graph: &mut SparseGraph, step: SimStep, spikes: &[NeuronId]) -> Result<HebbianStepReport, HebbianError>`.
- `HebbianWeightUpdate { synapse_id, old_weight_na, new_weight_na, delta_na, reason }`.
- `HebbianUpdateReason::{CoActivityPotentiation, PostOnlyDepression}`.
- `HebbianStepReport { step, enabled, spike_count, visited_incoming_excitatory_count, potentiated_count, depressed_count, weight_updates }`.

Report rules:
- `weight_updates` contains only edges whose numeric weight actually changed; entries are sorted by SynapseId.
- `potentiated_count` and `depressed_count` count changed records by reason and sum to `weight_updates.len()`.
- `visited_incoming_excitatory_count` counts every incoming excitatory edge inspected for active targets, including edges already at a bound that therefore do not change. Inhibitory edges are not counted.
- A disabled successful step reports `enabled=false`, zero visited edges, zero counts and an empty update list. It validates graph identity, exact current step, unique live spike IDs and monotonic step order before committing the step guard.
- An enabled step with no active target or no incoming excitatory edges returns a successful no-op report.
- A successful no-op does not advance graph mutation revision.
- The engine binds to one graph instance and accepts exactly `graph.current_step()`; a repeated or decreasing step is rejected.
- All candidate values and report records are computed before one atomic graph batch. The engine commits graph identity and last-processed-step bookkeeping only after the graph batch succeeds. Any error leaves graph weights and engine bookkeeping unchanged.
- There is no per-synapse trace state and no snapshot DTO in this task. The host must retain the engine instance for duplicate-step protection during its in-memory lifetime.

## Alternatives considered

1. **Unbounded additive Hebb (w += eta):** rejected because repeated co-activity can grow without bound.
2. **Independent per-edge soft-bound Hebb:** simpler candidate; does not include the postsynaptic-only depression term and was not selected as the current candidate.
3. **Binary Oja-style update (current candidate):** selected for review; binary x/y activity gives a bounded per-edge update and explicit postsynaptic-only depression without a population-wide normalization pass.
4. **Per-target incoming L1 budget:** rejected for this task because it introduces cross-edge coupling and interacts awkwardly with independent STDP updates; reconsider only with a dedicated normalization requirement.
5. **Temporal co-activity traces:** rejected for this task because it overlaps M06-001 STDP semantics and blurs rule attribution.
6. **Apply to inhibitory synapses identically:** rejected for the initial rule because increasing inhibitory magnitude under co-activity does not represent the intended excitatory association; inhibitory plasticity needs a separately specified objective.

## Consequences and open questions

- A memoryless rule can be deterministic and needs no per-synapse snapshot state.
- The candidate Oja update requires incoming-synapse lookup for active targets, not a full graph scan.
- The benchmark must vary fan-in, active-target density and co-activity density to measure incoming-edge traversal and update cost.
- Planning Gate must decide whether to freeze the binary Oja candidate or choose the simpler soft-bound alternative.
- Hebbian co-activity is an association statistic, not evidence of semantic similarity, truth or causality.
- M06-003 retains homeostasis, rule composition order and bounded learning-event audit.
