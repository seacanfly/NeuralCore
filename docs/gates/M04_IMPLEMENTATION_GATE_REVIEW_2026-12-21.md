# M04-001 Implementation Gate Review — 2026-12-21

- Task: M04-001 — Selective sparse activation and competitive inhibition
- Gate: M04 implementation acceptance
- Gate decision: **ACCEPTED**
- Verifier: PASS — `docs/gates/M04_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md`
- Exact verified implementation PR head: `cdf65d208ebcea9c66757b6c7330a95ee6195186`
- Main base at review: `350dddf1f6b1e9436b5f7959d268a50556c8234b`
- Exact-head Documentation CI: [50642924793](https://github.com/seacanfly/NeuralCore/actions/runs/50642924793) — Windows/Ubuntu PASS
- Exact-head Rust CI: [50642924727](https://github.com/seacanfly/NeuralCore/actions/runs/50642924727) — Windows/Ubuntu PASS
- M04 integration tests: 21 passed, 0 failed on both OS
- Runbook: `docs/verification/M04-selective-activation.md`, pinned code/test revision `af12dc78514205b588b8e8f3244b4ae933fc9901`

## 1. Gate scope

This Gate evaluates only M04-001 as defined by the frozen Task Brief, ADR-016 and the versioned clarification proposals:

- CP-M04-001-001: seed-inclusive global Top-K budget vector clarification; v1.1.0 frozen, v1.0.0 preserved.
- CP-M04-001-002: O(1) graph mutation revision binding for in-memory continuations.
- CP-M04-001-003: immutable shared RegionAssignments handle to prevent changes to any region assignment across suspension/resume without scanning the map.

It does not accept M05 persistence, plasticity, STDP, Hebbian learning, knowledge, memory, cognition, distributed execution, GPU execution or runtime hot-swap.

## 2. Mandatory acceptance checklist

| Criterion | Evidence | Gate |
|---|---|---|
| Active-frontier-only engine; no graph-wide scan | Source review: no `SparseGraph::stats()` or full-node iteration in activation hot path; M03 outgoing/event APIs only; `full_graph_scan_count=0`. | PASS |
| 100k graph with 100 reachable nodes | Benchmark: visited=100, edges/events=99. | PASS |
| 10x isolated-noise invariance | 1M fixture retains visited=100, edges/events=99. | PASS |
| Duplicate seed preflight, deterministic Top-K, global/per-region budgets | Dedicated integration tests and frozen v1.1 vectors. | PASS |
| Signed inhibition and strict threshold boundary | Frozen reference-vector integration test. | PASS |
| InputGate deterministic allow/reject trace | Gate rejection test with stable reason code. | PASS |
| Depth, per-step event, total, per-region and per-call step budgets | Dedicated tests; suspension/resume equivalence. | PASS |
| Recall@K and False Activation Rate | Test and both benchmark fixtures: Recall@K=1.0, FAR=0.0. | PASS |
| Full event/source/synapse/path trace provenance | Fan-out/fan-in trace test. | PASS |
| 100-run deterministic repeat | 100 fresh graph runs produce identical reports. | PASS |
| M03 graph topology and SynapseId preservation | Topology regression test and read-only source review. | PASS |
| Continuation cannot resume on changed graph | Mutation revision guard plus add/update/remove mutation tests. | PASS |
| Continuation cannot resume with changed region assignments | Immutable Arc-backed RegionAssignments; future-candidate replacement test and cloned-handle resume test. | PASS |
| Windows and Ubuntu exact-head fresh-checkout CI | Documentation and Rust CI pass on both OS; all 21 M04 tests, demo and benchmark pass. | PASS |
| Separate Verifier review | Read-only Verifier PASS; same-assistant fallback limitation is disclosed in report. | PASS |

## 3. Benchmark acceptance evidence

Five repetitions per fixture; build and pure activation are timed separately. No absolute microsecond threshold is used.

| OS / CPU | Total neurons | Median build | Median activation | Peak working set |
|---|---:|---:|---:|---:|
| Ubuntu 24.04 / AMD EPYC 9V74 | 100,000 | 19,674 μs | 214 μs | 22,933,504 bytes |
| Ubuntu 24.04 / AMD EPYC 9V74 | 1,000,000 | 217,982 μs | 211 μs | 202,067,968 bytes |
| Windows 2025 / AMD EPYC 9V45 | 100,000 | 22,005 μs | 286 μs | 26,198,016 bytes |
| Windows 2025 / AMD EPYC 9V45 | 1,000,000 | 242,979 μs | 301 μs | 206,639,104 bytes |

The reachable work remains identical across the 10x unrelated-neuron increase. The timing values are informational and hardware/load dependent.

## 4. Compatibility, rollback and residual risk

- No M00–M03 public API change.
- M04's pre-acceptance public region-map parameter is an immutable shared `RegionAssignments` handle; this avoids unsafe in-place mutation across continuation suspension.
- No third-party dependency added.
- Frozen M04 reference vector v1.0.0 remains byte-for-byte unchanged; v1.1.0 is the approved frozen successor.
- Rollback: revert the scoped M04 implementation/continuation commits. M00–M03 remain usable without M04.
- `full_graph_scan_count` is an interface invariant rather than runtime instrumentation; source review confirms the hot path has no graph-wide scan.
- Benchmark timings are informational.
- Owner's local clone/uncommitted files were not inspected.
- No second-model/agent environment was available; the separate read-only verifier fallback is documented.

## 5. Gate decision

**ACCEPTED.** Every mandatory M04-001 criterion has source, test, benchmark, exact-head CI and Verifier evidence. The feature may be marked ACCEPTED when this Gate record and the verified implementation are merged through the repository's standard PR process.

M04 acceptance does not imply that NeuralCore as a whole is complete. The next eligible work is M05 persistence planning, with M04 snapshots restricted to completed, quiescent episodes as specified by ADR-016.
