# M04-001 — Selective sparse activation and competitive inhibition

- Task ID: `M04-001`
- Milestone: M04 / V0.4
- Risk level: R2
- Planning Status: READY (Planning Gate only)
- Implementation Status: IN_PROGRESS — PR #14
- Planning baseline: `main` at `d6046cf5dce47a503d79c029f7bcbc266eceb28a` (PR #13 merged).
- Current main after docs PR #15: `8c21632c510f9019ded452ede8dd5de5244a258f`.
- Current implementation PR #14 head: `e40c241c3a42ff0c2c0076168afaf0c655788a4f`; exact-head CI pending.
- Planning branch: `planning/M04-001-sparse-activation` (merged into main via PR #13).
- Implementation branch: `feat/M04-001-sparse-activation` (PR #14; first implementation slice committed; exact-head verification pending).
- Previous dependency: M03-001 ACCEPTED and merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`
- Frozen ADR: `docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`
- Frozen reference vectors: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0

## 1. Problem

M03 provides a sparse directed graph and deterministic delayed event delivery, but it does not decide which event-reached neurons should enter an activation episode. A future activation policy must process only the active frontier, enforce explicit depth/event/activation budgets, support configurable competition and input gating, and explain every activation or suppression without scanning the entire graph.

## 2. Objective

Implement a deterministic, model-agnostic sparse activation episode over `SparseGraph`. The engine must use M03 event scheduling, process only event-reached active nodes, enforce global and per-region budgets, expose replaceable policy/gate contracts, and return an auditable activation path trace plus recall/false-activation metrics.

Requirements: FR-004, FR-015; NFR-001, NFR-002, NFR-003, NFR-005, NFR-006, NFR-008.

## 3. Scope

### Required
- A stateless-per-episode `ActivationEngine` that operates on `&mut SparseGraph`; it does not own the graph or concrete `NeuronModel` instances.
- An active frontier / active queue that schedules only accepted seeds and event-reached candidates.
- `RegionId` and an external region assignment map; missing assignments resolve to a documented default region.
- Configurable maximum propagation depth, events processed per simulation step, total activations, activations per region and step advances per run/resume call.
- A replaceable `ActivationPolicy` contract with deterministic built-in `TopKPerRegionPolicy` and `ThresholdInhibitionPolicy`.
- A replaceable `InputGate` contract with an explicit allow-all default.
- Deterministic candidate score aggregation from M03 signed current contributions; inhibitory input reduces the candidate score.
- Activation path trace, decision/reason codes and counters for visited active nodes, processed edges/events, activated, inhibited, gate-rejected and budget-truncated candidates.
- A deterministic demo, sparse/noise scaling tests and an informational benchmark.

### Explicitly out of scope
- LIF membrane integration changes or concrete neuron-model ownership.
- STDP, Hebbian learning, eligibility traces, homeostasis or any weight updates.
- Structural plasticity, automatic edge creation/deletion or graph rewiring.
- Knowledge, concept semantics, memory, retrieval, encoder/model adapters or claims of cognition.
- Persistence of an in-progress activation episode; continuation state is explicit and resumable in memory, but M05 v1.0 snapshots only completed, quiescent episodes.
- Parallel/distributed activation scheduling or GPU execution.

## 4. Frozen episode semantics

1. Seeds are validated, duplicate seed IDs are rejected, and the unique seeds are sorted by `NeuronId`, passed through `InputGate`, and admitted subject to the same global/per-region activation budgets as later candidates. Configuration, seed IDs and budgets are validated before the first graph mutation.
2. An activation episode starts at the graph's current completed `SimStep`; precondition: the graph has no pending events and no seed has already emitted at that step.
3. Every accepted active neuron schedules at most one spike for that completed step through M03 `SparseGraph::schedule_spike`. The graph remains the sole owner of event IDs, delays and the pending event queue.
4. The engine advances only with sequential `SparseGraph::drain_due` calls. It never enumerates all graph neurons. The only source-node work is performed for accepted active-frontier neurons.
5. Due events are already ordered by M03 as `(target, source, synapse, event_id)`. At each step, process the first `max_events_per_step` events; excess due events are explicitly recorded as budget-truncated and are not re-enqueued.
6. For each target, sum `signed_current_na` in delivered-event order using f64 left-to-right accumulation. The candidate depth is the minimum `source_depth + 1` among its triggering events. The primary path is the lexicographically smallest `(depth, source_id, synapse_id, event_id)`; all triggering event IDs are retained in deterministic order.
7. A neuron may activate at most once per episode. A candidate with non-finite score, score not greater than zero, depth above the configured maximum, a rejecting input gate, or an exhausted budget is not activated and receives an explicit trace decision.
8. The policy receives candidates in deterministic order. Top-K ranks by descending score then ascending `NeuronId`, independently per region. Threshold inhibition admits only candidates whose score is strictly greater than its finite non-negative threshold. Policy output must contain only unique input candidate IDs; the engine additionally enforces global and per-region limits.
9. Accepted candidates are scheduled in ascending `NeuronId` order for the current completed step. Their resulting M03 events can activate the next frontier at their due steps.
10. The episode completes when no pending events remain. If the per-call step-advance budget is exhausted first, return `Suspended(ActivationContinuation)`; pending M03 events remain in the graph and are resumed explicitly. A continuation is single-use; callers must retain the same region-map object alive and unchanged between `run` and `resume`. Input/configuration failures are rejected before graph mutation. Runtime graph/policy failures use sequential partial-progress semantics: prior successful operations remain committed, the failing M03 operation is transactional, later operations are skipped, and the failure carries the partial report/continuation. M05 v1.0 snapshots are allowed only after the episode completes and no continuation exists.

## 5. Allowed paths

- `src/activation/**`
- `src/domain/activation.rs`
- `src/lib.rs`
- `tests/sparse_activation.rs`
- `examples/sparse_activation_demo.rs`
- `benches/sparse_activation_baseline.rs`
- `Cargo.toml` only if a stable bench target is required; no third-party dependency is expected
- `.github/workflows/rust-ci.yml`
- `scripts/validate_docs.py`
- `docs/**`, `tasks/**`, `README.md`, `CHANGELOG.md`, `PROJECT_LEDGER.md`, `01_PROJECT_STATUS.md`, `06_ROADMAP_AND_ACCEPTANCE.md`

## 6. Acceptance criteria (frozen before implementation)

- [ ] The engine uses only the active frontier and M03 outgoing/event APIs; it exposes no full-graph scan path and reports `full_graph_scan_count = 0`.
- [ ] On a 100,000-neuron fixture with exactly 100 reachable active nodes, visited active nodes and processed edges remain bounded by the reachable subgraph and the frozen fixture's explicit upper bounds.
- [ ] Increasing unrelated isolated neurons from 99,900 to 999,900 changes node-visit count by no more than 1% (the expected result is identical visit count).
- [ ] Duplicate seeds are rejected before graph mutation; Top-K selection obeys per-region K and global/per-region budgets; equal scores use ascending `NeuronId` as deterministic tie-break.
- [ ] Threshold inhibition rejects candidates at or below threshold; inhibitory signed currents reduce score and cannot create positive activation by themselves.
- [ ] InputGate allow/reject decisions are deterministic and appear in the trace with the gate reason.
- [ ] Maximum depth, per-step event budget, total activation budget, per-region budget and per-call step-advance budget are enforced; a suspended episode resumes to the same final report as an uninterrupted run.
- [ ] Recall@K and False Activation Rate are both reported on frozen relevant/irrelevant target fixtures; lowering activation count alone is not a pass.
- [ ] Every activation trace record identifies trigger event(s), source, synapse, target, depth/path, score and decision/reason.
- [ ] The same graph fixture, seeds, policy, gate and budgets produce identical active set, trace ordering and counters in 100 fresh runs.
- [ ] M03 graph state is unchanged by the activation policy except for the documented scheduler step, last-spike markers and event queue changes.
- [ ] Windows/Linux exact-head CI, fresh-checkout repeat, AI Verifier and M04 Gate all pass; demo and informational benchmark run on both OS.

## 7. Frozen test and benchmark commands

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace --locked`
- `cargo run --example sparse_activation_demo --locked`
- `cargo bench --bench sparse_activation_baseline --locked`

The benchmark uses the frozen 100k/100-reachable and 1M/100-reachable fixtures, five repetitions, reports CPU/OS/toolchain, visited nodes, processed edges/events, active/inhibited counts, Recall@K, False Activation Rate, elapsed time and process peak working set where available. No absolute throughput threshold is claimed.

## 8. Risk and compatibility

- Public API impact: new versioned activation policy, gate, budget, region and trace contracts.
- Dependency impact: no third-party dependency expected.
- Persistence impact: activation queue and trace are episode-local; snapshots are permitted only after an episode returns. M05 persists the M03 graph scheduler state, not an in-progress M04 local queue.
- Performance impact: active-node and edge visits must scale with reachable active subgraph, not total graph size.
- Rollback: revert the M04 implementation PR; M03 graph and LIF APIs remain usable without activation.

## 9. Planning decision

- Planning Gate Review: `docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md` — READY.
- AI Technical Lead decision: READY for implementation; PR #13 is merged and final PR-head Windows/Linux Documentation/Rust CI passed.
- AI Verifier: planning review required.
- Owner authorization required: NO (routine R2 technical work is delegated).


## 10. Implementation progress and verification checkpoint

State: **IN_PROGRESS — not yet VERIFIED or ACCEPTED**.

The initial slice contains `src/activation/mod.rs` (engine, policies, gate, budgets, trace and continuation), `src/domain/activation.rs` (public contracts and Recall/FAR), `tests/sparse_activation.rs` (15 integration test cases), `examples/sparse_activation_demo.rs`, and `benches/sparse_activation_baseline.rs`. `src/graph/sparse.rs` includes a graph identity token for continuation binding.

CI on superseded head `b943d75` exposed root API re-export errors and a shadowed test helper. Both were fixed in `e40c241c3a42ff0c2c0076168afaf0c655788a4f`; the new exact-head CI has not yet confirmed the fix. No M04 test is claimed PASS before new Ubuntu/Windows CI, fresh-checkout repeat, independent Verifier and implementation Gate.

Specification reconciliation: reference vector section 2 says global budget 2 while section 6 says global activation budget includes seeds. Implementation follows the explicit seed-inclusive rule; one seed plus two non-seed winners needs total budget 3. This conflict remains disclosed for Verifier/Gate review.
