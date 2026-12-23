# M06-003 Planning Verifier Review — 2026-12-24

- Task: M06-003.
- Review scope: ADR-023, Task Brief, HC-001..039, MB-001..009, planning verification guide, design investigation, feature catalog and current STDP/Hebbian/Graph/SnapshotCodec contracts.
- Reviewed design revision before this report: 37a9cc9cb93889126144101960702bfae8ee091f.
- Current review result: **PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION.** All listed design findings were corrected in the planning proposal. Final exact-head Documentation CI #51385466799 and Rust CI #51385466666 both PASS on Ubuntu and Windows for planning head cbd6b3e698b5b73a5001f8ab5cb4d5a7047fa266. Later commits update the test-name mapping and gate records; their exact-head CI is required before merge.
- Production implementation: not authorized and not present in this planning PR.

## 1. Verified implementation constraints

- STDP scans live synapses, advances per-synapse traces and currently commits its own atomic batch.
- Hebbian traverses incoming excitatory edges of active targets and commits its own atomic batch. Its frozen config exposes w_max but no positive w_min.
- SparseGraph's atomic weight update validates all IDs/values before mutation, applies one batch and advances mutation revision only when a weight changes.
- SparseGraph does not own neuron models and does not expose canonical full-neuron enumeration.
- SnapshotCodec currently has a legacy schema-v1 encode path, a schema-v2 current encode path, v1→v2 migration and a 512 MiB payload ceiling. SnapshotStore commits one complete codec payload into its two-slot store.

## 2. Findings and corrections applied

1. **Vector inventory drift:** Task/guide/checkpoint references disagreed on HC count. Unified to HC-001..039 and MB-001..009.
2. **Homeostasis neutral point:** Factor bounds could exclude 1 despite the target-rate no-op requirement. Added the invariant 0 < min <= 1 <= max and HC-033.
3. **Combined weight compatibility:** Hebbian has no positive lower-bound parameter. Tightened Combined to [0,w_max], requiring STDP and Homeostasis minima to be zero; added HC-037.
4. **Window alignment:** Clarified ten consecutive successful process calls beginning at the first graph.current_step, not SimStep modulo; added HC-034 and explicit mid-window fixture state in HC-013.
5. **Population staleness:** Graph identity alone does not detect removal/reuse of a neuron ID in the same graph. Require per-call population liveness validation; added HC-031.
6. **Zero-weight limitation:** Multiplicative scaling cannot revive a zero-weight edge. Explicitly documented and covered by HC-032.
7. **Snapshot compatibility:** Preserved the legacy v1 encode contract, required a schema-specific v2 migration intermediate, and specified v1→v2→v3 with historical v1/v2 fixtures; added HC-035.
8. **Pre-allocation safety:** Required streaming preflight for population, STDP traces, window counters and event arrays before typed vector materialization; added HC-036 and HC-039.
9. **Impossible HC-015 setup:** The earlier suggested mismatched Hebbian bound is rejected by correct coordinator construction, so it cannot test a later-rule failure. Replaced it with a private unit-test-only proposal failure seam; no production failpoint or environment backdoor.
10. **Benchmark reproducibility:** Specified exact K=ceil(p*N), step counts, population sets and MB-006 spike sequence.

## 3. Remaining conditions

- Documentation CI and Rust CI must pass on the final exact PR head; results from earlier commits do not satisfy this condition.
- The exact implementation test names and measured benchmark digests are intentionally reserved until implementation exists; no reserved command is claimed as run.
- SnapshotCodec v3 is a proposed cross-milestone compatibility change. It requires explicit Planning Gate acceptance and executable v1/v2/v3 migration, store-recovery and resource-preflight tests before implementation can be accepted.
- The read-only review was performed without a separate second-model/agent execution environment. This limitation is disclosed; no independent second-agent execution is claimed.

## 4. Verdict

The design proposal is internally coherent after the listed corrections. The review PASS is subject to the disclosed execution-independence limitation. The Planning Gate decision is recorded separately in docs/gates/M06-003_PLANNING_GATE_REVIEW_2026-12-24.md.
