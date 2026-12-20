# M04-001 Implementation Verifier Review — 2026-12-20

- Verdict: **PASS — READY TO RESUME DEVELOPMENT**
- Acceptance boundary: **NOT** final M04 VERIFIED / ACCEPTED Gate.
- Review mode: a separate read-only evidence pass after implementation and exact-head CI. A second model/agent execution environment was not available in this run; this is not represented as a second-agent approval. No source or test files were edited during this read-only pass.
- Reviewed task: `M04-001`
- Live main at review: `350dddf1f6b1e9436b5f7959d268a50556c8234b`
- Reviewed branch: `recovery/M04-001-final-verification-ready`
- Exact PR head: `c6f852e2049cb534bf1f22abd616504690ba30fe`
- Source code revision pinned by the standalone test guide: `85e8ab93d69413e922cbb2e5695d367a89d27cd8`
- Compare at review: 93 commits ahead, 0 behind; merge base equals the live main SHA. Re-fetch live values at every handoff.

## 1. Exact-head CI evidence

Both workflows ran against the exact PR head above and completed successfully:

| Workflow | Run | Ubuntu 24.04 | Windows 2025 | Result |
|---|---|---|---|---|
| Documentation CI | [50636618036](https://github.com/seacanfly/NeuralCore/actions/runs/50636618036) | PASS | PASS | PASS |
| Rust CI | [50636618105](https://github.com/seacanfly/NeuralCore/actions/runs/50636618105) | PASS | PASS | PASS |

Rust CI includes formatting, workspace/all-target compile, strict Clippy, all-features strict Clippy, all workspace tests, docs, build, CLI smoke, LIF demo/benchmark, sparse-graph demo/benchmark, sparse-activation demo/benchmark. The workflow checks out the exact PR head SHA on both OS.

The M04 integration suite reports **16 passed, 0 failed** on both OS. The suite includes:
- active-frontier fan-out/fan-in and auditable trace paths;
- event IDs, source neuron IDs and synapse IDs in trace;
- graph topology and SynapseId invariance during activation;
- Top-K score ranking, NeuronId tie-break, seed-inclusive global budget, stable `PolicyRejected` reason code and deterministic activation scheduling order;
- signed inhibition, threshold boundary, InputGate, depth and per-region/global budgets;
- duplicate input/policy output handling, non-quiescent preflight, event-budget truncation;
- continuation/resume equivalence and wrong-graph rejection;
- 100 fresh deterministic runs and quality metrics.

The workspace also passes the M03 sparse-graph regression suite, including the new pending-event helper regression.

## 2. Active-frontier complexity review

### Finding and correction

An earlier benchmark exposed that the M04 run/resume/frontier loop called `SparseGraph::stats()`. That snapshot calculates maximum in/out degree by traversing the graph's adjacency maps, so the supposedly sparse hot path was still O(V) in unrelated graph size. This was a real implementation defect, not a documentation-only concern.

The reviewed code removes all `graph.stats()` calls from the M04 execution hot path:
- `SparseGraph::has_pending_events()` is an O(1) BTreeMap emptiness check and is used by resume/frontier-loop control.
- `SparseGraph::pending_event_count()` counts queued events only and is used for the preflight error detail, not per-frontier iteration.
- `SparseGraph::stats()` still computes maximum degrees by scanning adjacency maps for callers that request a full snapshot; its documentation explicitly warns that it is not a sparse traversal hot-path query.
- Event scheduling, due-event draining and synapse cancellation remove empty pending buckets. The regression test verifies queue presence/count after schedule, drain and cancellation.
- Static source review confirms `src/activation/mod.rs` has no `graph.stats()` call.

### Benchmark evidence

The benchmark now times graph fixture construction separately from pure `ActivationEngine::run`; the activation timer stops before quality-metric calculation. Both fixtures have the same reachable workload: 100 visited nodes, 99 processed edges, 99 processed events, 100 activated, 0 inhibited, 0 budget-truncated, Recall@K 1.0 and False Activation Rate 0.0.

| OS / CPU | Total neurons | Isolated neurons | Median fixture build | Median activation | Peak working set |
|---|---:|---:|---:|---:|---:|
| Ubuntu / AMD EPYC 9V45 | 100,000 | 99,900 | 21,030 μs | 247 μs | 22,933,504 bytes |
| Ubuntu / AMD EPYC 9V45 | 1,000,000 | 999,900 | 219,981 μs | 253 μs | 202,076,160 bytes |
| Windows / AMD EPYC 9V74 | 100,000 | 99,900 | 26,515 μs | 317 μs | 26,214,400 bytes |
| Windows / AMD EPYC 9V74 | 1,000,000 | 999,900 | 295,211 μs | 367 μs | 206,131,200 bytes |

Both environments report Rust 1.100.1 and Cargo 1.100.1. Increasing total graph size by 10× while keeping the reachable frontier fixed changed median activation time from 247→253 μs on Ubuntu and 317→367 μs on Windows. Fixture construction and memory scale with total node count, as expected; the measured activation work remains governed by the reachable frontier rather than linearly scanning unrelated nodes.

This benchmark is informational and has no absolute microsecond acceptance threshold. The source-level absence of graph-wide stats calls and the fixed visited/edge counts are the correctness evidence; timing is supporting evidence.

## 3. Trace, topology and determinism review

- The fan-in fixture checks the target's event IDs `[3, 4]`, source IDs and corresponding synapse IDs, plus its deterministic primary path.
- The topology test snapshots neuron/synapse counts and every source's outgoing synapse vector before activation, then checks them after activation, including the original SynapseIds.
- Top-K tests assert that candidates outside K have decision `PolicyRejected` and reason code `policy_rejected`.
- The Top-K policy ranks by descending score and ascending NeuronId tie-break; accepted candidates are subsequently scheduled by ascending NeuronId as required by ADR-016.
- The 100-run test compares fresh reports for deterministic behavior.
- Continuation/resume tests verify equivalence with uninterrupted execution and reject a continuation attached to a different graph identity.

## 4. Frozen-vector and change-proposal review

- Frozen v1.0.0 remains unchanged: blob SHA on main and reviewed branch is `eb68e440c40d48714f45941968fc83b82421a485`.
- CP-M04-001-001 correctly identifies the conflict: v1.0 Top-K fixture uses global budget 2 while canonical rules count seeds; it also labels Top-K policy rejection as global-budget truncation.
- Proposed v1.1.0 makes the fixture explicit: one seed + two Top-K targets = global budget 3; C/D are `PolicyRejected`, not `BudgetTruncated`; true global-budget truncation remains in its dedicated fixture.
- v1.1.0 lists `PolicyRejected` and stable `policy_rejected` reason code.
- v1.1.0 distinguishes Top-K ranking order A→B from post-selection activation scheduling B→A by ascending NeuronId.
- No algorithm, public API, third-party dependency, acceptance threshold or M00–M03 behavior is changed by CP-M04-001-001.
- The frozen v1.0 artifact is preserved as historical evidence.

**Verifier decision:** CP-M04-001-001 is approved by this separate read-only pass; v1.1.0 may be marked FROZEN. This does not make M04 itself VERIFIED or ACCEPTED.

## 5. Scope and residual limitations

- No third-party Rust dependency was added.
- M04 remains the first selective-activation implementation slice; persistence, plasticity, learning, cognition, knowledge, distributed execution and hot-swap remain out of scope.
- `full_graph_scan_count` is an explicit zero-valued report invariant, not runtime instrumentation. The read-only source review confirms the current M04 hot path does not call the O(V) graph snapshot API.
- `SparseGraph::stats()` itself remains O(V) for maximum-degree aggregation; future M04 hot-path changes must not introduce it.
- Benchmark timings are hardware/load dependent and are not absolute pass/fail thresholds.
- The M04 implementation Gate still needs its final acceptance review after all planned M04 scope and evidence are complete.

## 6. Decision

**PASS to resume M04 development on the clean main-based integration branch.** The initial synchronization, exact-head CI, trace/topology tests, O(1) active-frontier hot path, benchmark evidence and versioned Top-K clarification are sufficient to begin the next planned implementation slice.

This review is not a merge authorization, not a final M04 Gate, and not a claim that M04 is accepted. The active feature row remains **IN PROGRESS** until the remaining M04 implementation scope and final Gate are complete.
