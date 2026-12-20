# M04-001 Implementation Verifier Review — 2026-12-21

- Task: M04-001 — Selective sparse activation and competitive inhibition
- Review type: separate read-only implementation verification
- Verdict: **PASS**
- Verified PR: #44 — `feat/M04-001-continuation-integrity-ci-final`
- Exact PR head: `cdf65d208ebcea9c66757b6c7330a95ee6195186`
- Main base: `350dddf1f6b1e9436b5f7959d268a50556c8234b` (0 behind at the latest compare)
- Code/test runbook pin: `af12dc78514205b588b8e8f3244b4ae933fc9901`
- Scope reviewed: original M04 implementation plus CP-M04-001-002 graph mutation guard and CP-M04-001-003 immutable region assignments.

## 1. Review method and independence limitation

This review was performed as a new read-only pass from the frozen Task Brief, ADR-016, CP-001/002/003, source files, all M04 tests, runbook and exact-head CI evidence. The reviewer did not modify implementation or test results while reviewing.

No separate second-model/agent execution environment was available. In accordance with the repository's verifier fallback, this is a separate read-only pass by the same assistant, not a claim of independent second-model review.

## 2. Exact-head CI and fresh-checkout evidence

The GitHub Actions jobs checked out the exact PR head on fresh hosted runners. The Rust workflow runs the full workspace test suite, demo and benchmark on both OS.

