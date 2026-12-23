# M06-002 Planning Verifier Review — 2026-12-23

- Task: M06-002 — Deterministic Hebbian Association Rule.
- Reviewed branch: plan/M06-002-hebbian-association.
- Reviewed planning head: 9694f35acc52c91e5f844135ec24f716e87ef9f0 (before this verifier refresh).
- Baseline main: 327d6e275e76b714b71babdeb57d242da101ca01.
- Read-only review: PASS WITH PROCESS LIMITATION.
- Production implementation authorization: NOT GRANTED by this review; only the Planning Gate may unlock implementation.
- Independent second-agent availability: unavailable in this execution environment. This is a separate read-only review pass by the same model, not an independent second-agent review. The limitation must remain visible in the Planning Gate record.

## 1. Reviewed artifacts

- tasks/M06-002-hebbian-association.md
- docs/decisions/ADR-022-hebbian-association-semantics.md
- docs/benchmarks/M06-002-hebbian-reference-vectors.md
- docs/benchmarks/M06-002-hebbian-benchmark.md
- docs/verification/M06-002-hebbian.md
- docs/FEATURE_VERIFICATION_CATALOG.md (M06-001/M06-002 rows)
- workstreams/M06-001.md and workstreams/M06-002.md
- PROJECT_LEDGER.md
- Current implementation contracts: src/plasticity/stdp.rs, src/graph/sparse.rs, src/domain/graph.rs and src/lib.rs on main.

## 2. Candidate semantics reviewed

The candidate update is the binary Oja-style rule on normalized excitatory weight `u = w / w_max`:

`u' = u + eta * y * (x - y * u)`

where `x,y ∈ {0,1}`, `0 < eta <= 1`, and `u ∈ [0,1]`.

Case analysis:
- `y = 0`: `u' = u`; source-only activity has no effect.
- `y = 1, x = 1`: `u' = (1-eta)u + eta`; co-activity strengthens toward the upper bound.
- `y = 1, x = 0`: `u' = (1-eta)u`; postsynaptic-only activity depresses that incoming excitatory weight.
- Every case remains in [0,1] for the candidate eta range. With finite positive `w_max`, the reconstructed weight remains finite and in [0,w_max].
- Reciprocal directed edges both qualify when both endpoints spike; the rule updates only edges that already exist. This is explicitly documented and avoids falsely claiming that same-step binary co-activity distinguishes reciprocal orientation.
- Inhibitory synapses are explicitly excluded; no inhibitory weight is changed.
- There is no population L1 normalization or hidden full-graph pass. Only incoming excitatory synapses of active targets are visited.
- No per-synapse trace exists; no per-synapse snapshot DTO is required. Step monotonicity and graph-instance binding are ephemeral engine guards, not durable learning state.

## 3. API and transaction feasibility

Read-only source inspection confirms:
- SparseGraph exposes incoming_synapses(NeuronId), current_step() and the graph's deterministic ID-ordered synapse records.
- The crate has a crate-visible atomic update_synapse_weights_atomic operation, which validates all IDs, duplicates and finite non-negative weights before mutation and advances graph revision only when a weight changes.
- The graph identity token is crate-visible and can bind a Hebbian engine to one graph instance.
- SimStep, NeuronId, SynapseId and synapse polarity contracts already exist; no M03 topology change is needed.
- Existing StdpEngine demonstrates the required transaction pattern: compute candidate updates first, apply one atomic batch, then commit rule bookkeeping.
- A Hebbian implementation can therefore remain in the existing plasticity module without a new dependency or M05 snapshot wire-format change.

## 4. Test and benchmark review

- HB-001..015 cover config boundaries, co-activity, source-only and target-only controls, existing directed-edge eligibility, repeated saturation, Oja post-only depression, bounds, transactional failures, graph invariants including self-loop, step/duplicate rejection, enable/disable, deterministic replay, memoryless state, report reason/counts, rule ablation and 10,000-step stability.
- The test plan explicitly treats target-only activity as depression, not as a no-op.
- The reciprocal-edge case is accurately specified: both existing directions update when both endpoints spike; no edge is created.
- The 9 benchmark fixtures cover 1k/10k/100k edges, fan-in 10/10/100, three deterministic activity densities, 5 warm-up + 100 measured steps and replay.
- Canonical serialization, SplitMix-style integer activity generator, event counts, byte lengths and SHA-256 fixture hashes are recorded in the benchmark specification. Hashes were generated from the documented canonical serialization using Python SHA-256; the implementation must reproduce them before the benchmark is accepted.
- No runtime tests or benchmarks have been run for M06-002 because production source changes are still gated.

## 5. Scope, dependency and safety checks

- M03 graph/scheduler dependency: ACCEPTED / MERGED.
- M05 Aggregate Gate dependency: ACCEPTED.
- M06-001 STDP: merged at 327d6e275e76b714b71babdeb57d242da101ca01; final-head PR Rust/Docs and post-merge Rust/Docs/Backup all PASS.
- M06-003 homeostasis, rule composition and bounded learning-event audit remain out of scope.
- M07 structural plasticity remains out of scope.
- No semantic truth, causality or knowledge-quality claim is made.
- No source path was changed by the M06-002 planning work.
- No Critical or High design defect was identified in the reviewed candidate or report contract.

## 6. Required final Planning Gate checks

1. Confirm all planning files are internally synchronized and exact-head Documentation CI passes on both Ubuntu and Windows.
2. Freeze ADR-022, HB vectors and the 9 benchmark fixture hashes with explicit version/status.
3. Confirm the benchmark generator's Rust implementation must match all canonical hashes/counts before any performance claim.
4. Keep the same-model/no-second-agent limitation visible; do not label this review independent second-agent verification.
5. Only after Planning Gate ACCEPTED may implementation begin on a new isolated implementation branch.

## 7. Verifier conclusion

PASS WITH PROCESS LIMITATION for the current planning candidate. The mathematical update is bounded under the stated domain; the API/transaction path is feasible; scope separation and negative controls are clear. This review does not freeze the specification and does not authorize production implementation. Planning Gate remains the required decision point.
