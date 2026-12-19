# M03-001 — Sparse graph and deterministic spike-event propagation

- Task ID: M03-001
- Milestone: M03 / V0.3
- Status: ACCEPTED and MERGED — PR #11 squash merge `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; post-merge Windows/Linux CI and Repository Backup passed.
- Owner: Project owner (routine execution delegated to AI by GOV-AUTONOMY-001)
- Risk: R2 public API, graph lifecycle and event scheduling; AI Technical Lead owns routine design, AI Verifier checks frozen invariants and reference vectors.
- Baseline: main after M03 planning PR #10 merge `37ce7c3543d1622de52cf96dc05350e1895c728b`
- Planning branch: `planning/M03-001-sparse-graph` (merged); implementation branch: `feat/M03-001-sparse-graph`.

## 1. Problem

M02 provides an accepted, replaceable single-neuron model. NeuralCore still has no stable graph-level neuron/synapse identity, directed sparse adjacency, delayed event queue or deterministic event delivery. FR-001 and FR-003 therefore remain unimplemented.

## 2. Objective

Implement a deterministic sparse directed graph that owns generation-safe neuron/synapse identities and propagates emitted spike events through weighted, delayed synapses to valid target IDs. The graph/scheduler must remain independent of concrete neuron-model implementations.

## 3. Prerequisites

- M02 / V0.2 ACCEPTED and merged in PR #9 at `47652a6435f17e32b47500f465ce902c9fbcc3eb`.
- ADR-015: `docs/decisions/ADR-015-sparse-graph-and-event-semantics.md`.
- Frozen vectors: `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md` v1.0.0.
- FR-001, FR-003 and FR-015 mappings in `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`.
- M03 does not change ADR-014, LIF integration, or the `NeuronModel` contract.

## 4. Scope

### Allowed paths

- `src/graph/**`
- `src/domain/**` and `src/contracts/**` only for graph IDs, event envelopes and typed errors required by M03
- `src/simulation/**` only for graph event scheduling/dispatch integration
- `tests/**` for graph, lifecycle and event propagation tests
- `examples/**` for a deterministic graph trace example
- `benches/**` for the informational sparse-graph baseline
- `Cargo.toml` only to register a dependency-free benchmark target
- `docs/**`, task/status/ledger/traceability files, ADR and frozen benchmark documents

### Explicitly out of scope

- STDP, Hebbian learning, plasticity, automatic edge creation/pruning or homeostasis
- Sparse activation budgets, routing/attention or inhibition policy beyond the sign of a delivered synaptic contribution
- Knowledge, concepts, memory, persistence/snapshots or replay
- Runtime registry, hot swap, plugin loader, distributed graph or parallel scheduler
- GPU/SIMD/multithreading and performance claims beyond measured informational baselines
- Any change to M02 LIF numerical or spike semantics

## 5. Frozen graph and ID contract

1. Use typed `NeuronId` and `SynapseId` values containing a slot and generation counter. IDs are ordered, copyable value handles; memory addresses are never identities.
2. Slots may be reused. Removing an entity invalidates its old ID before the slot can be allocated again. If a generation counter reaches `u32::MAX`, retire that slot permanently rather than wrapping.
3. Graph storage is sparse adjacency; do not allocate a dense V×V matrix. Use deterministic ordered iteration for graph queries and event scheduling.
4. The graph owns neuron identity and graph metadata, not concrete `NeuronModel` instances. The host remains responsible for invoking neuron models and mapping their emitted spikes to graph step indices.
5. A directed ordered pair `(source, target)` may have at most one synapse. A duplicate add returns `DuplicateSynapse`; it never silently replaces or duplicates an edge. The reverse edge is independent.
6. Self-synapses are allowed and treated like any other directed edge. This is an explicit recurrent-network capability, not an accidental special case.
7. Synapse polarity is `Excitatory` or `Inhibitory`. `weight_na` is a finite, non-negative magnitude in nA; polarity supplies the sign. Zero weight is valid and still represents a structural edge.
8. `delay_steps` is a positive integer count of simulation steps. Zero delay is invalid. M03 does not support sub-step event delivery.
9. A delivered event contributes `+weight_na` for excitatory or `-weight_na` for inhibitory synapses. The scheduler returns ordered delivery records; the caller/host decides how to aggregate them into a target model's next input. The graph does not mutate LIF state.
10. Event timestamps are discrete `SimStep(u64)` indices. Step 0 is the initial boundary; an event emitted at completed step n over a synapse with delay d is due at the start of step n+d.
11. The scheduler advances one step at a time. `drain_due(n)` is valid only when n is exactly the next step after the last drained step. It returns only events due at n, sorted by the frozen tie-break key.
12. Event IDs are monotonically increasing u64 values starting at 1 and are never reused. Pending events snapshot the synapse's signed current and delivery step; later synapse updates affect future spikes only. Event-ID overflow is a typed error and scheduling a spike is transactional across all outgoing synapses.
13. At most one spike emission per source neuron per completed step may be scheduled. Duplicate scheduling returns a typed error without enqueuing partial events.

## 6. Required implementation