| Workflow | Run | Windows 2025 | Ubuntu 24.04 | Result |
|---|---|---|---|---|
| Documentation CI | [50642924793](https://github.com/seacanfly/NeuralCore/actions/runs/50642924793) | PASS | PASS | PASS |
| Rust CI | [50642924727](https://github.com/seacanfly/NeuralCore/actions/runs/50642924727) | PASS | PASS | PASS |

The M04 integration target ran **21 passed, 0 failed** on both operating systems. The test output explicitly includes the graph mutation, synapse update/removal, future region assignment replacement and failed-operation cases. The 100-fresh-run determinism test passed on both platforms.

The deterministic demo completed on both platforms with:
`activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2`.

## 3. Frozen acceptance criteria review

| Requirement | Evidence | Verdict |
|---|---|---|
| Active-frontier-only execution; no full graph scan | `src/activation/mod.rs` contains zero `.stats()` calls and uses only active-node outgoing-synapse queries plus M03 event draining; demo reports full_graph_scans=0. | PASS |
| 100k fixture bounded by reachable work | 100,000 total neurons, 100 reachable, 99 edges; visited=100, processed edges/events=99. | PASS |
| 10x isolated-noise invariance | 1,000,000 total neurons, 999,900 isolated; visited remains 100 and processed edges/events remain 99. | PASS |
| Duplicate seeds, Top-K, global/per-region budgets and deterministic tie-break | Dedicated preflight, Top-K and budget tests; v1.1 vectors and CP-M04-001-001 resolve seed-inclusive budget semantics. | PASS |
| Threshold and signed inhibition | Frozen-vector threshold boundary and signed-current integration test. | PASS |
| InputGate trace/reason | Gate rejection test verifies stable reason code and no activation. | PASS |
| Depth, per-step events, total/per-region activations, per-call step budget and resume equivalence | Dedicated budget tests plus uninterrupted/resumed report equivalence. | PASS |
| Recall@K and False Activation Rate | Quality metric test and both benchmark fixtures report Recall@K=1.0, FAR=0.0. | PASS |
| Full trace provenance | Fan-out/fan-in test checks event IDs, source IDs, synapse IDs, target, depth, primary path, score and decisions. | PASS |
| 100-run determinism | `one_hundred_fresh_runs_have_identical_activation_reports` passes. | PASS |
| M03 topology/identity preservation | Topology regression test compares neuron/synapse counts, outgoing synapse records and SynapseIds; source review confirms M04 mutates graph only through M03 spike scheduling and sequential event draining. | PASS |
| Exact-head Windows/Linux CI, fresh checkout, demo and benchmark | Both exact-head workflows pass on fresh Windows/Ubuntu runners; demo and benchmark steps pass on both. | PASS |

## 4. Continuation integrity review

### Graph mutation revision — CP-M04-001-002

- `SparseGraph` maintains an internal O(1) u128 mutation revision.
- Successful add/remove neuron, add/update/remove synapse, spike scheduling and event-step drain operations advance the revision.
- Validation failures occur before mutation/revision advancement; the regression test confirms an invalid synapse update does not invalidate a suspended continuation.
- `ActivationContinuation` records the expected revision after engine-owned graph mutations.
- Resume checks graph instance identity and exact mutation revision before processing more events.
- Tests prove that adding a neuron/synapse, updating a synapse and removing a synapse on the same graph instance are rejected.

### Immutable region assignments — CP-M04-001-003

- M04 now accepts `RegionAssignments = Arc<BTreeMap<NeuronId, RegionId>>`.
- The continuation retains a clone of the same Arc allocation; resume uses `Arc::ptr_eq`.
- Safe Rust cannot mutate the shared backing map in place while the continuation retains its clone. `Arc::make_mut` would create a new allocation, which resume rejects.
- The future-candidate test changes the assignment for a target that has not yet been reached and verifies that a newly constructed map cannot resume the old continuation.
- An unchanged cloned Arc handle resumes successfully.
- The implementation does not scan or clone the full region map.

## 5. Benchmark evidence

All fixtures hold reachable work constant at 100 nodes and 99 edges while increasing unrelated isolated neurons from 99,900 to 999,900. Each fixture uses five repetitions. Timings are informational, not absolute acceptance thresholds.

| OS / CPU | Total neurons | Median build | Median pure activation | Peak working set |
|---|---:|---:|---:|---:|
| Ubuntu 24.04 / AMD EPYC 9V74 | 100,000 | 19,674 μs | 214 μs | 22,933,504 bytes |
| Ubuntu 24.04 / AMD EPYC 9V74 | 1,000,000 | 217,982 μs | 211 μs | 202,067,968 bytes |
| Windows 2025 / AMD EPYC 9V45 | 100,000 | 22,005 μs | 286 μs | 26,198,016 bytes |
| Windows 2025 / AMD EPYC 9V45 | 1,000,000 | 242,979 μs | 301 μs | 206,639,104 bytes |

Both platforms report visited=100, processed edges=99, processed events=99, activated=100, Recall@K=1.0 and False Activation Rate=0.0 for both fixtures. Rust and Cargo are 1.100.1.

## 6. Specification and compatibility review

- Frozen M04 reference vectors v1.0.0 remain unchanged.
- CP-M04-001-001 is approved; successor vectors v1.1.0 are frozen.
- CP-M04-001-002 and CP-M04-001-003 strengthen the existing continuation contract without changing scoring, selection, event order, budgets, trace semantics or frozen outputs.
- No third-party dependency was added.
- M00–M03 public APIs are unchanged. The M04 API is not yet accepted, so the immutable `RegionAssignments` input is a pre-acceptance contract refinement.
- M05 persistence, plasticity, learning, cognition, distributed scheduling and hot-swap remain out of scope.

## 7. Residual limitations

- `full_graph_scan_count` is a zero-valued interface invariant, not runtime instrumentation. The source review confirms no full-graph scan path in the M04 engine.
- Benchmark time and peak working set vary with host load and hardware; only reachable-work counters and quality assertions are correctness gates.
- The user's local clone/uncommitted files were not inspected.
- No separate second-model verifier was available; the same-assistant read-only fallback is explicitly recorded above.

## 8. Verifier decision

**PASS.** All frozen M04-001 implementation criteria have matching source, test, benchmark and exact-head CI evidence. CP-M04-001-002 and CP-M04-001-003 close the continuation mutation gaps without changing the activation algorithm or frozen vectors.

This is a Verifier PASS, not by itself the Gate Manager's final ACCEPTED decision. The M04 implementation Gate review must still record the final acceptance decision and then the PR may be merged through the normal Integrator process.
