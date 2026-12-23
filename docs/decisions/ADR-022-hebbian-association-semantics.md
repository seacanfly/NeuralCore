# ADR-022 — Deterministic Hebbian Association Semantics

- Status: PROPOSED; not frozen; no production implementation authorized.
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
- Source-only, target-only, unrelated and reverse-direction-only activity do not strengthen the directed synapse.
- There is no temporal trace and no cross-step pairing in this rule. Delayed STDP association remains M06-001's separate responsibility.
- Each neuron may appear at most once in the step input.
- The rule is memoryless apart from enabled state, last processed step and graph-instance binding; no per-synapse learning trace or snapshot DTO is required.

### 2. Candidate bounded Hebbian update

For each active target with at least one co-active incoming excitatory synapse:

\[
\widetilde{w}_{ij}=\min(w_{ij}+\eta, w_{max})
\quad\text{if } x_i=x_j=1
\]

\[
\widetilde{w}_{ij}=w_{ij}
\quad\text{otherwise}
\]

where x is binary spike activity and eta is a finite positive per-event learning increment.

Then apply per-target incoming excitatory L1 normalization only when the candidate sum exceeds the configured target budget B:

\[
s_j=\sum_{i\to j,\;EXC}\widetilde{w}_{ij}
\]

\[
w'_{ij}=\widetilde{w}_{ij}\min(1,B/s_j)
\]

Candidate constraints:
- w_min = 0; all initial and resulting magnitudes are finite and non-negative.
- w_max is finite and positive.
- B is finite and positive.
- Existing incoming excitatory sum must be finite and <= B before a learning event; an invalid pre-existing state is rejected rather than silently repaired.
- Normalization applies to all incoming excitatory edges of a target only when at least one incoming excitatory edge is co-active. It can therefore reduce non-coactive incoming weights when the target's budget is exceeded; this competitive side effect must be explicit in tests and reports.
- Inhibitory synapses are ineligible and unchanged by this Hebbian rule. Inhibitory plasticity is not inferred from this association rule.
- No update is emitted for a target with no co-active incoming excitatory edge.
- Updates and reports are ordered by SynapseId; targets are processed in stable NeuronId order.
- If no normalization is needed, only co-active synapses change.
- No floating-point sum is allowed to overflow or become non-finite; any invalid candidate rejects the whole step before graph or rule state mutation.

This is a candidate, not a frozen formula. Planning Verifier must examine whether per-target normalization is appropriate for the stated association goal and whether its competitive effect is acceptably bounded.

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

## Alternatives considered

1. **Unbounded additive Hebb (w += eta):** rejected because repeated co-activity can grow without bound.
2. **Independent per-edge soft-bound Hebb:** candidate alternative; simpler and avoids competition, but does not impose a target-level incoming strength budget.
3. **Oja-style activity-dependent normalization:** candidate alternative; mathematically principled but introduces a different update law and requires deciding continuous/binary activity scaling.
4. **Per-target incoming L1 budget (candidate above):** offers explicit local capacity and deterministic normalization but can weaken non-coactive incoming edges. Requires verifier review and clear owner-facing explanation.
5. **Temporal co-activity traces:** rejected for this task because it overlaps M06-001 STDP semantics and blurs rule attribution.
6. **Apply to inhibitory synapses identically:** rejected for the initial rule because increasing inhibitory magnitude under co-activity does not represent the intended excitatory association; inhibitory plasticity needs a separately specified objective.

## Consequences and open questions

- A memoryless rule can be deterministic and needs no per-synapse snapshot state.
- The candidate target-local normalization requires incoming-synapse lookup for active targets, not a full graph scan.
- The benchmark must vary fan-in and co-activity density to measure normalization cost.
- Planning Gate must decide whether to freeze the L1 normalization candidate or choose a simpler Oja/soft-bound alternative.
- Hebbian co-activity is an association statistic, not evidence of semantic similarity, truth or causality.
- M06-003 retains homeostasis, rule composition order and bounded learning-event audit.