1. Add generation-safe slot allocators for neuron and synapse IDs, including stale-handle rejection, slot reuse and generation-overflow retirement.
2. Add sparse directed adjacency with node/synapse add, query, update and remove operations; support in/out-neighbor queries and graph statistics.
3. Add typed synapse polarity, non-negative nA weight, positive step delay and duplicate-edge protection.
4. Add a deterministic event scheduler with transactional fan-out scheduling, sequential step advancement, due-event delivery and stable tie-breaking.
5. Removing a synapse cancels its queued events. Removing a neuron removes all incident synapses and cancels every queued event where it is source or target.
6. Add trace records that explain source spike, traversed synapse, target, scheduled delivery step, delivered step, signed current contribution and cancellation reason.
7. Add a deterministic graph trace example and an informational benchmark for two frozen graph sizes.
8. Keep the public graph/scheduler independent of LIF concrete types. Include a conformance/integration test that uses the accepted M02 `LifNeuron` only as a spike producer, plus a fake model where useful.

## 7. Acceptance criteria (frozen before implementation)

- [x] Neuron and synapse IDs are generation-safe; deleted handles are rejected and reused slots receive a different generation.
- [x] Generation overflow retires a slot; IDs never wrap or alias an older entity.
- [x] Sparse adjacency supports directed edges, reverse edges, allowed self-edges, one-edge-per-ordered-pair uniqueness and deterministic queries.
- [x] Invalid source/target IDs, duplicate edges, non-finite/negative weights and zero delay return typed errors without partial graph mutation.
- [x] Single-edge, multi-hop, branch, fan-in, excitatory and inhibitory fixtures match every frozen delivery step and signed contribution.
- [x] No target receives an event before its due step; each delivered event names exactly one live target and source.
- [x] Removing a node or synapse removes relevant adjacency and cancels all associated pending events; no dangling event or synapse remains reachable.
- [x] Same-step events are delivered in the frozen deterministic order; 100 identical replays produce byte-for-byte equivalent delivery traces and final graph statistics.
- [x] Scheduling fan-out is transactional on event-ID or step-index overflow; no partial event set is enqueued.
- [x] A source cannot schedule more than one spike emission for the same completed step.
- [x] Updating a synapse changes future emissions only; already queued events retain the polarity-derived current and delivery step captured when scheduled.
- [x] M02 LIF spike time maps to the expected graph step in the frozen integration fixture; M02 behavior remains unchanged.
- [x] Graph trace example matches the frozen expected trace.
- [x] Windows/Linux exact-head CI passes format, check, Clippy with warnings denied, tests, docs, build, CLI smoke, graph example and benchmark.
- [x] Fresh-checkout repeat passes on both OS; AI Verifier PASS and M03 Gate Review ACCEPTED before M04/M05 implementation is unlocked.

## 8. Tests and evidence

Frozen fixture and benchmark procedure: `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md`.

| Test group | Purpose | Expected |
|---|---|---|
| ID lifecycle | stale IDs, slot reuse, generation overflow | exact frozen generation values; no alias |
| Graph structure | direction, uniqueness, self-edge, query/update/delete | exact frozen adjacency |
| Event timing | delay, no early delivery, sequential steps | exact delivery step |
| Propagation | single/multi-hop, branch, fan-in, excitation/inhibition | exact ordered event list and signed nA |
| Deletion | remove source/target/synapse with queued events | no dangling edge or queued delivery |
| Determinism | 100 repeated identical schedules | identical trace and stats |
| Integration | M02 LIF spike to graph event | step mapping matches frozen fixture |
| Benchmark | 1k/5k and 10k/50k graph fixtures | informational construction/propagation/working-set measurements only |

No benchmark performance threshold is claimed in M03.

## 9. Risk and compatibility

- Public API: introduces graph IDs, graph/synapse/event types; no M02 API changes permitted.
- Dependencies: remain dependency-free.
- Persistence: graph state is not durable in M03; M05 owns snapshot/restore.
- Performance: ordered maps prioritize determinism; record measurements before considering alternate storage.
- Rollback: PR branch only; revert the M03 merge commit if integration breaks M02; no force push or history rewrite.

## 10. Decision

- AI Technical Lead: M03-001 ACCEPTED and merged; post-merge Documentation CI, Rust CI and Repository Backup passed.
- AI Verifier: must independently check the frozen docs and implementation evidence before M03 Gate.
- Owner authorization required: NO; routine graph design and Git operations are delegated under GOV-AUTONOMY-001.

## 11. Current implementation evidence

- Tested code head: `8804c06915b742a89405b77ad5661efacdadd305`.
- Exact-head Documentation CI: run `50538477269`; Ubuntu／Windows PASS.
- Exact-head Rust CI: run `50538477293`; Ubuntu／Windows PASS; 58 tests passed per OS, 0 failed.
- Formatting, check, Clippy, docs, build, CLI smoke, LIF demo/benchmark, graph demo and graph benchmark all passed.
- Graph benchmark event counts: 5,750／57,500 scheduled and delivered for the small／medium fixtures; results are informational only.
- Fresh-checkout repeat on the updated code tree passed: Documentation CI `50538626314` and Rust CI `50538626426` on Windows/Linux. AI Verifier PASS and M03 Gate Review ACCEPTED. PR #11 merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; post-merge Documentation CI `50539177281`, Rust CI `50539177331`, and Repository Backup `50539177249` all passed. Backup artifact `17330263047` restored to the exact main HEAD and restored docs validation passed.
