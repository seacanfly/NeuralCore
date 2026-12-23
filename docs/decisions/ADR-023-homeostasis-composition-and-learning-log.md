# ADR-023 — Activity Homeostasis, Rule Composition and Bounded Learning Events

- Status: ACCEPTED — M06-003 Planning Gate accepted 2026-12-24; implementation remains subject to the frozen scope and Implementation Gate.
- Date: 2026-12-23.
- Milestone: M06 — Fixed-Topology Synaptic Plasticity.
- Task: M06-003.

## 1. Verified constraints

- SparseGraph exposes incoming_synapses, all_synapses, synapse and update_synapse_weights_atomic, but no public canonical neuron enumeration.
- Hebbian commits one atomic batch and stores graph identity/last step. STDP commits one atomic batch and stores per-synapse pre/post traces (snapshot schema v2).
- Both engines currently commit independently; sequential calls do not form a cross-rule transaction.
- LifNeuron parameters are immutable through the public API; SparseGraph does not own/step neuron models.
- SnapshotCodec is schema v2; SnapshotStore atomically commits one complete codec payload into a two-slot store. M05-004 ModuleStatePackage is in-memory only, not a durable snapshot format.

This ADR remains a proposal; no production implementation is authorized.

## 2. Homeostasis proposal

### Preferred: bounded multiplicative synaptic scaling

Measure a fixed, explicit population and scale each member's existing incoming excitatory weights. Do not change LIF thresholds or neuron parameters in M06-003.

This fits the existing graph/plasticity boundary, preserves fixed topology, and composes with STDP/Hebbian. A population member with no incoming excitatory edge can be measured but cannot be corrected; record this limitation rather than silently adding intrinsic adaptation.

Proposed constants (subject to Planning Verifier):
- Window: fixed at exactly 10 consecutive processed simulation steps for M06-003; it is not a runtime configuration field.
- Activity: unique spikes per population neuron per window; max one per step.
- Rate: r=n/10 spikes per processed step (not Hz; no dt dependency).
- Target r*=0.2 spikes/step (2 spikes/window).
- Config validation: target is finite in [0,1]; gain is finite in (0,1]; factor bounds are finite and satisfy 0<min<=1<=max; weight bounds are finite with 0<=min<max. Requiring the factor interval to contain 1 guarantees an exact no-op at the target rate. Window length is a fixed constant, not a configurable field.
- Gain eta=0.5.
- Factor f=clamp(1+0.5(0.2-r), 0.5, 1.5).
- Weight w'=clamp(f*w, 0, 2.0 nA).
- Apply only to existing incoming excitatory synapses; inhibitory edges remain unchanged.
- Apply after STDP and Hebbian on the tenth step, then reset window counters.
- Population is non-empty, sorted, duplicate-free and immutable; construction validates each generation-safe NeuronId against the bound graph, and every step revalidates that the IDs are still live (same-graph topology mutation can otherwise stale a member). No implicit graph enumeration.
- In Combined mode, the common interval is exactly [0, w_max]: STDP w_min=0 and w_max, Hebbian w_max, and Homeostasis w_min=0 and w_max must agree (default [0,2] nA). Hebbian's frozen API has no configurable positive minimum, so allowing STDP/Homeostasis w_min>0 would let Hebbian depress a weight below the next STDP step's minimum. Coordinator construction rejects mismatches and any pre-existing graph weight outside [0,w_max].

Analytic values for initial weight 1.0 nA:

| Spikes / 10 steps | Rate | Factor | New weight |
|---:|---:|---:|---:|
| 0 | 0.0 | 1.10 | 1.10 nA |
| 1 | 0.1 | 1.05 | 1.05 nA |
| 2 | 0.2 | 1.00 | 1.00 nA |
| 3 | 0.3 | 0.95 | 0.95 nA |
| 10 | 1.0 | 0.60 | 0.60 nA |

For w=1.95 nA and zero spikes, raw 2.145 is upper-clamped to 2.0 nA.

### Rejected for this task: intrinsic excitability adaptation

It could affect neurons with no incoming excitatory edges, but requires mutable neuron-model parameters and a graph/model ownership contract that do not exist. It expands scope and snapshot semantics; revisit only under a separate ADR if experiments show synaptic scaling is insufficient.

## 3. Composition and failure semantics proposal

Combined mode order: **STDP → Hebbian → Homeostasis**. All active rules consume the same complete duplicate-free spike set and SimStep. The first processed step is the graph's current step; a window begins on that first call and closes after exactly ten consecutive successful process calls (it is not aligned by SimStep modulo 10). Homeostasis runs only on the tenth call of each window, after including that call's spikes. Within each rule, updates sort by SynapseId; across rules, events follow rule order. Multiple updates to one edge form a continuous before/after chain.

Preferred transaction: pure proposal/commit pipeline, not sequential calls to today's committing APIs:
1. Validate graph identity, step, population, spikes, config and log counter capacity. After the first processed step, require exact contiguous SimSteps (previous+1); the first step must equal graph.current_step. A gap is rejected before mutation.
2. Obtain STDP proposal against current graph weights.
3. Apply proposed weights to a deterministic in-memory overlay.
4. Obtain Hebbian proposal against that overlay; update overlay.
5. At a window boundary, obtain Homeostasis proposal against the updated overlay.
6. Build ordered per-rule events and one final unique-synapse batch; preflight log sequence/drop arithmetic and prepare the next bounded log state.
7. Call update_synapse_weights_atomic exactly once with final weights.
8. Only after graph success, commit proposed engine/window states and replace the prebuilt log; these moves must be infallible.

STDP/Hebbian mathematical rules remain unchanged. Their existing direct process_step APIs should use the same proposal machinery but commit their own single-rule batch. Any proposal/preflight/final batch error leaves graph weights, traces, counters and log unchanged. Existing STDP reports can contain a zero-delta candidate for an incident synapse; the coordinator filters these out of the event log. Only per-rule candidates whose resulting weight differs from the overlay's prior weight produce events. A sequence of intermediate per-rule events may net to the original final weight; this is still a valid ordered rule-effect audit, while the graph's atomic batch remains a no-op. Do not rollback with a second graph write because mutation_revision would still change and invalidate continuations.

## 4. Bounded event log proposal

Each event: sequence u64 (starts at 1), SimStep, rule, typed reason, SynapseId, source/target NeuronId, weight_before_na, weight_after_na. Reasons: STDP timing potentiation/depression; Hebbian co-activity potentiation/post-only depression; Homeostasis above-target depression/below-target potentiation.

Only actual weight changes are logged; zero-delta and clamp no-ops are omitted. Ordering is rule order then SynapseId.

- Default capacity 4,096; configurable 1..=1,000,000.
- Fixed-capacity FIFO/ring; evict oldest on overflow.
- dropped_event_count includes every evicted record, including records immediately evicted when an append batch exceeds capacity.
- Sequence and dropped count use checked u64 arithmetic; preflight overflow before graph commit.
- Persist retained records, next sequence and dropped count. A zero-weight excitatory edge remains zero under multiplicative scaling; the controller cannot revive zero-weight edges or correct members with no incoming excitatory edges. This is an explicit limitation, not an implicit structural-growth rule.

## 5. Ablation modes

Coordinator has one immutable mode: StdpOnly, HebbianOnly, HomeostasisOnly or Combined. It constructs/runs only selected engines. Inactive rules are not called and cannot advance hidden state or append events. Compare fresh graph/coordinator fixtures with identical topology and spike streams. Runtime mode switching is out of scope.

## 6. Snapshot and M05 compatibility proposal

Select for Planning Gate: SnapshotCodec schema v3 with an optional versioned PlasticityCoordinatorSnapshot in the same payload. Reject a sidecar because SnapshotStore's two-slot transaction commits one payload; separate graph and sidecar files are not crash-atomic.

- Preserve the public legacy SnapshotCodec::encode / encode_with_limits schema-v1 writer byte-for-byte. Preserve the historical schema-v2 representation as a migration intermediate with a private/schema-specific v2 encoder. encode_current / encode_current_with_limits become schema-v3 writers with plasticity=null; add explicit stateful v3 encode entry points. Do not route the v1→v2 migration through the new current-v3 encoder.
- RestoredNetwork returns the optional DTO; caller restores/rebinds engines to the decoded graph.
- v1→v2 remains the existing M05-003 migration; v2→v3 adds plasticity:null; v1→v3 follows v1→v2→v3 using a schema-v2-specific intermediate encoder. Decoder must continue accepting v1 and v2 historical payloads as well as v3.
- Preserve existing v1/v2 golden fixtures and bytes; add v3 empty/populated fixtures.
- Persist coordinator mode/config, STDP traces, Hebbian config/last step, homeostasis population/window counters/last step, log capacity/records/next sequence/dropped count.
- Never serialize graph identity tokens. Restore validates all generation-safe IDs, ordering, DTO versions and graph-step consistency before exposing a coordinator.

This is an M06-driven, explicitly versioned M05 codec extension. It requires an accepted compatibility decision and migration fixtures before implementation.

## 7. Vectors, benchmark and Planning Gate

HC-001..039 are proposed in docs/planning/M06-003-reference-vectors.md. HC-013 freezes one overlapping-rule arithmetic chain using an existing STDP trace snapshot, Hebbian co-activity and a homeostasis window boundary. MB-001..009 and deterministic generators are proposed in docs/planning/M06-003-benchmark-spec.md. Complexity target: O(E+P+L) per processed step (E traversed synapses, P population, L emitted events); no full graph clone and no unbounded event history. Benchmarks report throughput and memory, but no hardware-independent absolute ops/s target is imposed.

Planning Gate requires acceptance of the formula/population, proposal/commit transaction, event schema/overflow, v3 migration, HC vectors/tolerances, MB fixtures/complexity, verification guide, read-only Planning Verifier PASS and Gate ACCEPTED. Until then ADR-023 remains PROPOSED and production code changes are prohibited.


## 8. Verifier clarifications incorporated into the accepted design

- Window alignment is call-count based: the first successful call is the first step of a window, regardless of the numeric SimStep value. Ten consecutive successful calls close one window. Snapshot state must make the partial-window start and processed-call count unambiguous.
- A fixed population is revalidated against the live graph on each call; graph identity alone does not detect removal/reuse of a NeuronId in the same graph.
- Multiplicative scaling cannot increase a zero-weight edge. No-incoming-edge and all-zero-incoming-edge populations are measured but may remain uncorrectable.
- The shared combined interval is [0,w_max] because the frozen Hebbian API has no positive minimum parameter.
- SnapshotCodec v3 must preserve the legacy v1 writer and v2 migration step explicitly; encode_current cannot be reused as the v1→v2 encoder after it becomes a v3 writer.
- HC-015 uses a private test-only proposal-failure seam to fail after an earlier rule proposal has been prepared; it must not rely on a mismatched weight bound that coordinator construction correctly rejects.
- HC-001..039, MB-001..009 and the verification guide are the complete planning inventory. All IDs and workload inputs must agree exactly.
