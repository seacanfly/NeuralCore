# M07-001 Planning Gate Audit Guide

- Status: DRAFT / PLANNING ONLY
- Task: tasks/M07-001-structural-plasticity-planning.md
- Checkpoint: workstreams/M07-001.md

## 1. Purpose

This guide is for read-only verification of the proposed M07 structural-plasticity contract. It does not authorize source implementation. The Planning Gate may accept only when every M07 roadmap requirement maps to a frozen decision, vector and future implementation test.

## 2. Required review inputs

1. 19_MILESTONE_EXECUTION_SPEC.md §M07.
2. 23_REQUIREMENTS_TRACEABILITY_MATRIX.md FR-006 and FTS-003, plus relevant NFR rows.
3. docs/decisions/ADR-015-sparse-graph-and-event-semantics.md.
4. docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md and ADR-019.
5. M06-001..003 ADRs, tests and public interfaces.
6. src/graph/sparse.rs, src/graph/ids.rs, src/graph/snapshot.rs, and src/persistence/snapshot.rs.

## 3. Planning acceptance checklist

- [ ] Candidate evidence API, provenance, time window, decay, threshold, expiry, proposal selection and contradictory evidence are specified.
- [ ] Single co-activation cannot create a permanent edge; negative controls and false-connection denominator are frozen.
- [ ] Edge polarity, initial weight, delay, duplicate handling and cooldown are specified.
- [ ] Global, per-neuron and regional budget ownership is explicit; region membership is not assumed.
- [ ] Pruning score, grace period, hysteresis, protection and deterministic tie-break are specified.
- [ ] Structural command ordering, complete preflight, allocator handling, atomicity and rollback are specified.
- [ ] Pending-event cancellation and active-continuation commit boundary preserve ADR-015 semantics.
- [ ] Bounded candidate state and bounded structural audit schema are specified, including incoming-candidate participation in eviction ranking and atomic rejection at per-candidate/total evidence caps.
- [ ] Snapshot schema evolution and explicit v1→v2→v3→v4 migration are specified without changing historical v1 bytes.
- [ ] 100,000-update stress definition, 20 replay topology hashes and cross-platform determinism are operationalized.
- [ ] Every FR-006/FTS-003 criterion maps to named vectors/tests.
- [ ] Neuron ceilings are covered at global and regional levels over a fixed population; region mapping completeness and stale mapping behavior are testable.
- [ ] Self-loop and cycle policies preserve M03 compatibility by explicit defaults; any rejection traversal has a deterministic work budget.
- [ ] STDP trace cleanup on pruning, zero-trace initialization on growth, historical M06 event-log retention and generation reuse are specified.
- [ ] Structural commit is blocked/retryable while activation continuation leases are outstanding.
- [ ] process_boundary requires step==graph.current_step() and rejects mismatch before any M07/audit/graph changes.
- [ ] Empty topology delta skips GraphStructuralBatch and M06 trace staging; both graph revisions and trace IDs remain unchanged.
- [ ] Active continuation blocks all process_boundary work, including evidence-only/no-topology updates.
- [ ] M07 failure after M06 step preserves already-committed M06 weights/events and discards only staged trace/M07 changes.
- [ ] Prepared graph batch exposes exact allocated SynapseIds before commit; M06/M07 staging failures drop the plan without graph mutation; commit is infallible.
- [ ] Growth/potentiation/depression/pruning counts have reason codes and do not duplicate M06 weight-event records.
- [ ] NFR-007 trace completeness: structural events include per-record provider/episode provenance, aggregate evidence digests, both graph revisions, monotonic sequence, step, affected IDs, reason codes and cancellation counts; one boundary's full event batch fits the FIFO capacity; bounded export/replay is deterministic.
- [ ] Snapshot v4 resource ceilings include candidate/evidence and structural audit arrays, with preflight before allocation.
- [ ] Multi-edge pruning scans pending events once per batch, preserves unrelated events, emits stable cancellation records and keeps cancellation memory bounded.
- [ ] Graph mutation_revision and topology_revision each increment exactly once on successful structural batch commit and remain unchanged on rejection; ordinary M06/event mutations advance only mutation_revision.
- [ ] Enabled STDP trace-ID set matches live synapses after topology change and snapshot/restore; disabled/re-enabled behavior is explicit.
- [ ] An immediate snapshot after growth, before the next STDP call, restores with the exact live trace-ID set and zero trace for the new synapse.
- [ ] Candidate/evidence/region-map state is bound to graph identity; coincident IDs from another graph are rejected and snapshot restore rebinds safely.
- [ ] Homeostasis-only M06 mode exposes its active [weight_min_na,weight_max_na] bounds through an additive M06 API without importing M07 types.
- [ ] RetentionSnapshot persists last_positive_feedback_step; neutral/missing evidence preserves it, protection expires inclusively, and last_used_step never regresses.
- [ ] Retention batches require current-step evidence at evaluation boundaries; off-boundary/stale inputs reject atomically.
- [ ] Snapshot restore requires exact one-to-one retention coverage of all live synapses and validates candidate score/proposal, cooldown, timestamp and audit sequence/drop invariants.
- [ ] Labelled false-connection fixture freezes graph IDs, disjoint candidate pairs, region map, budgets, proposal placement, final SynapseIds and exact confusion-matrix counts.
- [ ] M07-DIGEST-v1 freezes family tags/domain separators, all field orders, enum codes, Option/collection encodings and M06 snapshot representation.
- [ ] EvidenceRecordDigest, RetentionRecordDigest and EvidenceSetDigest have exact domain-separated bytes and every relevant event kind carries the correct record/aggregate digest.
- [ ] Candidate cooldown map enforces the 1,000,000 hard ceiling before pruning; cooldown_steps=0 creates no entry and capacity failure rolls back the whole boundary.
- [ ] FTS-003 clause-level traceability assigns growth/pruning to M07, strengthen/weaken to M06, and explicitly defers the live production evidence provider to M11.
- [ ] Planning Verifier and Planning Gate report all limitations and exact-head CI evidence.

## 4. Exit

Planning Gate remains NOT ACCEPTED until all checklist items have frozen evidence and the exact planning PR head passes Documentation and Rust CI on Ubuntu and Windows. No Owner manual test is needed for this planning-only review.


## 5. Exact-head and source recheck — 2026-12-28

- Exact PR #73 head checked: `45bbfc546bd59b8d3d4a2047be7b335befb72c3b`.
- Documentation CI run `52148240929`: SUCCESS.
- Rust CI run `52148240968`: SUCCESS on `ubuntu-24.04` and `windows-2025`; both jobs completed all 28 steps without failed steps.
- This CI evidence is for the existing main-branch code plus planning documents. It does not execute any proposed SP vector, M07 implementation test, aggregate-allocation oracle or cross-platform Store handle fixture.
- Current-main source recheck confirms the two pending-event snapshot/restore paths still use stable `sort_by_key`, and STDP restore still clones all live synapses through `all_synapses()`; see ADR-024 §19 and workstream §178. These remain source implementation/allocation-test obligations.
- The fixture index has mappings through SP-001..SP-144, but the mapping index is not itself proof that every referenced setup provides exact ordered inputs/actions and complete expected state/counter oracles. PV-45 remains OPEN pending a read-only verifier pass over all referenced fixtures.
- The proposed v4/M07 DTO and restore types do not exist on main. Consequently, PV-47/PV-50's future schema charge table cannot yet be reconciled to every actual implementation allocation/Layout. Keep the checklist above unchecked until each item has frozen documentary evidence and the applicable implementation/allocation tests are available.
- This is a same-model read-only checkpoint, not an independent second-agent verification and not Planning Gate acceptance. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED. No source/tests/Cargo/runtime changes are authorized.


## 6. SP-001..SP-144 fixture-structure pass — 2026-12-28

- Read the complete SP reference-vector index and the canonical fixture document's shared fixtures and vector sections. The reference index contains 144 distinct rows, SP-001 through SP-144; the fixture mapping covers the full range. The detailed fixture organization covers SP-001..SP-112, cross-references SP-113..SP-118 to their canonical persistence/stress/transaction fixtures, SP-119..SP-142 in the later vector sections, and SP-143..SP-144 in §9. No missing SP identifier or orphaned index row was found in this structural pass.
- The pass checked that vector groups have explicit baseline/config inheritance, ordered evidence/actions where applicable, typed outcomes and state/counter expectations, and that shared-fixture references do not silently introduce a second workload. It also rechecked the high-risk boundary groups: candidate qualification/TTL/capacity, regional/global budgets, pruning/cooldown, batch/allocator rollback, v1-v4 persistence/recovery, audit/digest semantics, graph identity/revision, M06 pairing/commit boundary, and sparse/stress classification.
- This is a same-model documentary consistency pass, not an independent verifier and not proof that every numeric oracle is semantically correct. In particular, SP-135 and other digest-dependent cases still intentionally lack implementation-generated literal SHA-256 goldens; several vectors rely on shared ADR/benchmark contracts; the future v4/M07 runtime types do not exist on main. Those require independent review and implementation-backed differential tests before PV-45 can close.
- Exact PR #73 head at the start of this pass: `5b6872e79e50ea362b5da97c9a579fe386196cee`. Rust CI run `52150287612` is now completed SUCCESS on `ubuntu-24.04` and `windows-2025`; Documentation CI run `52150287585` is SUCCESS. These workflows validate current main/runtime and docs only; they do not execute the proposed SP vectors or SNP-ALLOC fixtures.
- No fixture content, source, tests, Cargo files or runtime behavior were changed in this pass. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation or merge is authorized by this checkpoint.


## 7. SP-143 topology-reference correction — 2026-12-28

- The vector-by-vector cross-check caught a concrete fixture mismatch in SP-143: the shared G6 baseline defines S1 as N1→N4, but the SP-143 prose incorrectly called it N1→N3. Corrected the sentence to state that S1=N1→N4 and S2=N2→N5 have neither the step-9 presynaptic spike nor the step-10 postsynaptic spike, so neither emits an STDP learning event. S0/S3 remain the only two event-producing edges.
- Re-scanned every explicit S0..S3 assignment/reference in the canonical fixture document against §1's G6 definitions; no other S0..S3 identity/topology mismatch was found in that scan. This targeted check does not replace a full semantic or independent review.
- Canonical fixture document changed only; no source/tests/Cargo/runtime changes. The correction must be verified at the new PR head and CI rerun before considering this checkpoint complete. PV-45 remains OPEN; Planning Gate BLOCKED.


## 8. SP-024 degree-oracle correction — 2026-12-28

- A degree-accounting pass found SP-024's expected target in-degree was overstated. In canonical G6, N1 has no incoming edge; adding N0→N1 therefore makes N1 in-degree 1, not 2. N0 out-degree correctly becomes 2 because S0 already leaves N0. Corrected the expected state and made the baseline reason explicit.
- Rechecked all explicit degree-oracle lines in the canonical fixture document against G6's four baseline edges. SP-021 (N0 out-degree2), SP-022 (N5 in-degree2), SP-025 (N5 in-degree2), SP-026 (post-prune degrees), SP-079 (N0 out-degree2) and SP-101 (ring degree1) are consistent with their stated graph inputs in this bounded pass.
- Canonical fixture document changed only; no source/tests/Cargo/runtime changes. Exact-head CI must be checked again after the resulting documentation commits. PV-45 remains OPEN; Planning Gate BLOCKED.


## 9. SP-080 / SP-111 external-topology contract reconciliation — 2026-12-28

- Found a normative conflict: SP-080 previously returned RegionMapVersionMismatch and allowed the same engine to recover by supplying a remapped RegionMap, while ADR-024 §graph-identity/topology-binding and SP-111 require GraphTopologyRevisionMismatch and prohibit in-place rebind after external neuron/synapse topology changes.
- Corrected SP-080 to match ADR-024/SP-111: external add/remove invalidates the bound engine; the stale engine cannot be repaired through RegionMap replacement. Recovery requires a fresh engine with a complete current map (fresh retention, empty candidates/cooldowns/audit) or a snapshot matching the target topology. SP-120 remains the distinct explicit policy/map replacement path for an otherwise valid bound engine.
- Re-scanned canonical fixture occurrences of RegionMapVersionMismatch and GraphTopologyRevisionMismatch; the remaining RegionMapVersionMismatch references are the public error/reason taxonomy, while SP-111/SP-123 and corrected SP-080 use topology mismatch for external topology changes. No other fixture occurrence of the stale SP-080 behavior remains in this bounded search.
- Documentation-only correction; no source/tests/Cargo/runtime changes. New exact-head CI required. PV-45 remains OPEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-015 / SP-021..SP-023 summary-oracle reconciliation

A cross-document check found the compact reference-vector index contradicted the detailed canonical fixture and ADR-024 §17.1. Corrected SP-021..SP-023 to describe retryable BudgetDenied outcomes with the qualified candidate/evidence/immutable proposal retained, budget_denial_count incremented (not candidate_rejection_count), and next-boundary retry without resubmission. Clarified SP-015's inclusive evidence qualification window versus TTL: out-of-window evidence stops contributing to qualification but remains retained until candidate age exceeds TTL. The canonical fixture and ADR were already aligned; no vector IDs or fixture actions changed. Documentation-only, same-model audit; not independent verifier acceptance. No tests or source changes. PV-45 remains OPEN and Planning Gate BLOCKED.


## 2026-12-28 — SP-080 compact-summary consistency

A targeted repository search found two stale secondary summaries that still described “explicit remap” after external topology invalidation. Corrected the reference-vector status paragraph and Task Brief to match the canonical fixture and ADR-024/SP-111: a stale engine returns GraphTopologyRevisionMismatch and cannot be repaired in place; recovery requires fresh-engine construction with a complete current map/fresh M07 state or a matching snapshot. SP-120 remains valid-engine policy replacement. Documentation-only same-model consistency pass; not independent acceptance. No tests or source changes; PV-45 remains OPEN and Planning Gate BLOCKED.


## 2026-12-28 — SP-128 HomeostasisOnly fixture ownership

Found and corrected a fixture-map mismatch: SP-128's vector body requires HomeostasisOnly, but its mapping inherited G6-M06's STDP-only setup. It now maps to a dedicated G6-M06-HOMEOSTASIS setup in §27. Other STDP trace vectors remain mapped to G6-M06. This is a same-model documentary ownership check, not independent semantic acceptance; no tests/source changes. PV-45 remains OPEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-095 revision phase correction

Found a normative contradiction in SP-095: “same step/revisions” for all records disagreed with ADR-024 §18's pre-batch decision versus post-batch topology-action revision rule. Corrected SP-095 to carry the actual boundary step and phase-correct revisions; mixed prune/create from 20/10 uses 20/10 for accepted/decision records and 21/11 for SynapsePruned/SynapseCreated. Same-model documentary correction only; not independent acceptance. No tests/source changes; PV-45 OPEN and Planning Gate BLOCKED.


## 2026-12-28 — SP-095 event-source fixture refinement

Refined SP-095 beyond the revision-phase correction: it is explicitly an isolated serialization/import matrix assembled from legal event examples in SP-011, SP-026, SP-010, SP-015, SP-018, SP-021..SP-023, SP-081, SP-082 and SP-017, not a claim that one process_boundary generates all twelve event kinds. Each event retains its source vector's step, policy version, IDs, provenance and digest family; only the isolated fixture's audit sequence is renumbered contiguously. Revision values remain phase-correct per ADR-024 §18 and source vector. This prevents synthetic test data from pretending to be a single live boundary. Documentation-only; no source/tests/Cargo changes or tests executed.

Same-model documentary review only; not independent verifier acceptance. PV-45 remains OPEN and Planning Gate BLOCKED.

## 2026-12-28 — SP-080..SP-084 compact-index consistency

Found and corrected compact reference-vector descriptions that no longer matched canonical-fixtures §21: SP-080's stale-engine recovery cannot be an in-place RegionMap replacement; SP-081's normative control is `allow_self_loops=false` with SelfLoopPolicy; SP-083/084 cover initialized and disabled/re-enabled-uninitialized STDP states, including generation2 zero trace. This is same-model documentary consistency work, not independent semantic acceptance. No source/tests changes; PV-45 remains OPEN and Planning Gate BLOCKED.

## 2026-12-28 — SP-128 STDP fixture-scope cross-reference consistency

A cross-section audit found §6A still listed SP-128 as an STDP-only G6-M06 vector after §1B had moved it to G6-M06-HOMEOSTASIS. Corrected the canonical §6A introduction; SP-128 is now consistently scoped to §27. Same-model documentary consistency correction only, not independent semantic acceptance. No tests/source changes; PV-45 remains OPEN and Planning Gate BLOCKED.

## 2026-12-28 — SP-080 recovery ceiling and identity mapping

Found an underspecified SP-080 recovery control: adding N6 requires the replacement fresh engine's population and relevant regional ceilings to admit seven live neurons. The fixture now assigns N6 to Region B and explicitly raises max_live_neurons=7 and Region B's ceiling=4. The family map also distinguishes SP-080 reconstruction after external topology invalidation from SP-120 explicit map/policy replacement on a still-valid engine. Same-model documentary check only; no tests/source changes; PV-45 remains OPEN and Planning Gate BLOCKED.


## 2026-12-28 — SP-087..SP-094 bounded source audit

Checked canonical §22 against current-main persistence, graph and STDP source. SP-089's revision arithmetic is consistent (22/10 → 23/11, one increment per counter); SP-091/092 lifecycle premises match current STDP process/set_enabled/restore behavior; SP-093's fresh identity premise matches graph restore. The M07-specific behavior remains absent from main (schema v3; no M07 DTO/v4 migration, GraphStructuralBatch, topology_revision, M07 preflight or topology-triggered trace reconciliation). Therefore these checks establish fixture/source consistency only where current M06 primitives exist; they do not establish implementation acceptance. No executable M07 tests were run and no independent verifier was available. PV-45 remains OPEN; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-103..SP-110 bounded audit

Manually recomputed SP-103..107's fixed-point examples and checked SP-105/106 time and provider-scoped identity controls plus SP-109 hysteresis boundaries; the documented outputs are internally consistent. SP-110's RegionMap exact-coverage proof is sound for unique map keys after validating every supplied ID as live and comparing length with graph neuron count. Identified and corrected the SP-108/ADR-024 §18 mismatch: partial caller retention batches are valid; duplicate SynapseId rejects the complete submitted batch; omitted synapses remain unchanged; only initial seeding and snapshot restore require complete coverage. Canonical SP-108 and reference-vector index synchronized. These are manual/documentary checks only, not executable tests or independent verifier sign-off. No source/tests/Cargo changes; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 10. SP-111..SP-112 topology invalidation and revision overflow source audit — 2026-12-28

- Read canonical-fixtures §25 and current-main `src/graph/sparse.rs`. SP-111's intended contract distinguishes topology mutations from other observable graph mutations, but current `SparseGraph` has only `mutation_revision`; no `topology_revision` or M07 engine exists. Ordinary add/remove neuron and add/remove synapse, plus scheduling, delivery and weight/parameter updates, currently share the mutation marker. The fixture's topology-only invalidation behavior is therefore not implemented or executable on main.
- Current `mark_mutated()` uses `wrapping_add(1)`. SP-112's `GraphStructuralBatch` prepare/commit and typed mutation/topology overflow errors do not exist. The proposed failure must be detected before any graph/allocator/pending-event/M07 mutation and before publishing a reused generation-2 ID.
- SP-125 follow-on risk: `remove_neuron()` removes incident synapses through `remove_synapse_inner()` before removing the neuron; each inner removal updates indexes, releases allocator slots, cancels pending deliveries and advances mutation revision. A future topology-overflow check performed only at the final mutation marker would violate preflight atomicity. The entire ordinary operation must establish its revision budget before its first mutation.
- `drain_due()` advances current_step and mutation revision; `schedule_spike()` changes event/spike state; `update_synapse()` and atomic weight update change synapse state. These are the mutation-only controls in SP-111, but no separate topology revision currently exists to verify them.
- This is a bounded same-model read-only source audit, not independent verifier acceptance. No source/tests/Cargo/runtime changes and no SP-111/112/125 tests executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 11. SP-113..SP-118 persistence, stress and cooldown cross-reference audit — 2026-12-28

- SP-113 reuses the canonical snapshot preflight family. Current main is SnapshotCodec v3 and has no M07 v4 candidate/evidence/retention/cooldown/region/audit arrays; the proposed v4 preflight and typed-allocation sentinel cannot be executed.
- SP-114's current Store selector is consistent with the intended fallback model at the existing schema level: unsupported format/schema in either slot is fatal; otherwise the higher valid generation wins; equal generations require complete byte equality or return ConflictingGeneration; one valid slot is selected with the other slot's rejection reason; both missing return no snapshot and other no-valid combinations error. However, current main has no v4 structural restore. The Store test inventory includes bounded-reader growth and publication/failpoint cases but no dedicated v4 corrupt-newest-slot fallback test. A save/publication failure test is not equivalent to corrupting an already-published primary and restoring the other complete generation.
- SP-115/116 correctly reference the existing G1000-STRESS and G4000-CLASSIFICATION benchmark fixtures; no separate workload should be added. They remain unimplemented/unexecuted.
- SP-117's staged M06 trace reconciliation requires the absent GraphStructuralBatch/M07 transaction boundary; current M06 STDP primitives alone do not prove it.
- SP-118's cooldown timing is internally consistent: an entry created at step100 with duration100 is live through step199 and expires before candidate processing at step200. This is manual fixture arithmetic only; no M07 cooldown runtime test exists.
- Bounded same-model review only, not independent verifier acceptance. No source/tests/Cargo/runtime changes and no SP-113..118 tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 12. SP-119..SP-126 coordinator, revision and identity source audit — 2026-12-28

- SP-119 is not implemented as an M07 boundary contract. Current M06 `PlasticityCoordinator::process_step()` returns a report containing step/mode/appended events after staged M06 rules, event-log batch and graph weight updates commit; no M07 API validates coordinator/report presence, matching step/mode or aggregates only the current report.
- SP-120's atomic RegionMap/policy replacement and SP-122's M07 digest/provenance event behavior are absent. SP-121's boundary arithmetic is internally consistent: feedback at100 remains protected at600 (age500 inclusive), while age501 at601 is outside protection after two low evaluation windows.
- SP-123 cannot execute on main because `SparseGraph` has only mutation_revision, not topology_revision. SP-124's underlying restore identity premise is implemented: `from_snapshot()` creates a fresh Arc identity and zero mutation revision; an existing test asserts both. STDP captures the existing graph token and checks graph identity by `Arc::ptr_eq`. SP-126 should reuse this one graph-owned token; do not create an M07 duplicate.
- SP-125's ordinary-operation overflow atomicity is not implemented. `mark_mutated()` uses wrapping_add; add operations mutate allocator/indexes before the marker; `remove_synapse_inner()` removes graph indexes, releases the slot and cancels pending deliveries before marking; `remove_neuron()` can invoke that routine repeatedly before its own final mark. Revision capacity must be preflighted before the first side effect, with enough headroom for every mutation performed by the public operation. A final checked increment cannot restore atomicity.
- SP-121 arithmetic and SP-124/SP-126 primitive checks are manual/source-grounded only. This is a bounded same-model review, not independent verifier acceptance. No M07 tests/source/Cargo/runtime changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 13. SP-127..SP-134 retention, bounds, audit and classification audit — 2026-12-28

- SP-127/129/130/133 depend on M07 retention provenance, last-positive-feedback timestamp, freshness/monotonic last-use and exact generation-safe snapshot coverage. No such M07 state/DTO/restore implementation exists on main.
- SP-128 is not implemented by current M06 bounds validation. `validate_combined_bounds()` returns immediately outside Combined mode; its Combined comparisons use numeric `!=`, not `f64::to_bits()`. No additive M07 WeightBounds API or coordinator-supplied HomeostasisOnly interval is present. Current HomeostasisConfig range validation alone does not satisfy this vector.
- SP-131's canonical proposal selection/conflict/missing-proposal rules are M07 candidate/evidence behavior and absent.
- SP-132 distinguishes M07 structural audit admission from the M06 learning-event FIFO. Current M06 `LearningEventLog::append_batch()` computes drop/sequence bounds before mutation but then evicts front entries while appending; a batch larger than capacity can evict its own earlier records. SP-132 instead requires rejecting the whole batch if batch length exceeds audit capacity, and retaining all current-batch records. A separate M07 preflight is required; copying M06 FIFO behavior would fail the oracle.
- SP-134 correctly points to the single G4000-CLASSIFICATION benchmark fixture. No second classification workload should be introduced.
- Bounded same-model source/manual review, not independent verifier acceptance. No M07 tests or benchmark runs; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 14. SP-135..SP-142 digest, capacity and boundary audit — 2026-12-28

- Manually recomputed SP-136: 5,000bp confidence turns raw 32,768/32,768/65,536 into 16,384/16,384/32,768, total65,536; the three-32,768 control totals49,152. SP-138's candidate ranking evicts N0→N5 on the equal-score source tie; the incoming score5 candidate is the minimum; per-candidate/global caps reject exactly the next record. No arithmetic contradiction found in this bounded check.
- SP-139's generated cooldown cardinality is 1,000 sources × 1,000 non-self targets = 1,000,000; the absent N1000→N0 insertion would exceed by one, while 999,999 entries permit exact-cap insertion. At graph step2, existing expires_at=101 entries and new expires_at=102 remain live. Zero cooldown adds no key. This is manual arithmetic, not a runtime test.
- SP-135/137 require canonical digest byte encoders and golden bytes absent from main; no literal hashes are fabricated. SP-138/139 M07 candidate/cooldown state is absent.
- SP-140/141 require M07 process_boundary and GraphStructuralBatch, both absent. Current M06 coordinator validates combined bounds before rule processing and STDP checks step later; this does not establish the proposed M07 step-mismatch-first error precedence. No evidence-only M07 path exists to prove skipping empty graph/M06 topology staging.
- SP-142's graph RAII continuation lease and `SparseGraph::snapshot()` active-continuation rejection are source-grounded. M07 engine construction, M07 restore and every-boundary rejection are not implemented; the graph-level guard is not full-vector coverage.
- Bounded same-model review only, not independent verifier acceptance. No M07 tests, digest golden, allocation tests or classification runs; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 15. SP-143..SP-144 M06 commit scope and prepared-ID transaction audit — 2026-12-28

- SP-143's transaction boundary aligns with current M06 source: coordinator rule engines and event-log append are staged, graph weight updates are committed, then staged M06 state/log are installed before the report returns. A subsequent M07 failure must preserve this completed M06 step/report; only M07 changes and uncommitted topology trace staging can be rolled back. The M07 boundary/staging path is absent.
- SP-144 is absent from current graph/allocator source. `add_synapse()` allocates and inserts immediately; `SlotAllocator::allocate()` mutates in place; there is no prepared structural batch, exact-ID report, exclusive-borrow plan or infallible commit. A later staging failure therefore cannot currently drop a plan and preserve graph/allocator/pending state.
- Required future transaction: prepare projected topology and exact generation-safe IDs without publishing; stage M06 trace and M07 state/audit using those IDs; reject/drop plan with no side effects on any stage failure; commit the graph once and infallibly only after all fallible stages succeed.
- Bounded same-model source review, not independent verifier acceptance. No SP-143/144 tests or source/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 16. SP-125 mutation-revision overflow wording correction — 2026-12-28

A source/API audit found the phrase “separate existing typed error” was inaccurate for current main. `GraphError` contains no mutation-revision overflow variant and `mark_mutated()` wraps. `GraphStructuralBatchError::MutationRevisionOverflow` is the proposed SP-112 structural-batch result, not an existing runtime API; `GraphError::TopologyRevisionOverflow` is separately proposed for ordinary topology operations. Corrected canonical-fixtures SP-125 to state this distinction. Documentation-only; no source/tests/Cargo changes. This is a same-model wording correction, not implementation acceptance.

## 17. SP-001..SP-144 traceability range-expansion verification — 2026-12-28

The reference-vector inventory contains exactly 144 rows and 144 distinct IDs, SP-001..SP-144. Expanded all singleton/range references in the governing-requirement mapping, clause-level ownership mapping and future test-family mapping; each layer covers all 144 IDs with no orphan. This verifies traceability presence only. It does not prove each fixture's full semantic sufficiency, literal digest goldens, implementation tests or independent verifier acceptance. PV-45 remains OPEN; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED. Documentation-only; no source/tests/Cargo/runtime changes.

## 18. SP-001..SP-018 configuration, evidence and lifecycle oracle pass — 2026-12-28

Re-read canonical-fixtures §§11–13. Config controls SP-001..006 are internally consistent with the declared count/window/decay/pruning/batch/cycle/quota relationships. Manually recomputed SP-007..018: 32,768 at 5,000bp contributes16,384; SP-011/012 total65,536 and use new slot4/gen1; SP-010/013 are score-qualified but lack positive-value episodes; SP-014 totals49,152; SP-015 exits the 100-step qualification window at age100 but only expires TTL500 at age501; SP-016's second i64::MAX addition overflows; SP-018's equal-rank tie evicts N0→N5. Identical duplicate versus conflicting duplicate behavior is distinct in SP-008/009. This is manual arithmetic/spec review, not executable test evidence or independent verifier acceptance. No M07 tests/digest goldens or source changes. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.

## 19. SP-019..SP-036 budget and pruning oracle pass — 2026-12-28

Re-read canonical-fixtures §§14–15. Manually checked SP-019/020 fixed population and region ceilings; SP-021/022 projected N0 out-degree2/N5 in-degree2; SP-023 global cap4; SP-024 same-region A-only quota increment and N1 in-degree1; SP-025 cross-region A/B increment; SP-026 revision arithmetic10→11→12→13/11, final count4, quotas4/4 and slot0/gen2. Recomputed SP-027's score32,768 from two half-weight signals. SP-029/030 grace and min-age boundaries, SP-031 explicit protection, SP-032 inclusive feedback expiry600/601, SP-033 cooldown expiry350, SP-034/035 deterministic S0/S1 pruning and SP-036 inactivity behavior are consistent. No contradiction found in this bounded manual pass. Not executable tests or independent verifier acceptance; no M07 runtime/tests/digest goldens and no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 20. SP-037..SP-052 atomic-batch, cancellation and allocator oracle pass — 2026-12-28

Re-read canonical-fixtures §16. The isolated preflight rejection cases SP-037..044 preserve their expected pre-state. SP-043/049/050's remove-S0/add-N0→N5 plan correctly reuses slot0 at generation2; SP-052's removal order pushes free slots [0,1] and LIFO allocation yields slot1/gen2 then slot0/gen2. SP-045/046's cancellation set [1,2,3,5] and unrelated event set [4,6,7,8] agree with G6-PENDING. SP-047 drain/schedule operations move mutation revision10→14 while topology remains10; pending delivery order event2,event1 is intentionally different from cancellation output [1,2]; batch then yields15/11. SP-048's step3 retryable BudgetDenied state and step4 post-prepare injected failure leave the exact boundary-entry state at revisions22/10 and pending IDs1..8. SP-051 is source-grounded: current SlotAllocator retires a released u32::MAX generation slot rather than wrapping/reusing it. No GraphStructuralBatch/topology_revision/staged allocator exists on main; all proposed M07 batch behavior remains unexecuted. Bounded same-model manual/source review, not independent acceptance. No source/tests/Cargo/runtime changes; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 21. SP-053..SP-060 / SP-133 snapshot and migration oracle pass — 2026-12-28

Re-read canonical-fixtures §17. SP-053's explicit migration IDs preserve v1→v2→v3 historical writers, with v2→v3 using the frozen v3 writer before v3→v4. SP-054 explicit null remains absent state. SP-055 score/revision arithmetic is consistent: two records total32,768; third contributes32,768 to reach65,536; restore resets process revisions0/0; drain_due(11) yields1/0; one growth yields2/1; each restored engine binds its own fresh graph identity. SP-056..059 exercise distinct preflight limits and ensure other earlier-precedence counts stay within bounds. SP-060's post-SP-026 state, audit sequences1..8 and inactive-slot before_replace failure preserve generation1; SP-133 validates exact live retention coverage separately from historical audit references. Current main remains schema v3 with no M07 v4 DTO/restore/Store path. Manual/documentary only, not executable tests or independent verifier acceptance; no tests/goldens/source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-061 first-boundary revision correction

Found an omitted exact field in SP-061: seq1 step-1 RetentionEvidenceAccepted must carry graph revisions11/10 after drain_due(1) from G6's10/10. Added it; step-2 decisions12/10 and prune/create13/11 remain unchanged. Documentation-only; no tests/source changes.

## 22. SP-061..SP-070 audit ordering, overflow and M06 report pass — 2026-12-28

Checked §§18–19 against ADR-024 §18 and current M06 coordinator/event-log source. SP-061 revision phases are explicit: step1 seq1=11/10, step2 decision events=12/10 and prune/create=13/11. SP-062's reason1..46/event0..11 and SP-069's kind/reason/Option/provenance matrix match ADR. SP-063's retained suffix/drop arithmetic and whole-batch-over-cap rejection are consistent. SP-064 valid next=MAX/dropped=MAX−1 fails sequence before mutation; SP-065 advances a valid near-boundary state to next=MAX/dropped=MAX−2 and then fails sequence before drop overflow; forged snapshot violates the invariant. Current M06 `PlasticityStepReport.appended_events` contains the complete new batch while `LearningEventLog` retains a FIFO suffix, grounding SP-066..068. SP-069/070 M07 event wire/audit export/import/replay are absent; no literal digests or cross-platform replay results claimed. Bounded same-model review, not independent acceptance; no M07 tests/source/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 23. SP-071..SP-078 stress, classification and resource-boundary oracle pass — 2026-12-28

Re-read canonical-fixtures §20 and benchmark-spec §§2/8. Recomputed G1000 totals: 50k growth+50k prune=100k committed topology operations;150k drain calls;250k formation/retention records;8 events per candidate=400k; peak101/final100 edges; initial revisions1100/1100 plus150k drains and100k batches=251,100/101,100; slot100 generation50,001 after50k reuse cycles. SP-072 caps are consistent with the workload. G4000 positive/negative pairs are disjoint and region quotas fit exactly; expected TP/FN/FP/TN=1000/0/0/1000 and9,000 events. Negative-only transform gives2,000 value-free terminal rejections and8,000 events. SP-075 deterministic BFS order N0..N4 means budget4 fails before source dequeue and budget5 detects cycle. SP-076 exact-L/L+1 independent probes and SP-078 20 full runs/platform are appropriately separate from stress timing thresholds. No contradiction found in this manual pass. No G1000/G4000/cycle/preflight/replay tests or digest goldens executed; no source changes. Bounded same-model review, not independent acceptance. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 — SP-098 RegionMap duplicate-input correction

Found an API-shape mismatch: RegionMap is a live BTreeMap, so duplicate keys cannot be represented in a constructor input. Corrected SP-098 to test duplicate/descending NeuronId entries in the v4 wire Vec restore path before BTreeMap collection; constructor tests remain for incomplete/extra/stale IDs and quota keys. Documentation-only; no source/tests/Cargo changes.

## 24. SP-095..SP-102 audit, proposal and sparse-boundary pass — 2026-12-28

Checked canonical-fixtures §23 against ADR-024. SP-095 source-vector event matrix and revision phases align; SP-096 first accepted Some proposal is immutable, conflicting Some rejects and None is neutral; SP-097 config inequalities are consistent. Corrected SP-098: the live RegionMap BTreeMap cannot express duplicate keys, so duplicate/descending controls belong to the v4 entry Vec restore path, not constructor inputs. SP-099 BFS from N3 to N1 visits N3,N4,N5,N1; budget2 fails before source and budget4 detects. SP-100 accepts normalized endpoints0/65,536 and rejects out-of-range/future-use data; SP-101 ring score65,536, 5,000 events and revisions1,002/1,001 are consistent. SP-102's negative-zero rejection is important: current `validate_weight()` checks `is_finite() && weight >= 0.0`, which accepts -0.0, so M07 must inspect its sign bit before graph staging. Manual/source audit only; no M07 tests/sparse/cycle benchmarks/digest goldens; no source changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 25. SP-111..SP-126 topology, coordinator and restore oracle pass — 2026-12-28

Re-read §§25–26 against ADR-024 and current `SparseGraph`/M06 source. SP-111's topology-vs-general-mutation distinction is coherent; current graph has only mutation_revision and `mark_mutated()` wraps. SP-112's batch must preflight checked_add for both revisions before mutation. SP-113..118 correctly cross-reference the existing resource, recovery, stress/classification, M06 reconciliation and cooldown vectors; current main is schema v3 without M07 restore. SP-119 matches current M06 `PlasticityStepReport { step, mode, appended_events, ... }` and `PlasticityCoordinator::mode()`; pairing semantics remain future M07 behavior. Corrected SP-120 because the live RegionMap is a BTreeMap and cannot represent duplicate keys; duplicate/descending keys belong only to the v4 wire Vec restore test in SP-098. SP-121 inclusive feedback expiry and SP-122 per-record vs complete evidence-set digest distinction are coherent. SP-123's exact topology/mutation deltas and SP-125's pre-mutation topology overflow checks are proposed and absent from current main. SP-124/126 reuse the existing single `Arc<u8>` identity token; graph restore constructs a fresh token. No M07 tests/v4 restore/overflow tests/digest goldens executed; bounded same-model source/spec review only. No source/tests/Cargo/runtime changes; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 26. SP-127..SP-134 retention provenance, M06 bounds, audit capacity and classification pass — 2026-12-28

Re-read §27 and benchmark-spec §§2–3. SP-127's step12/16 retention provenance transitions provider2/episode41→provider3/episode42; SynapsePruned uses the latest step16 digest; missing steps4/8 preserve provenance/counters. SP-128 requires bitwise interval equality through a scalar coordinator query, not an M06 config type dependency. SP-129 step101 neutral score is exactly32,768 (16,384+16,384), so it does not refresh positive-feedback timestamp100; inclusive protection lasts through600 and expires601. SP-130 valid older last_used_step is max-clamped while observation freshness/future checks remain atomic. SP-131 canonical ordering fixes proposal choice independent of input permutation. SP-132 capacity5/FIFO append5 retains seq6..10, drops5 and sets next11; capacity4 rejects without eviction. SP-133 checks exact live generation-safe SynapseId coverage. SP-134 matches benchmark G4000's 4,000 neurons/20 regions/2,000 disjoint pairs/6,000 records and expected TP/FN/FP/TN=1,000/0/0/1,000, 9,000 events, 1,000 retention entries, revisions4,002/4,001. No M07 runtime tests, v4 restore, audit-capacity, classification replay or digest goldens executed; bounded manual/spec review only. No source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 27. SP-135..SP-142 digest, capacity and boundary oracle pass — 2026-12-28

Re-read §28 against benchmark-spec §§2–4 and ADR-024. SP-135 defines exact family bytes, then family/final hashes, domain-separated record/set digests, permutation and one-field-change controls; no invented literal goldens. SP-136's confidence-adjusted sum is65,536 but all records are RepeatedAssociation, so the terminal reason is MissingValueEvidence. SP-137 distinguishes record, full evidence-set and retention-record digests. SP-138's eviction tuple and incoming-candidate self-eviction match ADR; evidence caps reject the entire boundary. Found and corrected SP-139's missing pruning overrides: G6-RETENTION defaults to evaluation window50/min age100, so step2 would not evaluate or be age-eligible. It now explicitly sets window1/grace2/min-age0, ensuring the second low window is prune-eligible before the 1,000,001st cooldown insertion is rejected. SP-140 graph-step precedence, SP-141 no-topology-delta fast path and SP-142 active continuation guards match ADR. Current main lacks M07 engine/runtime; no digest golden, capacity, v4 restore or boundary tests were run. Bounded manual/spec review only; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 28. SP-143..SP-144 M06 post-commit and prepared-batch oracle pass — 2026-12-28

Checked §9 against current STDP/coordinator source. SP-143 step9 N0 creates S0 pre and S3 post traces; step10 N3 gives S0 delta +0.1×exp(-1/20) and S3 delta −0.12×exp(-1/25), yielding approximately0.5951229424500715 and0.3847052673017212; exactly two current-step M06 events. Those weights/traces/events are committed before M07 process_boundary, so MissingSynapseProposal rollback is limited to M07 staging and must preserve M06 entry state. SP-144 remove-S0/add-N0→N5 reuses slot0/gen2; M06 stage removes old generation1 trace and adds a zero generation2 trace at step10, preserving S1..S3 and historical event log. Stage failure drops the prepared plan before graph commit; successful commit is infallible then staged M06/M07 state installs by move. Current main has no M07 engine/GraphStructuralBatch/topology_revision/staging; no tests or failpoint executed. Bounded source/formula audit only; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 29. G1000-STRESS, G4000-CLASSIFICATION and SNP-ALLOC arithmetic replay — 2026-12-28

Independently recomputed the G1000 pair generator for i=0..49,999: 50,000 unique directed non-self pairs, each of1,000 neurons has50 candidate out-pairs and50 candidate in-pairs, offsets1..50 never overlap baseline +100 edges. Each pair's growth/first-retention/second-retention-prune occupies three consecutive steps; last step150,000. Peak synapses101, max degree51<64, audit records8×50,000=400,000<1,000,000. Current allocator source increments generation on release and pushes LIFO; 50,000 releases leave slot100 free at generation50,001. Revision totals recompute to mutation251,100 and topology101,100. G4000 gives100 disjoint candidate pairs per region, 1,000 positive growths, 1,000 negative MissingValueEvidence rejections, 9,000 events and TP/FN/FP/TN=1,000/0/0/1,000. SNP-ALLOC-001..005 arithmetic checks to67,456 B,70,545 B,+256 B, and1,267,200,000 B (>1 GiB). An initial manual recount of 002 mistakenly double-counted one256 B term; the literal expression is correct and no repository change was made. No runtime stress, cross-platform replay, allocation sentinel or preflight test executed. Bounded manual/source review only; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 30. Snapshot v4 positive-feedback timestamp consistency — 2026-12-28

Found a real SP snapshot restore oracle mismatch: S3's step10 accepted RetentionEvidence has predictive_utility=65,536, so ADR-024 §17.4 requires `last_positive_feedback_step=10`, while canonical-fixtures §7 said9. Corrected the fixture to10. `last_observed_step=10`, `last_used_step=10`, provider2/episode99 and the digest of that same normalized step10 record remain aligned. This is a documentation oracle correction, not a runtime test result. No source/tests/Cargo changes; PV-45 OPEN; Planning Gate BLOCKED.

## 31. Snapshot v4 cooldown exact-state completeness — 2026-12-28

Found that the non-empty v4 snapshot fixture described only “one cooldown pair with a future expiry”, leaving both key and expiry unspecified. Corrected it to N1→N5 with expires_at_step20 at graph step10. Both endpoints are live and the directed pair is not a baseline edge, so the fixture is valid and deterministic. No restore/digest test executed; documentation-only. PV-45 OPEN; Planning Gate BLOCKED.



## 32. PV-45 §48 Combined step-10 overlay oracle source cross-check — 2026-12-29

Re-read the exact PR-head implementations in `src/plasticity/coordinator.rs`, `src/plasticity/stdp.rs`, `src/plasticity/hebbian.rs`, `src/plasticity/homeostasis.rs` and `src/plasticity/event_log.rs`, plus the existing `tests/plasticity_coordinator.rs` composition test HC-013.

- The G6 fixture's directed edges are S0=N0→N3, S1=N1→N4, S2=N2→N5 and S3=N3→N0. The §48 Homeostasis population [N3,N4] and final spike set [N0,N3,N4] therefore target exactly S0/S1 for Homeostasis, while Hebbian also updates S0/S1/S3.
- Coordinator source stages three engine clones and calls STDP, Hebbian, then Homeostasis against one shared `SynapseWeightOverlay`. Hebbian reads the overlay and applies `w' = w_max * (w/w_max + eta*(activity - w/w_max))`; for w=0.5,w_max=1.6,eta=0.1 this gives 0.61 for co-activity and 0.45 for post-only. Homeostasis computes `factor = clamp(1 + gain*(target_rate-rate))`; each target has one spike in ten calls, so factor=1.1. It enumerates incoming edges through the same overlay, producing S0 0.61→0.671 and S1 0.45→0.49500000000000005. S3 is Hebbian co-active but is not incoming to either Homeostasis target, so it remains0.61. S2 is not incoming to either target and remains0.5.
- STDP scans all live synapses in sorted identity order; at step10 the trace values in §48 follow the final spikes and prior empty calls. With both amplitudes zero it emits no weight delta, but initializes/advances all four traces.
- EventLog `append_batch` explicitly sorts by (rule,SynapseId), validates every event and assigns contiguous sequence numbers. The five events in §48 therefore sort Hebbian S0/S1/S3 then Homeostasis S0/S1. The completed Homeostasis call resets counts/calls to zero and preserves last_processed_step=10.
- The §48 compact JSON block was re-read from the exact PR head. Independent byte/hash recomputation confirmed 2,037 ASCII/UTF-8 bytes, 2,038 bytes with M06-present tag, and SHA-256 `ff09474d0bfb5f1059a909fbe83572766adc3d739932ca3177d6f0e77bcc377e` over the documented family domain prefix plus tagged payload. This verifies the document's own byte-count/hash arithmetic only; it does not establish that Rust `serde_json::to_vec` emits these exact bytes.
- Existing HC-013 tests the general three-rule chain on one synapse, but does not cover this G6 topology, the ten-call window boundary, the exact five-event order or the §48 snapshot bytes. No new executable test was added or run.


- A second pass over the serde declarations confirmed the §48 JSON object's field order against `PlasticityCoordinatorSnapshot`, `StdpEngineSnapshot`/`StdpConfig`/`StdpTraceSnapshot`, `HebbianEngineSnapshot`/`HebbianConfig`, `HomeostasisEngineSnapshot`/`HomeostasisConfig`/`HomeostasisSpikeCountSnapshot`, `LearningEventLogSnapshot` and `LearningEvent`. `PlasticityMode` explicitly uses snake_case (`combined`); `LearningRule` and `LearningEventReason` retain their Rust variant spellings (`Hebbian`, `HebbianCoActivityPotentiation`, etc.); `SimStep` is a serde newtype over u64; and NeuronId/SynapseId serialize their declared `slot`, then `generation` fields. The field/variant shape in the fixture matches these declarations. This is a source-declaration cross-check, not proof of the exact serializer's float output or a runtime round trip.

This is a bounded same-model source/document cross-check, not an independent verifier or implementation-backed golden. PV-45 remains OPEN pending complete vector-by-vector independent review and executable M07 tests; PV-47/PV-50 remain OPEN pending actual v4 DTO/allocation layout and preflight tests. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED. No Rust source/tests/Cargo/runtime changes.

## 33. PV-45 §47 Combined first-step snapshot source cross-check — 2026-12-29

Re-read the exact PR-head STDP, Hebbian, Homeostasis, coordinator, event-log and serde DTO declarations, then compared the §47 oracle against the current source paths.

- G6 step1 spike set [N0,N3] makes both endpoints of S0 (N0→N3) and S3 (N3→N0) active. STDP's first-call default traces start at zero with elapsed=0; zero amplitudes therefore leave all weights unchanged while recording pre/post=1 for S0/S3 and zero for S1/S2. Every live synapse receives a trace stamped step1.
- Hebbian enumerates incoming excitatory edges for active targets, applies the normalized update using the shared overlay, and sorts its weight updates by SynapseId. S0/S3 each become0.61; event-log batch ordering is deterministic S0 then S3. No other edge is visited as an active-target incoming edge.
- Homeostasis population [N4,N5] receives no spikes, but the engine still increments processed_calls_in_window to1 on every successful call. Since the ten-call boundary is not reached, it performs no weight evaluation and retains zero counts. Coordinator snapshot last_processed_step values and the partial-window restore state are consistent with graph.current_step=1.
- The two retained events are finite unequal Hebbian co-activity transitions, sequences1..2, and their new weights match the graph. The event-log suffix equation is 0+2=3-1. Combined mode engine presence and [0,1.6] shared bounds match the configured engines.
- Existing HC-013 covers a generic three-rule one-edge chain, but not the §47 four-edge trace initialization, exact two-edge event set/order, or exact 1,507-byte coordinator serialization. No new executable test, serializer capture or restore round-trip was run; the JSON/hash remain reviewer-computed only.

This closes only a bounded source/declaration cross-check of §47, not PV-45. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No Rust source/tests/Cargo/runtime changes.

## 34. PV-45 §45 HomeostasisOnly completed-window snapshot source cross-check — 2026-12-29

Re-read the current Homeostasis configuration, process, restore and event-log validation paths, then compared the §45 ten-call G6 vector against the existing coordinator tests.

- The exact schedule yields N4=2 and N5=4 across ten successful calls. On the tenth call, the implementation computes rates using the fixed window constant 10; N4's rate equals target 0.2 and produces a neutral factor 1.0, while N5's rate 0.4 produces factor 0.8. Since the G6 incoming excitatory edges are S1→N4 and S2→N5, only S2 changes 0.5→0.4.
- The process path resets all population counts and processed_calls_in_window to zero only after the completed-window updates have been staged; it then records last_processed_step=10. Restore accepts a zero-call completed window, requires population IDs strictly ascending/live, requires count records to match population order, bounds each count by processed_calls_in_window, and checks the last step against graph.current_step. The §45 post-call state satisfies these conditions at graph step10.
- Event-log restore requires capacity in range, retained length within capacity, nonzero next_sequence, dropped+retained=next_sequence-1, contiguous retained sequence values, finite unequal weights and a reason variant compatible with Homeostasis. The §45 single event satisfies those invariants; its S2 ID and new weight agree with the live graph state.
- Existing HC-027 exercises a completed Homeostasis window followed by SnapshotCodec encode/decode and resumed execution, but uses a one-edge synthetic graph and does not assert §45's G6 N4/N5 counts, exact S2 depression/reason, or 706-byte M06 DTO. HC-021 covers mid-window restore, not this exact boundary oracle. Thus the vector adds useful semantic specificity rather than duplicating those tests.
- The config values meet source validation: target in [0,1], gain in (0,1], factor bounds straddling 1, and nonnegative ordered weight bounds. HomeostasisOnly engine presence matches coordinator mode validation.

No Rust test was executed for this exact fixture, and the documented JSON/hash remain reviewer-computed rather than actual serde output or an accepted Golden. No Rust source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 35. PV-45 §46 G6 HebbianOnly post-only depression source cross-check

**Disposition: semantic source cross-check PASS; executable exact-vector coverage OPEN.** This remains a reviewer-computed provisional oracle, not a frozen Golden.

Source review against the current branch:
- `HebbianEngine::process_step_with_overlay` validates graph step/identity, strictly increasing step, unique live spikes, and then visits incoming excitatory synapses only for active target neurons.
- For G6 spike set `[N3]`, S0=N0→N3 is the only visited incoming excitatory edge. N0 is inactive, so `source_active=false`; the implementation computes normalized weight `0.3125 + 0.1 * (0 - 0.3125) = 0.28125`, then `1.6 * 0.28125 = 0.45`. S1/S2/S3 are not visited and remain 0.5.
- The update reason is `HebbianUpdateReason::PostOnlyDepression`; the coordinator maps it to `LearningEventReason::HebbianPostOnlyDepression`. Event-log append sorts by `(rule, SynapseId)`; this one-event vector therefore receives sequence 1.
- Coordinator mode validation requires Hebbian present and STDP/Homeostasis absent for `HebbianOnly`. Hebbian restore revalidates config and rejects a last step later than graph.current_step or more than one step behind. At graph step 1, `last_processed_step=1` is valid.
- Event-log restore requires positive capacity/next_sequence, retained count consistent with next_sequence/dropped_count, contiguous retained sequence suffix, finite unequal weights and reason/rule compatibility. The single event at sequence 1 with capacity 3, next_sequence 2 and dropped_count 0 satisfies these conditions. The graph weight consistency check is a fixture-level invariant; event-log restore itself does not compare event new_weight to graph edge weight.

Independent reviewer arithmetic/serialization cross-check:
- The source formula evaluates to the binary64 value represented by `0.45`; the compact JSON text in canonical-fixtures.md §46 encodes to exactly 392 UTF-8 bytes.
- Adding the M06 present tag gives 393 bytes. Recomputing the documented family hash input yields `b052d13d508ac4f9bd15953e04eec86a8d5b03046282aabf38b0c26caa5f6b7d`.
- This reproduces the documented reviewer oracle only. No Rust `serde_json::to_vec` capture, executable G6 process/restore test, or implementation-generated digest has been run for this exact vector.

Existing test coverage:
- HC-014 checks deterministic SynapseId event ordering with a generic two-incoming-edge HebbianOnly graph.
- HC-023 checks invalid snapshot rejection; the existing coordinator mode tests check the engine-presence combinations; generic replay/snapshot tests cover broader restore behavior.
- These do not assert the exact G6 [N3] post-only S0 transition, untouched S1/S2/S3, exact event reason and full 392-byte snapshot together. Add an implementation test only after the Planning Gate authorizes implementation; do not change Rust source/tests/Cargo/runtime during planning.

PV-45 remains OPEN. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 36. PV-45 §47 zero-amplitude STDP report-versus-commit correction

**Disposition: documentation correction required and applied; semantic source cross-check PASS; exact executable G6 vector coverage OPEN.**

A line-by-line review of `stdp.rs`, `graph/weight_overlay.rs`, and `coordinator.rs` found that the original §47 wording ("STDP emits no weight updates") was too broad:
- On step 1 with spikes [N0,N3], STDP visits all four live synapses and initializes all traces. Because S0 and S3 each have at least one spiking endpoint, the STDP report contains two `StdpWeightUpdate` entries. With both amplitudes zero and default prior traces zero, each has old=0.5, delta=0.0, new=0.5.
- S1 and S2 have no spiking endpoint and do not produce STDP update entries; their traces are still initialized to zero at step 1.
- `SynapseWeightOverlay::set_weight` temporarily records S0/S3 at their original value. Its `updates()` filters entries where original == current, so no effective STDP graph batch is emitted. Coordinator event-draft generation independently skips STDP updates with equal old/new weights. Consequently there are no STDP events and no effective STDP weight changes.
- Hebbian then reads the unchanged 0.5 weights and changes S0/S3 to 0.61. The overlay's final effective update batch contains those two changes; therefore `committed_weight_updates=2`. The event log contains only Hebbian events sequence 1 (S0) and 2 (S3).
- Homeostasis records one call with N4/N5 counts zero; it does not evaluate its ten-call window.

Restore validation remains consistent: initialized STDP requires an exact set match between trace IDs and live synapse IDs, strict trace ordering, finite nonnegative traces and trace step equal to last_processed_step. Hebbian and Homeostasis step/population invariants match the fixture. Event-log suffix arithmetic is 0+2=3-1.

Existing HC-019 verifies omission of zero-delta STDP events; HC-013 verifies a generic three-rule chained update; HC-014 verifies multi-edge event ordering; HC-021 covers generic mid-window restore. None asserts the exact G6 [N0,N3] report's two zero-delta STDP entries together with four trace states, two Hebbian events, Homeostasis partial window and exact snapshot bytes. The fixture wording was corrected; its snapshot JSON (1,507 bytes), tagged M06 payload (1,508 bytes) and provisional family hash remain unchanged because the snapshot does not serialize the transient step report or overlay.

No Rust source/tests/Cargo/runtime changes. This is a documentation correction and reviewer source cross-check only; no Rust serializer capture or exact G6 executable test was performed. PV-45 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 37. PV-45 §48 Combined step-10 zero-delta STDP report and shared-overlay source cross-check

**Disposition: §48 wording correction applied; semantic source cross-check PASS; exact executable G6 vector coverage OPEN.** The byte vector remains a reviewer-computed provisional oracle, not a frozen Golden.

A line-by-line review of `stdp.rs`, `hebbian.rs`, `homeostasis.rs`, `coordinator.rs`, `graph/weight_overlay.rs`, and `event_log.rs` found that §48's original statement that STDP "emits no weight changes" omitted its transient report entries:
- The ten calls process steps1..10. With empty spike sets on steps1..9, STDP initializes the four trace records and advances their timestamps; all trace values remain zero. At step10, spikes [N0,N3,N4] touch S0=N0→N3, S1=N1→N4 and S3=N3→N0, so the STDP report contains exactly three sorted update entries for S0/S1/S3. With zero amplitudes and zero prior traces, each is old=0.5, delta=0.0, new=0.5. S2 has no STDP report entry. All four trace records finish at last_trace_step=10 with the fixture's stated pre/post values.
- STDP calls overlay.set_weight for those three report entries, but the overlay retains each original=0.5/current=0.5 pair and filters them from updates(). Coordinator independently skips equal-old/new STDP report entries when creating event drafts. Thus STDP has three report entries but zero effective graph updates and zero events.
- Hebbian then reads the unchanged overlay weights: S0/S3 co-activity transitions 0.5→0.61; S1 post-only transitions 0.5→0.45. It writes these three effective overlay values and creates the corresponding event drafts.
- Homeostasis runs after Hebbian and reads the updated overlay, not graph-original weights. N3 and N4 each spiked once in the ten-call window, giving rate0.1 and factor1.1. It changes S0 0.61→0.671 and S1 0.45→0.49500000000000005. Its completed window resets both counts and processed_calls_in_window to zero while retaining last_processed_step=10.
- The final effective graph batch therefore contains three synapses (S0/S1/S3), not five rule transitions. The five event drafts are sorted by (LearningRule,SynapseId), yielding Hebbian S0/S1/S3 then Homeostasis S0/S1; sequences1..5, next_sequence6, dropped_count0. Homeostasis event old weights 0.61/0.45 confirm the shared-overlay dependency.

Restore checks are consistent with source: initialized STDP requires exactly the live S0..S3 trace IDs in strict order and all trace steps equal last_processed_step; Hebbian last_processed_step=10 is valid; Homeostasis population [N3,N4] is ascending/live with two zero counts, zero calls and last_processed_step=10; event-log sequences form the retained suffix1..5 and each event has finite unequal weights and a rule-matching reason. The fixture's compact JSON length2,037, tagged M06 payload length2,038 and provisional family SHA-256 `ff09474d0bfb5f1059a909fbe83572766adc3d739932ca3177d6f0e77bcc377e` are unchanged because transient report entries and overlay no-op proposals are not snapshot fields.

Existing coverage: HC-013 exercises a generic one-edge three-rule chain with nonzero STDP/Hebbian/Homeostasis transitions; HC-014 covers generic SynapseId ordering; HC-019 covers zero-delta/clamp no-op event omission; HC-021 covers generic mid-window restore; HC-027 covers a generic completed-window snapshot/continuation. None asserts this exact ten-call G6 schedule, the three zero-delta STDP report entries, four trace values, same-synapse Hebbian→Homeostasis overlay transitions, five ordered events and complete 2,037-byte coordinator snapshot together. That exact end-to-end test remains an implementation obligation after Planning Gate acceptance.

No Rust source/tests/Cargo/runtime changes. No Rust serializer capture or exact G6 executable process/restore test was performed. PV-45 remains OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.



## 38. PV-47/PV-50 current-main snapshot allocation/lifetime conformance audit — 2026-12-29

**Disposition: proposed §19 charge families are directionally consistent with inspected allocation sites; current-main conformance FAIL; PV-47/PV-50 remain OPEN.** This is read-only source inspection, not allocator measurement or test execution.

Rechecked exact current-main source in src/persistence/snapshot.rs, src/persistence/store.rs, src/graph/sparse.rs, src/graph/ids.rs, src/plasticity/stdp.rs, and src/plasticity/homeostasis.rs against ADR-024 §19:

- **Encode buffers and admission order:** encode_envelope serializes through a bounded BoundedVecWriter into a payload Vec, computes its digest, then allocates a second envelope Vec and copies the payload. Thus payload and envelope buffers coexist. The v1/v2/current encode paths all call this helper. The current v1/v2/current writers also build graph DTO snapshots before all other family limits have been checked; e.g. the current v1 path calls graph.snapshot() before checking the LIF-model count. This confirms the proposal's one-final-buffer writer and complete pre-clone admission are not implemented.
- **Migration lifetimes:** migrate_to_current validates the original bytes, clones them into migrated_bytes, decodes each intermediate into a network, and the v1→v2 helper decodes the same input again. It validates each produced output while the edge's decoded input network remains in scope, and the outer loop repeats output validation after the helper has already validated it. This is consistent with §19's identified redundant input/output decoded-state and payload-copy peaks; the proposed single-decoded-state edge contract is not implemented.
- **Store selection/save/migration:** inspect_slots() constructs both slot states before selection, and valid states retain their envelope Vec and decoded network. save_internal() keeps both states while encoding the new source and decoding the output. migrate_to_current() likewise retains both inspected states and clones the selected active slot bytes before codec migration. The current paths therefore do not implement sequential metadata-only selection, selected-slot reread without clone, or the proposed operation-level lifetime peaks.
- **Opened-handle identity:** inspect_slot() checks symlink_metadata(path), then separately calls ordinary File::open(path); it bounds read_to_end with max+1 but does not bind the path check to the opened handle or use authoritative opened-handle length. acquire_lock() similarly uses ordinary OpenOptions::open and does not validate the opened lock handle as a regular non-reparse file. These confirm the existing no-follow/TOCTOU contract gaps; the current test failpoint before open does not prove opened-handle identity.
- **Graph sort scratch:** SparseGraph::snapshot() uses stable sort_by_key((delivery_step,event_id)) on the pending-event DTO Vec. SparseGraph::from_snapshot() groups events into per-step Vecs using or_default().push() and stable-sorts each bucket by event_id. The proposed in-place unstable sort and exact-capacity bucket construction are not implemented. Since event IDs are unique and the sort keys are unique after duplicate-ID rejection, the proposed unstable ordering can preserve the canonical result, but allocation-free behavior still needs SNP-ALLOC-024/033 execution.
- **STDP restore scratch:** StdpEngine::restore() validates trace records, then builds live_ids from graph.all_synapses(), which materializes a cloned Vec<Synapse>, and separately builds snapshot_ids from the restored trace map. This confirms the avoidable cloned-synapse Vec described in §19. The borrowed synapse_ids() iterator and allocation-sentinel proof are not present in the inspected implementation.
- **Other concrete temporary trees:** SlotAllocator::from_snapshot() constructs a BTreeSet for duplicate free-list validation; graph restore constructs the pending-event ID BTreeSet and the pending delivery-step BTreeMap; Homeostasis restore builds a BTreeMap while its population/count DTO vectors are present. These sites support the need for distinct typed tree-node and overlapping-vector charges in §19, but do not establish the proposed maximum node Layouts or requested byte bounds.

The current source inspection supports the existence of the listed allocation families and the identified lifetime violations. It does not verify that 512/256/128 B DTO row charges, the 65,536 B fixed reserve, String capacity formula, Vec spare-capacity formulas, B-tree node upper bounds, Arc control-block Layouts, source owner census or 1 GiB aggregate cap are conservative. Those require the specified allocator-recorder oracles on both supported targets, exact schema DTO types, and future v4 restore code. In particular, no M07 v4 DTO/runtime structures exist on current main, so M07 nested map/evidence/retention/cooldown/audit allocations cannot yet be source-enumerated against an implementation.

**Required disposition:** keep SNP-ALLOC-024..037, 048..059 and the existing Store fixture owners as proposed obligations; do not mark any charge verified from this read-only pass. PV-47 remains OPEN pending measured, type-aware source/DTO/decoded allocation census and cross-target upper-bound proofs. PV-50 remains OPEN pending one authoritative pre-admitted formula implemented consistently across all schema writers, decode, every migration edge and Store save/recovery, with fixed error precedence and bounded diagnostic behavior. PV-45 also remains OPEN for the complete SP-001..SP-144 exact input/action/state/digest matrix. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks were executed. ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 39. PV-45 SP-001..SP-144 requirement/fixture/test/digest traceability audit — 2026-12-29

**Disposition: inventory continuity PASS; requirement-to-vector family coverage PARTIAL; exact per-vector acceptance matrix NOT COMPLETE; PV-45 remains OPEN.** This is a documentation and cross-file traceability audit, not executable verification.

### Inputs inspected

- `docs/planning/M07-001-reference-vectors.md`: proposed vector inventory and expected-outcome rows SP-001..SP-144.
- `docs/planning/M07-001-requirement-traceability.md`: governing requirement mappings, vector-family ownership, future test-module names and coverage rules.
- `docs/planning/M07-001-canonical-fixtures.md`: grouped canonical inputs, action schedules, expected state/result oracles and selected byte/digest vectors.
- `docs/decisions/ADR-024-structural-plasticity-policy.md`: proposed policy semantics and governing invariants.

### Findings

1. **Inventory continuity — PASS.** The reference inventory contains a contiguous SP-001..SP-144 sequence. Each row has a named scenario/action and a summarized expected outcome. This proves naming/inventory continuity only; it does not prove every expected input field or state assertion is fully specified.
2. **Requirement-family mapping — PARTIAL.** The traceability document maps FR-006, FTS-003 and NFR-001/002/003/005/006/007/008 to vector ranges and maps vector ranges to proposed future test modules. Its own coverage rule 1 requires every SP row to link to a governing requirement and test module, but the delivered mapping is range/family-level rather than a 144-row normalized mapping. A reviewer must still expand the ranges and prove each individual SP ID has at least one applicable requirement and one owning test module, with no accidental range omission or ambiguous ownership.
3. **Fixture-to-vector mapping — PARTIAL.** The reference-vector file gives explicit canonical-fixture section pointers for several major families (including SP-019..026, SP-027..036, SP-037..052, SP-053..060, SP-061..066, SP-067..070 and SP-071..078). Other later vectors have detailed row-level expected outcomes, but the top-level matrix does not provide a single SP-ID → exact fixture anchor → input/action/result/state assertion row for all 144 IDs. That is the primary navigation/acceptance gap.
4. **Input/action/state completeness — PARTIAL.** Many SP rows state exact values and boundaries; others refer to a G6/G1000 fixture, a section reuse, a supplemental control or a future test name. Before gate acceptance, each row must identify the canonical fixture anchor and the exact input identity (including graph, policy/config, initial engine/snapshot state, evidence/proposal payload and step schedule where applicable), the operation sequence, expected typed result, and the state that must remain unchanged or change. Reused fixtures must name the exact subsection and any permitted delta; “reuse §…” alone is insufficient if the test's modified field is not restated in the row.
5. **Digest/byte oracle completeness — PARTIAL, by design scope.** SP-135 is the proposed canonical byte/digest schema; SP-069/070/078/088..095/114/122/127/132/137 and snapshot/audit/replay vectors depend on exact serialization or deterministic digest assertions. The current inventory and fixtures contain selected reviewer-computed byte lengths and hashes (notably M06 §38..48 and selected M07 evidence/retention/audit vectors), but not a single digest applicability table identifying for every digest-bearing SP row: digest domain/family, exact canonical input bytes, expected byte length, expected SHA-256, permutation/restore/platform equality controls, and whether the value is reviewer-computed or captured from implementation. Ordinary validation vectors need not invent a digest; they must explicitly mark digest as not applicable and identify the state assertions instead.
6. **Future test names are plans, not evidence.** No row is implemented or passed merely because a module name appears in the traceability matrix. Exact G6/M06 reviewer vectors remain provisional; no Rust serializer capture, M07 runtime implementation, or exact executable process/restore run is established by this audit.
7. **Requirement boundary retained.** M07's synthetic provider validates the typed evidence boundary only. Production eligibility/prediction/task-feedback integration remains deferred to M11; M07 alone cannot be declared end-to-end FTS-003 complete.

### Required closure artifact

Before PV-45 can close, produce one normalized 144-row matrix with columns: `SP-ID`, governing requirement/clause, canonical-fixture file+section anchor, exact initial state/input, exact action/step sequence, expected typed result, expected post-state and no-mutation assertions, digest/byte oracle (or explicit N/A), future executable test module/name, and status (documentary / source-cross-checked / executable / cross-platform). Validate mechanically that the SP-ID set is exactly 001..144, every row has requirement+fixture+test ownership, every digest-bearing row has its complete byte/digest contract, and every N/A digest is justified. Keep reviewer-computed hashes explicitly provisional until captured by implementation tests.

No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 40. PV-45 normalized 144-row traceability index and mechanical integrity check — 2026-12-29

**Result: normalized mapping integrity PASS; detailed acceptance evidence remains PARTIAL; PV-45 remains OPEN.**

Added `docs/planning/M07-001-normalized-traceability.md`, expanding the current governing-requirement ranges and future test-module ownership ranges into one row for each SP vector. Each row includes the requirement IDs, canonical fixture section anchor, proposed future test module(s), digest disposition and a concise scenario/expected-outcome reference to the source vector inventory.

### Mechanical check performed against the committed index

- Parsed index rows: 144.
- Unique SP IDs: 144.
- Missing IDs in SP-001..SP-144: 0.
- Duplicate IDs: 0.
- Every row has a non-empty governing-requirement mapping, future test-module mapping, fixture anchor and digest disposition: PASS (generation check).
- Digest-required membership is derived from the NFR-008 range mapping; this is a scope marker, not proof of exact byte/hash acceptance.

### What this closes and what it does not

- **Closed at documentary-index level:** prior range-only navigation gap. Reviewers and AI agents can now navigate directly from each SP ID to its requirement IDs, fixture section and proposed test module.
- **Not closed:** exact per-vector initial state/action/typed result/post-state/no-mutation assertion completeness. The index intentionally references the canonical fixture source rather than copying hundreds of thousands of characters; every referenced subsection and vector-specific delta still requires semantic review.
- **Not closed:** exact digest contract for all NFR-008 vectors. The row-level “Required” marker does not supply missing domain-specific expected bytes, lengths, hashes, permutation/restore/platform controls or implementation-captured provenance. Existing reviewer-computed hashes remain provisional.
- **Not closed:** executable test implementation or pass evidence. Future module ownership is not test evidence; no M07 runtime exists or was exercised in this audit.

The index generator's mechanical validation was performed in the review session against the committed Markdown table. The current repository Documentation CI and Rust CI are checked separately at the exact resulting HEAD; CI does not replace the semantic or executable vector acceptance.

No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 41. PV-45 semantic fixture review — SP-001..SP-018 — 2026-12-29

**Result: exact scenario/action/state coverage reviewed for this slice; literal digest outputs remain OPEN.** Compared the reference-vector expected-outcome rows SP-001..SP-018 directly against canonical-fixtures §§11–13.

### SP-001..SP-006 — configuration validation

- Shared precondition is explicit: fresh G6 graph at step 0, G6-DEFAULT, no M06 coordinator, empty M07 state, unbound engine; each invalid subcase is a separate one-field override.
- Each invalid case expects InvalidConfig before graph binding, with graph identity/revisions/allocator/pending events and M07 state unchanged and no audit event.
- Boundary/control cases are explicit: decay factor 0 and 65,536 valid; exact capacity upper bounds subject to aggregate snapshot budget; max_cycle_visits=1 with CyclePolicy::Allow is valid and does not traverse.
- Cross-check: the six reference-vector summaries agree with the canonical table's validation family and expected no-mutation result. No inconsistency found in this slice.

### SP-007..SP-014 — evidence qualification

- Shared setup pins G6 at step 10, mutation_revision=20, topology_revision=10, provider=1, pair N0→N5, confidence=5,000bp and sorted evidence order.
- Exact contribution/aggregate oracles are supplied for single episode, idempotent duplicate, conflicting duplicate, repeated-association-only, predictive/task corroboration, task-feedback corroboration, eligibility-only and negative-feedback offset.
- Terminal MissingValueEvidence rejection (SP-010/SP-013) is distinguished from a retained below-threshold candidate (SP-014); the expected event/state behavior is explicit.
- SP-011/SP-012 pin the generation-safe created SynapseId and graph revision increments, not merely “candidate qualifies”.

### SP-015..SP-018 — lifecycle and capacity

- SP-015 fixes inclusive evidence-window and independent TTL boundaries at steps 109/110 and 510/511.
- SP-016 pins i64::MAX first contribution and second-boundary checked overflow with preservation of the prior candidate/audit/graph state.
- SP-017 pins low-confidence EvidenceRejected behavior and record digest requirement.
- SP-018 pins equal-score candidate ranking, pair-order tie-break, eviction digest and unchanged topology.

### Digest correction to the normalized index

The first index draft used “not in NFR-008” too close to a digest N/A conclusion. That was too broad: canonical-fixtures §12 explicitly requires SP-007..SP-014 evidence-record and evidence-set digest inputs/order, and §13 references evidence-set digests for expiry/eviction. The index has been corrected to separate (a) NFR-008 digest/replay scope from (b) whether the mapped fixture section contains digest/byte requirements. “Not in NFR-008” is not an N/A digest declaration. Exact per-vector applicability and literal SHA-256 outputs remain to be reviewed/pinned.

### Disposition

- SP-001..SP-018: scenario/action/state fixture review COMPLETE at documentary level; no discrepancy found in this slice.
- Digest bytes/lengths/hashes and implementation capture: OPEN.
- No executable M07 tests or Rust changes; no tests/benchmarks executed.
- PV-45 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 42. PV-45 semantic fixture review — SP-019..SP-036 — 2026-12-29

**Result: exact scenario/action/state coverage reviewed for this slice; no discrepancy found; literal digest outputs remain OPEN.** Compared the reference-vector rows SP-019..SP-036 with canonical-fixtures §§14–15 and ADR-024 §§17.1–17.2 plus the retention/pruning rules.

### SP-019..SP-026 — fixed-population and topology budgets

- SP-019 correctly separates the fixed live-neuron ceiling from synapse growth: G6 is valid at six neurons and regional ceilings A=3/B=3, and the N0→N5 candidate can create SynapseId(slot=4,generation=1) without allocating or renumbering a neuron.
- SP-020's complete unique RegionMap deliberately assigns four live neurons to A against the A=3 ceiling; InvalidConfig is expected before graph binding. Its balanced A={N0,N1,N2}/B={N3,N4,N5} control is valid.
- SP-021..023 each isolate one projected cap (source out-degree, target in-degree, global synapse count). The existing G6 edge S0/S2 establishes the relevant endpoint degree; the existing four synapses establish the exact global-cap boundary. Their BudgetDenied outcomes preserve the qualified candidate/evidence/proposal, do not allocate an ID or change graph revisions, increment budget_denial_count only, and retry at a later boundary without resubmission, matching ADR-024 §17.1.
- SP-024 correctly charges a same-region A→A edge once; SP-025 correctly charges cross-region A→B once to each distinct endpoint region. Both use the baseline four cross-region edges and the correct post-admission degree/quota counts.
- SP-026's revision sequence is internally consistent: G6 begins at mutation/topology 10/10; drain_due(1) and drain_due(2) advance mutation revision to 11 then 12 while topology remains 10; the single atomic prune+grow graph batch advances mutation revision once more to 13 and topology revision to 11. Removing S0 frees the slot for generation-2 reuse; projected final global/regional/degree budgets pass, and the batch contains two topology operations within max_batch_operations=4. No transient add-before-remove budget state is admitted.

### SP-027..SP-036 — retention, protection, cooldown and prune ordering

- SP-027..030 correctly exercise the hysteresis boundaries: below-prune increments; exactly keep-threshold resets; the first low window is grace; the second permits pruning only when observed age also meets min_age_steps. SP-030's 251-step minimum blocks at age 250 and permits the third low observation at age 300.
- SP-031 matches explicit-protection semantics: accepted protected=true blocks pruning, missing evidence preserves it, and only a later accepted protected=false clears it.
- SP-032 matches the inclusive positive-predictive-feedback protection interval: step 100 sets last_positive_feedback_step; neutral evidence preserves it; step 250 remains protected; with evaluation_window_steps=1, step 601 is a valid boundary and 501 elapsed steps ends the 500-step inclusive window. The low-window counter can continue accumulating while protected, so the third low observation at 601 permits pruning.
- SP-033 matches ADR-024 §17.2: cooldown blocks the pair for [prune_step, expiry), a qualifying candidate at step 300 is terminally rejected and removed without ID allocation/revision change, step 349 remains blocked, and a fresh candidate at expiry step 350 can reuse slot 0 at generation 2.
- SP-034's equal score and last-use values resolve by ascending SynapseId; the two-prune cap and four-operation batch ceiling are respected. SP-035 defers the remaining eligible edges without resetting their low-window counts and enforces one prune per boundary. SP-036 correctly treats missing RetentionEvidence as no observation: seeded keep-threshold scores/counts/provenance remain unchanged and inactivity alone cannot prune.

### Digest and evidence disposition

- Formation evidence and retention records have engine-computed record digests; formation decisions/creation use the sorted evidence-set digest; pruning uses the last accepted retention-record digest and provenance. The fixture sections identify these obligations, but literal per-record/per-set digest bytes, lengths and SHA-256 values are not pinned here and remain PV-45 work.
- The normalized traceability index's fixture-section digest signal must not be read as proof that every row has a complete literal hash. NFR-008 replay scope remains a separate classification.
- SP-019..SP-036 scenario/action/state review is COMPLETE at documentary level. No discrepancy found in this slice. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 43. PV-45 semantic fixture review — SP-037..SP-044 — 2026-12-29

**Result: atomic-batch scenario/action/state coverage reviewed for this slice; no discrepancy found.** Compared the reference-vector summaries SP-037..SP-044 with canonical-fixtures §16's shared batch rules and exact cases.

- SP-037 establishes a genuinely stale generation: remove S0(slot0,generation1) first, leaving slot0 free at generation2 and graph revisions 11/11; attempting to remove the old ID returns StaleSynapse without a second allocator or revision mutation.
- SP-038 rejects duplicate removal IDs before any mutation. SP-039 rejects duplicate ordered-pair additions before reserving the next ID. SP-040 rejects removing and adding the same directed pair rather than treating replacement as a duplicate-edge bypass. SP-041 rejects a missing N6 endpoint before allocator reservation.
- SP-042 isolates three projected-budget failures: global synapse ceiling, both endpoint-region quotas, and source out-degree. Each starts from the same four-edge G6 baseline, rejects before allocation and preserves graph, pending queue, allocator and both revisions.
- SP-043 proves a successful two-operation mixed batch: release S0's slot, allocate the new N0→N5 edge at generation2, and advance mutation/topology revisions once each (10→11), not once per operation.
- SP-044 pins stale expected_topology_revision=9 against live revision10 and requires TopologyRevisionMismatch with unchanged four-edge graph, allocator, pending queue and 10/10 revisions. This supplies the representative rejected-batch no-revision-change case summarized by SP-044.
- The fixture's shared rules consistently require complete projected-topology validation and staged allocator release/allocate ordering before one compact commit. Each negative subcase has one fault, so no unspecified cross-error precedence is assumed.

SP-037..SP-044 documentary review COMPLETE; no discrepancy found. These are future M07 GraphStructuralBatch contracts, not current-main behavior; current main has no GraphStructuralBatch/topology_revision implementation. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. Literal audit digest vectors remain OPEN. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 44. PV-45 semantic fixture review — SP-045..SP-048 — 2026-12-29

**Result: pending-event cancellation and prepared-plan rollback scenarios reviewed; no discrepancy found.** Compared reference-vector summaries SP-045..SP-048 with canonical-fixtures §§2 and 16 and the GraphStructuralBatch atomic-commit contract.

- SP-045 reuses the exact G6-PENDING queue at step4 (event IDs1..8, graph revisions22/10). Removing S0/S1/S2 cancels IDs1,2,3,5 exactly once, retains four events and commits one revision increment per revision counter (23/11).
- SP-046's retained IDs4,6,7,8 all reference S3 and preserve their captured signed current, emitted/delivery steps and IDs. This is stronger than merely asserting that four events remain: unrelated records are unchanged.
- SP-047 deliberately makes delivery order differ from event-ID order: event2 is due before event1, but the cancellation report is [1,2]. Its revision baseline is consistent with two drains plus two scheduled events (mutation14, topology10); the removal batch advances to15/11 once.
- SP-048's schedule/revision arithmetic is consistent: the first two drains plus six scheduled deliveries establish mutation18; drain+schedule at step3 yields20; drain+schedule at step4 yields22. Step3's one retention record produces low-window count1 while the qualified candidate is retained after global-cap denial. Step4's second low observation makes S0 prune-eligible; the candidate retry plus prune forms one projected mixed batch. The injected staging error occurs after graph prepare but before commit, so dropping the prepared plan preserves the pre-boundary graph, allocator, pending IDs1..8, candidate/evidence, retention provenance/count, audit sequence/drop count and counters.
- SP-048 explicitly separates the test-only staging fault seam from production API behavior and points to SP-143 for M06 staging rollback. The fixture's event grouping/order and sequence1..6 at the successful step3 boundary are consistent with the proposed audit group order.

SP-045..SP-048 documentary review COMPLETE; no discrepancy found. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. Literal event digests remain OPEN under PV-45. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 45. PV-45 semantic fixture review — SP-049..SP-060 — 2026-12-29

**Result: allocator-generation and v4 persistence/migration/preflight/Store scenarios reviewed; no documentary discrepancy found.** Compared reference-vector summaries with canonical-fixtures §§16–17, ADR-024 persistence/preflight rules and read-only current-main source for SlotAllocator, SnapshotCodec and SnapshotStore.

### SP-049..SP-052 — generation-safe allocator lifecycle

- SP-049/050 are consistent with the established allocator contract: release of S0(slot0,generation1) increments the free slot to generation2; allocation reuses that slot only as generation2; old and new handles are unequal, the old handle is stale and the new one resolves. Queries do not mutate graph revisions.
- SP-051 is directly supported by current src/graph/ids.rs: releasing an occupied slot at u32::MAX marks it retired and does not push it onto the free stack; next allocation extends to slot1 generation1. Existing unit test retires_slot_instead_of_wrapping_generation covers this behavior, and the private test seam is in the same module.
- SP-052's LIFO result is correct: removals are normalized by ascending SynapseId [S0,S1], releases push free slots in order [0,1], and allocation pops slot1 then slot0. Thus sorted additions N0→N5 then N1→N3 receive (slot1,generation2) then (slot0,generation2). Both graph revisions advance once for the non-empty mixed batch.

### SP-053..SP-055 — legacy migration and v4 structural state

- SP-053 preserves the legacy v1 public writer and the v1→v2→v3 byte-compatible intermediate chain, then adds only the proposed v3→v4 edge. Direct decode of v1/v2/v3 remains supported; migration IDs and empty migration list for v4 are consistent with the schema-edge chain. Read-only current-main snapshot.rs confirms the current schema is still v3 and the registry currently has only v1→v2 and v2→v3; v3→v4 is not implemented.
- SP-054 correctly distinguishes explicit structural_plasticity: null from an absent/default-created engine. A v4 decode/re-encode control should preserve canonical payload bytes while leaving M07 state None.
- SP-055's evidence arithmetic is consistent with 5,000bp confidence: two +32,768 repeated-association records contribute +16,384 each, aggregate +32,768; the third +65,536 predictive record contributes +32,768, aggregate +65,536 with three distinct episodes. Restoring two copies creates distinct process-local graph identity tokens, and each engine binds only its own graph. The restored process-local revisions start at 0/0; drain_due(11) increments mutation once and the successful topology batch increments mutation/topology once, yielding 2/1. The observed_step=10 input at current step11 is non-future and remains inside the inclusive evidence window.

### SP-056..SP-059 — typed-allocation preflight boundaries

- SP-056 isolates candidate count (2 against limit1); SP-057 independently isolates nested per-candidate count (2 against1) and total evidence count (4 against3); SP-058 isolates audit count (2 against1). All are below payload-byte limits and require rejection before typed collection allocation.
- SP-059 isolates each of the three region collections at six entries against max_region_entries=5 while keeping earlier-precedence counts within bounds. The exact stable labels are M07 region-map entry count, M07 max-neurons-per-region entry count, and M07 max-incident-synapses-per-region entry count. ADR-024's fixed array precedence and object-key-order independence are respected; exact-at-limit acceptance and +1 behavior remain separately pinned by SNP-ALLOC-007/008.
- These are proposed preflight oracles only. Current-main SnapshotLimits and SnapshotPayloadV3 contain no M07 fields or M07 per-array limits; no implementation-level pre-DTO sentinel was executed.

### SP-060 — SnapshotStore round-trip and inactive-slot failure

- The source state matches SP-026: S0 generation1 is pruned, slot0 is reused as generation2 for N0→N5, four synapses remain, mutation/topology revisions are13/11, and the two-step retention plus formation lifecycle yields eight audit events (two retention, three formation, CandidateAccepted, SynapsePruned, SynapseCreated), next sequence9, dropped0, growth/prune counters1/1. Cooldown N0→N3 expires at step102 under prune step2 plus cooldown100.
- A first save to an empty store correctly commits generation1 to slotA. A second save targets inactive slotB; an injected before-replace error must leave slotA as the only valid generation, so reload returns generation1 and the identical structural state. The proposed M07 Store path must reuse direct SnapshotCodec limits/preflight. Current-main Store only has v3 save/save_with_plasticity; no M07-aware v4 save path exists.

SP-049..SP-060 documentary review COMPLETE; no discrepancy found. SP-051 is additionally cross-checked against current allocator implementation and its existing unit test. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed in this review. Literal M07 digest bytes/lengths/hashes and implementation captures remain OPEN. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 46. PV-45 semantic fixture review — SP-061..SP-070 — 2026-12-29

**Result: structural audit ordering/capacity/overflow and M06 aggregation/replay scenarios reviewed; no documentary discrepancy found.** Compared canonical-fixtures §§18–19, ADR-024 §18 numeric/event matrices and current-main M06 event-log/coordinator source.

### SP-061..SP-066 — M07 structural audit behavior

- SP-061 exactly reuses SP-026: step1 RetentionEvidenceAccepted carries pre-batch revisions11/10; step2 formation records seq2..4 and retention seq5 carry pre-batch12/10; candidate decision seq6 also pre-batch12/10; prune/create seq7/8 carry post-batch13/11. Group order is deterministic and agrees with ADR-024's formation → retention → candidate → prune → create ordering.
- SP-062's numeric code coverage matches ADR-024: all 46 reason variants map to explicit u16 codes1..46 and all 12 event kinds to u8 codes0..11. Unknown 0/47 and 12/255 reject; code43 is round-trippable as a reserved defensive reason but cannot be emitted from valid state.
- SP-063's capacity arithmetic is consistent. Case A starts full (seq1..3, next4, dropped0); appending two records requires two evictions and leaves [3,4,5], next6,dropped2. Case B has capacity1 and a two-event boundary, so whole-batch preflight rejects before FIFO eviction or any graph/M07 state change.
- SP-064 uses a valid empty suffix at next=u64::MAX,dropped=u64::MAX−1; checked sequence advancement fails before eviction or commit, preventing wrap to zero.
- SP-065's valid near-boundary state satisfies the suffix invariant. First append evicts one and advances next to u64::MAX with dropped=u64::MAX−2; the next append fails sequence preflight before another eviction. The forged snapshot with dropped=u64::MAX and next2 fails the checked suffix invariant, so DropCounterOverflow is unreachable for valid state and remains defensive only.
- SP-066 correctly counts only the two same-step appended M06 events (one potentiation, one depression); historical M06 events remain M06-owned and are not duplicated in M07 audit.

### SP-067..SP-070 — M06 report aggregation and audit replay

- SP-067 matches G6-M06-COMBINED §6A: six appended events in canonical (rule,SynapseId) order, three potentiations and three depressions, but only four unique SynapseIds in the final sparse overlay. M07 counts 3/3 from appended_events; M06 FIFO capacity3 retains seq14..16 after six appends, next17,dropped13.
- SP-068 matches current LearningEventLog::append_batch ordering by (rule,SynapseId): five appended drafts sort to Stdp/S0, Stdp/S1, Hebbian/S2, Hebbian/S3, Homeostasis/S0. The final overlay touches four unique IDs, while event counts are 3 potentiation/2 depression. With capacity3 and two prior events, four evictions leave seq5..7 and dropped4; M07 must use all five appended events, not the retained FIFO suffix.
- SP-069's 12 event-kind/reason assignments and Option matrix match ADR-024 §18. Current kinds all require evidence_digest=Some; provider/episode/source/target/synapse presence and the prune-only cancellation count are explicit. The wire oracle correctly avoids relying on Rust enum discriminants and rejects unknown codes and non-contiguous retained suffixes.
- SP-070's 20 independent replays compare canonical audit bytes/digests and continuation state across fresh graphs; import rejects reordered/gapped/truncated/unknown-code records. Literal implementation golden hashes remain intentionally unclaimed until an accepted M07 implementation exists.

Source cross-check: current main's LearningEventLog::append_batch sorts drafts by (LearningRule,SynapseId), returns the complete appended Vec even when its bounded VecDeque evicts older events, preflights sequence and drop-counter arithmetic before mutating the log, and the PlasticityCoordinator report exposes appended_events plus unique overlay update count. This supports SP-066..068. Current main has no M07 StructuralEvent or audit export/import implementation, so SP-061..065 and SP-069..070 remain proposed M07 contracts.

SP-061..SP-070 documentary review COMPLETE; no discrepancy found. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed in this review. Literal M07 audit digest golden values remain OPEN. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 47. PV-45 semantic fixture review — SP-071..SP-078 — 2026-12-29

**Result: deterministic stress, classification, cycle-work, snapshot-limit and replay oracles reviewed against benchmark-spec §§2–3; no arithmetic or scenario discrepancy found.** The review checks schedule/state arithmetic and does not execute the 100,000-operation workload.

### SP-071..SP-072 — canonical 100,000-operation workload and continuous invariants

- SP-071 matches the single G1000-STRESS schedule: 50,000 candidates × (one growth + one prune) = 100,000 successful topology operations; three formation records plus two retention records per candidate = 150,000 formation and 100,000 retention records; 150,000 drain_due calls and 400,000 audit records (8 per candidate).
- The revision arithmetic is consistent: initial graph construction contributes mutation/topology 1,100/1,100; 150,000 empty drains contribute mutation only; 100,000 non-empty topology batches contribute one mutation and one topology revision each; final 251,100/101,100.
- Slot100 starts at generation1, is released/reused 49,999 times and is finally free at generation50,001; slots0..99 remain baseline generation1. With cooldown disabled, no cooldown entries remain. The final graph, candidate map and retention state return to the stated baseline shape.
- SP-072's sampled bounds agree with the workload: candidate/evidence maxima 1/3/3, live synapses peak101, degree bound64 (actual peak51 including baseline), regional incident count <=1,000, audit <=400,000 of capacity1,000,000, and one topology operation per batch. Sampling after every drain and boundary is stronger than final-state-only checks.

### SP-073..SP-075 — classification and deterministic cycle search

- SP-073 reuses the exact 4,000-neuron/2,000-disjoint-pair/6,000-record G4000-CLASSIFICATION fixture. Positive/negative class sizes are 1,000 each; expected TP/FN/FP/TN=1,000/0/0/1,000, FPR denominator FP+TN=1,000 and FDP denominator FP+TP=1,000. Graph revisions reconcile: 4,000 neuron additions + one drain + one structural batch gives mutation4,002/topology4,001.
- SP-074 changes only the labels/evidence kinds to an all-negative repeated-association-only control. Each candidate reaches score98,304 and three episodes but has zero positive-value episodes, so all 2,000 terminate as MissingValueEvidence. Audit arithmetic is 6,000 EvidenceAccepted + 2,000 CandidateRejected = 8,000; no edge is created.
- SP-075 BFS is deterministic and fail-closed: dequeue order N0,N1,N2,N3,N4. With budget4, N4 is not dequeued and the result is CycleVisitBudgetExceeded; with budget5, N4 is reached and the result is CycleDetected. Existing degree/global/region quotas allow the candidate, so cycle work cap is the isolated reason; neither subcase reserves an ID or changes revisions.

### SP-076..SP-078 — resource boundaries, allocator churn and replay

- SP-076 tests each collection independently at L and L+1 under lowered caller limits, with all other counts within bounds; the expected L+1 result is the collection-specific pre-DTO ResourceLimitExceeded. The 512 MiB payload and 1 GiB working-set gates remain separate aggregate checks.
- SP-077 correctly reuses only slot100 through 50,000 cycles; each release increments generation, each prior handle becomes stale, and the final free generation is50,001. Baseline IDs0..99 are invariant.
- SP-078 requires 20 independent runs on both Ubuntu and Windows to match all family bytes and M07-DIGEST-v1 digests. It correctly treats wall-clock and RSS as informational and fails on any family mismatch even if an aggregate digest were to collide.

SP-071..SP-078 documentary review COMPLETE; no arithmetic/scenario discrepancy found. These are benchmark/acceptance oracles, not executed tests. No Rust source/tests/Cargo/runtime changes; no benchmarks or stress workloads executed. Literal implementation-generated digests remain OPEN; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 48. PV-45 semantic fixture review — SP-079..SP-086 — 2026-12-29

**Result: fixed-population/topology-policy, M06 trace reconciliation and continuation-boundary scenarios reviewed; no documentary discrepancy found.** Compared canonical-fixtures §21, ADR-024 §18 API/event contract, G6-M06-COMBINED §6A and read-only current-main SparseGraph/STDP/coordinator behavior.

### SP-079..SP-082 — population, graph binding, self-loop and cycle policy

- SP-079 exact-equality G6 limits match live population/degree/incident counts. The nonzero degree control adds N0→N1: N0 out-degree becomes2 while max_out_degree=1; the adjusted global synapse cap5 and A quota5/B quota4 keep other limits non-binding. Missing/stale/duplicate RegionMap entries are independently rejected before a live map is constructed.
- SP-080 correctly treats external add/remove as topology-revision invalidation of the old engine's fixed RegionMap. Recovery requires a fresh engine with a complete current map and ceilings matching the new population; in-place remapping of the stale engine is not an authorized repair.
- SP-081 self-loop accounting is consistent: N0→N0 consumes one same-region A quota, raises N0 in/out degree from1 to2, and remains within max degree2/global cap8. allow_self_loops=false is the isolated terminal SelfLoopDenied path; default true preserves the existing M03-compatible policy.
- SP-082 reuses SP-075's exact five-node graph. N4→N0 fits the A/B incident quotas and degree/global limits. Allow bypasses cycle traversal; RejectNewCycles visits the same BFS order and detects N4 on visit5; visit4 remains the fail-closed CycleVisitBudgetExceeded case in SP-075.

### SP-083..SP-086 — STDP trace reconciliation and M06/M07 boundary

- SP-083 removes S1(slot1,generation1) and creates N0→N5 as slot1 generation2. Both edges are cross-region, so regional incident counts remain4. The pruned trace must disappear, the new generation trace is zeroed at last_trace_step10, and S0/S2/S3 traces remain unchanged. The following STDP step11 and restore exercise the no-stale-trace guarantee.
- SP-084's disabled/uninitialized states match current STDP source: set_enabled(false) clears traces and traces_initialized; processing a disabled step records last_processed_step without initializing traces; re-enabling does not itself fabricate traces. Reconciliation therefore leaves empty traces, and the first enabled step11 initializes only the current live SynapseIds. M06 historical event-log state is independent of trace reconciliation.
- SP-085 acquires the existing internal activation-continuation lease; ActiveContinuation is retryable and must preserve the candidate and all graph/M06/M07 state. Dropping the lease then retrying the same input allows one successful boundary; no public test-only lease API is introduced.
- SP-086 correctly reuses G6-M06-COMBINED: step9 first low retention observation does not trigger topology work; step10 six M06 events yield 3 potentiation/3 depression but four unique committed IDs. M07 then prunes S0 and creates N0→N5 in one batch. Audit order is seq1 retention at step9; seq2..4 formation evidence; seq5 retention; seq6 candidate accepted; seq7 prune; seq8 create. M06 FIFO moves from retained seq8..10/next11/dropped7 to seq14..16/next17/dropped13. Topology reconciliation replaces only S0's generation1 trace with slot0 generation2 zero trace and preserves other traces plus post-step10 Hebbian/Homeostasis state.

Source cross-check: current STDP set_enabled(false) clears trace state and marks it uninitialized; disabled process_step updates last_processed_step while leaving traces empty; enabled processing initializes current live synapses and rejects stale trace IDs. Current main still has no M07 topology-reconciliation implementation, StructuralPlasticityEngine or active-continuation M07 boundary path.

SP-079..SP-086 documentary review COMPLETE; no discrepancy found. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed in this review. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 49. PV-45 semantic fixture review — SP-087..SP-094 — 2026-12-29

**Result: v4 preflight, migration restore, batch cancellation/revision, STDP restore and graph identity scenarios reviewed; no documentary discrepancy found.** Compared canonical-fixtures §22, ADR-024 §18–19, G6/G6-M06 baselines and current-main graph identity/STDP contracts.

### SP-087..SP-090 — persistence, cancellation and revision behavior

- SP-087 extends SP-056..059 without changing the fixed preflight order: candidate, per-candidate evidence, total evidence, retention, cooldown, region map, two region budget maps and audit counts are each isolated; exact-at-limit controls pass array preflight, and a separate payload-length case isolates the 512 MiB envelope cap.
- SP-088 adds only the proposed v3→v4 migration ID and explicit structural_plasticity=null. The graph/allocator/LIF state and legacy v1/v2 intermediate bytes remain unchanged; re-encode at the same generation is the canonical v4 byte-stability control.
- SP-089 reuses G6-PENDING: the removal set {S0,S1,S2} cancels event IDs [1,2,3,5], leaves [4,6,7,8], and one queue traversal is the required algorithmic bound. Because this fixture's delivery ordering is already event-ID ascending, queue-order and event-ID-order result arrays coincide.
- SP-090 successful mixed batch increments mutation/topology once (20/10→21/11); no-topology boundary increments neither and does not stage M06 traces; stale topology and either u128 revision overflow reject before allocator/index/pending changes. This is consistent with the proposed dual-revision contract.

### SP-091..SP-094 — STDP trace set and graph-instance identity

- SP-091's initialized trace set after pruning S1 and reusing slot1 generation2 is exactly {S0,S2,S3,new slot1 generation2}; the removed generation1 trace is absent. Snapshot/restore at step10 and the following step11 both preserve the no-stale-trace invariant.
- SP-092's two cases align with current STDP lifecycle: disabled processing keeps traces empty and records last_processed_step; enabled-but-uninitialized after disable/re-enable remains empty through topology reconciliation and initializes only current live IDs on first enabled step11. M06 historical event log/sequence/drop counters remain unchanged.
- SP-093 distinguishes identity from coincident IDs/revisions. Two independently created G6 graphs may share numeric handles and topology shape but have distinct opaque Arc identity tokens; an engine bound to A rejects B. Graph snapshot restore creates a fresh identity token, so the M07 snapshot must be rebound to restored A′; the old engine must not follow it.
- SP-094 covers growth-only topology commit while STDP is already initialized: next allocator ID slot4 generation1 gets a zero trace at step10, and the trace set equals all five live SynapseIds before any step11 STDP call. Restore order remains graph, M06, then M07.

Source cross-check: current SparseGraph owns an opaque Arc identity token, returns a cloned token for binding, and from_snapshot constructs a new graph with a fresh token. Current STDP restore/process paths bind graph identity, reject stale trace IDs and initialize missing live traces; set_enabled(false) clears/uninitializes traces. Current main still lacks M07 topology_revision, v4 M07 restore, one-pass structural batch cancellation and M07 trace reconciliation.

SP-087..SP-094 documentary review COMPLETE; no discrepancy found. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed in this review. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 50. PV-45 semantic fixture review — SP-095..SP-102 — 2026-12-29

**Result: audit completeness, proposal/config validation, region-map integrity, cycle bounds, retention validation and sparse-provider scale reviewed; no arithmetic or scenario discrepancy found.** Compared canonical-fixtures §23, ADR-024 §§17–20 and benchmark-spec §2.

### SP-095..SP-098 — audit/proposal/config/map integrity

- SP-095 correctly composes all 12 event kinds from existing concrete vectors rather than requiring one boundary to emit every kind. It preserves source-vector provenance, phase-correct graph revisions and the ADR event-kind/reason/Option matrix; synthetic contiguous sequences are confined to the isolated serialization fixture.
- SP-096 separates three cases: a fully qualified candidate with no proposal rejects the whole boundary without committing evidence/audit; a later conflicting Some(Q) cannot replace the first accepted Some(P); identical Some(P) is idempotent and None is neutral. Confidence-adjusted score progression remains below threshold until the required evidence is present.
- SP-097's positive retention weights sum exactly to 65,536 in the control; invalid sum, equal/reversed prune/keep thresholds and grace_windows=1 are isolated config failures. Negative penalty remains independently bounded and is not part of the positive-weight sum.
- SP-098 requires complete live-neuron coverage and exact quota-key coverage. It correctly separates constructor BTreeMap inputs (which cannot represent duplicate keys) from wire RegionMap entry-array duplicate/descending-order rejection before map construction.

### SP-099..SP-102 — cycle, retention, sparse scaling and proposal bounds

- SP-099's chain N3→N4→N5→N1 makes N1→N3 cyclic. BFS dequeue count is N3,N4,N5,N1: max visits0 is invalid under RejectNewCycles; budget2 fails closed before dequeuing the third node; budget4 detects the cycle. The N0→N1 control has no path back to N0 and may grow.
- SP-100 tests each Q16.16 signal at −1 and 65,537, and last_used_step one beyond observed_step; endpoints0/65,536 are valid. Each malformed record rejects the complete retention boundary before audit/state mutation, while missing evidence remains absence rather than synthetic zero.
- SP-101's 1,000-neuron ring uses exactly 1,000 submitted pairs and 3,000 records; every candidate reaches 65,536 (16,384+16,384+32,768), all 1,000 edges fit degree/global/region budgets, and audit count is 3,000+1,000+1,000=5,000. The 10-pair control correspondingly yields 10 edges/50 events. Revision arithmetic 1,002/1,001 includes 1,000 neuron additions, one drain and one topology batch; no all-pairs enumeration is authorized.
- SP-102 correctly accepts inclusive finite +0.0/1.0 and delays1/1,000; rejects negative zero, negative, non-finite, out-of-range and delay0/1,001; active M06 bounds compare by exact f64 bit patterns, as does immutable proposal equality.

SP-095..SP-102 documentary review COMPLETE; no discrepancy found. These are proposed, unexecuted acceptance oracles. No Rust source/tests/Cargo/runtime changes; no benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 51. PV-45 semantic fixture review — SP-103..SP-110 — 2026-12-29

**Result: fixed-point evidence arithmetic, decay/window/TTL, provider-scoped episode identity, retention math/cadence and sparse RegionMap replacement reviewed; no discrepancy found.** Compared canonical-fixtures §24, ADR-024 evidence deduplication and retention rules, and the earlier exact candidate/retention fixtures.

### SP-103..SP-106 — evidence arithmetic and lifecycle

- SP-103 uses signed truncation toward zero: +163,840,000/10,000=+16,384 and −163,845,000/10,000=−16,384; the full-confidence ±65,536 controls preserve sign. The separate primitive fixture avoids conflating score arithmetic with kind/sign validation.
- SP-104 Q16.16 exponentiation is consistent: 0.5^3=0.125 (raw8,192), multiplied by input0.5 gives0.0625 (raw4,096). Exponent0..4 and the age99/100 window boundary match floor(age/decay_window_steps).
- SP-105's inclusive active-window lower bound at step10/window5 is6; changing one record to step5 leaves only two active distinct episodes. TTL is independent: age8 remains; age9 expires before new evidence, with the old evidence-set digest.
- SP-106 correctly distinguishes episode identity (provider_id,episode_id) from evidence deduplication key (source,target,provider_id,episode_id,kind). Same numeric episode7 from providers1 and2 counts twice; provider1 episode7 with two different kinds is two records but one distinct episode; identical full dedup key/payload is idempotent and a conflicting payload rejects atomically.

### SP-107..SP-110 — retention score, partial evidence, cadence and RegionMap

- SP-107 weighted subtotal is 32,768+8,192+16,384=57,344; penalty is16,384; final score40,960. Zero/full-positive/penalty-dominant controls exercise clamp endpoints without float arithmetic.
- SP-108 correctly distinguishes caller-supplied evaluation slices from lifecycle coverage: partial or empty batches are valid and omitted synapses preserve every prior retention field; duplicate SynapseId rejects the complete submitted slice; engine construction and snapshot restore still require one retention entry per live synapse.
- SP-109 cadence boundaries are exactly steps8,12,16,20,24,28 for a four-step window. Scores below prune increment, the inclusive middle band [16,384,32,768) preserves, and >=32,768 resets. Step7 is not an evaluation boundary; prune eligibility at step28 remains subject to age/protection/cooldown/budgets.
- SP-110 checks sparse exact coverage by validating every unique BTreeMap key as live and requiring map length equal to live population; quota maps must have exactly the configured region keys. It correctly keeps wire duplicate/ordering validation separate from constructor maps. A valid explicit replacement is a separate safe-boundary operation with increasing policy_version, candidate/cooldown reset and retention reseeding; it does not imply that a topology-stale engine from SP-080 may be repaired in place.

SP-103..SP-110 documentary review COMPLETE; no arithmetic/scenario discrepancy found. These are proposed, unexecuted acceptance oracles. No Rust source/tests/Cargo/runtime changes; no benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 52. PV-45 semantic fixture review — SP-111..SP-112 — 2026-12-29

**Result: external topology invalidation and dual-revision overflow probes reviewed; no discrepancy found.** Compared canonical-fixtures §25 with ADR-024 graph-binding and prepared-batch revision contracts.

- SP-111 distinguishes topology_revision from mutation_revision. External neuron or synapse add/remove changes topology and invalidates the engine before any M07 state/audit mutation; an ordinary drain, spike schedule/delivery or M06 weight-only update may advance mutation_revision without invalidating the topology binding. Recovery by fresh-engine construction reseeds retention and starts empty candidates/cooldowns/audit; snapshot restore is valid only against matching topology and references. This does not contradict SP-110's explicit, safe-boundary map/policy replacement operation on an engine whose topology binding remains valid.
- SP-112 independently injects mutation_revision=u128::MAX with topology_revision10/expected10, then topology_revision=u128::MAX with expected revision matching that maximum and a non-overflowing mutation revision. Each checked-add failure is discovered during prepare before allocator release/allocation or graph mutation; the corresponding typed overflow error is unambiguous. The already-committed M06 entry state is outside the rollback scope and remains unchanged; M07 state/audit and both graph revisions remain unchanged.
- SP-113..SP-118 are explicitly cross-references, not additional workload definitions. Their references are consistent with SP-087/preflight, SP-060 plus two-slot fallback, SP-071/078 stress, SP-073/074 classification, SP-144 staged M06 reconciliation, and the SP-033 cooldown expiry boundary. SP-114's two-slot corruption fallback remains a separate exact restore assertion and will be checked alongside persistence/recovery coverage; it is not conflated with SP-060's before-replace failure.

SP-111..SP-112 documentary review COMPLETE; no discrepancy found. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 53. PV-45 semantic fixture review — SP-119..SP-126 — 2026-12-29

**Result: coordinator/report pairing, explicit RegionMap transition, feedback protection, provenance digest, dual revisions, restore identity and ordinary revision overflow reviewed; no documentary discrepancy found.** Compared canonical-fixtures §26, ADR-024 §§17–20 and current-main graph/M06 identity/revision semantics.

### SP-119..SP-122 — paired M06 inputs, map transition and evidence provenance

- SP-119 enforces an inseparable optional pair: None/None and Some/Some are valid; coordinator without report and report without coordinator reject before M07 mutation. Report step/mode checks apply only after pair presence is valid; M06 historical FIFO records are not replayed as current-step events.
- SP-120 is an explicit safe-boundary transition on a still-valid graph binding, not recovery from SP-111 topology invalidation. Swapping N2/N3 preserves three neurons in each region; the map and policy version install atomically, candidates/cooldowns clear, retention is reseeded for all four live synapses, and historical audit/counters/sequences remain unchanged. Same/lower policy versions, incomplete/stale IDs, wrong quota keys and active continuation reject without partial transition.
- SP-121's inclusive feedback protection interval [100,600] protects at age500 on step600; step601 is age501 and outside. With evaluation_window=1, the two low observations occur at600 and601; pruning is only eligible on the second boundary.
- SP-122's three records have three distinct provider-scoped episode identities: (1,7),(1,8),(2,7). Confidence10000bp leaves their contributions 32,768+32,768+65,536; the complete evidence-set digest is shared by CandidateAccepted and SynapseCreated, while each EvidenceAccepted has its own record digest. Input permutation canonicalizes to identical bytes; a later failure emits no partial audit/sequence advance.

### SP-123..SP-126 — revision and identity lifecycle

- SP-123 separates graph content mutation from topology mutation: one mixed structural batch increments both once; ordinary weight/parameter/schedule/delivery changes affect mutation only; ordinary node/edge add/remove affects both; a no-op M07 boundary affects neither. External topology mutation invalidates the engine, while non-topology changes preserve its binding.
- SP-124 restores in dependency order graph+allocator → M06 → M07. The restored graph has a fresh process-local identity and reset process-local revisions; M07 binds to that graph's current identity/topology revision, while historical audit IDs/revisions/sequences remain unchanged. The old engine cannot be reused against the restored graph.
- SP-125 independently tests ordinary neuron/synapse add/remove at topology_revision=u128::MAX and requires preflight failure before allocator/free-list, pending-event cancellation or mutation revision changes. The fixture explicitly acknowledges this is a proposed new error contract: current main has no topology revision or overflow variant, and mutation mark_mutated currently wraps.
- SP-126 is consistent with the current single SparseGraph Arc<u8> identity field/getter: repeated getter clones are pointer-equal; a separately constructed ID-identical graph is not; graph restore creates one fresh token which restored M06/M07 share. No duplicate identity token is proposed.

SP-119..SP-126 documentary review COMPLETE; no discrepancy found. Current main supports the shared Arc identity foundation but not M07 topology revision, M07 restore or explicit map transition. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 54. PV-45 semantic fixture review — SP-127..SP-134 — 2026-12-29

**Result: retention provenance, Homeostasis-only bound compatibility, feedback persistence, freshness, proposal selection, audit capacity, exact restore coverage and labelled classification reviewed; no discrepancy found.** Compared canonical-fixtures §27, ADR-024 §§17–20 and benchmark-spec §2.

### SP-127..SP-130 — retention provenance and time semantics

- SP-127's step12/16 observations are both evaluation boundaries for window4. Zero signals produce consecutive low counts1 then2; age16 meets min_age0. The second accepted record replaces provider/episode/digest provenance, so SynapsePruned must carry provider3/episode42 and the step16 M07-RETENTION-v1 digest. Missing observations at steps4/8 do not synthesize zero or clear provenance; no pending deliveries means cancellation count0.
- SP-128 correctly requires exact f64::to_bits equality between M07 WeightBounds and the active Homeostasis-only interval; one-ULP mismatch rejects before mutation, inclusive endpoint proposals pass, and M07 receives primitive interval values without importing M06 config types.
- SP-129 persists last_positive_feedback_step=100 through v4 snapshot/restore. The neutral keep-threshold observation at101 does not clear it; missing evidence at102 leaves it unchanged; age500 at600 is protected and age501 at601 falls outside the inclusive 500-step interval after two low windows.
- SP-130 separates record freshness from monotonic last-use state: valid evaluation observations require observed_step=current; last_used_step may be older and is clamped with max(previous,incoming), never regressing. Missing/empty inputs do not advance state; off-boundary, stale/future, future last-use, duplicate or stale-ID input rejects the complete slice.

### SP-131..SP-134 — proposal, audit and restore invariants

- SP-131 chooses the first Some proposal in canonical evidence order, not caller order; None is neutral, identical Some is idempotent, conflicting Some rejects atomically, and qualification without any Some produces MissingSynapseProposal.
- SP-132's five-event SP-122 boundary exceeds capacity4 and rejects before FIFO eviction/sequence/state change. At capacity5 with prior seq1..5, appending seq6..10 evicts exactly five old entries, leaves all current-batch events, dropped5 and next11; empty-log capacity5 control has no drops.
- SP-133 requires exact generation-safe SynapseId set equality, not just count equality. Missing, duplicate, stale-generation and extra-stale retention references reject before partial M07 engine exposure; the exact S0..S3 control preserves every field/provenance.
- SP-134 reuses the exact G4000-CLASSIFICATION fixture: TP/FN/FP/TN=1,000/0/0/1,000, 9,000 audit events, 1,000 growths and 1,000 terminal MissingValueEvidence rejections, with FPR and FDP both 0/1,000.

SP-127..SP-134 documentary review COMPLETE; no arithmetic/scenario discrepancy found. These are proposed, unexecuted acceptance oracles. No Rust source/tests/Cargo/runtime changes; no benchmark runs. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 55. PV-45 semantic fixture review — SP-135..SP-142 — 2026-12-29

**Result: digest contract, terminal candidate rejection, provenance domains, candidate/cooldown capacity, step/no-op/continuation boundaries reviewed; no scenario discrepancy found.** Compared canonical-fixtures §28, benchmark-spec §3, ADR-024 §17–20 and the previously reviewed G6/scale fixtures.

### SP-135..SP-137 — canonical digest and provenance

- SP-135 correctly treats exact family bytes as normative before comparing hashes. It covers all nine M07-DIGEST-v1 families/final envelope, explicit widths/endianness/Option/enum codes/f64 bits, canonical map/vector ordering, M06 absent/present payload distinction, process-local identity/revision exclusion, and strict restore ordering. Existing reviewer micro-oracles are explicitly provisional; they do not constitute implementation-generated goldens or close PV-45. The full M06-present and nine-family cross-platform byte suite remains outstanding.
- SP-136's independent 5,000bp all-RepeatedAssociation records contribute16,384+16,384+32,768=65,536 across three provider-scoped episodes; score/episode thresholds pass but positive-value count is zero, so MissingValueEvidence is terminal and removes the candidate without ID/topology mutation. Three equal raw+32,768 records contribute only49,152 and remain pending.
- SP-137 keeps digest domains distinct: individual formation record digests for EvidenceAccepted/EvidenceRejected; full sorted evidence-set digest for candidate decisions and SynapseCreated; complete retention-record digest for RetentionEvidenceAccepted and the latest accepted retention digest for SynapsePruned. Input permutations canonicalize; changing a field changes the corresponding digest.

### SP-138..SP-139 — bounded candidate and cooldown capacity

- SP-138 candidate ranking is deterministic: in the first case, scores10/10/20 and equal step10 evict N0→N5 by ordered-pair tie-break; in the second, incoming score5 is minimum and is immediately self-evicted. Both candidate evidence overflow cases reject the entire boundary: per-candidate 3→4 and total3→4, with no prefix append, score/TTL update or audit sequence change.
- SP-139's cooldown seed count is exactly 1,000×(1,001−1)=1,000,000 unique future pairs and excludes the target prune pair N1000→N0. Inserting the new cooldown would exceed the cap and must reject before prune/allocator/audit mutation. The 999,999 control reaches exactly1,000,000; cooldown_steps=0 inserts nothing. The explicit min_age=0 override avoids the default age100 from masking cooldown-capacity behavior.

### SP-140..SP-142 — step, empty-delta and continuation boundaries

- SP-140 requires graph-step mismatch to win before later validation and preserve the complete entry state.
- SP-141 allows candidate/evidence/audit state to commit while skipping graph batch and M06 topology reconciliation when the boundary has no topology delta; graph revisions, allocator, pending queue and M06 traces remain unchanged.
- SP-142 applies ActiveContinuation to engine construction, restore and every process_boundary, including empty/no-op boundaries; the RAII lease drop returns active count to zero before retry.

SP-135..SP-142 documentary review COMPLETE at scenario/action/state level; no discrepancy found. However literal full-family/final SHA-256 goldens and implementation capture remain OPEN under PV-45. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 56. PV-45 cross-reference review — SP-113..SP-118 — 2026-12-29

**Result: five cross-reference vectors reviewed against their normative fixtures; SP-117 remains coupled to the detailed SP-144 transaction review.**

- SP-113 reuses SP-087 and SNP-ALLOC preflight rules: reject declared payload length above512 MiB before JSON parse; below the byte cap, fixed-order streaming per-array preflight precedes typed DTO allocation; within-limit arrays proceed to semantic validation. It adds no competing limit or precedence.
- SP-114 is a distinct two-slot corruption/recovery case, not SP-060's failed inactive-slot replace. Save generation1 to A and generation2 to B; corrupt only B's payload/checksum and a fresh Store must reject B then select A generation1. Reverse corruption selects B generation2; both invalid returns NoValidSnapshot without defaults. Current Store source confirms this fallback selection for one valid plus one invalid slot, while v4 structural decode/restore is not implemented on main.
- SP-115 reuses the exact G1000-STRESS schedule already reviewed in SP-071/072/077/078: 50,000 growth plus 50,000 prune commits, peak101 edges and no second workload.
- SP-116 reuses G4000-CLASSIFICATION and the all-negative control already reviewed in SP-073/074/134: exact confusion matrix and FPR/FDP denominators remain unchanged.
- SP-117 is explicitly the staged M06 trace reconciliation failure/success transaction, with exact details in SP-144. Its semantic disposition is deferred until the SP-143/144 detailed transaction review below; no separate workload is introduced.
- SP-118 reuses the exact cooldown boundary: S0 prunes at step100 and sets expiry200; the pair is blocked through199, candidate is terminally rejected at199, and fresh evidence at200 removes expired cooldown before candidate processing and grows using slot0 generation2. The separate step20/21 cleanup-before-processing micro-control in §29 is not a substitute for this exact 100/199/200 lifecycle.

SP-113, SP-114, SP-115, SP-116 and SP-118 cross-reference review COMPLETE; SP-117 pending SP-144 transaction review. No Rust source/tests/Cargo/runtime changes; no tests/benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 57. PV-45 transaction fixture review — SP-143..SP-144; SP-117 disposition — 2026-12-29

**Result: post-committed-M06 failure scope and prepared-graph-batch staging/commit lifecycle reviewed; no documentary discrepancy found. SP-117 is now closed at documentary level by the SP-144 cross-reference.**

### SP-143 — M07 rejection cannot roll back an already committed M06 step

- Step9 spikes[N0] initialize the STDP pre-trace on S0 (N0→N3) and post-trace on reverse S3 (N3→N0). At step10 spikes[N3], S0 potentiates by +0.1×exp(−1/20), producing0.5951229424500715; S3 depresses by −0.12×exp(−1/25), producing0.3847052673017212. S1/S2 have no matching spiking endpoint and produce no update. Exactly two M06 events are appended.
- The step10 candidate has three corroborating records and qualifies by score/episode/value criteria but has no Some proposal. MissingSynapseProposal is therefore the expected M07 boundary error, not MissingValueEvidence.
- The rollback comparison is correctly taken at process_boundary entry: already-committed M06 weights, both step10 learning events, and full STDP traces remain installed. Only M07-uncommitted candidate/retention/audit/counter changes and any prepared topology work are discarded. This preserves the M06 transaction boundary.

### SP-144 — prepared IDs are exposed before all staging; commit is infallible

- Removing S0(slot0,generation1) stages its release before sorted addition allocation, so the prepared report predicts N0→N5 as slot0 generation2. The live graph remains unchanged while the prepared plan holds its exclusive borrow.
- M06 topology reconciliation is staged against the exact prepared removed/added IDs: remove S0 trace, add generation2 zero trace at step10, preserve S1/S2/S3 and historical M06 events.
- A test-only failure after prepare and during M06/M07 staging drops the prepared plan; graph topology/revisions, allocators/free list, pending events, live M06 trace/event log and all M07 state remain equal to boundary-entry snapshots. No generation2 ID is published or consumed.
- On success, all fallible staging has completed before commit; the graph commit is infallible, followed by infallible installation of staged M06/M07 state. Exactly one mutation and topology revision increment occurs; the four live synapse IDs are slot0 generation2 plus S1/S2/S3, and STDP traces match those IDs. Immediate snapshot/restore before step11 is required to succeed.

### SP-117 cross-reference disposition

SP-117 maps to this exact SP-144 staged reconciliation failure/success contract. Its expected removed/new trace set, single graph commit, preserved M06 historical event log and unchanged non-STDP engine state are all covered above. SP-117 is therefore COMPLETE at documentary review level; this does not imply implementation tests exist.

SP-143..SP-144 documentary review COMPLETE; no discrepancy found. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45 remains OPEN for implementation-generated digest bytes/hashes and independent capture; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 58. PV-45 SP-001..SP-144 documentary scenario coverage checkpoint — 2026-12-29

**All 144 vector IDs have now received documentary scenario/action/state review or an explicit normative cross-reference disposition. This is not PV-45 closure.**

- Reviewed slices: SP-001..018 (§41); SP-019..036 (§42); SP-037..044 (§43); SP-045..048 (§44); SP-049..060 (§45); SP-061..070 (§46); SP-071..078 (§47); SP-079..086 (§48); SP-087..094 (§49); SP-095..102 (§50); SP-103..110 (§51); SP-111..112 (§52); SP-119..126 (§53); SP-127..134 (§54); SP-135..142 (§55); SP-113..118 cross-reference review (§56, with SP-117 completed by §57); SP-143..144 (§57).
- Documentary semantic result: no unresolved internal scenario/action/state contradiction was found in the reviewed slices. Corrections and detailed arithmetic/revision/provenance reconciliations are recorded in the corresponding sections above.
- Normalized traceability index rechecked at this head: 144 rows; 144 unique IDs; missing IDs0; duplicate IDs0; all seven row fields populated (empty field rows0). The NFR-008 digest/replay list remains a separate classification; the fixture-section digest signal is not proof that each vector has a literal hash.
- **Still OPEN under PV-45:** implementation-generated exact record/set/family/final digest bytes and SHA-256 values, complete nine-family/M06-present executable capture, serializer/restore/replay tests and independent cross-platform Ubuntu/Windows byte equality. Reviewer-computed micro-oracles remain provisional and cannot be promoted to Golden without the accepted implementation and independent verification.
- No Rust source/tests/Cargo/runtime changes; no M07 tests or benchmarks executed in this checkpoint. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; PV-45/PV-47/PV-50 remain OPEN; Planning Gate remains BLOCKED.


## 59. PV-45 executable-evidence handoff after complete SP semantic review — 2026-12-29

**Purpose: freeze the documentary review scope and make the remaining implementation evidence an auditable, finite handoff. This section does not accept ADR-024 or authorize implementation.**

### Review work is no longer the critical path

- SP-001..SP-144 scenario/action/state review and cross-reference disposition are complete (§§41–58). The normalized index has 144 unique, fully populated rows.
- The remaining PV-45 gap is executable proof, not another prose pass over the same 144 scenarios. Re-review only when an implementation discrepancy, changed normative clause, or newly discovered contradiction provides a concrete trigger.
- Reviewer-calculated bytes and SHA-256 values remain provisional. Existing CI success for documentation/spec validation does not convert them into implementation goldens.

### Required evidence bundle when implementation is authorized

1. **Canonical encoder capture:** for each digest-bearing record, set, family and final envelope, persist the exact preimage bytes (hex or binary artifact), byte length, domain/version label, and SHA-256. Include the source fixture/vector ID and exact serializer entry point. A hash without its exact byte preimage is insufficient evidence.
2. **Nine-family envelope capture:** capture all nine M07 families in canonical family order, including the complete final digest preimage and digest. Capture both M06-absent and M06-present forms; M06 presence must be represented by the specified tagged payload distinction, not by omission or an inferred default.
3. **Round-trip and replay:** serialize→restore→serialize equality for every snapshot family; deterministic replay must reproduce the same family bytes and final digest. Include malformed/truncated/noncanonical inputs and assert the specified error precedence without state mutation.
4. **Permutation controls:** reorder semantically unordered inputs (evidence records, candidate insertion order, map construction order, and other explicitly canonicalized collections) and prove identical canonical bytes/digests. Preserve order where the normative contract makes order significant; do not normalize it away.
5. **Independent platform capture:** Ubuntu and Windows jobs each generate artifacts from the same committed fixtures. Compare exact bytes and SHA-256 across platforms; both jobs must upload identifiable artifacts tied to the same commit. Merely passing the same test names is not byte-equality evidence.
6. **Golden provenance:** only implementation-generated output from the accepted implementation may be proposed as Golden. A second independent verifier must recompute hashes from the captured bytes, and the reviewed artifact manifest must record implementation revision, toolchain, target, vector IDs, and verification result.

### Coverage/acceptance accounting

- Traceability ownership remains the seven-field SP matrix; it is the authoritative index for requirements, fixture anchors, test-module ownership, NFR-008 scope, fixture digest signals and scenario outcome.
- The executable test inventory must add exact test identifiers beside the existing proposed module names; do not treat a module name or a documentation fixture as a test.
- PV-45 can be proposed for closure only after every SP row has executable input/action/result/post-state/no-mutation assertions, all applicable digest-bearing vectors have exact implementation captures, all nine families and both M06 presence states are covered, restore/replay and malformed-input precedence pass, and independent Ubuntu/Windows bytes match.
- SP-001..SP-144 remain PROVISIONAL until that evidence is reviewed. No implementation, test, benchmark or Golden promotion is implied by this handoff.

No Rust source/tests/Cargo/runtime changes; no M07 tests or benchmarks executed. ADR-024 remains PROPOSED / NOT ACCEPTED; PV-45/PV-47/PV-50 remain OPEN; Planning Gate remains BLOCKED.


## 60. PV-47 / PV-50 current-main source conformance checkpoint — 2026-12-29

**Read-only source review at main; this records observed implementation facts, not measured allocation bounds or acceptance.** Reviewed source revisions:
- `src/persistence/snapshot.rs` — `ddff6fe071c2b82571b336d71a49d03fafe354a3`
- `src/persistence/store.rs` — `ce54d23756a37ef21e049c3207474144faebe0d9`
- `src/graph/sparse.rs` — `7779159baebb9fcb584fa1935909233656673736`
- `src/graph/ids.rs` — `ce041e2d3d68c35a22ba80b4c489b6a9382ccb51`
- `src/plasticity/stdp.rs` — `b2b04b20ceb311dd91b1d7b7a1e805365a3b44a8`
- `src/plasticity/homeostasis.rs` — `419bc46cab1ab51f6e91c5d73223d9a807c97a83`
- Proposed allocation contract reviewed in ADR-024 §19 at branch revision `51f7185fd263523af73e761921aabfbc37567387`.

### PV-50: one authoritative aggregate budget is not implemented

1. Current `SnapshotLimits` has only `max_payload_bytes`, `max_neurons`, `max_synapses`, `max_pending_events`, and `max_lif_models`; it has no `max_snapshot_working_set_bytes`. Current validation therefore cannot admit/reject a complete operation against the proposed aggregate 1 GiB budget.
2. `encode_envelope` serializes into a bounded payload Vec, computes the digest, then allocates a second envelope Vec with capacity `HEADER_LEN + payload_bytes.len()` and copies the payload. This directly conflicts with ADR-024 §19's required one-final-buffer writer. The contract must cover v1, v2 migration writer, v3 and future v4, while preserving legacy bytes exactly.
3. Current v2 and v3 encoders call `graph.snapshot()` before checking the LIF-model count. The graph DTO clone is therefore already live when that later family limit is checked. Per-array checks exist, but they are not a complete aggregate pre-admission before all DTO/model/M06 clones.
4. `decode_with_limits` performs the existing IgnoredAny preflight and then typed deserialization; the preflight enumerates graph, allocator, LIF and M06 arrays but no M07 v4 families and no aggregate working-set charge. The current schema payload structs end at v3; no M07 v4 DTO path exists in this source revision.
5. Migration first decodes the original input for validation, clones it into `migrated_bytes`, decodes the current intermediate for each edge, and validates each produced output through another decode. The v1→v2 helper also has its own source decode path. This does not implement the proposed single-decoded-state edge lifetime. The original borrowed input, current intermediate, next output and decoded runtime state must be charged at their actual overlap.
6. Store `inspect_slots()` constructs both slot states before selection. Each valid slot retains both its envelope Vec and decoded `RestoredNetwork`. `save_internal()` retains those slot states while encoding and decoding the new output; `migrate_to_current()` retains both inspected slots, clones the selected bytes, performs migration, and validates the result. Sequential metadata-only selection/reread and explicit operation-lifetime peaks are not implemented.

### PV-47: source-observed scratch/allocation families and remaining proof

1. `SparseGraph::snapshot()` builds pending-event DTOs and uses stable `sort_by_key((delivery_step,event_id))`. `from_snapshot()` rebuilds neuron/synapse/index/adjacency B-tree structures, then groups pending events into a delivery-step BTreeMap of Vec buckets and uses an event-ID BTreeSet for duplicate detection. The proposed in-place sort and exact-capacity bucket construction are not implemented.
2. `SlotAllocator::from_snapshot()` constructs a temporary BTreeSet to validate the free list before building runtime slot/free vectors.
3. `StdpEngine::restore()` materializes `graph.all_synapses()` as a cloned Vec<Synapse>, then constructs live-ID and snapshot-ID BTreeSets for exact set equality. The proposed borrowed ID iterator is absent.
4. `HomeostasisEngine::restore()` constructs the spike-count BTreeMap while population and count DTO vectors remain in scope. This confirms overlapping DTO/runtime-map lifetimes, not the exact maximum allocator Layout or a measured byte bound.
5. Store slot inspection checks `symlink_metadata(path)`, then separately opens the path with ordinary `File::open`; bounded read-to-end limits the bytes read to max+1 but does not bind the earlier path identity check to the opened handle or verify authoritative opened-handle length. Lock acquisition similarly opens with ordinary `OpenOptions` and does not validate the opened lock handle as a regular non-reparse file.
6. These source observations identify allocation families only. They do not prove the proposed 128/256/512 B row charges, 65,536 B reserve, B-tree node Layout maxima, String/Vec spare-capacity formulas, Arc control-block Layouts, path/syscall scratch, allocator implementation behavior, or 1 GiB aggregate ceiling. Those require type-aware derivation and allocator-recorder oracles on supported Linux and Windows targets.

### Disposition

- PV-50 remains OPEN: aggregate budget absent; one-buffer writer absent; complete pre-clone admission absent; migration and Store peak lifetimes remain nonconforming to the proposal.
- PV-47 remains OPEN: source families are better enumerated, but no measured allocator proof, maximum-Layout derivation, complete DTO census or cross-target upper-bound evidence exists. ADR-024 §19 values remain proposed charges, not verified guarantees.
- Existing bounded payload/per-array checks and bounded slot reads are useful controls but must not be represented as satisfying the aggregate contract.
- No source, test, Cargo or runtime files changed. No tests or benchmarks executed. This is same-model read-only review, not an independent second-verifier result.
- ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; PV-45/PV-47/PV-50 remain OPEN; Planning Gate remains BLOCKED.


## 61. PV-47 type-level allocation inventory and measurement boundary — 2026-12-29

This section advances the source audit from container names to concrete DTO/runtime element types. It deliberately separates wire-field payload widths from Rust `Layout`: field-width sums are not accepted allocation charges because struct padding, enum representation, allocator rounding, Vec capacity and B-tree node layout are target/toolchain dependent.

### Source revisions examined

- `src/graph/snapshot.rs` — `8cdada99f57985978350f0032b521d040e3c2c83`
- `src/graph/ids.rs` — `ce041e2d3d68c35a22ba80b4c489b6a9382ccb51`
- `src/graph/sparse.rs` — `7779159baebb9fcb584fa1935909233656673736`
- `src/plasticity/stdp.rs` — `b2b04b20ceb311dd91b1d7b7a1e805365a3b44a8`
- `src/plasticity/homeostasis.rs` — `419bc46cab1ab51f6e91c5d73223d9a807c97a83`
- `src/persistence/snapshot.rs` — `ddff6fe071c2b82571b336d71a49d03fafe354a3`

### DTO element inventory

| DTO collection | Concrete element type | Declared fields / raw scalar payload | What still must be measured |
|---|---|---|---|
| Graph neurons | `NeuronSnapshot` | `IdSnapshot {u32,u32}` + `Option<u64>` | `Layout::array::<NeuronSnapshot>` on both targets; Vec actual capacity |
| Graph synapses | `SynapseSnapshot` | 3 × `IdSnapshot`; `SnapshotPolarity`; `f64`; `u32` | enum/struct padding and array Layout |
| Pending events | `PendingEventSnapshot` | `u64`; 3 × `IdSnapshot`; 2 × `u64`; `f64` | array Layout and grouped runtime bucket Layout |
| Allocator slots | `SlotSnapshot` | `u32` + 2 × `bool` | padding, array Layout and Vec capacity |
| Allocator free list | `u32` | one `u32` per slot index | actual capacity; free-list clone/restore overlap |
| Allocator runtime slots | private `SlotState` | `u32` + 2 × `bool` | target Layout and slots Vec capacity |
| STDP traces | `StdpTraceSnapshot` | `SynapseId`; 2 × `f64`; `SimStep` | wrapper Layout and BTreeMap node Layout |
| Homeostasis population | `NeuronId` | generation-safe ID | concrete wrapper Layout and Vec capacity |
| Homeostasis spike counts | `HomeostasisSpikeCountSnapshot` | `NeuronId` + `u32` | DTO Layout, BTreeMap key/value node Layout, Vec overlap |
| LIF/neuron models | `LifNeuronSnapshot` / `NeuronModelSnapshotV2` | IDs, two owned Strings, scalar parameter/state structs and enum | complete nested Layout; owned String capacity; per-schema DTO variants |
| M07 v4 families | not present on current main | region map, two region budget maps, candidate/evidence, retention, cooldown, audit | cannot source-enumerate against implementation until v4 DTO/runtime types exist |

The graph DTO definitions live in `src/graph/snapshot.rs`, not `src/graph/sparse.rs`; the latter imports and constructs them. This distinction is recorded to prevent future inventory from overlooking the dedicated snapshot module.

### Runtime reconstruction and overlap inventory

1. `SparseGraph::from_snapshot` consumes the DTO arrays while building neuron/synapse BTreeMaps, outgoing/incoming BTreeMaps of BTreeSets, edge-index BTreeMap, and pending-event delivery-step BTreeMap of Vec buckets. Pending-event ID validation also creates a BTreeSet. These are distinct node families; one generic “B-tree node” multiplier is not sufficient.
2. Each allocator restore constructs a `BTreeSet<u32>` for free-list duplicate/membership validation while the decoded allocator `slots: Vec<SlotSnapshot>` and `free: Vec<u32>` are still live. The two allocator restores occur sequentially; the maximum one-set peak, not their sum, is the relevant overlap if source lifetime remains unchanged.
3. STDP restore constructs its runtime `BTreeMap<SynapseId, TraceState>` from the decoded trace Vec, then builds `live_ids: BTreeSet<SynapseId>` from `graph.all_synapses()` (which itself materializes a cloned Vec<Synapse>) and `snapshot_ids: BTreeSet<SynapseId>`. The decoded trace DTO and runtime map remain relevant to the peak. A future borrowed graph ID iterator can remove the cloned Synapse Vec but must still be proven with an allocation sentinel.
4. Homeostasis restore constructs `BTreeMap<NeuronId,u32>` from zipped population and spike-count DTO vectors, then moves the population Vec into runtime state. During insertion, both DTO vectors and the partially built BTreeMap coexist; after return the runtime population Vec and map coexist.
5. `SlotAllocator::from_snapshot` consumes the DTO vectors only after validation; the free-list membership BTreeSet and DTO vectors overlap. The runtime `Vec<SlotState>` and `Vec<u32>` are then allocated/collected as the snapshot vectors are consumed; the exact move/collect behavior and capacity must be recorded, not assumed.

### Required measurement protocol (not yet run)

For each supported target (Ubuntu 24.04 and Windows 2025), the future accepted implementation must capture:

- `size_of` and `align_of` for every DTO element and runtime row type above, plus every M07 v4 element type; use the exact compiler/toolchain pinned by the repository.
- Actual `Vec::capacity()` and requested `Layout::array::<T>(capacity)` at each admission/serialization and restore boundary, including DTO spare slots, allocator vectors, STDP trace Vec, Homeostasis vectors, flat pending-event Vec and every grouped event bucket Vec.
- Requested allocation Layout (size and alignment) for each B-tree node family: graph neuron/synapse/index maps; outgoing/incoming maps and adjacency sets; pending delivery-step map; pending event-ID set; allocator free-list sets; STDP trace map and ID sets; Homeostasis spike-count map; plus M07 nested maps/sets. Node count alone is not proof of node bytes.
- String backing-buffer requested Layout/capacity for core instance name, model IDs and model versions, with escaped/unescaped JSON preflight cases. String descriptors are already included in their containing DTO/node Layout and must not be double-counted.
- Peak overlap traces keyed by operation phase (encode DTO capture, decode preflight, typed DTO decode, graph restore, M06 restore, M07 restore, migration edge, slot A inspect, slot B inspect, selected-slot reread). The recorder must distinguish requested allocation from retained-live allocation and must not count freed allocations as live.
- One-buffer output envelope capacity and the actual read-buffer Layout for SnapshotStore; the opened-handle metadata and bounded-read sentinel are separate correctness checks, not substitutes for allocation capture.

### Static conclusions vs unproven quantities

- Statically grounded: DTO field types and collection ownership; graph restore collection families; allocator free-list validation set; STDP cloned-synapse vector and two ID sets; Homeostasis DTO/map overlap; current schema ends at v3.
- Not statically accepted: exact target-specific `Layout` values for aggregate rows; B-tree node byte upper bounds; allocator metadata/rounding; Vec/String spare-capacity upper bounds; peak live-allocation totals; M07 v4 DTO/runtime charges; the 1 GiB aggregate cap.
- Do not substitute raw scalar field-width sums or generic 128/256/512 B per-row estimates for actual `Layout` evidence. If a fixed conservative row charge is retained, prove it dominates measured Layouts on both supported targets and every permitted toolchain.

### Disposition

PV-47 remains OPEN. This inventory makes the future measurement matrix concrete but does not provide allocator-recorder results, cross-platform Layout output or a conservative aggregate proof. No Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. Same-model source review only; no independent verifier claim. PV-45/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 62. PV-47 measurement environment pinned to repository CI — 2026-12-29

The repository's authoritative toolchain and CI matrix were checked after §61:

- `rust-toolchain.toml` at main `07bbb783deee9b78aea61edc4d75ed2e63342464`: Rust channel `1.100.1`, minimal profile, rustfmt and clippy.
- `Cargo.toml` at main `b76a6146d6ee9ded2c34f8a9265783432d42681c`: edition 2024, `rust-version = "1.100"`; dependencies are lockfile-controlled in CI.
- `.github/workflows/rust-ci.yml` at main `a71cd9aaaf6b6df2149834bb6f9493f3c57d2355`: CI explicitly verifies rustc 1.100.1 and exact hosts `x86_64-unknown-linux-gnu` on `ubuntu-24.04` and `x86_64-pc-windows-msvc` on `windows-2025`. It exports compiler/cargo version metadata and runs format, check, clippy, tests, docs, build, demos and benchmark smoke jobs.

Therefore PV-47 Layout evidence must be captured on these exact two target/OS combinations with the pinned compiler, not inferred from a developer workstation or from CI pass/fail alone. CI success proves existing checks passed; it does not produce requested allocator Layout traces, per-type capacity observations or peak-live operation traces. The future recorder must report target triple, OS image, rustc verbose version, Cargo version, lockfile revision, type `size_of/align_of`, requested Layout size/alignment, Vec/String capacities and live-byte high-water marks, with a machine-readable artifact retained per target.

No allocation recorder or new measurement harness was run or added in this checkpoint. No tests/benchmarks were run by this audit. PV-47 remains OPEN; the exact environment is now pinned but quantitative evidence is absent. PV-45/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 63. PV-50 operation-phase admission and lifetime reconciliation — 2026-12-29

This checkpoint translates the existing ADR-024 §19 formulas into a source-to-contract phase matrix. It is a read-only conformance analysis, not a revised budget formula and not implementation authorization.

### Source anchors rechecked

- `src/persistence/snapshot.rs` blob `ddff6fe071c2b82571b336d71a49d03fafe354a3`: `SnapshotLimits` still has no aggregate working-set field; `encode_envelope()` serializes to a bounded payload Vec, then allocates a second final-envelope Vec; migration validates the original input, clones it, decodes edge inputs and validates outputs; `decode_with_limits()` performs schema/preflight/typed restore without an aggregate charge.
- `src/persistence/store.rs` blob `ce54d23756a37ef21e049c3207474144faebe0d9`: `save_internal()` retains both inspected slot states while encoding and validating the new output; `migrate_to_current()` retains both slot states, clones selected bytes, migrates and validates while the source bytes remain live; `inspect_slot()` checks pathname metadata separately from the subsequently opened handle.
- ADR-024 §19 already defines the proposed single-buffer writer, pre-clone admission, per-operation formulas, sequential slot selection, migration phase order and source-runtime charge partition. This section does not supersede or silently weaken those requirements.

### Required phase matrix

| Operation phase | Required admission point and live-set model | Current source conformance |
|---|---|---|
| All schema encoders (legacy v1, v2 migration writer, current v3 writer, future v4) | Compute the complete encode charge before the first graph/allocator/M06/M07 DTO clone. One final envelope Vec is allocated at the pre-admitted capacity; JSON is written after the reserved header, hashed in place, then the header is patched. DTO Vec capacities and all B-tree/String scratch are included. | **Fail**: payload Vec and final envelope Vec coexist; source DTO snapshots are built before all family checks/admission. |
| Direct decode | Validate envelope and run a streaming schema-aware census; compute the complete decode charge before typed DTO construction. Count input payload once, root/fixed reserve, restored owner/Arc, DTO live elements, B-tree nodes, Vec spare capacity, grouped pending-bucket spare, JSON scratch and owned String buffers. | **Fail**: per-array preflight exists, but no aggregate field/charge; M07 v4 families do not exist in current schema. |
| Each migration edge | Admit the edge peak before edge decode/transform. Borrow original input; charge original + current intermediate (if any) + next output + one decoded/restore peak. Drop prior intermediate only after next output has passed its required validation. Do not clone original input into a redundant initial intermediate. | **Fail**: original input is decoded before path execution, copied to `migrated_bytes`, then edge inputs and outputs are decoded/validated repeatedly; v1→v2 has a nested decode path. |
| Recovery / slot selection | Inspect one slot at a time. Admit and read one exact-length buffer with a fixed-size sentinel; decode it, reduce to bounded metadata, then drop its bytes and restored network before reading the other slot. Preserve unsupported-version precedence and byte-for-byte equal-generation comparison. | **Fail**: `inspect_slots()` returns both complete states; valid slot buffers and restored networks remain retained together. Path metadata is not bound to the opened handle. |
| Store save — selection | Complete sequential slot selection first; retain only bounded status/generation/digest metadata. Exact same-generation equality still requires full byte comparison, not digest equality alone. | **Fail**: both slot states are retained in `(a,b)`. |
| Store save — encode | After selection, admit the entire save peak before DTO cloning: caller-owned source-runtime census + one final envelope + encode DTO/scratch terms + bounded Store metadata. No old slot bytes or decoded network may remain. | **Fail**: old slot states remain live during encode; aggregate admission is absent. |
| Store save — output validation | Keep caller-owned source runtime and the one returned envelope; decode at most one output state. Charge source owner layouts, unique Arc blocks, source tree nodes and full Vec/VecDeque/String buffers exactly once. No old slot state may remain. | **Fail**: old slots remain retained and output decode occurs without prior aggregate admission. |
| Store migration — codec | After sequential selection and dropping both inspected states, reread only the selected slot into one pre-admitted fixed slice; borrow it through migration edges. | **Fail**: selected bytes are cloned from a retained `ValidSlot` while both slot states remain live. |
| Store migration — digest/header patch | After codec output, patch generation/header and compute source plus committed envelope digests while original input and final output coexist; charge exactly that phase. | **Not implemented**: current source hashes after final decode and keeps cloned source bytes. |
| Store migration — final validation/publication | Drop original input before decoding the exact generation-patched output. Validate that exact output before publishing to inactive slot; source slot remains unchanged. | **Fail**: final decode runs while `source_bytes` remains live; no prior phase-specific aggregate admission. |

### Cross-check rules and fixture ownership

1. The operation's admission check must precede the earliest allocation that belongs to its measured peak: first DTO clone for encode/save; first typed DTO allocation for decode/migration/validation; first read-buffer allocation for slot inspection/reread.
2. A post-allocation measurement is evidence for the recorder, not a substitute for pre-admission. Each exact-budget control must pass; one-byte-under must reject before the relevant allocation sentinel fires.
3. Keep disjoint ownership: owner `size_of` includes inline collection/String/Arc descriptors; source B-tree nodes own inline keys/values; Vec/VecDeque/String backing buffers are charged by requested Layout once; shared Arc control blocks are deduplicated by identity; decoded DTO spare slots and runtime bucket spare slots are separate from live row charges.
4. Keep existing fixture owners; do not create duplicate IDs: SNP-ALLOC-027 (save phase lifetime), 028/035 (source owner census), 029 (preflight and precedence), 030 (single-buffer writers), 032/033/034 (tree/pending/FIFO restore), 036/037 (DTO Vec and JSON scratch), 038/047 (opened-handle identity/read bound), 048/049 (decoded root/Arc and pending buckets), plus the existing migration/Store fixtures.
5. PV-47 supplies measured per-target Layout/capacity/allocation high-water evidence used by the formula. PV-50 additionally requires source-to-formula conformance across every writer, decode branch, migration edge and Store path. Passing ordinary CI is not evidence for either allocator proof.

### Disposition

The phase matrix makes the pre-admission boundary and simultaneous-live-set expectation explicit, but does not close any fixture. No allocation recorder, test or benchmark was run; no Rust source/tests/Cargo/runtime changes were made. PV-50 remains OPEN; PV-47 remains OPEN pending measured type-aware bounds; PV-45 remains OPEN. ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model review only; no independent-verifier claim.


## 64. PV-47 deterministic Rust allocation-recorder architecture — 2026-12-29

This section defines the proposed recorder shape and its proof boundary. It is a design specification only: the recorder has not been implemented or run, and no allocation measurements are claimed.

### 64.1 Recorder placement and isolation

Use a dedicated Rust unit-test executable for the allocation census, with exactly one test-owned recording scope active at a time. The test executable declares one `#[global_allocator]` wrapper around `std::alloc::System`; do not add a second global allocator in library code or ordinary integration-test executables. Keep the recorder behind test-only compilation and do not expose a production API or change runtime allocation behavior.

The wrapper must observe the actual `Layout { size, align }` passed to `alloc`, `alloc_zeroed`, `dealloc` and `realloc`. It delegates every operation to `System` with the original arguments and returns the original pointer/result unchanged. The recorder must not allocate, format, log, panic, acquire an allocating mutex, or call collection APIs from inside allocator callbacks.

Proposed implementation constraints:

- A `thread_local!` const-initialized `Cell` holds the active scope token and a recursion/bypass flag. Calls outside the designated scope go straight to `System` without recording. The callback sets the bypass flag before touching recorder state and restores it on every path.
- Recorder metadata lives in a statically allocated, fixed-capacity table/ring; no `Vec`, `HashMap`, `String`, channel, tracing subscriber or heap-backed lock is permitted in callbacks. Table exhaustion is a hard test failure reported after the scope, never a silent dropped event.
- Each captured allocation is associated with pointer, requested size, alignment and scope/family tag. A fixed open-addressed pointer table supports exact live-byte accounting and detects unknown/double frees; `realloc` removes the old pointer/layout and inserts the returned pointer/new layout as one transition. A separate fixed event/histogram area records allocation count and Layout size/alignment distributions.
- Use a non-allocating atomic spin gate only around shared recorder metadata. The thread-local bypass prevents recursive recorder entry while the gate is held. The test harness may run unrelated tests on other threads, but those threads must never join the measured scope; the measured operation itself is synchronous and single-threaded.
- The recorder must be armed only after fixture setup and source-state construction. Stop it before assertions, formatting, serialization of the report, or cleanup of test harness objects. The capture scope owns only the operation under measurement.
- A captured allocation may not be transferred to another thread or deallocated outside its recording scope. If a future operation spawns workers or transfers ownership across threads, this recorder architecture is insufficient and the fixture must use an explicitly cross-thread-aware ownership ledger before claiming a live-byte high-water result.
- Rust `GlobalAlloc` observes Rust global allocator requests only. It does not observe libc/native allocations, OS kernel buffers, mapped pages, allocator metadata/rounding, RSS, or physical resident memory. Native canonicalization remains separately governed by SNP-ALLOC-052; no Rust recorder result may be presented as total process memory.

### 64.2 Required per-allocation and per-scope outputs

For every allocation event retain: operation ID, collection-family ID, operation phase, pointer identity, requested Layout size and alignment, operation kind (alloc/zeroed/realloc/dealloc), old/new Layout for realloc, and whether the event was admitted to the current scope. At scope close compute:

- allocation/deallocation/reallocation counts;
- requested Layout size/alignment histograms and maxima by family;
- current live requested bytes and peak simultaneous live requested bytes;
- peak live allocation count and fixed-table high-water;
- per-family live/peak bytes, allocation count and deallocation count;
- explicit unknown-pointer, duplicate-pointer, arithmetic-overflow and recorder-capacity failure flags.

Use checked integer arithmetic for every counter and byte sum. Record `Layout::array::<T>(capacity)` separately from the allocator event so the artifact can compare the type-level expected backing Layout with the actual requested Layout. An observed allocator request is not itself a policy upper bound; the bound must be derived from the concrete type, pinned toolchain, tested capacity rule and worst observed supported history, then cross-checked against all fixtures.

### 64.3 B-tree node-family census

Do not infer node size from key/value field widths or assume one generic B-tree node size. For each concrete family, construct the exact `BTreeMap<K,V>` or `BTreeSet<K>` type in an isolated scope, with the same key/value types, comparator/Ord implementation and ownership as the production source. The initial required families are:

1. graph neurons: `BTreeMap<NeuronId, NeuronRecord>`;
2. graph synapses: `BTreeMap<SynapseId, Synapse>`;
3. outgoing adjacency: `BTreeMap<NeuronId, BTreeSet<SynapseId>>`, plus each nested set;
4. incoming adjacency: same concrete shape, measured independently;
5. edge index: `BTreeMap<(NeuronId, NeuronId), SynapseId>`;
6. pending delivery buckets: `BTreeMap<SimStep, Vec<ScheduledSynapticEvent>>`, plus each bucket Vec backing allocation;
7. pending event-ID validation: `BTreeSet<u64>`;
8. allocator free-list validation: `BTreeSet<u32>`;
9. STDP runtime trace map: `BTreeMap<SynapseId, TraceState>`;
10. STDP live-ID and snapshot-ID sets: each `BTreeSet<SynapseId>`;
11. Homeostasis restored spike-count map: `BTreeMap<NeuronId, u32>`;
12. every M07 v4 map/set family once its concrete runtime type exists.

For each family run empty, singleton, leaf-fill, split, multi-level growth, alternating insert/remove, merge/rebalance and full teardown histories around every observed node-allocation transition. Record node allocation Layouts and live-node count at every checkpoint; separately count payload Vec allocations nested inside map values. Isolate nested sets from the outer map to measure their node Layouts, then run the complete production restore path to capture overlap and confirm that the sum of independently measured family bounds is not double-counted.

The per-family node upper bound is `max_requested_node_Layout_size × maximum_simultaneously_live_node_count`, with checked multiplication and a target-specific maximum over Linux/Windows. It is valid only if the fixture proves that all node allocations for that exact type use the recorded finite Layout set under the pinned compiler/standard library and insertion/removal histories. Any new Rust toolchain, key/value type, collection type or implementation change invalidates the corresponding evidence. A generic “bytes per row” constant is not accepted.

### 64.4 Vec, VecDeque, String and Arc census

- **Vec/VecDeque:** capture element type, len, capacity, `Layout::array::<T>(capacity)`, actual allocator Layout and pointer/lifetime. Include source DTO spare capacity, allocator slots/free, each pending-event bucket, STDP traces, Homeostasis vectors, M06 FIFO and future M07 evidence/audit buffers. For ownership-transfer conversions, assert pointer/capacity identity and zero allocation events; for copies, record both allocations and overlap.
- **String:** record UTF-8 byte length, capacity, actual requested Layout and lifetime for core instance name, model IDs/versions and all decoded/encoded DTO-owned strings. The String descriptor is charged only in its containing owner/DTO Layout; its backing buffer is charged once as a separate allocation. Escaped JSON scratch is a separate deserializer allocation and must not be confused with a String backing buffer.
- **Arc:** isolate each `Arc::new` construction and record its single requested control-block allocation Layout. Use `Arc::ptr_eq` or stable data-pointer identity only to deduplicate shared ownership; do not assume the data pointer equals the allocation base. Verify clones create no new allocation and that M06/M07 graph identity clones share the intended block. Distinguish graph identity and active-continuation Arc blocks.
- **Root/owner types:** record target-specific `size_of` and `align_of` for `RestoredNetwork`, `CoreConfig`, `SparseGraph`, `SlotAllocator`, `PlasticityCoordinator`, each engine and future M07 root/engine. Inline descriptors are included in owner size and must not be added again as separate fixed charges.

### 64.5 Production-phase probes and artifact contract

The recorder must be invoked around the exact source operations, not around synthetic approximations alone. Keep the isolated type probes for deriving node/buffer bounds, then separately capture end-to-end peaks for graph restore, allocator restore, STDP restore, Homeostasis restore, direct decode, each migration edge, sequential slot A/B inspection, Store save encode/output validation and Store migration final validation. The phase boundaries and required live sets are defined in audit §63 and ADR-024 §19.

Emit one machine-readable artifact per supported target containing: target triple, OS image/build, `rustc --version --verbose`, Cargo version, lockfile hash/revision, repository commit, test/fixture IDs, concrete type names, `size_of`/`align_of`, collection lengths/capacities, requested Layout records/histograms, B-tree node histories/counts, Arc identities/Layouts, allocation/deallocation/reallocation events, per-phase peak live bytes, recorder overflow/error flags and computed policy-charge vector. Artifacts must be retained as CI outputs and compared by deterministic policy integers, not wall-clock time or RSS.

Run the same fixture matrix on `ubuntu-24.04 / x86_64-unknown-linux-gnu` and `windows-2025 / x86_64-pc-windows-msvc` using Rust 1.100.1 and the repository lockfile. The policy charge for each shared logical fixture is the maximum supported-target bound; both jobs must independently calculate and report the same selected cross-target integer.

### 64.6 Proof limits and gate status

The recorder can prove Rust allocator requested Layouts and synchronous same-thread live requested bytes for the captured scope. It cannot by itself prove allocator-internal overhead, fragmentation, RSS, native C allocation, OS/kernel memory or allocations outside the active scope. The 1 GiB policy is therefore a deterministic admitted requested-allocation budget, not a claim about total process RSS, unless ADR-024 explicitly changes and separately proves that stronger claim.

No recorder code, tests, benchmarks or allocation measurements were added or run in this checkpoint. This design does not close SNP-ALLOC-027/028/032/035/036/037/048/049 or PV-47; it defines the instrumentation needed to execute them. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model design review only; no independent-verifier claim.


### 64.7 Recorder accounting clarification — pre-existing allocations and external frees

The recorder's pointer table contains only allocations first observed after the capture scope is armed. Therefore an unmatched `dealloc` or `realloc` pointer can be an allocation that legitimately predates the scope; it must be counted in a separate external-release/reallocation counter and must not subtract bytes from the captured live ledger. Do not claim that the recorder detects arbitrary double frees: double free is undefined behavior and cannot be made into a reliable allocator oracle by this table.

For end-to-end phases whose source runtime/Store owner exists before the scope, initialize the scope with an explicit, independently measured `baseline_live_requested_bytes` charge from the disjoint source census (for example SNP-ALLOC-028/035/050). The reported peak is `baseline_live_requested_bytes + captured_new_live_requested_bytes`. The baseline must not be reconstructed from RSS or guessed. The operation must borrow and preserve those baseline owners until scope close; if it releases/reallocates a baseline-owned allocation during the measured phase, either add a reviewed pointer-seeding/lifetime adapter for that exact owner or mark the fixture invalid rather than silently misreporting the peak.

For objects allocated inside the scope, pointer/Layout records remain authoritative through deallocation and reallocation. The pointer table must retain the original family tag across realloc, handle allocator address reuse after a recorded deallocation, and fail closed on table exhaustion or inconsistent tracked-pointer/Layout transitions. Report baseline and newly captured terms separately as well as their combined peak. This clarification supersedes any interpretation that every deallocation observed inside a scope must have originated inside that scope.


## 65. PV-47 concrete collection fixture matrix and B-tree bound acceptance rules — 2026-12-30

This section converts the §64 recorder architecture into an executable fixture plan and makes the B-tree proof boundary explicit. It remains a plan: no recorder, fixtures, Rust tests, allocation traces or measurements were implemented or run.

### 65.1 B-tree stable-state bound versus mutation-peak bound

For a non-empty stable BTreeMap<K,V> or BTreeSet<K> containing N entries, every reachable allocated tree node in the completed collection contains at least one entry; therefore the stable live-node count is at most N. This elementary bound applies only at completed-operation checkpoints. It is not, by itself, a bound on transient nodes allocated during insertion, split propagation, deletion or rebalancing: a mutation can allocate a node before it has received its final entries, and node release may occur later in the same operation.

Accordingly, do not multiply a guessed node size by N and label the result a mutation peak. Each family must produce two separate quantities:

1. **Stable checkpoint bound:** maximum simultaneously live node count after each completed operation, checked against N and the observed node-allocation ledger.
2. **In-operation transient bound:** maximum simultaneously live node count between allocator callbacks during one insert/remove/clear operation. The recorder must track alloc/dealloc events continuously through the operation; source review of the exact pinned Rust standard-library implementation must establish a conservative transient-node bound for split propagation and deletion/rebalancing. If that source proof is unavailable or the trace contradicts it, report only the measured history maximum and keep the universal upper-bound claim OPEN.

For each concrete collection family, the node charge is the checked product of the maximum applicable requested node Layout size and the proven maximum simultaneously live node count. The finite set of node Layout sizes must be justified from the pinned compiler/standard-library source and confirmed by the recorder. A history suite is regression evidence, not a mathematical proof that every possible key order or mutation sequence was exercised.

### 65.2 Isolation requirements and family fixture matrix

Each isolated B-tree fixture must construct the exact production collection type and exact Ord semantics. Prebuild any heap-owning values before arming capture, or assign their allocations to a separately named payload family; otherwise the B-tree node histogram is contaminated by nested payload allocations. Use unique family/scope tags, retain the collection through the intended checkpoint, then clear/drop it while capture remains active to verify complete node release.

| Family | Exact collection shape | Required deterministic histories | Additional assertions |
|---|---|---|---|
| G-NEURON | BTreeMap<NeuronId, NeuronRecord> | ascending, descending, alternating low/high, fixed-seed shuffled, repeated insert/remove | node Layout histogram; value-owned buffers separately tagged |
| G-SYNAPSE | BTreeMap<SynapseId, Synapse> | same five histories; generation/slot key boundaries | no nested value allocation attributed to node family |
| G-OUT | BTreeMap<NeuronId, BTreeSet<SynapseId>>, plus isolated inner set | outer growth; one hot high-degree set; many sparse sets; interleaved set growth/removal | outer-map nodes and each inner-set node family charged separately |
| G-IN | same incoming-adjacency shape | same as G-OUT, independently | do not reuse outgoing measurements as incoming evidence |
| G-EDGE | BTreeMap<(NeuronId,NeuronId),SynapseId> | pair-key ascending/reverse/shuffled; endpoint boundary values | tuple key ordering matches production |
| G-PENDING | BTreeMap<SimStep,Vec<ScheduledSynapticEvent>> | one bucket; many one-event buckets; one large bucket; mixed bucket sizes; remove empty buckets | map nodes and every bucket Vec capacity/layout are separate families |
| G-EVENT-ID | BTreeSet<u64> | ascending/reverse/shuffled IDs; duplicate admission control outside set | set node count and teardown |
| A-FREE | BTreeSet<u32> | dense/sparse free slots; alternating removal/reinsertion | distinguish validation set from allocator Vec buffers |
| STDP-TRACE | BTreeMap<SynapseId,TraceState> | ordered/reverse/shuffled IDs; full restore then teardown | trace DTO Vec and map nodes overlap measured in production restore |
| STDP-LIVE | BTreeSet<SynapseId> | graph iteration order, reverse and shuffled controls | cloned all_synapses() Vec is a separate family |
| STDP-SNAPSHOT | BTreeSet<SynapseId> | ordered/reverse/shuffled snapshot IDs | decoded trace Vec remains separately charged |
| HOMEOSTASIS | BTreeMap<NeuronId,u32> | population order, reverse, shuffled, sparse/dense populations | population and count DTO vectors remain live during map construction |
| M07-* | each concrete v4 map/set family | repeat the above once actual v4 runtime types exist | no estimated placeholder family or generic row charge accepted |

For every family, capture empty and singleton controls, every observed leaf-fill/split/multi-level-growth transition, alternating insert/remove, root collapse, merge/rebalance, clear and full drop. Include boundary sizes immediately before and after each observed Layout/count transition. Record input order and fixed PRNG seed in the artifact so a failing history is exactly reproducible.

### 65.3 Required per-operation assertions

The dedicated recorder tests must fail closed on any of the following:

- an allocation/deallocation/reallocation event is dropped, reordered in the ledger, overflows a counter, or exhausts fixed recorder storage;
- a tracked pointer is released with an inconsistent Layout, a tracked realloc loses its family tag, or a pointer address is reused before the prior lifetime is closed;
- the stable live-node count exceeds the entry count at a completed checkpoint;
- a family produces an unclassified allocation Layout or a new Layout size/alignment absent from the pinned-source explanation;
- teardown leaves a tracked node or payload allocation live;
- observed Vec capacity differs from the capacity used to calculate Layout::array::<T>(capacity), or the actual requested Layout is not reconciled;
- the production restore peak is less than the independently reconciled sum of simultaneously live, disjoint owner/buffer/node terms;
- baseline and in-scope allocation terms are combined without preserving the §64.7 separate fields.

For every operation, assert exact entry count, collection capacity where applicable, stable node count, transient node high-water, allocation/deallocation totals, node Layout histogram, payload-buffer histogram and final zero-live delta for allocations created inside the scope. For source owners that predate capture, retain their independently proven baseline and report it separately; do not require their pointers to appear in the in-scope table.

### 65.4 Pinned-source proof package and cross-target acceptance

Each target artifact must include the exact rustc --version --verbose output, standard-library source commit/hash corresponding to that compiler, Cargo version, target triple, OS image, lockfile hash and repository commit. The review package must cite the relevant pinned alloc::collections::btree implementation paths/line ranges for node allocation, split propagation, deletion/rebalancing and root collapse. Do not cite moving master source as evidence for the pinned compiler.

Acceptance requires all of the following on both supported targets:

1. every concrete family has a finite, explained requested node Layout set;
2. stable-state and transient mutation-peak node-count bounds are separately derived and checked;
3. each test history's event stream reconciles to the pointer ledger with no overflow or unknown transition;
4. exact production restore scopes reproduce the disjoint family sums and phase overlap in §63;
5. the per-fixture policy charge is the maximum of the two target bounds, and both CI jobs independently emit the same selected integer;
6. a toolchain, standard-library, key/value type, collection shape or allocator-scope change invalidates the affected evidence and forces recapture.

A target mismatch, unexplained Layout, unproven transient bound, or artifact omission keeps PV-47 OPEN. Synthetic map tests alone cannot close the production-phase census; production traces alone cannot establish the concrete per-family node Layout proof.

### 65.5 Disposition

This section supplies fixture IDs-by-family and explicit proof obligations; it does not establish measured node sizes/counts or close PV-47. No source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model planning review only; no independent-verifier claim.


## 66. PV-47 pinned Rust 1.100.1 B-tree source review — 2026-12-30

The repository toolchain pin is Rust 1.100.1. Its exact upstream rust-lang/rust release commit is `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf` (release tag `1.100.1`; commit date 2026-11-25). This review reads source files at that immutable commit, not the moving `main` branch. The release commit identity is part of the evidence key and must be recorded with each future measurement artifact.

Pinned source files and relevant ranges:

- `library/alloc/src/collections/btree/node.rs`:
  - lines 40-55: B-tree degree constants, `B = 6`, `CAPACITY = 11`, `MIN_LEN_AFTER_SPLIT = 5`;
  - lines 80-95: leaf node allocation through `Box::new_uninit_in`;
  - lines 220-253: leaf and internal node construction;
  - lines 610-650: root-height growth allocates a new internal node; root-height shrink deallocates the old root;
  - lines 1090-1125: one split is propagated upward per parent level by `insert_recursing`;
  - lines 1310-1365: leaf and internal split each allocate one new right sibling node;
  - lines 1445-1510: merge moves entries/edges and deallocates the right sibling; no replacement node is allocated.
- `library/alloc/src/collections/btree/map/entry.rs`:
  - lines 425-475: normal vacant-entry insertion invokes `insert_recursing`; when the root itself splits, the callback invokes `push_internal_level` to allocate the new root. An empty map instead allocates one leaf root.
- `library/alloc/src/collections/btree/remove.rs`:
  - lines 1-100: removal delegates to leaf/internal removal, then uses sibling merge or steal and recursively fixes affected ancestors.
- `library/alloc/src/collections/btree/fix.rs`:
  - lines 1-75: underfull nodes are fixed by merging or stealing; an empty root is handled by top-level removal.
- `library/alloc/src/collections/btree/map/entry.rs`:
  - lines 650-670: occupied-entry removal calls `remove_kv_tracking` and pops an empty internal root.

### 66.1 Single-key insertion bound (source-derived, conditional)

Let `h` be the root node height immediately before a vacant-key `BTreeMap::insert`/entry insertion. The search path contains at most `h + 1` nodes. At each level, the pinned `insert_recursing` loop can split that level at most once; the leaf/internal split implementations each allocate one right sibling. If the split propagates through the root, the caller allocates one new root via `push_internal_level`. Therefore the source-derived upper bound on *new B-tree node allocations during this one insertion* is:

`new_nodes <= (h + 1) right-sibling nodes + 1 new root = h + 2`.

If propagation stops before the root, or the key updates an existing entry, the actual count is lower. An empty map allocates one leaf root and is also below this bound for `h = 0`. The bound counts node allocations, not arbitrary key/value destructor behavior or non-node allocations.

The pinned source establishes the path structure and per-level allocation sites; the future recorder must still confirm that observed allocator events reconcile to this count and to the two concrete node Layouts (leaf and internal) for each exact `K,V,target` family. For a completed tree with `N` entries and root height `h >= 1`, the map invariants in `map.rs` require at least one root key and at least five keys in each non-root node. The minimum entry count at height `h` is therefore `N_min(h) = 2 * 6^h - 1`. Thus the maximum possible pre-insert height under a known entry cap can be computed with checked integer arithmetic as the largest `h` satisfying that inequality. The empty/leaf-root case `h = 0` is handled separately. Do not use floating-point logarithms or unchecked exponentiation in policy code.

This gives a candidate conservative insertion node-count bound for the single-key vacant-entry path only. It is not yet an accepted charge: concrete collection caps, key/value node Layouts, target differences, allocator callback traces and actual construction APIs must all be reconciled.

### 66.2 Deletion and balancing path

For the pinned ordinary removal path, `remove.rs` delegates to leaf/internal removal. Underfull nodes are repaired by either:
- merging adjacent nodes, whose `do_merge` path moves contents and deallocates the right node; or
- stealing entries/edges from a sibling without allocating a node.

If the root becomes empty, `pop_internal_level` promotes its first child and deallocates the old internal root. The reviewed `fix.rs`, `remove.rs` and node merge/root-pop paths contain no B-tree node allocation in this removal/repair sequence. The candidate B-tree-node allocation bound for one ordinary key removal is therefore zero; its node event stream should contain deallocations only, aside from unrelated allocations made by user-defined key/value code. Recorder fixtures must verify this exact distinction.

### 66.3 Explicit non-coverage and remaining source review

The `h + 2` insertion bound must not be applied automatically to `append`, `split_off`, `retain`/`extract_if`, `Extend`/`FromIterator`, bulk construction, cursor operations, or other specialized paths. Their source paths must be enumerated against the actual NeuralCore call sites. In particular, a restore path that uses `collect` or bulk operations cannot be assumed to be equivalent to repeated `insert` without tracing the pinned implementation.

The source review also does not establish target-specific Layout byte sizes, allocator rounding, Vec payload allocations, production phase overlap, M07 v4 collections, or the aggregate 1 GiB budget. It supplies a pinned-source-derived node-count bound for one insertion path and a no-node-allocation expectation for ordinary removal; PV-47 remains OPEN pending exact call-path coverage, recorder traces and cross-target artifacts.

No Rust source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model source review only; no independent-verifier claim.


## 67. PV-47 NeuralCore B-tree call-path inventory and FromIterator bulk-builder review — 2026-12-30

This section connects the pinned §66 standard-library proof to actual NeuralCore construction sites. It also resolves the specific `FromIterator` exclusion in §66.3 for the current source paths; other specialized APIs remain excluded until separately reviewed.

### 67.1 Current production call sites

Reviewed current branch source at the following files/revisions:

- `src/graph/sparse.rs` (blob `7779159baebb9fcb584fa1935909233656673736`), lines 200-312:
  - graph restore builds neuron, outgoing-adjacency, incoming-adjacency, synapse, edge-index and pending-delivery B-tree maps using `new`, `insert`, and `entry(...).or_default()`;
  - outgoing/incoming nested BTreeSets use individual `insert`;
  - pending event-ID BTreeSet uses individual `insert`;
  - pending event map uses `entry(delivery_step).or_default().push(...)`; its Vec bucket is a separate payload family.
- `src/graph/ids.rs` (blob `ce041e2d3d68c35a22ba80b4c489b6a9382ccb51`), lines 85-153:
  - allocator free-list validation BTreeSet is populated by individual `insert`;
  - the runtime slot Vec is separately built by Vec `collect`, not a B-tree family.
- `src/plasticity/stdp.rs` (blob `b2b04b20ceb311dd91b1d7b7a1e805365a3b44a8`), lines 421-453:
  - restored trace BTreeMap uses individual `insert`;
  - `live_ids` and `snapshot_ids` BTreeSets use `FromIterator` via `collect`;
  - `graph.all_synapses()` materializes a Vec while `live_ids` is constructed; the FromIterator input Vec and resulting B-tree nodes are additional distinct live families.
- `src/plasticity/homeostasis.rs` (blob `419bc46cab1ab51f6e91c5d73223d9a807c97a83`):
  - constructor `spike_counts` BTreeMap uses `FromIterator` at line 265;
  - restore `spike_counts` BTreeMap uses individual `insert` at lines 342-352;
  - population and snapshot count vectors remain separate owners during restore/construction.

No call site in this inventory uses BTreeMap/BTreeSet `append`, `split_off`, cursor insertion, or `retain`/ `extract_if` to build these restore-side collections. Runtime graph mutation and other call sites outside these restore constructors still require a separate complete call-site audit before a repository-wide claim.

### 67.2 Pinned FromIterator and bulk-build path

At Rust commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`:

- `map.rs` lines 2548-2562: BTreeMap `FromIterator` first collects input pairs into a Vec, stable-sorts by key, then calls `bulk_build_from_sorted_iter`.
- `set.rs` lines 1469-1490: BTreeSet `FromIterator` first collects values into a Vec, sorts, then calls `from_sorted_iter`, which delegates to BTreeMap's sorted bulk builder.
- `map.rs` lines 1708-1718: sorted bulk builder creates a root and calls `Root::bulk_push`.
- `append.rs` lines 1-55: `bulk_push` fills the rightmost leaf; when full it ascends to a parent with room, or grows the root, then creates the right subtree using one leaf root plus one internal level per subtree height. It finally calls `fix_right_border_of_plentiful`.
- `fix.rs` lines 95-115: the final right-border repair uses stealing/moving entries, not node allocation or deallocation.

For a `bulk_push` insertion with current root height h, if an ancestor has room, the new right subtree allocates at most h nodes. If the full path reaches the root, root growth allocates one new root and the right subtree allocates at most h+1 nodes. Thus the same conditional per-item node-allocation ceiling `h + 2` applies to this pinned sorted bulk-push path. All nodes allocated by the bulk-push path become part of the resulting tree; the reviewed final right-border repair steals entries and does not free or allocate nodes. The B-tree node live count is therefore monotonic through this builder and its peak is the completed tree's node count, bounded by the final entry count N.

Important additional overlap: both BTreeMap and BTreeSet FromIterator hold their collected/sorted input Vec while the sorted bulk builder consumes it. That input Vec is not part of the B-tree node charge; it is a separate simultaneously live buffer family and must be captured in PV-47/PV-50 phase accounting. In the STDP and Homeostasis call sites above, it may overlap with the already-live graph synapse Vec or snapshot population/count vectors.

The pinned BTreeMap/BTreeSet `Extend` implementations instead call `self.insert` for each incoming item; those paths are covered by the single-key insertion analysis in §66, but the entire Extend operation must still be measured as a sequence, not assigned only one h+2 allowance.

### 67.3 Revised source-derived node-count conclusions

For the specifically reviewed ordinary single-key insert, sorted FromIterator bulk-build, and ordinary removal/repair paths:

- insert and bulk-build allocate nodes that become part of the resulting tree and do not deallocate B-tree nodes during the reviewed operation; node live count is monotonic, so its peak is the final node count, no greater than the final entry count N;
- one individual vacant insertion or one bulk-push overflow allocates no more than h+2 B-tree nodes at pre-operation root height h;
- ordinary removal/repair allocates no B-tree nodes; merges and root shrink deallocate, while stealing only moves entries, so node live count is nonincreasing and peak is no greater than the pre-removal node count, itself no greater than pre-removal entry count N;
- these node-count bounds do not include the separate FromIterator Vec, DTO Vecs, nested payload buffers, or non-B-tree allocations.

These are source-derived structural bounds for the listed paths, not measured byte charges. Recorder evidence must confirm event counts, exact Layout families, actual live-node high-water and buffer overlap on both supported targets.

### 67.4 Remaining exclusions and disposition

Still not covered by this proof: BTreeMap/BTreeSet `append`, `split_off`, specialized cursor insertion/removal, arbitrary bulk APIs not listed above, future M07 v4 collection types, custom allocator behavior outside the current Global/System configuration, and runtime call sites not in the listed restore constructors. Each must either be shown unreachable in the measured scope or receive its own pinned-source path proof and fixture.

No Rust source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model source review only; no independent-verifier claim.


## 68. PV-47 runtime B-tree mutation call paths in graph and plasticity modules — 2026-12-30

This section extends §67 from restore-side construction into the ordinary runtime mutation paths of the four production modules already under review. It is a bounded source scan of these files, not a repository-wide search or proof that no other Rust module owns a B-tree.

### 68.1 NeuralCore call-site inventory

Reviewed exact current-branch blobs:

- `src/graph/sparse.rs` — `7779159baebb9fcb584fa1935909233656673736`:
  - restore path, lines 217-312: individual inserts into neuron/synapse/edge-index maps, adjacency maps and nested sets, pending event-ID set, plus pending delivery `entry(...).or_default()`; this agrees with §67.
  - runtime neuron creation, lines 351-353: individual inserts into neuron, outgoing and incoming maps.
  - runtime neuron removal, lines 390-392: removes the corresponding entries from those three maps.
  - runtime synapse creation, lines 436-438: inserts into synapse and edge-index maps and into outgoing/incoming nested sets.
  - runtime synapse removal, lines 726-733: removes from synapse/edge-index maps and outgoing/incoming sets.
  - pending delivery, line 659: removes one delivery-step key from the pending BTreeMap.
  - pending cleanup, lines 739-740: BTreeMap `pending.retain` filters delivery-step buckets; the Vec inside each bucket separately calls Vec::retain. The outer B-tree deletion and inner Vec retention are different allocation families.
  - additional temporary ordered sets: duplicate-update validation `seen` (line 481); event-ID validation during restore (line 276); these are short-lived BTreeSet families and must be isolated from long-lived graph indexes.
  - lines 467-524 and 582-589 also materialize Vec collections for graph query/event work; these are not B-tree nodes and must remain separate recorder families.
- `src/graph/ids.rs` — `ce041e2d3d68c35a22ba80b4c489b6a9382ccb51`:
  - free-list validation `seen` BTreeSet is populated by individual insert at lines 93-105; allocator slot and free-list Vecs are separate owners.
- `src/plasticity/stdp.rs` — `b2b04b20ceb311dd91b1d7b7a1e805365a3b44a8`:
  - per-step spike validation uses a temporary BTreeSet insert (line 267);
  - the live synapse-ID BTreeSet is built with `collect` (line 288);
  - next-trace BTreeMap is populated with individual insert (line 333);
  - restore trace BTreeMap uses individual insert (line 437);
  - restored snapshot-ID BTreeSet uses `collect` (line 453). The source synapse Vec and FromIterator Vecs are separate overlapping buffers.
- `src/plasticity/homeostasis.rs` — `419bc46cab1ab51f6e91c5d73223d9a807c97a83`:
  - constructor spike-count BTreeMap uses `collect` (line 265);
  - restore spike-count BTreeMap uses individual insert (line 350);
  - per-step spike validation uses a temporary BTreeSet insert (line 417). Population/count Vecs remain distinct live owners.

### 68.2 Pinned standard-library path classification

At the same Rust 1.100.1 commit pinned in §66:

- `BTreeMap::insert` and the vacant `entry` insertion path use the ordinary insertion/split/root-growth analysis in §66; duplicate/occupied updates do not allocate a new B-tree node.
- `BTreeSet::insert` delegates to its backing map's `insert` (`set.rs` lines 899-904).
- `BTreeMap::remove` / `remove_entry` and `BTreeSet::remove` delegate to the ordinary map removal path (`set.rs` lines 1052-1058; `remove.rs` lines 13-22). The reviewed removal/repair path allocates no B-tree nodes; it may merge/deallocate or steal/move.
- The runtime `pending.retain` is not a specialized cursor or `split_off` operation. Pinned `BTreeMap::retain` delegates to `extract_if(.., ...).for_each(drop)` (`map.rs` lines 1193-1199), and `extract_if` obtains its iterator through the map's extraction path (`map.rs` lines 1624-1632). Each selected item therefore follows the reviewed ordinary removal/repair path; it does not create a second B-tree. The Vec bucket's own `retain` is outside this B-tree proof.
- The targeted production modules contain no observed B-tree `append`, `split_off`, cursor insertion/removal, or BTreeSet `retain` call. This statement is scoped to the four exact files listed above.

### 68.3 Recorder fixture and peak requirements

PV-47 must add the following distinct probes rather than folding every call site into one generic map fixture:

1. SparseGraph runtime add/remove neuron and add/remove synapse, with separate family tags for neuron map, synapse map, edge index, outer adjacency maps and nested adjacency sets.
2. Pending scheduler insertion/removal and full-map `retain`, recording the outer pending BTreeMap separately from each Vec bucket's capacity and retain activity.
3. Allocator free-list duplicate validation BTreeSet, with slot/free Vec allocations recorded separately.
4. STDP per-step temporary spike set, live-ID FromIterator set, next-trace map, restore trace map and snapshot-ID FromIterator set, preserving the source synapse Vec and each FromIterator input Vec as separate simultaneous owners.
5. Homeostasis constructor FromIterator map, restore insert map and per-step temporary spike set, with population/count vectors separately charged.

For insertion probes, assert the pinned per-operation node-count ceiling against the pre-operation height and capture the continuous live-node peak. For removal and `retain`, assert zero B-tree node allocations and reconcile every deallocation/steal against the final tree. For FromIterator, capture the input Vec through sorting and bulk build until it is dropped; a post-build tree-only checkpoint is insufficient to prove phase peak.

### 68.4 Scope and disposition

This source pass closes the previously named runtime-path question only for `sparse.rs`, `ids.rs`, `stdp.rs` and `homeostasis.rs`. It does not establish repository-wide absence of other B-tree owners, exact target-specific node Layout bytes, Vec capacities, production phase overlap, allocator event counts or the 1 GiB aggregate budget. Other modules and future M07 v4 collections still require inventory before any repository-wide coverage statement.

No Rust source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model source review only; no independent-verifier claim.


## 69. PV-47 concrete B-tree node Layout derivation and attribution limits — 2026-12-30

This section defines how the recorder must establish exact node allocation Layouts without inventing byte sizes from field-width arithmetic. It is based on the immutable Rust 1.100.1 source commit pinned in §66.

### 69.1 Source structure that determines each node Layout

Pinned `library/alloc/src/collections/btree/node.rs`:

- `CAPACITY = 11` (lines 43-45).
- `LeafNode<K,V>` (lines 50-67) contains:
  - `Option<NonNull<InternalNode<K,V>>>` parent pointer;
  - `MaybeUninit<u16>` parent index;
  - `u16` initialized-entry count;
  - `[MaybeUninit<K>; 11]` key storage;
  - `[MaybeUninit<V>; 11]` value storage.
- `InternalNode<K,V>` is `#[repr(C)]` (lines 102-111), embeds the LeafNode prefix and adds `[MaybeUninit<BoxedNode<K,V>>; 12]` child-edge storage.
- Leaf allocation is through `LeafNode::new` / `Box::new_uninit_in`; internal allocation is through `InternalNode::new` / boxed allocation (lines 69-85 and 113-121). These are the actual allocator requests the GlobalAlloc recorder is intended to observe.

The formula above is a structural description, not a byte-size calculation. Rust field layout, padding, alignment, target ABI, the concrete K/V types, and the internal-node edge array all affect the final Layout. Do not publish a guessed formula such as fixed overhead + 11*(size_of K + size_of V) as an exact allocated byte charge. The allocator callback's requested `Layout { size, align }` is authoritative for the measured allocation event.

### 69.2 Exact collection type-to-node-family mapping

Use one isolated fixture scope for each exact production collection type from §65/§68:

- `BTreeMap<NeuronId, NeuronRecord>`
- `BTreeMap<SynapseId, Synapse>`
- `BTreeMap<NeuronId, BTreeSet<SynapseId>>` (outer adjacency map), plus the independent inner `BTreeSet<SynapseId>`
- `BTreeMap<(NeuronId, NeuronId), SynapseId>`
- `BTreeMap<SimStep, Vec<ScheduledSynapticEvent>>`
- `BTreeSet<u64>`, `BTreeSet<u32>`, `BTreeSet<NeuronId>`, and `BTreeSet<SynapseId>`
- `BTreeMap<SynapseId, TraceState>`
- `BTreeMap<NeuronId, u32>`

For a BTreeSet, the pinned set implementation stores values in its backing BTreeMap with a zero-sized `SetValZST` value (`set.rs` lines 899-904). Therefore its node Layout is not interchangeable with a BTreeMap node carrying an ordinary non-zero-sized value, even when the key type is the same.

Every target artifact must record, per isolated exact-type fixture: `type_name`, key/value type names, target triple, `Layout.size`, `Layout.align`, allocation count by Layout pair, deallocation count by Layout pair, and live/peak requested bytes. It must also record collection-owner `size_of`/`align_of` and Vec capacity/Layout separately; the inline owner size is not a heap node allocation.

### 69.3 Attribution rule for simultaneous production collections

GlobalAlloc exposes pointer and Layout, not Rust generic type identity or the semantic collection owner. A Layout pair can therefore be attributed to one collection type only when the measured scope isolates that exact type or a reviewed adapter supplies a trustworthy family tag. If two different collection types request the same Layout in one overlapping production phase, the raw callback cannot distinguish their owners.

Required handling:

1. Keep isolated exact-type fixtures as the source of per-type Layout distributions.
2. In a production phase containing multiple live B-tree owners, report the aggregate B-tree node charge by Layout pair unless a non-allocating, reviewed ownership tag is available at each allocation site.
3. Never infer the owner from pointer address, allocation order, key count, or a guessed K/V byte formula.
4. If a future per-family attribution requirement cannot be satisfied without production instrumentation, record that limitation and obtain an explicit scope decision before adding instrumentation. Do not silently label ambiguous events.

This preserves a sound aggregate memory bound even when per-type attribution is unavailable. The production phase artifact still needs all owners' entry counts and independent DTO/Vec/payload charges to reconcile the full working set.

### 69.4 Acceptance checks and current disposition

The future recorder must fail closed if a captured B-tree allocation has zero/invalid Layout, pointer collision, unknown release/reallocation, counter overflow, event-table exhaustion, or an ambiguous family tag where a per-family result is claimed. It must reconcile every captured node allocation with final live nodes plus deallocated nodes at teardown. A successful CI workflow without the two target allocation artifacts does not satisfy this section.

No target-specific Layout bytes have been measured or calculated in this source-only pass. No recorder, tests, benchmarks, allocation measurements, or Rust source/tests/Cargo/runtime changes were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 70. PV-47 repository-wide production-source B-tree inventory — 2026-12-30

This section broadens the earlier four-module review (§§67-68) to all 36 production Rust source files under `src/` in the current branch tree at HEAD `56ea9b6df42324ce7858559a9b2aab511b4f7513`. The recursive tree contains 63 Rust files total: 36 production modules, 14 test files, 3 examples and 10 benchmarks. The B-tree declaration/call-path scan was completed across the 36 production modules; test/benchmark/example files were enumerated and selectively spot-checked, not exhaustively content-scanned. This inventory records production B-tree declarations and call paths; it does not prove bounded allocation where the caller has no hard cardinality cap.

### 70.1 Additional production owners found

Beyond the graph/allocator/STDP/Homeostasis owners already listed in §§67-68, the full production-source scan found these additional B-tree families:

- `src/activation/mod.rs`:
  - `RegionAssignments = Arc<BTreeMap<NeuronId, RegionId>>`: externally supplied immutable shared owner; Arc clones share one map allocation and must be charged once by identity, not once per continuation.
  - `ActivationContinuation`: `depths: BTreeMap<NeuronId,u32>`, `paths: BTreeMap<NeuronId,Vec<NeuronId>>`, `activated: BTreeSet<NeuronId>`, `region_counts: BTreeMap<RegionId,usize>`. These persist across suspension/resume and are not merely transient scratch.
  - temporary region grouping `BTreeMap<RegionId,Vec<&ActivationCandidate>>`; duplicate-seed BTreeSet; due-event grouping `BTreeMap<NeuronId,Vec<_>>`; eligible-ID and policy-output BTreeSets; all are separate from continuation owners.
  - `depths`, `paths`, `activated`, and `region_counts` grow with accepted activations. The default `max_total_activations` is 10,000, but `ActivationBudget::validate` checks only that relevant limits are nonzero; it does not impose a hard upper ceiling. Therefore the default is not a proof bound. Caller-provided budget values, seed count, policy output and RegionAssignments cardinality must be admitted/capped by a higher-level contract before they can serve as finite memory bounds.
  - due grouping is at most `min(due.len(), max_events_per_step)` entries, but the caller-controlled limit has no hard maximum in this module. Candidate and path Vec payloads remain separate simultaneous allocation families.
- `src/domain/activation.rs`: `ActivationQualityMetrics::calculate` constructs a temporary seed BTreeSet from `report.seed_ids`; its maximum cardinality is the report's seed count and is not independently capped here.
- `src/graph/weight_overlay.rs`: `SynapseWeightOverlay.changes` is a per-transaction `BTreeMap<SynapseId,WeightChange>`, populated by `entry`; it is bounded by distinct synapses touched by the transaction, but this module has no independent hard cap. Returned synapse/update Vecs are distinct overlapping owners.
- `src/persistence/snapshot.rs`: restored `lif_neurons: BTreeMap<NeuronId,LifNeuron>` is built by individual insert on schema v1/v2/v3 restore paths. `SnapshotLimits::max_lif_models` has a hard default ceiling of 10,000,000 and cannot be configured above it; the payload byte ceiling is 512 MiB. This family therefore has an explicit decode-side cardinality limit, unlike activation and runtime migration registries. Snapshot encoding and restore input/output buffers remain separate phase owners.
- `src/runtime/migration/mod.rs`: setup-time `RuntimeStateMigrationRegistry` owns validator and migration BTreeMaps plus a migration-ID BTreeSet, populated by individual inserts. It is sealed after registration and has no maximum registration count. The shared validate_identifier helper already limits each module/schema/migration identifier to 128 ASCII bytes; the missing registration-count ceiling therefore leaves aggregate retained key/ID bytes and node count unbounded. Treat it as a distinct configuration/setup owner with an explicit entry-count budget, not as a fixed-size runtime constant.

The complete set of additional production paths in this section was not found in the four previously reviewed files; those remain covered by §§67-68. The recursive source scan found no other BTreeMap/BTreeSet declarations or operations in the remaining production Rust modules.

### 70.2 Hard-cap classification and memory-bound consequences

| Family | Source cardinality evidence | PV-47/PV-50 treatment |
|---|---|---|
| Activation continuation maps/sets | `max_total_activations` default 10,000; no enforced upper ceiling in `validate_budget` | Must add explicit admission cap or keep Planning Gate blocked; default is not a hard bound |
| Activation region assignments | External Arc<BTreeMap>; no local cardinality cap | Charge shared owner once; require caller-side bounded admission |
| Activation per-step grouping | `max_events_per_step`, caller-controlled with no hard upper ceiling | Bound by admitted event limit only after a hard cap is specified |
| Activation seed/report quality set | Caller seed/report length; no local hard cap | Charge seed Vec, report Vec and derived set as overlapping owners |
| Synapse weight overlay | Distinct touched synapses; no local independent cap | Bound through an admitted graph/transaction cardinality and capture overlay separately |
| Restored LIF models | `max_lif_models <= 10,000,000`; payload <=512 MiB | Explicit decode-side bound; measure BTreeMap nodes and LifNeuron-owned payloads separately |
| Runtime migration registry | Per-identifier strings are individually limited to 128 ASCII bytes; total validator/migration registration counts have no hard ceiling | Require explicit validator/edge/ID count caps or a separate documented setup budget; the existing per-identifier bound makes aggregate string bytes finite once counts are capped |

Do not use the graph snapshot decode ceilings as proof of a runtime graph mutation ceiling. They constrain snapshot decoding, not every public/runtime graph construction path. Similarly, the default activation budget is a default, not a validated maximum. Until the relevant higher-level admission contracts impose finite maxima, their B-tree heights and aggregate bytes cannot be converted into a closed global upper bound.

### 70.3 Non-production source disposition

Selective spot-checks also found B-tree references in benchmark and test sources (including sparse-activation benchmark fixtures and persistence snapshot tests). These are test/measurement harness owners, not production state owners. They still need to be included in recorder self-overhead/bypass validation where the tests execute, but must not be added to the production working-set charge merely because the test executable allocates them. The 14 test, 3 example and 10 benchmark files have not yet received a complete B-tree content audit.

No specialized B-tree `append`, `split_off`, cursor mutation, or `BTreeSet::retain` production call was found in the scanned current branch. The previously identified `BTreeMap::retain` in `SparseGraph` remains the only specialized retention path found and is classified in §68.

### 70.4 Disposition

This completes the current-branch Rust-source inventory for BTreeMap/BTreeSet production owners at the stated HEAD, not the cardinality proof or measurement. Newly identified unbounded activation/region/overlay/registry owners must be addressed in the relevant admission contracts before a finite memory ceiling can be claimed. Exact target Layouts, recorder traces, Vec capacities, shared Arc overlap and production phase peaks remain unmeasured.

No Rust source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model source review only; no independent-verifier claim.


## 71. PV-47 cardinality-derived B-tree height ceilings — 2026-12-30

This section converts source-established cardinality ceilings into a conservative maximum B-tree height using the Rust 1.100.1 B=6 occupancy rules pinned in §66. The result is a structural operation bound, not a byte estimate or allocator measurement.

### 71.1 Checked integer derivation

For a non-empty B-tree whose root is at height h (h=0 means a leaf root), each non-root internal node has at least 6 children and 5 keys; a non-leaf root has at least 2 children and 1 key. Therefore the minimum number of keys required for height h≥1 is:

`N_min(h) = 2 × 6^h − 1`

and `N_min(0)=1`. Given a hard maximum key count N, the maximum possible height is the largest h for which `N_min(h) <= N`.

Implementation of this derivation in a future fixture generator must use checked integer multiplication/addition (or checked repeated multiplication), stop on overflow, and compare against N. It must not use floating-point logarithms or unchecked exponentiation. Empty collections have no root and are reported separately.

### 71.2 Current source-backed ceilings

| Collection family | Cardinality ceiling used | Maximum root height |
|---|---:|---:|
| Graph neuron map, outer outgoing/incoming maps, Homeostasis spike-count map | 10,000,000 neurons (snapshot decode ceiling) | 8 |
| Graph synapse map, edge index, each inner adjacency set, STDP trace map, STDP live/snapshot ID sets | 100,000,000 synapses (snapshot decode ceiling) | 9 |
| Pending event-ID set and pending delivery-step map | 100,000,000 pending events (snapshot decode ceiling; distinct delivery keys cannot exceed event count) | 9 |
| Allocator free-list validation set (snapshot restore) | at most u32::MAX entries, because SlotAllocator::from_snapshot rejects slots.len() > u32::MAX and every free index must address an accepted slot | 11 |
| Restored LIF model map | 10,000,000 models (explicit SnapshotLimits ceiling) | 8 |

The snapshot count limits are decode-side ceilings. They do not independently constrain every runtime graph-construction path; this distinction remains explicit from §70. The allocator slot-domain row is a type-domain ceiling, not a practical operating target or evidence that such a collection can be allocated within the system budget.

### 71.3 Runtime-only families without a finite source ceiling

The following families cannot yet receive a finite source-backed height bound from current module-local admission rules:

- Activation continuation maps/sets and shared RegionAssignments.
- Activation seed, quality-metric and per-step temporary sets/maps when caller-provided counts exceed any fixed maximum.
- SynapseWeightOverlay when the number of touched synapses is not constrained by a hard runtime graph/transaction admission ceiling.
- Runtime migration registry maps/ID set and owned String key/identifier bytes.

Their structural maximum is limited by their key type or address space in theory, but that is not a useful memory-budget admission bound. A caller-selected default is not a hard maximum. These families remain blockers until a higher-level finite admission limit is specified and enforced.

### 71.4 Consequences for insertion recorder fixtures

Combining §66's single vacant-key insertion source bound (`h+2` newly allocated nodes) with the height ceilings above yields these conservative per-insert allocation-count bounds for the capped families:

- Height 8: at most 10 newly allocated B-tree nodes in one insertion.
- Height 9: at most 11 newly allocated B-tree nodes in one insertion.
- Height 11: at most 13 newly allocated B-tree nodes in one insertion.

These are node counts, not bytes. Duplicate-key updates allocate no B-tree node; ordinary removal/retain repair allocates no B-tree nodes under the reviewed source path. The recorder must still capture actual Layouts, continuous live-node peaks, deallocations, and transient Vec/owner overlap. The insertion bound does not replace operation-history coverage or a measured peak trace.

### 71.5 Allocator slot-count edge condition

The source `SlotAllocator::allocate` converts the current `slots.len()` to u32 before pushing a slot, so the runtime representation can theoretically append the slot whose index is `u32::MAX`, reaching a vector length of 2^32. The snapshot restore guard currently rejects `snapshot.slots.len() > u32::MAX`, which permits at most `u32::MAX` entries and therefore does not accept that terminal 2^32-length state. This is a source-level boundary discrepancy, not changed here; it should be resolved or explicitly excluded by a separately reviewed allocator/snapshot invariant before using the theoretical full u32 slot-domain count as a round-trip guarantee. The height-11 free-list bound is only a theoretical type-domain ceiling.

### 71.6 Disposition

The height ceilings above are mathematical consequences of pinned B-tree occupancy plus the cited source cardinality limits. They do not establish exact per-target node bytes, aggregate memory, allocator rounding, Vec capacity, Arc overlap, or a global 1 GiB working-set bound. Runtime-only families listed in §71.3 remain unbounded by current module-local admission rules.

No Rust source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 72. PV-47 scope reconciliation: snapshot working-set owners versus unrelated runtime collections — 2026-12-30

Section §70 correctly found several production B-tree owners without local hard caps, but the inventory must not imply that every such owner is simultaneously live in the SnapshotCodec/Store operation covered by ADR-024 §19. This section separates the snapshot charge boundary from other runtime/setup budgets and checks the proposed M07 caps against the actual source ownership model.

### 72.1 Snapshot-operation owner boundary

ADR-024 §19 defines a specific operation working set: SnapshotCodec encode/decode, schema migration, SnapshotStore recovery/save/migration. Its source_runtime_live_charge is the set of caller-owned graph/config/LIF/M06/M07 owners still live while snapshot DTOs and/or a restored output are built. A production B-tree elsewhere in the repository is not automatically part of that simultaneous phase.

| §70 family | Snapshot-operation disposition | Required accounting / separate action |
|---|---|---|
| ActivationContinuation maps/sets and its report/path Vecs | Not a valid concurrent snapshot source owner: the continuation holds a graph lease and snapshot capture is rejected while a lease is active. | Keep its independent activation-episode admission bounded; do not add its suspended continuation allocations to the accepted snapshot charge while the no-active-continuation precondition remains normative and tested. |
| Activation RegionAssignments = Arc<BTreeMap<NeuronId, RegionId>> | Not the proposed M07 persisted RegionMap owner. It is an external activation API handle; Arc clones share one map. | Charge it once in any activation-operation budget that owns it. Do not silently count it as M07 StructuralPlasticityEngine state. The proposed v4 M07 RegionMap has its own max_region_entries=10,000,000 census and node charge. |
| Activation seed/quality/per-step temporary sets/maps | Temporary to activation execution; not part of SnapshotCodec encode/decode. | Keep separate activation admission and peak fixtures. The existing default ActivationBudget values are not hard caps because validate_budget only rejects zero for three fields. |
| SynapseWeightOverlay | Stack-local M06 transaction overlay, not a field of PlasticityCoordinator or RestoredNetwork; the mutably borrowed graph/coordinator transaction cannot be snapshot-encoded concurrently through the same safe Rust ownership path. | Keep its touched-synapse peak in the M06 operation/transaction budget. It must not be added to the snapshot source-owner census unless a future API permits an overlapping owner and documents that lifetime. |
| RuntimeStateMigrationRegistry | A separate module-state migration facility with validator/migration BTreeMaps and an ID BTreeSet. It is not SnapshotCodec's schema MigrationStep slice and is not part of ADR-024 §19's snapshot migration path. | Give it a distinct setup/configuration budget (registration count plus UTF-8 bytes for all retained identifiers/keys); do not attribute it to the snapshot codec's migration-path reserve. |
| SnapshotCodec schema migration registry/path | Snapshot code accepts a borrowed &[MigrationStep]; MAX_MIGRATION_STEPS bounds path length. The registry validation scratch uses Vecs, not the runtime BTree registry. | Include bounded path metadata in the existing 65,536 B reserve and verify the maximum-step constant against the actual migration call path. |
| Restored LIF model map | Direct snapshot decode/restore owner. | max_lif_models is hard-capped at 10,000,000; charge its exact BTreeMap node Layouts and DTO/owned-string terms separately as §19 requires. |
| Future M07 region, retention, candidate, cooldown, evidence and audit state | Direct v4 snapshot DTO/runtime owners when M07 state is present. | Apply the proposed SnapshotLimits ceilings and the corresponding distinct DTO Vec, B-tree node, nested evidence Vec, audit buffer and string terms in §19. |

The no-active-continuation snapshot precondition is the decisive exclusion for activation continuation/report state. This is not permission to ignore those allocations in activation runtime performance or memory budgeting; it only prevents double-counting unrelated owners in the specific snapshot-operation peak.

### 72.2 M07 caps already proposed and remaining cap consistency checks

ADR-024 §§11/17/19 already proposes the following hard ceilings for M07 persisted state and process-boundary input:

- Region map entries: 10,000,000.
- Retention entries: 100,000,000 (one per live synapse).
- Structural candidates: 1,000,000.
- Total retained evidence: 1,000,000; per-candidate evidence: 64.
- Structural audit events: 1,000,000.
- Live candidate cooldowns: 1,000,000.
- Evidence records per process boundary: 1..=1,000,000 and no greater than total evidence capacity.
- Retention records per evaluation boundary: 1..=max_synapses.
- Total graph batch operations: 1..=4,096.
- Cycle visits: zero only when cycles are allowed; otherwise 1..=max_live_neurons.
- Encoded snapshot payload: 512 MiB; proposed aggregate encode/decode/Store working-set admission ceiling: 1 GiB.

These are proposed policy limits, not implemented SnapshotLimits fields or measured working-set evidence. The 512 MiB payload ceiling does not prove decoded heap size, and independent per-array maxima do not imply that all maxima fit together under 1 GiB.

Audit finding and correction: ADR-024 §17 validation invariants and its consolidated validation table now explicitly require current_graph_neurons <= max_live_neurons <= SnapshotLimits.max_neurons <= 10,000,000; every per-region neuron ceiling is bounded by max_live_neurons; current_graph_synapses <= max_synapses <= SnapshotLimits.max_synapses <= 100,000,000; every regional incident quota is bounded by max_synapses; and RegionMap plus both regional quota maps have no more than SnapshotLimits.max_region_entries <= 10,000,000 keys while covering exactly the configured live regions. This closes the previously missing absolute max_live_neurons and region/quota-map cardinality statements at the proposal level. The future implementation must derive both runtime config validation and SnapshotLimits from the same hard-maximum constants; no implementation or executable test currently proves that.

### 72.3 Separate admission work required outside PV-47 snapshot charge

The following gaps remain real, but they belong to separate runtime/setup admission contracts rather than being silently folded into the 1 GiB snapshot formula:

1. Activation episode: enforce hard maxima for seed count, max_events_per_step, max_total_activations, max_activations_per_region, max_step_advances_per_call, policy output cardinality, and externally supplied RegionAssignments count. Bound the continuation BTreeMaps/Sets, report/trace Vecs, per-candidate Vec payloads and temporary grouping Vecs together; the default values are not maxima.
2. M06 weight transaction: bound distinct touched synapses by the graph/transaction admission contract and account the overlay BTreeMap plus all_synapses/incoming/update Vec overlap in the M06 transaction peak. Do not assume a default graph size is a hard runtime limit.
3. Module-state migration registry: define hard maximum validator count, migration-edge count and migration-ID count; reject before inserting a registration that would exceed any cap. The existing validate_identifier helper already limits each module/schema/migration identifier to 128 ASCII bytes, so aggregate retained identifier bytes become finite when registration counts are capped. Because RuntimeStateMigrationRegistry stores owned Strings in BTreeMap/BTreeSet keys and values, count each distinct owned String buffer once and its node Layout in the registry/setup charge. This is distinct from SnapshotCodec's fixed, borrowed migration path.
4. Activation quality metrics: ensure the report seed count is bounded by the same admitted activation seed ceiling before constructing the derived BTreeSet.

These separate contracts should be tracked under their owning runtime milestones. They are not grounds to claim that the snapshot working-set formula includes every allocation in every unrelated operation.

### 72.4 Disposition

This reconciliation narrows the PV-47 snapshot census without dropping the §70 discoveries. The snapshot operation includes only owners proven to overlap its actual API/lifetime phases; the M07 v4 RegionMap and all future M07 persisted collections remain in scope. Activation continuation, activation scratch, M06 weight overlay and the module-state migration registry require their own finite admission/measurement contracts. The proposal-level max_live_neurons absolute ceiling and region-budget map cardinality invariant have now been added to ADR-024 §17; implementation validation and executable proof remain pending.

No Rust source/tests/Cargo/runtime changes, recorder implementation, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 73. PV-47 future M07 B-tree family fixture matrix — 2026-12-30

ADR-024 §18 fixes the concrete future M07 runtime collection types. The current §65 recorder matrix covers existing production families but explicitly deferred future M07 types. This section adds those exact proposed types and converts the corrected ADR cardinality ceilings into fixture entry counts and source-derived height/insertion bounds. These remain planning oracles; no M07 type exists in production source yet.

### 73.1 Exact future M07 runtime tree families

| Fixture ID | Exact proposed collection type | Maximum entries | Max root height | Single vacant-key insert node bound | Separate simultaneous owner |
|---|---|---:|---:|---:|---|
| M07-REGION | BTreeMap<NeuronId, RegionId> | 10,000,000 | 8 | 10 | Live engine RegionMap; wire DTO is an entry Vec, not a map |
| M07-REGION-NEURON-BUDGET | BTreeMap<RegionId, usize> | 10,000,000 keys | 8 | 10 | StructuralBudgetConfig.max_neurons_per_region |
| M07-REGION-SYNAPSE-BUDGET | BTreeMap<RegionId, usize> | 10,000,000 keys | 8 | 10 | StructuralBudgetConfig.max_incident_synapses_per_region |
| M07-CANDIDATE | BTreeMap<(NeuronId, NeuronId), CandidateState> | 1,000,000 | 7 | 9 | CandidateMap; CandidateState's embedded evidence Vec descriptor is inline in the node |
| M07-RETENTION | BTreeMap<SynapseId, RetentionState> | 100,000,000 | 9 | 11 | RetentionMap |
| M07-COOLDOWN | BTreeMap<(NeuronId, NeuronId), SimStep> | 1,000,000 | 7 | 9 | CooldownMap |

The two regional budget maps have the same exact key/value type and therefore may request identical node Layouts. They are nevertheless two distinct simultaneously live owners: a combined source/decoded phase must charge up to 2 × region_count entries for this exact type, not only one map's maximum. GlobalAlloc cannot distinguish those owners by type or Layout; report their combined node charge unless an approved non-allocating owner tag exists. RegionMap uses a different key/value type and is a separate node family.

CandidateState's embedded Vec descriptor is part of the CandidateMap node Layout. Its evidence Vec backing allocation is a separate family bounded by max_total_evidence=1,000,000, with max_evidence_per_candidate=64. Do not add the Vec descriptor again to the node charge, and do not fold its backing bytes into the B-tree node Layout. RetentionState's inline optional fields and 32-byte digest are part of its node Layout; no separate per-entry heap String is proposed in that value. CooldownMap values are inline SimStep values.

The RegionMap, CandidateMap, RetentionMap and CooldownMap wire forms are canonical entry arrays; their DTO Vec records/backing allocations are separate from the runtime B-tree nodes. The two region-budget maps remain BTreeMap<RegionId,usize> config maps, with canonical decimal-u32 JSON object keys and preflight duplicate/order validation as specified in ADR-024 §18. Measure the actual serializer/deserializer ownership path: do not assume a second DTO map exists if the implementation serializes a borrowed config map directly, and do not omit a decoded map that is independently materialized.

### 73.2 Height and insertion-bound derivation

Using §71's checked integer minimum-key formula N_min(h)=2×6^h−1:

- 10,000,000-entry RegionMap and either region-budget map: maximum height 8; single vacant-key insertion allocates at most 10 B-tree nodes.
- 1,000,000-entry CandidateMap and CooldownMap: maximum height 7; single vacant-key insertion allocates at most 9 nodes.
- 100,000,000-entry RetentionMap: maximum height 9; single vacant-key insertion allocates at most 11 nodes.

These are per-tree structural bounds. They do not add the two region-budget maps together for height (each has its own 10M key ceiling), but the allocation recorder's simultaneous phase must account for both maps' combined live nodes. The h+2 insertion result remains conditional on the pinned Rust 1.100.1 single-key vacant insertion path; it is not a bound for bulk construction, Extend, FromIterator or future specialized operations.

### 73.3 Required recorder and preflight fixture histories

For each exact type, isolate empty, singleton, leaf-fill, first split, multilevel growth, ascending, descending, alternating low/high and fixed-seed shuffled insertion histories; then test duplicate/occupied updates, removal, alternating remove/reinsert, merge/steal repair and full teardown. Record exact target Layout size/alignment, node allocation/deallocation counts, live and continuous peak requested bytes, owner size/alignment, and the matching final entry count.

Do not construct all six maps simultaneously at their individual maximum cardinalities: the per-family SnapshotLimits are independent rejection ceilings, not a guarantee that their combined working set fits the 1 GiB aggregate budget. Test each family at its own exact cardinality ceiling and at ceiling+1 using preflight/admission controls; only allocate a representative budget-feasible combined-owner fixture. That combined fixture must keep both RegionId-to-usize budget maps live simultaneously, verify their aggregate same-Layout attribution, and include CandidateMap/RetentionMap/CooldownMap/RegionMap only at counts whose complete measured charge is within the admitted budget. Separately submit a synthetic aggregate charge above 1 GiB and require rejection before the first map insertion, DTO clone or backing allocation. No maximum-cardinality map should be materialized merely to prove its preflight ceiling. For decode, the schema-aware preflight must reject oversized/duplicate/noncanonical wire entries before typed BTreeMap construction. For encode, the complete aggregate charge must be admitted before the first DTO clone.

Candidate evidence backing Vecs, structural audit VecDeque, wire DTO arrays, owned JSON strings and B-tree nodes remain distinct allocation families. The audit FIFO is not a B-tree; its 1,000,000 cap is included for overlapping M07 working-set coverage, not in this tree matrix. The same applies to per-boundary evidence/retention input slices, which require their own pre-admission and overlap accounting.

### 73.4 Disposition

This closes the documentary inventory of the proposed future M07 BTreeMap families and supplies deterministic maximum-cardinality fixture sizes and conditional node-count bounds. Cross-document review found and corrected an over-strong combined-owner instruction: independent per-family maxima must not be simultaneously materialized unless their full aggregate charge is proven to fit 1 GiB. SNP-ALLOC-060 now separates per-family ceiling preflight, budget-feasible simultaneous-owner measurement and aggregate-over-budget fail-before-allocation controls. It does not close PV-47: exact per-target Layout bytes, continuous peak traces, DTO/Vec overlap, aggregate 1 GiB admission and implementation-generated preflight evidence remain outstanding. No M07 Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 74. PV-47 independent cardinality ceilings versus aggregate 1 GiB admission — 2026-12-30

Cross-document review of §73 against ADR-024 §17/§19 found an unsafe ambiguity in the original combined-owner instruction. The per-family ceilings (RegionMap 10M, each regional budget map 10M, CandidateMap 1M, RetentionMap 100M, CooldownMap 1M) are independent schema/configuration rejection limits. ADR-024 §19 explicitly says those independent maxima do not promise that every maximum can be reached in one snapshot, and separately imposes the authoritative 1 GiB aggregate working-set admission budget. Therefore a fixture must not allocate all six maps at their individual maxima simultaneously merely to demonstrate the family caps.

The corrected fixture contract is:

1. **Per-family ceiling controls:** for each of the six exact collection types, exercise the exact count ceiling and ceiling+1 through preflight/admission. The +1 case must reject before typed collection construction, first insertion or DTO clone. Do not materialize a maximum-sized collection solely to prove the admission check.
2. **Budget-feasible combined-owner control:** construct only a deterministic, representative set of counts whose complete charge is within the admitted 1 GiB budget. Keep both `BTreeMap<RegionId, usize>` budget maps simultaneously live, because they are separate owners with the same node Layout family. Include all other map families only at the selected feasible counts. Verify per-owner cardinality, aggregate same-Layout accounting, exact Layout size/alignment and continuous peak.
3. **Aggregate-over-budget control:** calculate a synthetic proposed owner set whose aggregate charge exceeds 1 GiB, including DTO Vec/spare, nested evidence Vec backing, audit VecDeque and all simultaneously live B-tree node families. Require admission rejection before the first collection insertion, DTO clone or backing allocation; assert no partial state mutation.
4. **Phase separation:** test encode, decode and migration owner sets separately. Do not add a DTO map owner unless the actual serializer/deserializer path materializes one. Do not omit a decoded runtime map that is independently built. Record the live-owner timeline so source/runtime maps and DTO/runtime maps are not accidentally counted as either simultaneous or mutually exclusive without evidence.
5. **Same-Layout attribution:** both regional budget maps must be reported as one aggregate node-Layout family unless a reviewed non-allocating owner tag is available. Their combined count can reach 20M entries across two maps even though each individual map is capped at 10M.

The correction is a specification/fixture-design change only. No maximum-sized maps were allocated, no recorder/tests/benchmarks or allocation measurements were run, and no Rust source/tests/Cargo/runtime changes were made. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.




## 75. M07 family-count ceiling versus aggregate allocation admission — 2026-12-30

Review of SNP-ALLOC-060 found that “exact-limit admission” could be misread as requiring a maximum-sized collection to be allocatable under the 1 GiB aggregate budget. This is incorrect, especially for RetentionMap's 100,000,000-entry ceiling. A family ceiling is a count-only gate: count == ceiling passes that gate; count == ceiling+1 fails that gate. The exact-limit count-pass case is then independently subjected to phase-specific aggregate admission, which may reject before typed collection construction, DTO cloning or first insertion. The family-count result and aggregate-budget result must be reported as separate assertions. No maximum-sized collection is materialized. SNP-ALLOC-061 records this distinction and applies it to source, encode, decode, migration and Store-save/recovery owner phases.

This is a planning/specification correction only. No maximum-sized map, DTO or buffer was allocated; no recorder, tests, benchmarks or allocation measurements were run; no Rust source/tests/Cargo/runtime changes were made. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 76. Allocator free-list validation ceiling reconciled with snapshot restore guard — 2026-12-30

A source-level boundary recheck of `src/graph/ids.rs` found that §71.2's phrase “at most 2^32 slot indices” was one entry too high for the snapshot-restore validation set. `SlotAllocator::from_snapshot()` rejects `snapshot.slots.len() > u32::MAX`; every free-list index must refer to one of those accepted slots. Therefore the maximum free-list validation BTreeSet cardinality on the snapshot decode/restore path is `u32::MAX` entries, not `2^32`. The theoretical runtime allocator can append slot index `u32::MAX` and reach a Vec length of `2^32`, but that terminal state is not accepted by the current snapshot restore guard, as already noted in §71.5.

The maximum B-tree height remains 11 under the pinned B=6 occupancy rule, so the previously derived 13-node single-insert structural bound is unchanged. This correction narrows the decode-side cardinality statement only; it does not alter the runtime allocator behavior, snapshot guard, resource policy, or implementation. No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements were made or run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 77. PV-47 duplicate pending-bucket Vec spare-capacity term removed — 2026-12-30

A cross-formula audit of ADR-024 §19 found that `decoded_pending_vec_spare_bytes` and `decoded_runtime_pending_bucket_vec_spare_bytes` both described the spare backing capacity of the same restored per-delivery-step `Vec<ScheduledSynapticEvent>` buckets. The former is defined in §19 with the accepted exact-capacity builder (`capacity() == len()`, hence zero spare bytes); the latter added a second geometric-growth upper bound for those same buckets. Summing both would double-count one allocation family and leave the formula internally inconsistent with the exact-capacity restore requirement.

ADR-024 §19 is corrected to remove `decoded_runtime_pending_bucket_vec_spare_bytes` from decode, migration and Store-validation formulas. `decoded_pending_vec_spare_bytes` is the sole authoritative term: zero under the required exact-capacity builder, or the exact pre-admitted requested-Layout excess if a separately reviewed builder leaves spare capacity. SNP-ALLOC-049 is retained but now verifies exact-capacity construction, zero spare bytes and partition-shape coverage; it no longer defines a second charge. The pending-event live element charge, B-tree bucket-node charge and flat DTO Vec spare charge remain distinct and are each counted once.

This is a planning formula correction only. No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 78. PV-47 pinned Rust 1.100.1 B-tree minimum-occupancy formula independently verified — 2026-12-30

The §71 height calculation was rechecked directly against the exact pinned Rust 1.100.1 standard-library source, rather than relying only on the earlier summary:

- `library/alloc/src/collections/btree/node.rs` declares `B = 6`, `CAPACITY = 2 * B - 1 = 11`, and `MIN_LEN_AFTER_SPLIT = B - 1 = 5` (source lines 43–46 in the pinned file).
- `LeafNode<K,V>` stores 11 key slots and 11 value slots; `InternalNode<K,V>` adds `2 * B = 12` child-pointer slots (node.rs lines 62–67 and the `InternalNode` definition).
- `library/alloc/src/collections/btree/map.rs` sets the non-root minimum to `node::MIN_LEN_AFTER_SPLIT` and states that every non-leaf node has at least one key and every non-root node at least five keys (map.rs lines 30–38).
- The single-key insertion path in node.rs splits a full node, recursively propagates splits to ancestors, and creates a new root when the old root splits (node.rs around lines 976–1010 and 1098–1120). Thus the conditional worst-case newly allocated node count for one vacant-key insertion in a tree of height h is h+2: one sibling per split level plus a new root if the old root splits.

For h measured as root-to-leaf edge depth (a one-node root leaf has h=0), let M(h) be the minimum keys in a non-root subtree of height h: M(0)=5 and M(h)=5+6×M(h−1), so M(h)=6^(h+1)−1. The root minimum is N_min(0)=1 and, for h≥1, N_min(h)=1+2×M(h−1)=2×6^h−1. The verified ceilings remain: 10M entries → h≤8 / ≤10 new nodes; 1M → h≤7 / ≤9; 100M → h≤9 / ≤11; snapshot-restorable free-list set ≤u32::MAX → h≤11 / ≤13. These are structural bounds only, not byte/Layout or peak-allocation evidence. The node Layout remains target/type dependent and must still be measured by SNP-ALLOC-032.

This source review confirms the pinned occupancy and insertion-bound premises used by §71; it does not close PV-47. No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements were made or run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 79. PV-47 nested candidate-evidence Vec ownership made explicit — 2026-12-30

A further ownership-boundary review of ADR-024 §19 and SNP-ALLOC-036 identified that the 256 B M07 evidence-record row and `decoded_dto_vec_spare_bytes` are only disjoint if the nested `CandidateSnapshot.evidence` backing buffer is transferred into `CandidateState.evidence` without creating a second live evidence-record buffer. The candidate B-tree node Layout separately owns the inline CandidateState and Vec descriptor; the nested Vec backing allocation is not part of that node Layout. SNP-ALLOC-036 now requires allocation-identity evidence for the nested Vec transfer across direct decode, migration, recovery and Store-save output validation, and requires the structural-audit Vec-to-VecDeque backing transfer to be proven alongside SNP-ALLOC-034. If restore copies/reallocates evidence records, its second simultaneously live buffer must be pre-admitted as a distinct phase-specific charge before that implementation can be accepted.

This is a planning/fixture clarification, not evidence that the transfer has been implemented or measured. No Rust source/tests/Cargo/runtime changes; SNP-ALLOC-036 remains proposed/unexecuted; PV-47/PV-50/PV-45 remain open and the Planning Gate remains blocked.


## 80. PV-47 pinned Vec-to-VecDeque ownership-transfer source proof — 2026-12-30

The current M06 learning-event restore path was checked against both NeuralCore source and the exact pinned Rust 1.100.1 standard-library implementation. In `src/plasticity/event_log.rs`, `LearningEventLog::from_snapshot()` validates the snapshot by borrowing `snapshot.events`, then constructs the runtime owner with `events: snapshot.events.into()` (source lines 221–261). The pinned `library/alloc/src/collections/vec_deque/mod.rs` implements `From<Vec<T, A>> for VecDeque<T, A>` by taking the Vec raw parts (pointer, length, capacity and allocator) and constructing the deque RawVec from those same parts; its source documentation explicitly guarantees O(1) conversion without reallocation or additional allocation (around lines 4057–4075). Thus the existing M06 DTO Vec-to-runtime VecDeque conversion has a source-backed same-buffer transfer contract; the pointer/allocator-call recorder in SNP-ALLOC-034 remains necessary to verify the actual compiled path and empty/singleton/capacity cases on both targets.

This source proof does not establish that the future M07 structural-audit restore path or nested candidate-evidence restore has been implemented: those M07 types/paths are not present in current production source. SNP-ALLOC-034 and SNP-ALLOC-036 therefore remain proposed, unexecuted acceptance fixtures for those future paths. The accounting boundary remains: live DTO/event records are charged once, typed-Vec spare capacity is charged under the single `decoded_dto_vec_spare_bytes` term, and a transferred backing allocation is not charged a second time as a simultaneously live runtime buffer. Any future copy/reallocation must instead add its real overlapping second buffer to the appropriate phase charge before acceptance. No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements were made or run; PV-47/PV-50/PV-45 remain OPEN and the Planning Gate remains BLOCKED.


## 81. PV-47 pending-event restore DTO/runtime overlap and geometric-growth gap — 2026-12-30

The current production restore path in `src/graph/sparse.rs` (around lines 272–320) consumes `snapshot.pending_events` with a `for record in ...` loop, inserts each event ID into a validation `BTreeSet`, and appends each runtime `ScheduledSynapticEvent` through `pending.entry(delivery_step).or_default().push(...)`. The consuming iterator owns the DTO Vec allocation for the duration of the loop; it is not released record-by-record. Consequently, while restoration is in progress, the typed `Vec<PendingEventSnapshot>` backing allocation remains live concurrently with the partially/fully constructed runtime per-delivery-step bucket Vec allocations, pending BTreeMap nodes, and event-ID BTreeSet nodes. The live DTO records and runtime event elements are distinct objects and are covered by the per-event element charge; DTO Vec spare capacity remains in `decoded_dto_vec_spare_bytes`; runtime bucket Vec spare capacity remains in the single `decoded_pending_vec_spare_bytes` term; pending BTreeMap and validation BTreeSet nodes remain in `decoded_btree_node_charge`. None of these terms can be omitted on the assumption that consuming iteration transfers the DTO allocation into runtime buckets: the current code constructs new `ScheduledSynapticEvent` values and does not transfer the DTO backing buffer.

The current `or_default().push()` path uses ordinary Vec growth and therefore does not establish the future exact-capacity contract in SNP-ALLOC-049. The existing fixture correctly requires per-bucket `capacity() == len()` and zero runtime pending-bucket spare bytes for the accepted M07 bounded restore path; until that construction strategy is implemented and instrumented, the proposed `decoded_pending_vec_spare_bytes = 0` outcome is not a property of current source. The current implementation must be treated as an unclosed allocation path, not as evidence that the formula's spare-capacity term is zero.

A future exact-capacity builder must derive each delivery-step group length before allocating that bucket's event buffer, preserve validation and error precedence, and ensure its counting/indexing workspace is itself pre-admitted and included in the correct phase charge. Candidate approaches (for example, a validated monotonic-order pass with run-length grouping, or a separately bounded counting/index structure) are design alternatives only; no approach is accepted here. In particular, do not assume the input DTO records are sorted merely because `SparseGraph::snapshot()` currently emits them sorted: externally supplied/decoded snapshots still require an explicit ordering validation or deterministic grouping rule. If an in-place reorder is considered, its algorithm and any scratch allocation behavior must be pinned and tested. The final implementation must retain coverage for zero, singleton, geometric-growth boundary and large bounded P values; one bucket, balanced buckets, maximum bucket count, mixed sizes and permuted valid input order; and must record the DTO iterator/backing-buffer drop point relative to runtime bucket creation. The DTO Vec buffer, every runtime bucket buffer, BTreeMap node family and event-ID BTreeSet node family must have non-overlapping owner identities and complete lifetime traces.

This is a source audit and planning clarification only. It does not change Rust source/tests/Cargo/runtime, does not execute SNP-ALLOC-049, and does not prove any allocation Layout or measured peak. SNP-ALLOC-049 remains PROPOSED / NOT EXECUTED; PV-47/PV-50/PV-45 remain OPEN and the Planning Gate remains BLOCKED.


## 82. PV-47 Store slot-state lifetime and migration restore multiplicity contradict the proposed phase formulas — 2026-12-30

A direct lifetime audit of the current `src/persistence/store.rs` and `src/persistence/snapshot.rs` found that the proposed ADR-024 §19 phase formulas describe a sequential ownership schedule that the current implementation does not yet follow. This is a source-level discrepancy, not a measured allocation result.

### 82.1 Save retains both inspected slot states through later phases

`save_internal()` binds `let (a, b) = self.inspect_slots()?` and selects the next generation/target from references into those values. It then encodes the caller's source runtime, decodes the newly encoded bytes for validation, hashes/writes/publishes the output, and returns without explicitly dropping `a` or `b`. Rust lexical drop scope therefore keeps both returned `SlotState` values live throughout encode, output validation and publication. Every valid slot retains both its envelope `bytes: Vec<u8>` and `network: Option<RestoredNetwork>`; an invalid slot retains its diagnostic String. Consequently the current save peak can include the retained A/B slot states in addition to the caller source runtime, new output envelope and its validation `RestoredNetwork`. ADR-024 §19 currently takes the maximum of slot-selection and later save phases as if those phases were sequential, so that formula is not justified by the present lifetime schedule.

Required correction before PV-47 closure: after selecting only the required generation/target metadata, explicitly end the slot-state lifetimes before encode begins (and prove the selected metadata is sufficient to preserve the exact recovery/selection semantics). Add an owner-lifetime fixture that keeps two valid slots, one valid plus one invalid slot, and both-invalid controls; assert both slot byte buffers, decoded networks and diagnostic strings are released at the specified boundary. Until then, the actual overlapping slot-state charge must be added to each later phase where the source retains them; it cannot be hidden inside the earlier slot-selection maximum.

### 82.2 Store migration retains slot states and clones the selected envelope

`SnapshotStore::migrate_to_current()` likewise binds `(a, b)`, obtains `active` by reference, clones `active.bytes` into `source_bytes`, and proceeds into codec migration, final validation, hashing and tempfile publication without dropping `a` or `b`. The current path therefore retains the inspected slot states (including their decoded networks and both valid-slot byte buffers where present) while also retaining a separate selected-source byte clone and the migration output. This differs from ADR-024 §19's stated phase order, which requires discarding both inspected slot states and rereading only the selected source slot into one pre-admitted buffer before codec migration. The current source also does not release `source_bytes` before the final generation-patched `decode_with_limits()`; it remains in scope through that validation and publication. The source-envelope hash is computed after final validation, not in a distinct pre-validation hash phase.

Required correction: preserve selection metadata, release both inspected slot states, then obtain exactly one selected-source input buffer under the stated read bound; after migration, compute source and committed digests while both original input and final output are live, release original input, and only then perform final validation of the generation-patched output. Keep the source slot byte-for-byte unchanged and preserve all current recovery/atomic-publication behavior. If a different order is chosen, revise every corresponding phase formula to include the real simultaneous owners. Tests must assert the exact release point and source-slot byte equality on success and every pre-publication failure path.

### 82.3 V1-to-v2 codec edge can hold three restored networks concurrently

In `SnapshotCodec::migrate_to_current()`, each migration-loop iteration first creates `network = decode_with_limits(&migrated_bytes, ...)`. For the v1-to-v2 edge it then calls `migrate_v1_to_v2()`, which independently decodes the same input again, encodes the v2 output from that inner network, and calls `validate_migration_output()`; that helper decodes the newly created v2 output and drops the returned network only at the end of the validation statement. At that validation peak, the outer loop's v1 `network`, the inner v1 `network`, and the v2 output-validation `RestoredNetwork` can all be live simultaneously, alongside the input and output envelope buffers. This is a concrete three-restored-network overlap in the current call structure, not the single decoded-runtime term in the proposed migration formula. The v2-to-v3 edge similarly keeps the loop's decoded v2 network alive while validating the encoded v3 output, producing two concurrent restored networks at that validation point.

Required correction: remove the redundant outer/inner decode for the v1-to-v2 edge and define one explicit ownership schedule per migration edge. The migration implementation must still validate every edge output, preserve schema/generation/state/byte compatibility requirements, and retain error precedence. Record each input/intermediate/output envelope and each decoded runtime owner's allocation identity and drop point. If a duplicate decode is intentionally retained, its full additional fixed, record, string, Vec and B-tree charges must be included in the phase-specific admission formula before it can pass.

### 82.4 Acceptance and disposition

SNP-ALLOC-057 (Store slot-selection and retained-state lifetimes), SNP-ALLOC-058 (Store migration input/output and final-validation order), and SNP-ALLOC-059 (codec migration per-edge decoded-owner multiplicity) must be extended or explicitly cross-referenced to cover these exact current-source paths. Required cases include two valid slots, valid/invalid combinations, v1→v2→v3 and v2→v3 migration, generation-patched final validation, migration errors, and every publication failpoint. Record requested Layout/capacity, owner identity, simultaneous live bytes and exact drop order on Linux and Windows. Update ADR-024 §19 formulas only after the implementation schedule is chosen and verified; do not treat the current proposed formula as proof of current-source compliance.

This is a source audit and planning correction only. No Rust source/tests/Cargo/runtime changes, allocation recorder, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 83. PV-47 current snapshot writers allocate separate payload and envelope Vec buffers — 2026-12-30

The current `src/persistence/snapshot.rs` writer path was checked directly. All three schema writers (legacy v1 `encode_with_limits()`, v2 `encode_v2_with_limits()`, and current v3 `encode_current_with_plasticity_and_limits()`) serialize through `encode_envelope()`; the v1 writer has the same buffer pattern in its own inline writer block. `encode_envelope()` first creates `BoundedVecWriter::new(limits.max_payload_bytes)`, serializes into its owned `bytes: Vec<u8>`, moves that Vec out as `payload_bytes`, computes its digest, and then allocates a second `Vec<u8>` with capacity `HEADER_LEN + payload_bytes.len()` and copies the full payload into it. The payload Vec remains live until the function returns, so the payload backing allocation and final envelope backing allocation coexist during the copy. The v1 inline writer likewise retains `payload_bytes` while allocating/copying into its final envelope Vec.

This is incompatible with ADR-024 §19's explicit single-buffer envelope-writer requirement, which exists because a 512 MiB payload buffer plus a second 512 MiB final envelope buffer would violate the proposed 1 GiB aggregate ceiling once fixed reserve and other live owners are included. The current bounded writer only bounds payload length; it does not make the envelope construction single-buffer and does not prove the aggregate peak. The same issue affects direct v1/v2/v3 encoding and the migration edges that call those writers. In v1→v2 migration, the source input envelope, v2 payload Vec and v2 final envelope Vec can coexist with decoded runtime owners; in v2→v3, the v3 payload and final envelope similarly coexist with the prior input and decoded runtime state.

Required correction: implement one final envelope Vec with checked capacity and reserve/header layout, serialize the JSON payload directly into its post-header region through a bounded writer that cannot grow/reallocate the envelope, hash that in-place payload slice, then fill the header. Apply the same audited primitive to every existing schema writer and future v4 writer; do not patch only the new schema. Preserve exact v1/v2/v3 bytes, schema-specific field ordering, checksums, error precedence and payload-limit behavior. SNP-ALLOC-050 must record allocation identities, requested Layout/capacity, copy absence, reallocation absence, and live/drop timeline for empty, small, near-64-KiB, growth-boundary and maximum-admitted payload cases on Linux and Windows. Until then, the proposed encode/migration working-set formulas cannot be treated as current-source evidence.

This is a source audit and planning clarification only. No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or allocation measurements were made or run. PV-47/PV-50/PV-45 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.



## 84. PV-47 migration decode-call multiplicity exceeds the canonical edge schedule — 2026-12-30

A call-site count of the current `SnapshotCodec::migrate_to_current()`, `migrate_v1_to_v2()` and `validate_migration_output()` was compared with the existing SNP-ALLOC-058 migration oracle. The discrepancy is larger than the simultaneous-owner overlap already recorded in §82: current migration also performs repeated full decodes sequentially, increasing CPU work and creating extra allocation phases that the canonical fixture explicitly forbids.

For a v1→v2→v3 migration, the current codec call graph performs seven full `decode_with_limits()` operations:

1. Initial source validation in `migrate_to_current()` before path resolution.
2. Outer-loop v1 decode into `network` for the v1→v2 step.
3. Inner v1 decode inside `migrate_v1_to_v2()`.
4. V2 output validation inside `migrate_v1_to_v2()`.
5. A second v2 output validation in the outer loop after the helper returns.
6. Outer-loop v2 decode into `network` for the v2→v3 step.
7. Final v3 output validation in the outer loop.

For a v2→v3 migration, the current codec call graph performs three full decodes: initial source validation, outer-loop v2 decode for the migration edge, and v3 output validation. The Store's generation-patched final validation is a separate additional decode in the Store path, not part of the codec call count above.

The canonical SNP-ALLOC-058 oracle requires one source-schema decode for each migration edge and one final decode after generation patching at Store level, with no preliminary duplicate decode, nested helper decode or duplicate intermediate-output decode. The current codec-level v1→v2→v3 path therefore decodes v1 three times and v2 twice before the Store's generation-patched final validation; v2→v3 decodes v2 twice before its v3 output validation. The exact call trace should be pinned by a test-only decode counter rather than inferred from aggregate allocations.

Required correction: restructure migration so each edge receives exactly one validated source `RestoredNetwork`, emits one output envelope, and validates that edge output exactly once only where the accepted contract requires it; avoid having both helper and caller validate the same output. Resolve whether the initial source validation is the first edge's source decode or a separate operation; the accepted schedule must not decode it twice. Preserve the public migration API's validation guarantees, schema/generation/state compatibility, exact v1/v2/v3 bytes, error precedence and failure behavior. At Store level, separately retain the required generation-patched final validation, but do not repeat the same validation at codec and Store boundaries without an explicit compatibility rationale and charge. Update SNP-ALLOC-058's call-count oracle only if a reviewed API contract requires a different count; otherwise implementation must meet the existing oracle.

The counts above are source-derived. No test counter or runtime instrumentation was executed. No Rust source/tests/Cargo/runtime changes were made. PV-47/PV-50/PV-45 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 85. PV-47 normal Store load retains both decoded slot graphs until return — 2026-12-30

A focused audit of `SnapshotStore::load()` found an additional recovery-path lifetime not explicitly described in §82. The method calls `inspect_slots()`, which reads and decodes both slots into `SlotState` values, then selects the active slot and takes only that slot's `RestoredNetwork` out of its `ValidSlot`. The other slot's decoded `RestoredNetwork` remains owned by the local `a` or `b` until the function returns. Both slot envelope byte Vecs also remain live through selection, hashing and construction of `LoadedSnapshot`; the selected envelope bytes are not needed after the digest is computed, but are not explicitly released at that point. Thus the normal successful load path can retain two decoded networks and two envelope buffers while returning one network, even though the returned value needs only the selected restored network, slot metadata, digest and bounded recovery report.

The recovery semantics require care: `select_active()` first rejects either unsupported format/schema, chooses the greater generation, accepts equal generations only when the complete envelope bytes are equal, and reports an invalid peer's diagnostic string when exactly one slot is valid. A sequential inspect/discard implementation therefore cannot simply drop the first decoded slot before retaining enough bounded metadata to preserve generation comparison, equal-generation byte-equality semantics, unsupported-version precedence, and invalid-peer diagnostics. The current implementation also computes the selected envelope digest from the retained selected bytes. Any replacement schedule must preserve that digest and byte-for-byte conflict rule without retaining two decoded graphs.

Required correction and proof: separate bounded slot metadata from decoded runtime ownership; release each slot's decoded graph immediately after extracting the metadata needed for deterministic selection, then reread/decode only the selected winner (or prove an equivalent one-live-RestoredNetwork schedule). Preserve exact equal-generation byte comparison, unsupported-version/error precedence, invalid-peer recovery report and selected-envelope SHA-256. Explicitly release the selected envelope buffer immediately after its final digest/selection use. Extend SNP-ALLOC-012 and SNP-ALLOC-057 with successful load cases for two valid slots (higher A/B), equal-generation identical and conflicting bytes, valid+invalid, valid+missing, unsupported peer, and both missing/invalid. Record envelope/decoded owner identities, peak live bytes and exact drop points on Linux and Windows. This is source-derived; no allocation recorder, test, benchmark or runtime measurement was run.

This is a planning audit only. No Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 86. PV-47 sequential slot selection needs an exact equal-generation comparison path — 2026-12-30

A cross-check of §85 against the canonical allocation fixtures and ADR-024 §19 found that the proposed recovery schedule needs one more explicit algorithmic condition. The current source's `select_active()` compares the complete `Vec<u8>` envelope contents when two valid slots have equal generations. ADR-024 §19 already preserves that byte-for-byte rule and states that unsupported format/schema in either slot is fail-closed before ordinary fallback; slot A's unsupported error wins when both are unsupported. However, SNP-ALLOC-012's summary row only describes distinct-generation valid slots and ordinary invalid fallback, while SNP-ALLOC-058 lists broad both-valid/unsupported cases without explicitly pinning equal-generation identical and conflicting bytes. §85 also incorrectly named SNP-ALLOC-057 as a recovery fixture; SNP-ALLOC-057 is the lock-file open/OS-lock lifetime fixture and is not a slot-selection fixture.

A sequential decode/discard schedule cannot retain only generation/validity metadata and then claim the existing equal-generation semantics are preserved by comparing hashes. A digest match is not proof of complete byte equality. The accepted schedule must therefore specify an exact bounded comparison path: after both slots have been validated sequentially and their compact metadata retained, if both are valid with equal generations, compare their complete envelope contents exactly using bounded chunked reads (or another proven exact, bounded comparison) while the shared Store lock is held; do not use digest equality as a substitute. Different generations need no byte comparison. Unsupported-version precedence must be decided only after both slot statuses are known, in A-then-B order. After selection, reread and decode only the winning slot; compute the selected envelope SHA-256 from that final winner read, then release its envelope buffer as soon as the digest is complete while transferring only the decoded winner into `LoadedSnapshot`. The comparison path must account for both file handles, fixed-size comparison buffers, path scratch and lock lifetime without retaining both decoded graphs or two full envelope Vecs.

Corrected fixture ownership: extend SNP-ALLOC-012 with A/B generation ordering in both directions, equal-generation identical and byte-different envelopes, valid+invalid in both directions, valid+missing, both missing, both invalid, and unsupported format/schema in A/B (including both unsupported to pin A-first precedence). Extend SNP-ALLOC-058 with explicit equal-generation identical/conflicting byte controls and the unsupported-precedence matrix while retaining its diagnostic-allocation assertions. SNP-ALLOC-057 remains exclusively the lock-file/open-handle fixture; it is not a substitute for these recovery cases. Update the §19 recovery formula/wording to include the bounded exact-comparison phase and its owner identities, and prove the one-live-RestoredNetwork invariant plus exact buffer drop points on Linux and Windows. This is a specification clarification; no allocation recorder, test, benchmark or runtime measurement was run.

No Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 87. PV-47 exact equal-generation comparison phase was not yet represented in the aggregate formula — 2026-12-30

The §86 correction required a bounded exact byte comparison for equal-generation slots, but a follow-up read of the actual ADR-024 §19 formula found that the new comparison phase was named in prose without being included in store_slot_selection_working_set_charge. That would leave two simultaneously opened File owners and the comparison buffers outside the explicit phase maximum. The formula now includes store_equal_generation_compare_phase_charge: two target-sized File owner Layouts plus two fixed comparison buffers, each bounded by min(65,536 B, max_envelope_bytes). The common Store handle, path scratch and fixed selection reserve remain added once by the enclosing selection formula. SNP-ALLOC-012 now instruments those exact owners and chunk bounds. The algorithm compares file lengths and then every byte in bounded chunks; digest equality is not used as proof of byte equality.

This is a documentary formula correction only. No allocation recorder, tests, benchmark or runtime measurement was run. No Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## 88. PV-47 comparison rereads inherit the existing no-follow and fixed-read contracts — 2026-12-30

The current Store source still performs path-based symlink_metadata followed by ordinary File::open in inspect_slot(), then allocates a growable Vec and uses read_to_end. ADR-024 §26 and canonical SNP-ALLOC-038/047 already identify these as conformance gaps: the accepted path must atomically open without following the final symlink/reparse component, validate type/length from that same handle, pre-admit an exact-length byte slice, use read_exact, and detect growth with a fixed stack sentinel. The equal-generation exact-comparison phase added in §§86–87 must not introduce a weaker second read path. Its two comparison handles must use SNP-ALLOC-038 no-follow semantics and opened-handle metadata; comparison reads must follow the fixed-length/read-exact and sentinel contract of SNP-ALLOC-047. Short read or detected growth fails closed without an unbudgeted retry. The comparison phase is bounded, but it is not exempt from the established file-identity/read-safety requirements.

Threat-model boundary: ADR-024 §20/23 explicitly says the Store lock coordinates cooperating Store participants and does not prevent arbitrary non-cooperating external modification. The private/stable application-controlled directory and cooperating-writer precondition remains in force. Do not describe the new comparison as defending against hostile same-directory namespace mutation, and do not claim that a shared lock freezes slot pathnames. This audit adds no new fixture ID: SNP-ALLOC-012 owns selection/comparison semantics and owner accounting; SNP-ALLOC-038 owns no-follow/path-replacement behavior; SNP-ALLOC-047 owns fixed-length read/growth detection; SNP-ALLOC-057 owns lock-file identity and cross-process lock cooperation.

This is a specification integration correction only. Current source remains non-conforming to the existing 038/047 requirements; no Rust source/tests/Cargo/runtime changes or tests were run in this turn. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 89. Ordinary slot-read File owner was absent from the recovery charge — 2026-12-30

- ADR-024 §19 charged the full exact-length slot buffer and bounded read/error scratch, and the equal-generation comparison phase separately charged two File owner Layouts. However, the ordinary slot-open/read phase did not explicitly charge the one opened slot File whose lifetime overlaps allocation/filling of that exact-length buffer. The common Store handle term is the SnapshotStore owner, not the per-slot File.
- Added `slot_read_open_phase_charge(slot)`: one target-sized `File` Layout plus the exact opened-handle-length byte-buffer Layout when within the envelope cap; an over-cap opened file has no payload buffer charge. This phase is included in the per-slot maximum for both A and B and therefore also covers the selected-winner reread.
- The accepted lifetime order now explicitly closes the slot File after the fixed read/sentinel check and before decode, so the File does not overlap the decoded RestoredNetwork phase. Opened-handle metadata and the fixed stack sentinel remain within the existing bounded 65,536 B reserve; native kernel handle state is reported separately from Rust requested Layout accounting. No second reserve or duplicated common term is introduced.
- SNP-ALLOC-012 now requires owner-identity/drop instrumentation for ordinary reads, winner reread and comparison separately, including proof that each ordinary-read File closes before decode. SNP-ALLOC-038/047 remain the no-follow and fixed-read contracts; SNP-ALLOC-057 remains lock-file lifetime only.
- Source-derived formula correction only. No recorder, tests, benchmarks, runtime measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 90. Persistent SnapshotLock owner was absent from common Store charge — 2026-12-30

- Source inspection confirms load(), save_internal() and migrate_to_current() bind the result of acquire_lock() to _lock for the full Store operation. acquire_lock() returns SnapshotLock { file }; the guard owns a File and releases the OS lock in Drop.
- ADR-024 §19's common store_handle_live_charge previously included the inline SnapshotStore owner and directory path buffer but omitted the simultaneously live SnapshotLock owner. The per-slot File charge added in §89 is distinct: it covers transient slot-read handles, not the persistent lock-file handle.
- Added max_supported_target(size_of::<SnapshotLock>()) to store_handle_live_charge. This includes the guard's embedded File exactly once; do not add another separate lock File Layout. Kernel handle/lock state remains separately reported from Rust requested Layout accounting, and transient lock-path join/native conversion buffers remain in store_path_scratch_bytes.
- SNP-ALLOC-012 now records the persistent SnapshotLock owner across all Store phases. SNP-ALLOC-057's existing File/SnapshotLock Layout and kernel-state separation is tied explicitly to the common charge and exact-budget admission.
- Source-derived formula correction only. No recorder, tests, benchmarks, runtime measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 91. Slot-read scratch must overlap the live File owner — 2026-12-30

- A second pass over the §89 formula found that `slot_read_open_phase_charge` charged the live slot `File` plus exact buffer, while `slot_read_rejection_working_set_charge` separately charged the exact buffer plus 65,536 B read/error scratch. Taking the maximum of those two terms did not charge the File and scratch simultaneously during a normal in-limit read/sentinel/error path.
- Corrected `slot_read_open_phase_charge` to include the target-sized File Layout, the exact buffer Layout when in limit, and the 65,536 B bounded opened-handle metadata/read/sentinel/error scratch in the same phase. For over-cap opened length, the payload buffer remains zero but File plus bounded metadata/error scratch are charged. The existing rejection term remains a separate max alternative for rejection paths without a simultaneously retained File; it is not added a second time to the open/read phase.
- Updated SNP-ALLOC-012 to instrument the co-live owner set and prove the File closes before decode. This scratch term is not the general Store-selection reserve: it represents the bounded read-phase scratch that coexists with the opened slot handle and exact byte slice. The common Store path and persistent SnapshotLock terms remain separately charged.
- Source/formula audit only. No recorder, tests, benchmarks, runtime measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 92. Store diagnostic-selection and path-scratch owner sets need explicit phase definitions — 2026-12-30

A focused cross-check of ADR-024 §19 against current `src/persistence/store.rs` found two accounting terms whose names existed but whose owner sets were not fully defined. This is a specification precision correction; it does not establish that the current source meets the proposed bounded contract.

### 92.1 Error conversion has two ordered overlap windows, plus retained slot/report states

The current `inspect_slot()` calls `SnapshotCodec::decode_with_limits(&bytes, ...)`; on a non-unsupported error it stores `SlotState::Invalid(error.to_string())`. The already-formatted `SnapshotError` therefore overlaps the Store's second formatted String. Earlier, serde_json parser error ownership overlaps the first codec/preflight message String. The parser error object is dropped before the Store formats the returned SnapshotError; these are two alternative conversion peaks, not one three-String simultaneous peak. This matches ADR-024 §37–§38 and the later decoder provenance audits.

The cross-slot and selection phases add different simultaneous owners:

- If A is invalid, its retained `SlotState::Invalid(String)` remains live while B is read and decoded. If B is also invalid, both independently allocated diagnostic Strings remain live at the final both-invalid selection failure; that path does not clone either reason.
- If one slot is valid and the other invalid, `invalid_reason()` clones the full invalid String while the original remains in the invalid SlotState. The valid slot's envelope Vec and decoded RestoredNetwork remain retained at that point. In `load()`, the cloned reason is moved into the report and the selected RestoredNetwork is subsequently taken; the invalid original and selected slot's remaining state are still alive until their local SlotState owners drop.
- Unsupported format/schema is checked before ordinary valid/invalid fallback and remains a fatal operation error; it must not be folded into the public rejection-report clone term.

ADR-024 §19 now defines `slot_A_retained_state_charge`, the valid/invalid retained-state owner charge, and `store_slot_final_diagnostic_selection_peak` as explicit alternatives. The current-source branches charge two invalid diagnostic buffers for both-invalid, or valid slot state + original invalid diagnostic + cloned report diagnostic for valid/invalid. The accepted private-code path must replace the input-dependent strings with fixed codes and at most one bounded static report String. The parser-to-codec and codec-to-Store windows remain a max, not a sum. The fixed 65,536 B selection reserve cannot absorb an input-proportional parser error; the unbounded wrong-type/unknown-key/unknown-variant diagnostic issue and its required redesign/admission remain open under §§37–§39 and PV-47/PV-50.

### 92.2 Store path scratch is a simultaneous-owner peak, not a per-path maximum

Current path-producing sites were checked directly:

- `slot_path()` and `acquire_lock()` each construct a joined PathBuf while the Store's canonical directory PathBuf remains live.
- `cleanup_stale_temps()` binds `DirEntry::file_name()` as an OsString, then `to_string_lossy()`; for a non-UTF-8 name the owned Cow String coexists with the still-live OsString. The later `entry.path()` PathBuf remains live through symlink_metadata and possible remove_file.
- Save/migration publication keeps the tempfile path representation and a destination slot PathBuf alive across replacement.
- On Windows, `replace_slot()` constructs source_wide and destination_wide UTF-16 Vecs before the synchronous MoveFileExW call, so both backing allocations coexist.
- The pinned tempfile implementation may retain or allocate additional path/name buffers and must be measured rather than assumed allocation-free.

ADR-024 §19 now states that `store_path_scratch_bytes` is the maximum over Store phases of the sum of every simultaneously live transient path/name backing-buffer Layout. The persistent Store directory PathBuf backing is charged once by `store_directory_path_buffer_bytes`; it must not be duplicated in transient scratch. Rust requested Layout bytes remain separate from native OS/kernel path processing and handle state.

### 92.3 Fixture and disposition

SNP-ALLOC-012 now explicitly requires the two-invalid and both valid/invalid selection owner timelines, including original diagnostic plus report clone, and path scratch owner identity/capacity records for cleanup, tempfile publication and Windows replacement. SNP-ALLOC-058/059 retain parser/codec/public API diagnostics and exact public report-string controls; no new fixture ID or duplicate charge is introduced.

Source-derived/documentary only. No allocation recorder, tests, benchmarks, measurements, or Rust source/tests/Cargo/runtime changes were made or run. Current source still uses input-derived diagnostic Strings, clones fallback reasons, path-based slot inspection/open, and ordinary growable read_to_end; it does not satisfy the proposed bounded/no-follow/fixed-read contract. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 93. Persistent Store directory backing charge was referenced but not defined — 2026-12-30

A final symbol-definition pass over ADR-024 §19 found that `store_directory_path_buffer_bytes` was used in `store_handle_live_charge` but had no explicit definition. It now means the requested Layout bytes of the persistent canonical `self.directory` PathBuf backing allocation, using actual retained capacity. The inline PathBuf descriptor is already part of `size_of::<SnapshotStore>()` and must not be charged again. This persistent backing is distinct from transient joined slot/lock/temp paths in `store_path_scratch_bytes`; count the persistent allocation once and only transient allocations in the per-phase path peak.

This closes a formula-definition ambiguity only. It does not provide measured Layout/allocator evidence and does not change the current source. No Rust source/tests/Cargo/runtime changes or tests/benchmarks/measurements. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 94. Store path-scratch terms overlapped and diagnostic clone capacity was misidentified — 2026-12-30

A second formula audit found that the generic `store_path_scratch_bytes` definition included tempfile Builder/name/path allocations, while the tempfile publication formulas separately add `store_tempfile_name_path_scratch_bytes`. This made the same tempfile candidate name/path and retained TempPath backing eligible for double charging. The formula now defines the generic term as the residual common Store paths only: transient slot/lock/destination paths and their slot/lock/replacement syscall conversion buffers. Cleanup enumeration remains solely in `store_directory_enumeration_scratch_bytes`; tempfile Builder randomized name, candidate path, retained TempPath and create-open conversion remain solely in `store_tempfile_name_path_scratch_bytes`; Store-open canonicalize/metadata conversion remains solely in its two open-phase terms. The tempfile formula's existing explicit exclusion of destination/replacement paths is retained. This is a partition correction, not a reduction in the required peak: each allocation must still occur exactly once in its owning phase.

The same review found that the valid/invalid diagnostic formula used the original invalid String capacity for both the original and `invalid_reason()` clone. Pinned Rust 1.100.1 source shows String::clone → Vec::clone → slice::to_vec_in → Vec::with_capacity_in(slice.len()), so the clone's requested Layout is based on UTF-8 byte length, not the original retained capacity. ADR-024 §19 now defines `store_slot_invalid_report_clone_buffer_charge(slot)` separately; the original String remains charged by actual requested capacity/Layout. SNP-ALLOC-059 must confirm the requested Layout and lifetime on both supported targets. Do not infer the original String capacity from its length.

This audit also rechecked the pinned tempfile 3.27.0 `create_helper`: its base path is already canonical/absolute for SnapshotStore, so the current working-directory fallback is not taken; each retry's candidate PathBuf is passed by value to the create closure and dropped before the next retry after AlreadyExists. Candidate name/path and retained TempPath ownership remain in the tempfile-specific term, while destination/replacement path ownership remains in the generic residual term.

Source-derived/documentary only. No recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes were run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 95. SnapshotLock owner was assigned to both Store-handle and fixed bookkeeping charges — 2026-12-30

ADR-024 §19 correctly defines `store_handle_live_charge` as the inline `SnapshotStore` Layout + inline `SnapshotLock` Layout (including its File) + persistent directory PathBuf backing. However, later publication and lock-file prose also said that the 65,536 B fixed bookkeeping reserve included the `SnapshotLock`/File inline owner. That would charge the same owner twice and contradict the common Store-handle formula. The migration codec phase similarly used the ambiguous phrase "path/lock bookkeeping".

Corrected the prose so the owner has one allocation category: the `SnapshotLock`/File inline Layout is charged only by `store_handle_live_charge`, which is included once in each Store phase. The 65,536 B reserves cover bounded stack metadata/error bookkeeping and the relevant phase-specific inline owners (such as tempfile wrapper/Builder state), but not the SnapshotLock owner. The lock's kernel handle/OS lock state remains separately reported, outside Rust requested Layout bytes. The lock-path PathBuf and native syscall conversion remain in the residual `store_path_scratch_bytes` term.

This was a source-to-formula ownership reconciliation; no new additive charge was introduced. SNP-ALLOC-056/057 must assert one SnapshotLock owner identity/Layout throughout each operation and verify it appears once in the aggregate budget. No recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes were run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 96. Store operation phase maxima and fixed-reserve ownership cross-check — 2026-12-30

A complete pass compared ADR-024 §19's Store phase formulas with the current `src/persistence/store.rs` call/lifetime structure and the exclusive path-owner definitions. No additional duplicate byte term was found in the proposed formulas after §94–§95:

- Cleanup is a distinct sequential phase: `store_cleanup_working_set_charge` owns the persistent Store/lock owner, cleanup enumeration scratch and bounded cleanup metadata. Its enumeration-owned names/paths are excluded from generic `store_path_scratch_bytes`, so cleanup does not add that generic term a second time.
- Slot selection takes a `max` of the per-slot read/decode/rejection alternatives, retained-A plus B-inspection overlap, final diagnostic-selection peak and equal-generation comparison peak. The common Store/lock owner, residual path scratch and bounded selection reserve are added once outside that `max`. The opened slot File + exact buffer + read scratch is a single co-live read term; comparison File/buffer owners are separate because they belong to a different alternative phase.
- Save encode and save validation are separate peaks. Validation includes caller-owned source runtime, one encoded output buffer, decoded output owners/collections and its decode reserve, plus the separate bounded selection metadata that remains live. The save tempfile phase uses the same source/output owners but replaces decode owners with tempfile-specific path scratch and wrapper bookkeeping. The 65,536 B tempfile reserve excludes the SnapshotLock/File already charged by `store_handle_live_charge`.
- Migration codec-edge, input/output hash, final-output validation and tempfile publication are separate peaks. The hash phase owns original input + final output; final validation owns final output + decoded output state after the input is released; publication owns only final output plus tempfile/path/wrapper owners. The migration tempfile reserve likewise excludes SnapshotLock/File. The aggregate save/migration formulas use `max(...)`, not a sum of sequential phases.
- The two 65,536 B terms in save/migration final validation are not duplicate copies of one reserve: one is the decoder/schema-root fixed reserve, the other is the separately retained bounded Store selection/report metadata reserve. The tempfile 65,536 B reserve is phase-specific wrapper/Builder/error bookkeeping and does not own the persistent lock or path buffers.

Source comparison also confirms that the present `save_internal()` and `migrate_to_current()` still retain the current `inspect_slots()` states beyond the proposed sequential-selection boundary; migration additionally clones `active.bytes` and retains that source buffer through final validation. Thus the formula is an accepted-path planning contract, not a claim that current source lifetimes already conform. `cleanup_stale_temps()` is streaming over one `DirEntry` at a time, with its per-entry OsString/lossy-name/path overlap owned by the dedicated enumeration term. The audit did not find a reason to add another common fixed reserve or another copy of path/lock/tempfile owners.

SNP-ALLOC-012 must retain the selection/read/diagnostic owner timeline; SNP-ALLOC-055 owns cleanup enumeration allocations; SNP-ALLOC-056 owns tempfile Builder/name/path and publication wrapper allocations; SNP-ALLOC-057 owns persistent lock identity/cooperation. These are distinct fixture responsibilities, not additive charge terms. This pass is source-derived/documentary only: no allocation recorder, tests, benchmarks or measurements were run, and no Rust source/tests/Cargo/runtime changes were made. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 97. Store-open canonicalize and metadata scratch are sequential, not additive — 2026-12-30

A phase-lifetime review of ADR-024 §27 found that the Store-open formula added \`store_open_path_scratch_bytes\` and \`store_open_metadata_path_scratch_bytes\` even though they describe two sequential calls. \`fs::canonicalize()\`'s internal native/Rust scratch is released before it returns; only the returned canonical PathBuf remains live when the following \`fs::metadata(&directory)\` performs its separate native-path conversion. The returned PathBuf backing and inline Store owner are common retained owners across the two phases, but the two transient scratch peaks do not overlap.

Corrected \`store_open_working_set_charge\` to \`store_handle_live_charge + max(store_open_path_scratch_bytes, store_open_metadata_path_scratch_bytes) + 65,536 B\`. Both scratch terms exclude the retained canonical PathBuf backing, which is included once in \`store_handle_live_charge\`. The fixed metadata/error reserve remains additive because its bounded metadata/error bookkeeping belongs to the construction phase and is not a substitute for either path-length-dependent scratch term. Exact-budget admission still must happen before canonicalize, and the cross-target canonicalization native/Rust allocator proof remains required.

Synchronized ADR-024 §27, SNP-ALLOC-051 and SNP-ALLOC-053, and the benchmark specification. This reduces only the overcount caused by summing sequential scratch peaks; it does not remove any live allocation from either individual phase. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; no allocation recorder, tests, benchmarks or measurements were run and no Rust source/tests/Cargo/runtime changes were made. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 98. Store-open resolved-path ceiling is still unspecified and unenforced — 2026-12-30

A follow-up check searched the current Store implementation, Cargo configuration and ADR/fixture path requirements for a concrete supported resolved-path ceiling. SnapshotStore::open() currently validates limits, calls fs::canonicalize(directory), calls fs::metadata(&directory), and retains the returned PathBuf; it has no path-length preflight or explicit rejection of a path outside a documented ceiling. The repository's Windows publication contract discusses MAX_PATH/extended-length behavior, and §27 refers to the selected Windows long-path mode, but neither the source nor the current Store-open contract pins one concrete supported mode and resolved-path maximum for each target.

This leaves a necessary input to SNP-ALLOC-051/052/053 undefined. A bound based only on caller input length is invalid because canonicalization can resolve symlinks/junctions to a longer path. A generic PATH_MAX/MAX_PATH constant must not be substituted without proving it matches the actual supported OS/runtime/API path model and the selected Windows long-path configuration. The accepted contract must explicitly specify, per supported target/runtime, the maximum canonical resolved path representation (bytes on Unix; UTF-16 code units and accepted prefix/mode on Windows), component constraints, and whether the path is rejected before canonicalize or whether a bounded resolver can prove the resolved result. It must also show that the same path mode is accepted by later lock, tempfile and replacement APIs; Store-open success must not defer a path-limit failure until save/migration publication.

SNP-ALLOC-051 must include exact-limit acceptance and limit+1 rejection controls that prove rejection occurs before canonicalize/metadata/Store construction, plus symlink/junction cases where a short input resolves beyond the ceiling. SNP-ALLOC-052 must use the exact selected runtime/allocator implementation and demonstrate that its scratch bound follows from this same resolved-path ceiling. SNP-ALLOC-053 must exercise metadata conversion using canonical outputs at the ceiling and relevant Windows verbatim/non-verbatim branches. Until the target-specific resolved-path ceilings and Windows long-path mode are selected and enforced, the Store-open scratch terms cannot be converted into an enforceable pre-admission bound. This is an unresolved planning blocker, not a claim that a particular numeric limit is safe. No Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or measurements were made or run. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 99. CI Windows path-mode and allocator-domain evidence boundary — 2026-12-30

The current branch's actual CI configuration was inspected, rather than inferring path behavior from the runner labels:

- `.github/workflows/rust-ci.yml` blob `a71cd9aaaf6b6df2149834bb6f9493f3c57d2355` defines exactly two Rust quality targets: `ubuntu-24.04 / x86_64-unknown-linux-gnu` and `windows-2025 / x86_64-pc-windows-msvc`. It verifies Rust 1.100.1 and runs compile, Clippy, tests, docs, build, examples and benchmark smoke operations.
- The Rust workflow contains no Windows setup/assertion for the process manifest's long-path-aware state or the effective Windows `LongPathsEnabled` policy, and it does not record either value or test both path-mode branches. A `windows-2025` runner label is therefore not proof of the selected long-path contract. The repository has no `.cargo/config.toml`; in any case Cargo/Git path settings must not be treated as the Rust process's Windows API path-mode guarantee. `docs/BUILDING_AND_TESTING.md` lists the two CI targets but does not add a path-mode guarantee.
- `Cargo.toml` blob `b76a6146d6ee9ded2c34f8a9265783432d42681c` pins `windows-sys = 0.61.2` for Windows filesystem APIs. It does not select a canonical-path ceiling or process long-path mode. The current `SnapshotStore::open()` source still calls `fs::canonicalize(directory)` and then `fs::metadata(&directory)` without a resolved-path preflight/ceiling. This confirms §98; it does not supply the missing numeric bound.
- The recorder design in §64 explicitly delegates Rust allocation calls to `std::alloc::System` and observes Rust `GlobalAlloc` requests only. It does not observe native C allocator requests or kernel/native buffers. ADR-024 §27 and SNP-ALLOC-052 correctly require a separate native allocator domain for Unix `realpath(path, NULL)`; the ordinary CI workflows do not run that recorder or emit its required artifacts.

**Required closure evidence.** Keep the Windows path ceiling unresolved until CI or a reproducible supported-runtime contract explicitly establishes and records: exact Windows OS build; process manifest long-path-awareness; effective long-path policy; canonical path prefix/representation; and compatibility of canonicalize, metadata, lock open, tempfile creation and replacement APIs. If only one mode is supported, reject the other before Store construction and test that rejection. If both are supported, test and budget both branches and select the maximum. Do not use Git `core.longpaths` as a substitute for process/runtime evidence. The selected resolved-path ceiling must still be derived from the canonical result, component limits and symlink/junction resolution behavior, not caller-input length.

For allocator evidence, exact-head green CI proves only that the configured existing jobs passed; it does not establish native canonicalization scratch bounds, requested Layout maxima or the 1 GiB working-set proof. SNP-ALLOC-051/052 must remain unexecuted until the accepted path implementation has an enforceable pre-call bound across both Rust and native allocator domains. The Windows runner configuration check is a documentation/CI-input audit, not an executed Windows runtime probe.

**Disposition.** This is a documentary source/configuration audit. No Rust source/tests/Cargo/runtime changes, CI workflow changes, recorder implementation, tests, benchmarks or allocation measurements were made. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model review only; no independent-verifier claim.


## 100. Windows canonical-path representation across tempfile and replacement APIs — 2026-12-30

The current Store path chain was traced through the pinned dependency, not just the `open()` call:

1. `src/persistence/store.rs` blob `ce54d23756a37ef21e049c3207474144faebe0d9` passes the retained canonical `self.directory` to `tempfile::Builder::tempfile_in()` in save and migration, then converts the temporary file to a `TempPath` and calls NeuralCore's own `replace_slot()`.
2. `Cargo.lock` pins `tempfile 3.27.0` (checksum `32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd`). In the tagged Windows implementation, tempfile's create path uses `OpenOptions::open(path)`; its helper forms the candidate using `base.join(tmpname(...))`. The Windows path conversion helper `to_utf16()` directly calls `encode_wide().chain(NUL)`; cleanup/keep/persist paths call Windows path APIs using those encoded strings. The crate does not establish a repository-specific canonical-path ceiling or select the process long-path mode.
3. NeuralCore's Windows `replace_slot()` independently encodes both temporary and destination paths with `OsStrExt::encode_wide()`, appends NUL and passes them directly to `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)`. This function does not add, strip or normalize a verbatim `\\\\?\\` prefix. Therefore the canonical `PathBuf` representation emitted by `std::fs::canonicalize()` must be proven compatible, unchanged, with tempfile's create/cleanup path and NeuralCore's direct replacement call; no compatibility can be inferred from the fact that each individual API compiles.

**Required closure evidence.** SNP-ALLOC-051/056 must run an end-to-end Windows boundary fixture at the proposed maximum canonical directory path and one unit beyond it. Capture the exact UTF-16 representation (including prefix), then exercise Store open/metadata, lock open, tempfile candidate creation, file close/TempPath cleanup, and the direct `MoveFileExW` replacement path. Verify the final slot is loadable and that temporary files are cleaned on both success and injected failure. Include multibyte path components and a canonicalized junction case. If a prefix transformation is required for one API, specify exactly where it occurs, charge its additional buffer overlap, and prove that the transformed path still names the same directory/object; do not silently normalize or strip a prefix. The supported ceiling must be the minimum compatible limit across the complete API chain, not a canonicalize-only limit.

The upstream dependency source inspected was the `tempfile` v3.27.0 tag (`src/util.rs`, `src/file/imp/windows.rs` and `src/file/mod.rs`); the source references are pinned by the Cargo.lock version/checksum above. This is a source-level path-representation audit only; no Windows runtime probe, test, benchmark, allocation recorder or path-boundary measurement was executed. No Rust source/tests/Cargo/runtime changes were made. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 101. Pinned Rust canonicalization source and runtime-evidence boundary — 2026-12-30

The exact Rust 1.100.1 standard-library implementation was re-read against the Store-open formula and SNP-ALLOC-051/052/053. This confirms the allocator-domain overlap already required by ADR-024 §27, and exposes one CI evidence gap that must not be mistaken for a numeric path bound:

- Unix `std::fs::canonicalize` routes through `sys/fs/unix.rs::canonicalize`, which calls `libc::realpath(path, null_mut())`. After the native call returns, Rust copies the returned C string into a Rust `Vec<u8>` with `to_vec()` and only then calls `libc::free`. The native realpath buffer and Rust output Vec are therefore simultaneously live during the copy. The resulting Vec is moved into the returned PathBuf/OsString; its backing is retained and charged once through `store_handle_live_charge`. A Rust GlobalAlloc-only recorder cannot observe or prove the native realpath allocation's upper bound.
- Windows `std::fs::canonicalize` opens the path with backup-semantics and resolves it through `GetFinalPathNameByHandleW` in `get_path_canonical`. Rust 1.100.1 `fill_utf16_buf` begins with a 512-element stack buffer, spills to a `Vec<MaybeUninit<u16>>` when needed, and invokes the output-conversion closure while that heap buffer is still live. The output `OsString::from_wide` allocation overlaps that heap buffer. The fallback path uses `VOLUME_NAME_NT`, a separate fixed `MAX_PATH` stack buffer for drive lookup, and constructs a verbatim drive-root result. These exact branches are already required by SNP-ALLOC-052; no runtime observation has yet been executed.
- The Rust CI workflow blob for this audit pins toolchain version `1.100.1` and host targets `x86_64-unknown-linux-gnu` on `ubuntu-24.04` and `x86_64-pc-windows-msvc` on `windows-2025`. It does not record `ldd --version`, libc identity/build, runner kernel build, or Windows long-path manifest/policy state. The runner labels are hosted-image selectors, not a pinned libc/OS ABI contract. Thus the existing CI target matrix does not identify which libc implementation/version must be used to bound `realpath(NULL)`, nor prove that the supported production runtime set is limited to the runner image.

**Required closure.** Before any numeric Store-open path ceiling or `store_open_path_scratch_bytes` can be accepted, choose and document one of: (A) a deliberately narrow runtime support contract with exact libc family/version and OS/runtime constraints, captured and asserted in CI; or (B) a bounded path-resolution implementation that does not rely on an unbounded native `realpath(NULL)` allocation. If multiple libc implementations remain supported, SNP-ALLOC-052 must establish an enforceable upper bound for each and select the maximum; measuring only Ubuntu CI's libc is insufficient. On Windows, add a reproducible runtime probe for the actual canonical path prefix and `fill_utf16_buf` spill/fallback behavior, plus the process long-path state and end-to-end API compatibility required by §§99–100. The exact-boundary admission check must run before the first native or Rust path-resolution allocation; a recorder that only reports the observed peak afterwards is not a preflight mechanism.

**Disposition.** Existing ADR-024 §27 and SNP-ALLOC-051/052/053 already specify the core overlap model; this audit confirms it against the pinned standard-library source and adds the missing libc/runtime identity evidence requirement. No numeric ceiling is inferred. No Rust source/tests/Cargo/runtime or CI workflow changes, recorder, tests, benchmarks or measurements were made. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model review only; no independent-verifier claim.


## 102. Linux GNU realpath(NULL) source model and Rust input conversion — corrected

Rust 1.100.1 library/std/src/sys/fs/unix.rs::canonicalize() calls libc::realpath(path, NULL), then copies the returned C string into a Rust Vec<u8> and frees the native result only after the copy. Before that call, run_path_with_cstr() uses a fixed 384-byte stack workspace for encoded inputs shorter than 384 bytes; inputs at or above 384 bytes allocate a Rust CString that remains live throughout the resolver call.

A line-by-line check of the pinned glibc 2.39 stdlib/canonicalize.c corrects the earlier audit model. That version does not use the later scratch_buffer trio (rname, extra, link), and it does not return a final strdup for realpath(path, NULL). Its actual ownership is:
- rpath: when resolved == NULL, initially malloc(path_max); it may grow through realloc() as components are appended. This same allocation is returned as the native canonical result. A moving realloc may temporarily keep old and new requested allocations live.
- Per-symlink buf: __alloca(path_max) is executed inside the symlink loop before the num_links limit check. Therefore the K+1th symlink attempt also allocates its stack buffer before the function rejects it.
- extra_buf: a single __alloca(path_max) buffer is created on the first successfully read symlink and reused for the unresolved suffix plus target. It is not a growable heap scratch buffer.
- num_links: the libc counter rejects when it exceeds __eloop_threshold(). This bounds the number of per-symlink stack-buffer allocations, not a set of three heap scratch buffers.

The glibc 2.39 source sets path_max from compile-time PATH_MAX when defined (otherwise pathconf, with a fallback), uses it for the initial rpath allocation and symlink buffers, and checks n + len against it when combining a readlink result with the unresolved suffix. When resolved == NULL, the rpath buffer can be enlarged; the non-NULL-output branch instead returns ENAMETOOLONG when its caller buffer would be exceeded. Thus it is incorrect to say that the null-output branch performs a final strdup, or that all PATH_MAX checks disappear in that branch. The exact maximum rpath request still needs to be derived against component-by-component kernel lookups and the selected filesystem/runtime contract.

The successful realpath(path, NULL) return is the rpath allocation itself. Rust then allocates the output Vec while that native allocation remains live and frees rpath only after the copy. The per-link and extra alloca storage has ended when realpath returns, so it is a separate peak from the native-result/Rust-Vec overlap. A Rust GlobalAlloc recorder cannot observe libc malloc/realloc, and a C allocator hook cannot by itself measure native stack consumption.

**Required closure.** SNP-ALLOC-051/052 must account separately for (1) Rust input CString lifetime, (2) glibc rpath malloc/realloc requested sizes and moving-realloc overlap, (3) per-link and extra native stack allocation, including the K+1th pre-check buffer, (4) native-result/Rust-Vec overlap, and (5) returned PathBuf backing storage. Pin the exact libc/runtime build and prove the actual PATH_MAX, effective K and compiler/runtime stack behavior. Filesystem readlink-target bounds remain relevant to canonicalization correctness and truncation behavior; they are not a bound on a growable glibc link heap buffer in 2.39 because that heap buffer does not exist in this version. Do not carry forward the previous 417,792-byte scratch candidate or the three-scratch-buffer model.

## 103. glibc 2.39 symlink-count bound applies to native stack usage — corrected

The earlier §103 derivation of 262,144-byte extra, 8,192-byte link, 16,384-byte rname, and a 417,792-byte simultaneous heap-scratch peak is invalid for glibc 2.39 and is withdrawn. Those sizes describe a different, later scratch_buffer implementation, not the pinned 2.39 source.

In glibc 2.39, realpath_stk() maintains num_links and rejects when the count exceeds __eloop_threshold(). The generic threshold is the maximum of the reported _SC_SYMLOOP_MAX (or the POSIX fallback) and MIN_ELOOP_THRESHOLD=40; upstream's March 2025 Linux cross-check states the Linux result is 40. For this source version, K therefore controls a repeated __alloca(path_max) inside the symlink loop. Because that allocation occurs before the increment-and-reject check, up to K+1 per-link stack buffers may be allocated, plus the one extra_buf stack allocation after a successful first readlink. On a build where path_max=4096 and K=40, the source-level candidate for these two stack owners is (K+2) × path_max = 172,032 bytes, excluding the ordinary function frame, alignment, compiler-generated spills and call-chain stack. This is not an accepted stack budget until the exact build and generated code/runtime behavior are verified.

The heap side is different: rpath begins with malloc(path_max) and may be enlarged by realloc(); it is also the native result returned to Rust, not a separate final duplicate. Its maximum requested capacity and any old/new moving-realloc overlap must be derived from the exact source, path-component progression and kernel pathname lookup behavior. After the native function returns, Rust's output Vec is allocated while the returned rpath remains live; this is the native-result/Rust-output peak, separate from the native stack allocations that ended at function return.

The generic __eloop_threshold() source-history result remains relevant to the count K, but it now supports a stack-allocation-count premise rather than the withdrawn heap-scratch formula. The previous §104 procfs/FUSE target-length source checks remain relevant to proving that canonicalization does not silently accept a truncated readlink target or otherwise misresolve a special filesystem path; they do not establish a growable link scratch allocation bound for glibc 2.39.

**Required closure.** Keep PV-47 blocked until SNP-ALLOC-051/052 prove: exact libc build and path_max; K and the K+1 rejection path; stack high-water or compiler-level evidence for repeated alloca; exact rpath malloc/realloc request sizes and moving-realloc overlap; no incorrect resolution on overlong/special readlink targets; Rust input CString pre-admission; and native-result/Rust-Vec overlap. The previous 417,792-byte figure must not be used in any budget, benchmark target or acceptance calculation.

## 104. Linux procfs and FUSE readlink-target source bounds — 2026-12-31

The §103 special-filesystem uncertainty can now be narrowed for two important Linux implementations; it is not correct to describe procfs and FUSE as wholly unexamined. The Linux v6.8 procfs do_proc_readlink() allocates a PATH_MAX temporary, calls d_path(..., PATH_MAX), and copies at most the resulting pathname length. Since PATH_MAX includes the terminating NUL, the exposed readlink payload is at most 4095 bytes on the selected Linux pathname model. This covers textual readlink() results for procfs PID links such as /proc/<pid>/fd/*. When the kernel itself follows a procfs magic link through ->get_link(), procfs uses nd_jump_link() to jump to the referenced path rather than returning an arbitrarily long string to VFS. The glibc realpath() code path audited in §103 uses readlink() and therefore observes the bounded textual procfs representation.

The Linux v6.8 FUSE fuse_readlink_page() allocates one base page, sets the FUSE_READLINK response capacity to PAGE_SIZE - 1, rejects a response >= PAGE_SIZE, and appends NUL at the returned offset. The non-cached fuse_get_link() path uses that page; the cached path uses page_get_link() over the same readlink-page fill path. On the CI target architecture x86_64, the kernel base page is 4096 bytes, so this implementation exposes at most 4095 target bytes. This conclusion is architecture/configuration-specific: it must not be generalized to a kernel with a larger PAGE_SIZE or a different FUSE implementation without pinning and checking that build.

These source checks remove procfs and the Linux v6.8 x86_64 FUSE implementation as examples of known over-4095-byte readlink targets. They do not establish a universal Linux VFS readlink-target cap. The VFS delegates link content to filesystem ->get_link()/readlink implementations; the two examined implementations impose their own bounds. Every other filesystem type that the Store path may traverse (for example NFS, CIFS, overlay/union filesystems, vendor filesystems, or future kernel implementations) still needs a source-level or runtime-enforced bound. The hosted ubuntu-24.04 runner label does not pin the kernel build, page size, or mount topology. Nor does this audit yet prove the effective __eloop_threshold() of the exact Ubuntu glibc binary; the generic glibc 2.39 header still requires the selected build's threshold to be captured/asserted.

**Required closure update.** Keep PV-47 blocked. The allowlist route must enumerate every filesystem type and kernel/runtime configuration permitted in any component of the resolved Store path, including bind mounts and mount crossings; enforce the allowlist before canonicalization, or reject unsupported filesystem types before admitting the path. For procfs and FUSE, the current source evidence may be used only with the matching Linux implementation and x86_64 4 KiB base-page premise recorded in the support contract. Add fixtures for procfs fd links and FUSE readlink at exactly PAGE_SIZE - 1 plus over-limit rejection, as well as rejection of every filesystem type not in the enforced allowlist. Continue to pin/capture libc build and effective K, and verify all scratch growth/realloc peaks against the built runtime. A bounded resolver remains the alternative if such an allowlist cannot be reliably enforced.

**Disposition.** Documentary source audit only: Linux v6.8 fs/proc/base.c, fs/fuse/dir.c, and fs/namei.c, alongside the glibc 2.39 and Rust 1.100.1 sources audited in §§101–103. No runtime mount/filesystem probe, tests, recorder, benchmark or allocation measurement was performed. No Rust source/tests/Cargo/runtime or CI workflow changes. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model review only; no independent-verifier claim.
## 105. glibc Linux ELOOP threshold cross-check against upstream simplification — 2026-12-31

The remaining §103 uncertainty about whether Linux glibc's generic 2.39 threshold could exceed 40 is narrowed by the upstream glibc change that removed eloop-threshold.h in March 2025. Its commit rationale states that on both Linux and Hurd, __eloop_threshold() is always a constant (40 on Linux, 32 on Hurd), and the change replaces the Linux runtime sysconf-based calculation with the Linux constant 40. The patch was checked on x86_64-linux-gnu. This is strong upstream confirmation that the Linux glibc policy is K=40, and that the old generic header's MAX(_SC_SYMLOOP_MAX or POSIX fallback, 40) resolves to 40 on Linux rather than an unbounded/higher value.

This cross-check does not identify the exact Ubuntu 24.04 runner's installed glibc package build or prove that its downstream patch set is byte-for-byte the same as upstream. Keep the CI/runtime identity assertion and effective-threshold probe in SNP-ALLOC-051/052 as a reproducibility guard; however, the source-level K premise is no longer an open conceptual uncertainty for upstream Linux glibc 2.39. The candidate formula may therefore use K=40 when the accepted runtime is explicitly narrowed to the corresponding Linux glibc behavior. This does not close the independent filesystem-target, caller-input/cwd, allocation-capacity, realloc-overlap, or preflight-admission requirements.

**Disposition.** Source-history cross-check only, based on the upstream glibc 2025 change removing eloop-threshold.h and its stated Linux constant 40. No Ubuntu runner runtime probe or binary identity capture was performed. No tests, recorder, benchmark, allocation measurement or source/Cargo/runtime/CI workflow changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.
## 106. Linux directory-FD admission alternative to realpath/readlink budgeting — 2026-12-31

The §103–105 work suggests a simpler Linux design candidate than attempting to enumerate every filesystem readlink() implementation: stop following symlinks when opening the Store directory, retain the resulting directory file descriptor, and perform all later Store namespace operations relative to that descriptor. Linux openat2(2) has RESOLVE_NO_SYMLINKS, which rejects symbolic-link traversal in every path component and implies RESOLVE_NO_MAGICLINKS. Thus neither ordinary symlink target expansion nor procfs-style magic-link jumps are part of the accepted path. This removes the premise that glibc realpath() must expand and buffer arbitrary filesystem-provided link targets; more importantly, the design need not call std::fs::canonicalize()/realpath() at all.

**Candidate admission sequence (Linux only).** Before constructing a CString, reject an input path whose Unix encoded bytes exceed the explicit path-input ceiling (candidate 4095 bytes, including no NUL in the payload). Call openat2() with O_RDONLY|O_DIRECTORY|O_CLOEXEC and RESOLVE_NO_SYMLINKS. The exact syscall wrapper and its own requested allocations must be audited. If openat2 is unavailable (kernel older than 5.6, unsupported syscall, or unsupported resolution flag), fail closed; never fall back to std::fs::canonicalize(), open(), or an unrestricted path resolver. The syscall resolves relative paths from the kernel's current-working-directory object, so the application need not call getcwd() or allocate a cwd string. On success, fstat() the descriptor to confirm it is a directory and fstatfs() it to identify the final Store filesystem; the accepted filesystem-type allowlist remains to be selected based on required file-lock, atomic-replace, and fsync/durability semantics. Retain the directory descriptor for the entire SnapshotStore lifetime (an Arc<File> is a candidate compatible with the current Clone derive, but its allocation/owner charge must be measured and included).

Do not blindly add RESOLVE_NO_XDEV to an absolute-path open rooted at AT_FDCWD: the kernel treats an absolute path as starting at '/', and NO_XDEV would reject ordinary traversal across any mount point, including the mount containing a normal user data directory. If the API is instead changed to accept a trusted pre-opened base directory FD plus a relative path, RESOLVE_BENEATH|RESOLVE_NO_XDEV|RESOLVE_NO_SYMLINKS can enforce containment and forbid mount crossings beneath that base; this is a stricter, more breaking API contract and should be evaluated separately. In the simpler existing-path API candidate, symlinks are rejected but mount crossings during initial resolution are allowed; fstatfs validates the final opened Store directory, and subsequent operations are anchored to its retained descriptor.

**Required follow-on conversion.** Retaining a directory FD alone is insufficient while Store operations still reconstruct pathnames. Current store.rs uses `self.directory.join()` for slot/lock paths, `tempfile::Builder::tempfile_in()` for save/migration, path-based symlink_metadata()/File::open(), fs::read_dir(), fs::remove_file(), and a path-based rename. The candidate must replace these with directory-relative operations: open lock/slot entries with openat()-family calls and O_NOFOLLOW; validate slot type and length from fstat() on the same opened handle; create unique temporary entries with O_CREAT|O_EXCL|O_NOFOLLOW; publish with renameat()/renameat2() relative to the same directory FD; remove with unlinkat(); enumerate cleanup entries using a directory-relative descriptor; and fsync the retained directory FD. The tempfile 3.27.0 path-based Builder/TempPath integration must be replaced or proven to support dirfd-relative operation. The temporary cleanup owner must retain enough directory-FD/name state to unlink safely on Drop. This refactor also closes the existing metadata-then-open final-component race more directly than the current path-based sequence, but every operation and failure/cleanup branch needs its own proof.

**Memory/admission implications.** The Rust input CString remains a bounded caller-path allocation and must be pre-admitted before it is created; unlike realpath(), openat2() does not create a userspace result path or glibc realpath() rpath heap/per-symlink stack workspaces. No getcwd string or canonical PathBuf backing is retained. The directory FD/File owner (and any Arc control block), path-input conversion, temporary basename generation, directory enumeration state, and per-operation file owners still require exact requested-Layout/lifetime accounting. Kernel pathname lookup memory and kernel file/dentry/mount objects are outside the Rust/native userspace requested-Layout total and must be reported separately, not silently treated as zero. `fstatfs()` itself is a syscall and does not make the filesystem's durability semantics automatically acceptable.

**Compatibility and risks.** This design intentionally rejects paths containing any symlink, including benign user-selected symlinked directories; that is a behavioral/API contract change and must be explicit. It requires Linux 5.6+ openat2 support and a safe wrapper/implementation under the repository's unsafe-code policy. The final filesystem allowlist is still open; FUSE/network/overlay filesystems must not be accepted merely because path resolution is bounded. Lock semantics, atomic replacement, directory fsync behavior, cleanup, concurrency, and cross-process coordination must be validated per allowed filesystem. Windows retains a separate path/handle design and its own long-path proof. Do not claim this candidate closes PV-47 until the dirfd conversion is complete and the full operation matrix passes.

**Disposition.** Candidate design audit only, based on current `src/persistence/store.rs` path usage and Linux openat2/path-lookup documentation. No Rust source/tests/Cargo/runtime/CI changes, implementation, runtime probe, tests, recorder, benchmark or allocation measurement. Record as a preferred Linux alternative for the next planning decision, not an accepted architecture. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §107 — dirfd design: lock lifetime, Clone semantics and existing safe-wrapper candidate

A focused source pass of `src/persistence/store.rs` clarifies three important details for §106:

1. `SnapshotStore` currently derives `Clone`, but its stored state is only `directory: PathBuf`, `limits`, and `max_envelope_bytes`. Retaining a Linux directory descriptor can preserve Clone through a shared owner such as `Arc<File>`; the directory descriptor itself is not the per-operation lock.
2. Every `acquire_lock()` call currently opens the lock file anew with `OpenOptions`, then calls `try_lock()` or `try_lock_shared()`. `SnapshotLock` owns that distinct File and explicitly unlocks in Drop. Therefore the dirfd conversion must continue to open the lock basename relative to the retained directory FD for each acquisition, producing a fresh lock-file open description per operation. Do not share one lock-file FD across cloned stores or concurrent operations. Preserve the explicit unlock and test same-process clones plus cross-process contention.
3. Current publication syncs the temporary file, path-renames it over the inactive slot, then opens/syncs the parent directory. A dirfd implementation can preserve the ordering with file sync, `renameat(dirfd, temp_name, dirfd, slot_name)`, then `fsync(dirfd)`; a post-rename directory-sync error remains an uncertain durability result, not a pre-publication failure. Temp cleanup must preserve the RAII guarantee currently provided by `TempPath`, including cleanup on every early return and accurate handling of cleanup failure.

Dependency feasibility: Cargo.lock already contains `rustix 1.1.6` transitively through `tempfile 3.27.0`, while Cargo.toml does not declare rustix directly. The published rustix filesystem API exposes safe-wrapper candidates for `openat`, `openat2`, `fstat`, `fstatfs`, `renameat`/`renameat_with`, and `unlinkat`; its filesystem module also documents raw directory iteration. This is promising because it may avoid introducing handwritten unsafe syscall wrappers, but it is not yet a dependency decision: direct use requires an explicit Cargo.toml dependency/feature declaration, exact 1.1.6 API compatibility verification, Linux target gating, and review against the repository unsafe-code lint. Do not rely on a transitive dependency as an undeclared crate API.

Cleanup enumeration needs special care: a plain duplicated descriptor shares the same open-file-description directory offset. Use an independently opened directory handle relative to the retained dirfd (for example, opening `.` with directory flags) for each enumeration, then enumerate and remove candidates relative to the original dirfd. Verify that the selected safe iterator owns/closes only its enumeration handle and does not invalidate the Store's retained FD.

**Disposition.** §106 remains a preferred but unaccepted Linux candidate. Lock semantics are now source-grounded; rustix is a promising safe-wrapper candidate, not yet approved or pinned. Remaining proof includes exact rustix 1.1.6 API/features, TempPath-equivalent cleanup ownership, independent enumeration offsets, same-process and cross-process lock tests, atomic rename/fsync fault injection, supported filesystem matrix, and memory owner measurement. No source/tests/Cargo/runtime/CI changes. SNP-ALLOC-063 is proposed and unexecuted; PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §108 — rustix 1.1.6 fixed-buffer RawDir closes the cleanup-enumeration allocation gap

The exact upstream rustix v1.1.6 source for `src/fs/raw_dir.rs` was inspected, rather than extrapolating only from latest docs.rs pages.

Verified API facts:
- `RawDir::new(fd, &mut [MaybeUninit<u8>])` accepts a caller-owned byte buffer; its `next()` method returns a borrowed `RawDirEntry` and does not grow the buffer.
- `RawDirEntry::file_name()` returns `&CStr`; file type and inode number are exposed without allocating a filename String.
- The implementation is available under rustix's `fs` feature (the source file is in the filesystem module); unlike `Dir`, it does not require the `alloc` feature.
- The portable docs example explicitly handles `Errno::INVAL` by resizing/restarting with a larger buffer. A bounded Store implementation must not copy that growth strategy: choose a fixed, admitted buffer for the supported filesystem/name-length contract and fail closed on `INVAL` or any iterator error.
- The v1.1.6 RawDir implementation contains internal unsafe parsing of kernel dirent records, but its public construction and iteration interface is safe. This avoids introducing unsafe code in NeuralCore itself; dependency internals still require normal supply-chain/version review.
- rustix's default feature set is `std`; `fs` and `alloc` are separately named features. A direct Linux-target dependency can explicitly request `fs` and avoid enabling `alloc` solely for enumeration. Exact Cargo feature resolution must still be confirmed in a future isolated dependency-only verification, not by editing Cargo now.

Candidate bounded enumeration sequence:
1. Open a fresh directory open-file-description relative to the retained Store dirfd using `openat(dirfd, ".", O_RDONLY|O_DIRECTORY|O_CLOEXEC)`; do not use `dup`.
2. Keep that fresh FD alive and construct `RawDir::new(&enumeration_fd, &mut fixed_buffer)`.
3. Match temp-name prefix/suffix directly against the borrowed CStr bytes; do not create a String or PathBuf per entry.
4. Treat `d_type` only as a hint. Where the contract requires regular-file-only deletion, verify the candidate with a no-follow metadata/open strategy and preserve the private, stable, application-controlled directory precondition; a directory-entry name can be replaced between enumeration and unlink.
5. Remove through `unlinkat(original_store_dirfd, borrowed_name, ...)`; the enumeration FD is dropped independently and never changes the retained Store FD.
6. Any fixed-buffer `INVAL`, malformed/unsupported entry, metadata race, or unlink error must have an explicit fail-closed/cleanup result; do not silently skip an entry that could leave unsafe stale state.

This provides a concrete bounded-memory alternative to `Dir`/read_dir's hidden allocation and makes enumeration owner accounting tractable: one separately opened enumeration FD plus a fixed `MaybeUninit` buffer, with no per-entry filename allocation. It does not yet prove a chosen buffer size or the final-file-type check; those depend on the filesystem/name-length allowlist and exact cleanup contract.

**Disposition.** Stronger rustix candidate: direct pinned dependency with `fs` feature, `openat2` admission, descriptor-relative namespace operations, and fixed-buffer `RawDir` enumeration. Still proposed only. Required next evidence: supported FS maximum component-name bound, selected buffer size and exact-limit/one-over fixture, no-follow candidate verification API, direct dependency feature graph, and complete integration tests. No source/tests/Cargo/runtime/CI changes. SNP-ALLOC-064 is proposed and unexecuted; PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §109 — dirfd temporary-file creation and TempPath replacement

The exact tempfile 3.27.0 documentation/source confirms the current named-tempfile contract: Builder defaults to six random filename characters, permits up to 65,536 collision retries, and reseeds the random filename generator from system randomness after three failed creates when its getrandom feature is enabled. `TempPath` owns a path and its Drop calls path-based `remove_file`; `NamedTempFile::into_temp_path` moves out the TempPath and drops/closes the file handle. The Store currently uses precisely this Builder/tempfile_in/into_temp_path flow. Therefore the Linux dirfd design cannot simply wrap tempfile's TempPath: it must replace both path-based creation and path-based destructor cleanup.

Cargo.lock already resolves `getrandom 0.4.4` transitively through tempfile 3.27.0. Its 0.4 API exposes safe `getrandom::fill(&mut [u8])`, returning an error on entropy-source failure. Candidate Linux design:
- Declare `getrandom = "=0.4.4"` directly under Linux target dependencies if this route is accepted; never import the transitive crate implicitly.
- Generate a fixed-size basename without heap allocation: fill a stack `[u8; 16]` with getrandom, encode as 32 lowercase hex bytes, and place between the existing fixed temp prefix/suffix in a fixed byte array with a trailing NUL. This provides 128 random bits and a bounded name representation.
- Create relative to retained dirfd with `openat(O_CREAT|O_EXCL|O_NOFOLLOW|O_RDWR|O_CLOEXEC, 0o600)`. Retry only `EEXIST` with fresh entropy, under a finite attempt cap; entropy failure or cap exhaustion fails closed. The exact retry cap and whether 128 bits is the desired policy remain decisions, not established requirements.
- Keep a bounded RAII temp-path owner containing the shared directory-FD owner, fixed basename bytes/length, and an armed flag. The writable file handle can be closed after successful file sync to mirror current `into_temp_path` timing. On any pre-publish exit, Drop attempts `unlinkat(dirfd, basename)`; provide an explicit close/cleanup method if a caller must observe cleanup errors.
- On successful renameat, disarm the owner immediately; then directory fsync can report the existing published-but-durability-uncertain outcome without Drop trying to remove the now-published slot. On rename failure, leave it armed so cleanup remains attempted.
- Preserve 0600 permissions and verify effective mode under supported umasks/filesystems. Do not claim destructor cleanup after SIGKILL/power loss; stale-temp cleanup currently runs only on the next successful exclusive save or migration operation, not during Store open or shared load.

This is a candidate implementation contract, not a decision to change Cargo. It keeps filename storage bounded and removes path-based TempPath, but changes the random-name generator/retry policy; that policy needs an explicit security review and tests for entropy failure, collisions, O_EXCL behavior, early-return cleanup, rename success/failure, Drop, explicit cleanup error, and crash leftovers.

**Disposition.** SNP-ALLOC-065 proposed. No Cargo/source/tests/runtime/CI changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §110 — stale-temp cleanup is an exclusive write/migration phase, not Store-open

A complete call-site search of current `src/persistence/store.rs` found exactly two production call sites for `cleanup_stale_temps()`: `migrate_to_current()` and `save()`. Both acquire the exclusive Store lock before cleanup. `load()` acquires a shared lock and does not clean stale temps; `SnapshotStore::open()` canonicalizes/validates the directory and does not clean them either.

Therefore the actual recovery contract is: a temp left by process crash or abrupt termination persists across Store open and load, and is removed on the next successful operation that acquires the exclusive lock and enters save or migration. If the next operation is read-only load, cleanup is deferred. This must be preserved or deliberately changed as a separate policy decision; do not describe it as open-time cleanup.

The dirfd implementation must keep cleanup after exclusive lock acquisition, enumerate through a fresh directory OFD, and never remove another cooperating writer's live temp. Because the exclusive lock serializes cooperating writers, active-temp deletion is prevented for conforming processes; the existing application-controlled/private-directory assumption remains necessary against non-cooperating namespace mutation. Tests must cover open-only, load-only, save, migration, lock-busy, and crash-leftover sequences.

**Disposition.** This corrects §109's timing statement. SNP-ALLOC-066 proposed. No source/tests/Cargo/runtime/CI changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §111 — Linux O_PATH|O_NOFOLLOW provides a no-I/O cleanup type check

A further rustix 1.1.6 API check found `OFlags::PATH`, `OFlags::NOFOLLOW`, and `AtFlags::SYMLINK_NOFOLLOW` in the safe filesystem API. Linux open(2) documents that `O_PATH|O_NOFOLLOW` returns a descriptor referring to the final symlink itself rather than following it; `fstat` is supported on O_PATH descriptors. This gives a safer candidate for classifying cleanup entries than opening them with O_RDONLY|O_NONBLOCK, which can still have undesirable interactions with device nodes.

Candidate cleanup classification:
- For each borrowed RawDir filename, open relative to Store dirfd with `O_PATH|O_NOFOLLOW|O_CLOEXEC`.
- Run fstat on that descriptor and accept only a regular file.
- Close the classification descriptor, then unlinkat the basename relative to Store dirfd.
- ENOENT from an entry disappearing during enumeration can be treated as a benign concurrent disappearance only if the directory-mutation contract explicitly allows it; other errors remain explicit cleanup failures.
- This avoids following a final symlink and avoids opening the contents/device itself. It does not make the final fstat-to-unlink sequence atomic: a non-cooperating actor with write access to the Store directory could replace the basename between those operations. The design therefore still requires a private/stable app-controlled directory and cooperating-writer lock discipline. Do not claim protection against a hostile directory writer.

For slot reads, the correct pattern remains openat with `O_RDONLY|O_NOFOLLOW|O_CLOEXEC`, followed by fstat on the same returned descriptor to validate regular-file type and length before bounded reading. A separate statat/symlink_metadata then open sequence is not equivalent because it reintroduces a name race.

**Disposition.** This closes the API-selection question for a no-follow cleanup type check, not the namespace race against non-cooperating writers. SNP-ALLOC-067 proposed. No source/tests/Cargo/runtime/CI changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §112 — SnapshotStore source-level lifecycle correction for directory-FD design

A direct source recheck of `src/persistence/store.rs` establishes the exact current lifecycle. `SnapshotStore` derives `Clone` and stores a `PathBuf`, `SnapshotLimits`, and `max_envelope_bytes`; cloning duplicates the path buffer and scalar/configuration fields, not an open directory descriptor. `acquire_lock()` constructs the lock path and opens a fresh lock `File` for each operation, then calls `try_lock()` or `try_lock_shared()`. `SnapshotLock::drop()` explicitly calls `unlock()`. A future retained directory FD may be shared by clones, but each lock acquisition must still open its own lock-file handle and preserve explicit unlock semantics.

The cleanup trigger is narrower than Store open or load: `save_internal()` and `migrate_to_current()` acquire the exclusive lock and then call `cleanup_stale_temps()`. `load()` does not call cleanup. Cleanup currently uses `read_dir`, `entry.path`, `symlink_metadata`, and `remove_file`; the type-check/unlink name interval is raceable by non-cooperating directory writers. A descriptor-relative replacement must preserve exclusive-lock ordering and must not claim race freedom beyond the private/stable application-controlled directory contract.

Both save and migration use `tempfile::Builder::tempfile_in(&self.directory)`, write and sync the temporary file, then publish via `replace_slot`. Linux `replace_slot` calls path-based `fs::rename` and subsequently opens the destination parent path and `sync_all()`s it. A directory-FD implementation must keep temp creation, publication, cleanup, and parent-directory sync relative to the same retained directory object; it must preserve the existing distinction between pre-publication failure and post-publication durability uncertainty. `TempPath`/temporary-file Drop behavior must be explicitly replaced or proven equivalent.

This section is a source audit and a required compatibility checklist, not an accepted implementation design. No source/tests/Cargo/runtime/CI changes. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §113 — `fstatfs` type alone cannot establish Store durability or lock semantics

Linux kernel documentation for OverlayFS explicitly distinguishes `fsync=auto`, `fsync=strict`, and `fsync=volatile`. In volatile mode sync calls are omitted and the mount is not guaranteed to survive a crash. In auto mode, OverlayFS does not explicitly sync copied-up directories or metadata-only copy-up; strict mode has stronger directory-sync behavior. Therefore an `fstatfs()` result identifying OverlayFS cannot establish the active durability mode, and accepting OverlayFS solely by filesystem magic would be unsafe. A Store policy must reject OverlayFS unless it can reliably establish the mount's effective options and validate the required durability semantics; a conservative initial policy is to reject it.

The Linux `flock(2)` documentation also records filesystem-dependent network semantics: NFS clients emulate flock using whole-file fcntl byte-range locks on supported configurations, while SMB behavior changes across kernel versions (not propagated before Linux 5.5; emulated as byte-range locks since 5.5, with mandatory-locking side effects). Consequently, a successful local `try_lock()` call is not sufficient proof that the Store's cross-process and cross-host lock contract holds on NFS/SMB. These should be rejected by the initial supported-filesystem policy unless their exact server/client/mount contract is separately tested and documented.

Admission implications:
- `fstatfs()` is useful to reject known unsupported filesystem types, but is not a complete mount-policy or durability proof.
- The initial Linux supported set should be intentionally narrow and limited to specifically validated local filesystems; do not claim a generic local/network distinction solely from filesystem magic.
- Explicitly reject overlayfs, NFS, CIFS/SMB, FUSE and unknown filesystem types in the initial candidate policy. This is a proposed compatibility restriction, not an accepted product decision.
- Even for candidate local filesystems (e.g. ext4/XFS/Btrfs), require documented kernel/runtime coverage and crash/power-loss-oriented integration evidence for file fsync, same-directory atomic rename, and directory fsync. A successful syscall in a normal test is not a crash-durability proof.
- Capture mount namespace and mount options for reproducibility. If reliable option admission cannot be done without an unbounded or racy parser, reject ambiguous mounts rather than infer safety.
- Keep locking and durability as separate acceptance axes: local rename/fsync success does not prove flock scope, and flock success does not prove persistence ordering.

**Disposition.** Filesystem magic allowlisting alone is insufficient. This is a policy gap, not a completed filesystem whitelist. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime/CI changes.

## §114 — Mount identity is observable, but effective mount policy is not generally inspectable by an unprivileged Store

A follow-on Linux API audit narrows the admission options. statx() with STATX_MNT_ID can associate an already-open directory FD with the mount ID exposed by /proc/self/mountinfo; STATX_MNT_ID_UNIQUE provides a non-reused-while-running identifier intended for listmount()/statmount(). This is useful for binding observations to the retained directory object, but statx does not itself return the effective mount-option set. The ordinary mount ID may be reused after unmount, so a check that joins a retained FD to a later mountinfo read must not treat the numeric ID as a permanent identity.

/proc/self/mountinfo distinguishes per-mount options from superblock options, has variable optional fields, and encodes selected path characters as backslash plus three octal digits. A correct parser must locate the literal " - " separator rather than assume a fixed field count, handle escaped fields, and enforce explicit limits on total bytes, line length, entry count and token count. Even a bounded parser only reports the mount namespace view at read time; it does not turn mount-option observation into a durable guarantee about the storage stack or hardware.

statmount() is a more structured interface and can return filesystem type and mount options, but the documented interface requires CAP_SYS_ADMIN in the relevant user namespace. STATMOUNT_MNT_OPTS is documented since Linux 6.11; querying by the directory FD itself (STATMOUNT_BY_FD) is documented only since Linux 7.0. These requirements make it unsuitable as a mandatory capability for a general-purpose unprivileged Store, and the current Ubuntu 24.04 CI runtime does not establish availability of the Linux 7.0 by-FD interface. A privileged optional probe may improve diagnostics, but absence or denial must not be interpreted as safe defaults.

Admission consequences:
- fstatfs remains a coarse filesystem-type discriminator only.
- statx(STATX_MNT_ID) may bind a diagnostic mountinfo row to an opened directory FD, but cannot establish effective OverlayFS fsync mode on its own.
- Do not require CAP_SYS_ADMIN or assume statmount/STATMOUNT_BY_FD exists in ordinary deployments. If an implementation optionally uses it, verify the returned mask includes every required field; missing fields or permission/version errors fail closed for any policy that depends on them.
- If mountinfo is used for diagnostics or a restricted admission profile, implement a fixed upper bound for input bytes, records, line/token lengths and escape decoding; reject malformed, truncated, duplicate/ambiguous or unmatched mount identity rather than guessing.
- Do not claim that a mountinfo/statmount snapshot proves crash durability. Keep the supported-filesystem policy narrow, and define the guarantee as successful OS-requested synchronization under a documented runtime/filesystem contract; physical power-loss behavior still requires platform/storage-specific evidence.
- Treat mount replacement, lazy unmount, namespace changes and mount-ID reuse as explicit adversarial test cases. The retained directory FD must remain the object used for all subsequent operations; no path re-resolution is permitted after admission.

**Disposition.** This closes the API capability question, not the filesystem admission policy. A general unprivileged runtime cannot assume authoritative effective mount-option inspection. SNP-ALLOC-070 records the bounded-parser and fail-closed fixtures. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime/CI changes.

## §115 — Rust 1.100.1 File locking is platform-specific: Unix flock versus Windows LockFileEx

The pinned Rust 1.100.1 standard-library source confirms the current Store's File::try_lock()/try_lock_shared() calls do not have one cross-platform kernel contract. On Linux and the other listed Unix targets, std dispatches to flock(fd, LOCK_EX|LOCK_NB) and flock(fd, LOCK_SH|LOCK_NB); unlock dispatches to flock(fd, LOCK_UN). On Windows, std dispatches to LockFileEx over the byte range starting at offset zero with both length words set to u32::MAX, and unlock uses UnlockFile over the same range. Rust's public API documentation explicitly describes these as platform-specific implementations that may change.

The current Store opens the lock pathname anew for each operation using read/write/create with truncate(false), then takes the shared or exclusive lock on that newly opened File. SnapshotLock retains that File and explicitly unlocks in Drop. This fresh-open behavior is material: on Linux, flock ownership is associated with an open file description, so a new open obtains a distinct lock owner while dup/try_clone of an existing descriptor would share its open-file-description lock state. The Windows implementation instead uses a whole-file byte-range lock through LockFileEx. The two platforms therefore need separate contention, handle-lifetime and aliasing evidence; a generic statement that the Store uses "an OS file lock" is not a sufficient portability proof.

Required contract and test implications:
- Preserve a distinct lock-file open per acquire_lock call; do not replace it with a cloned/duplicated lock handle shared across independent Store operations.
- Treat Unix flock and Windows LockFileEx as separate platform contracts. Verify shared/shared compatibility, shared/exclusive exclusion, exclusive/exclusive exclusion, nonblocking busy mapping, unlock and automatic release on handle/process termination on each CI target.
- Verify two Store clones in one process and two independent processes contend through separately opened lock handles. Also verify the lock remains held for the complete protected operation and is released on every early-return/error path.
- Verify lock-file identity stability: final-component symlink/reparse substitution, dangling links, non-regular objects, path replacement, hard-link aliases and concurrent replacement must not silently cause cooperating processes to lock different objects. The lock file must not be removed/recreated during normal cleanup.
- Unix flock is advisory on local Linux filesystems; it does not prevent non-cooperating code from modifying Store files. NFS and SMB/CIFS require separate client/server/kernel-specific behavior checks and remain rejected by the initial candidate policy.
- Windows byte-range locking and Unix flock are not assumed to have identical interaction with unrelated reads/writes, inherited/duplicated handles, network shares or filesystem redirection. Any supported remote filesystem needs an explicit platform-specific contract.
- Keep lock coordination distinct from durability: a successful lock does not prove file/rename/directory synchronization, and successful fsync does not prove lock exclusivity.

**Disposition.** This pins the existing Rust std implementation and sharpens the cross-platform lock contract; it does not prove every filesystem/server implementation or resolve lock-file identity races. SNP-ALLOC-071 records the platform-specific fixtures. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime/CI changes.

## §116 — Current lock-file admission follows links and has only an in-process busy test

The current Store source opens .neuralcore-snapshot.lock with OpenOptions read/write/create/truncate(false), then immediately applies File::try_lock() or try_lock_shared(). It does not request a no-follow open, inspect the opened handle's file type, or compare the lock object's identity against a previously validated object. Therefore the lock pathname can currently resolve through a final symlink/reparse point, and a non-regular replacement or path swap is not rejected by an explicit opened-handle validation step. A future directory-FD design must validate the actual lock handle after opening; a separate symlink_metadata(path) followed by open(path) would retain the same check/open race already identified for snapshot slots.

The current store.rs test module has one direct StoreBusy lock test: it acquires an exclusive lock in the same process and verifies migration returns StoreBusy without mutating the source snapshot. That test does not establish independent-process contention, shared/shared compatibility, clone behavior, process-death release, lock-file replacement resistance, or Windows LockFileEx parity. No such broader lock proof should be inferred from this test.

The current lock file is not part of stale-temp cleanup, and that must remain true. Unlinking/recreating the lock file while another process holds a lock can split cooperating processes across different file objects and invalidate mutual exclusion. The directory-FD implementation should treat the lock object as a persistent coordination inode/handle, open it without following the final component, validate the opened object as a regular file, and never unlink it as ordinary cleanup.

**Disposition.** This is a source/test coverage gap, not a claim that current locking is broken on every trusted local directory. It establishes that current tests and lock-file admission do not yet prove the intended cross-process/platform contract. SNP-ALLOC-072 captures the missing tests. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime/CI changes.

## §117 — Explicit SnapshotLock Drop unlock makes direct fork-with-live-guard unsupported

Rust's File locking documentation states that a lock is released when the file and any duplicated or inherited descriptors/handles are closed, or when unlock() is called. On Linux, flock locks belong to the open file description: after fork(), parent and child descriptors refer to the same lock owner. The current SnapshotLock::drop explicitly calls self.file.unlock(), so dropping the guard in either process releases the shared lock even if the other process still has an inherited descriptor and continues executing.

This is not the same as the normal Rust Command spawn/exec use case, where close-on-exec descriptors are not available to the executed child. The risk is direct fork (or equivalent descriptor inheritance) while a Store operation holds SnapshotLock, followed by parent/child code both continuing the protected critical section. A child that merely inherited the descriptor but does not continue Store work is not itself evidence of a race; the dangerous condition is continued protected work after another process explicitly unlocks the shared open-file-description lock.

The pinned Rust 1.100.1 source also supports the ordinary spawn/exec distinction: Unix OpenOptions opens with O_CLOEXEC, while Windows OpenOptions defaults inherit_handle to false. Therefore a lock File opened through the current acquire_lock() path should not be inherited as a usable handle by the executed/created child in the normal std::process::Command path. This is standard-library source evidence, not an end-to-end Store subprocess test.

The current repository's subprocess tests use std::process::Command; no direct fork-based Store test or documented fork contract was found in the audited store.rs region. Therefore the supported contract must be explicit:
- Do not fork a process while any SnapshotLock is held, unless the child is guaranteed not to continue or enter Store operations before the inherited descriptor is closed.
- A child that may continue Store work must first exec a fresh program image through the supported spawn path, or otherwise ensure inherited lock descriptors are closed before any Store access.
- Keep the explicit unlock behavior only with this process model documented; do not claim that a guard's Drop protects a critical section continued in both sides of a fork.
- Add a Linux regression fixture that forks while a guard is held, confirms the child cannot assume it owns an independent lock, and verifies the parent Drop's explicit unlock effect. The test should assert the documented unsupported boundary rather than legitimizing concurrent critical sections.
- Separately verify ordinary Command-spawned child processes do not inherit a usable lock descriptor and contend through a fresh open.

**Disposition.** This identifies a process-lifecycle constraint of the existing flock + explicit-unlock design. It does not require changing the implementation in this planning phase. SNP-ALLOC-073 records the fork/exec fixtures and the contract wording. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime/CI changes.

## §118 — Windows default share-delete mode can split the persistent lock-file identity

The pinned Rust 1.100.1 Windows standard-library source initializes OpenOptions.share_mode to FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE. Its OpenOptionsExt documentation states that FILE_SHARE_DELETE permits other processes to delete or rename the file while the handle remains open. NeuralCore's current acquire_lock() uses ordinary OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path), and does not override this Windows default.

The same pinned standard-library source implements Windows File locking with LockFileEx over the full byte range beginning at offset zero. That byte-range lock coordinates access to the file object opened by the handle; it does not itself pin the pathname to that object. Consequently, while one process holds SnapshotLock, a cooperating or non-cooperating process with suitable directory/file permissions may be able to rename the lock file through the default share-delete permission, then create/open a different file at the original lock pathname. A later Store process could then acquire a lock on the replacement object while the first process still holds the old object's lock. This is a potential mutual-exclusion split, not a reproduced Windows runtime result.

The proposed Windows admission contract must therefore:
- Open the persistent lock file with a share mode that denies delete/rename while the lock handle is live, unless an alternative Windows handle-identity protocol is proven equivalent. The candidate is FILE_SHARE_READ | FILE_SHARE_WRITE without FILE_SHARE_DELETE; exact required read/write sharing compatibility must be checked against all supported Store opens.
- Validate the opened handle itself as a regular non-reparse file and retain that exact handle for LockFileEx; do not rely on a pre-open pathname metadata check.
- Add a Windows-only regression test that holds the lock, attempts to rename the lock pathname from another handle/process, and requires the rename to fail while the guard remains alive. After release, verify rename/replacement policy and ensure every Store opener still coordinates on one persistent object.
- Add a replacement-object control that proves a second Store process cannot acquire a lock on a newly created object at the original path while the first Store still holds the original lock. Record file identity from handles, not path strings alone.
- Keep this Windows test separate from Linux flock/open-file-description and fork tests. Do not infer Windows behavior from Unix results or vice versa.

**Disposition.** This is a source-proven Windows configuration gap; the exact race and mitigation still require execution on Windows CI. It strengthens SNP-ALLOC-072's persistent-identity requirements and is recorded separately as SNP-ALLOC-074. No source/tests/Cargo/runtime/CI changes. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## §119 — Windows lock-file open follows reparse points and FileType.is_symlink is not a complete reparse test

The current acquire_lock() opens `.neuralcore-snapshot.lock` through ordinary std::fs::OpenOptions with read/write/create/truncate(false), without Windows-specific custom_flags. Rust 1.100.1's Windows implementation initializes custom_flags to zero. Unless FILE_FLAG_OPEN_REPARSE_POINT is supplied, CreateFile follows an existing symbolic link and returns a handle to its target. Microsoft documents that FILE_FLAG_OPEN_REPARSE_POINT instead opens the reparse point itself; it is ignored for a non-reparse file and cannot be combined with CREATE_ALWAYS. The current create(true) path maps to OPEN_ALWAYS. Microsoft documents OPEN_ALWAYS as a distinct creation disposition and specifically says FILE_FLAG_OPEN_REPARSE_POINT cannot be combined with CREATE_ALWAYS; it does not list OPEN_ALWAYS as prohibited. Thus the published restriction does not itself rule out the current disposition, although the existing-file and missing-file cases still require Windows CI execution.

A second subtlety: Rust 1.100.1's Windows FileType::is_symlink() is true only when FILE_ATTRIBUTE_REPARSE_POINT is set and the reparse tag has the NAME_SURROGATE bit. It is not a complete test for every reparse point. A policy that rejects all reparse-backed lock files must inspect the opened handle's raw FILE_ATTRIBUTE_REPARSE_POINT bit (for example MetadataExt::file_attributes() on metadata obtained from that same File handle, or GetFileInformationByHandleEx(FileAttributeTagInfo)); checking only file_type().is_symlink() can miss non-name-surrogate reparse tags.

The proposed Windows lock-file admission sequence is therefore:
- Open with FILE_FLAG_OPEN_REPARSE_POINT through OpenOptionsExt::custom_flags, and combine it with the no-delete share mode proposed in Audit §118. Do not use a pre-open symlink_metadata check as the security decision.
- Obtain metadata from the opened File handle. Reject any handle whose FILE_ATTRIBUTE_REPARSE_POINT bit is set, not merely FileType::is_symlink(); also reject directories and non-regular objects according to the supported Windows file-type contract.
- Retain and lock that exact validated handle; never close it and reopen the path between validation and LockFileEx.
- Confirm that OPEN_ALWAYS plus FILE_FLAG_OPEN_REPARSE_POINT works for both existing regular files and missing lock files on the supported Windows filesystem. If CreateFile behavior differs, use a dedicated CreateFile path with explicit disposition rather than silently weakening no-follow semantics.
- Add Windows CI tests for file symlink and directory symlink at the lock pathname, plus a supported non-name-surrogate reparse fixture where available. Assert that Store rejects them and does not read, modify, or lock the target. Keep these tests distinct from §118 rename/share-mode tests.

**Disposition.** Source-proven admission gap; proposed handle-based mitigation and fixtures only. No Windows runtime test has yet reproduced the behavior. This extends SNP-ALLOC-072 and is recorded as SNP-ALLOC-075. No source/tests/Cargo/runtime/CI changes. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## §120 — Windows final-component no-follow does not secure Store-directory ancestors

The proposed §119 use of FILE_FLAG_OPEN_REPARSE_POINT is deliberately narrow: it opens the final lock-file component itself rather than following a reparse point on that component. Microsoft documents the flag as controlling the file being opened; it does not establish a guarantee that earlier components in the supplied pathname are resolved without reparse processing. The CreateFileW API has no parent-directory-handle parameter. A final-component no-follow open must therefore not be described as a whole-path or Store-root containment guarantee. [Microsoft CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) and [Reparse Point Operations](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-point-operations) document the final object behavior and reparse attributes.

This matters in the current implementation because SnapshotStore::open() canonicalizes the caller path and stores a PathBuf, but it does not retain an opened directory handle. acquire_lock() later reconstructs the lock pathname with self.directory.join(LOCK_NAME) and opens it by path; the other Store operations are likewise path-based. Canonicalizing once is not equivalent to retaining a stable directory object for later operations. If an actor can mutate an ancestor namespace after Store construction, a later path-based open can be redirected through an ancestor reparse point even when the lock-file leaf itself is opened with FILE_FLAG_OPEN_REPARSE_POINT. This is a threat-model limitation inferred from the current path-based design, not a reproduced Windows exploit.

The planning contract must choose and state one of two boundaries before claiming Windows path containment: (A) explicitly require the canonical Store directory and every ancestor namespace component to remain private and stable against untrusted mutation for the Store lifetime, with this trust assumption reflected in the public API/security documentation; or (B) adopt a supported, tested handle-anchored directory-relative design for every lock/slot/temp/cleanup/publication operation. Do not claim that FILE_FLAG_OPEN_REPARSE_POINT on the lock leaf alone implements option B. Avoid treating undocumented NtCreateFile flag combinations or an unverified native API as a portable guarantee. If option A is selected, document that protection against hostile ancestor replacement is outside the supported threat model; if option B is selected, its exact Windows API/version/filesystem contract and race tests are separate acceptance evidence.

SNP-ALLOC-076 must cover a stable private-root control and an adversarial ancestor-junction/reparse substitution between Store construction and a later lock operation. The test must either prove the selected handle-anchored design remains on the originally admitted directory object, or demonstrate that the supported API rejects the mutation; if the chosen contract excludes hostile ancestor mutation, the test/report must explicitly record the exclusion and must not count the final-component test as whole-path protection. Also retain the exact canonical path and opened-directory/file identity evidence where available. This remains an unresolved design/threat-boundary decision; no Windows runtime reproduction or test was executed. No Rust source/tests/Cargo/runtime/CI changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §121 — CreateFile3 offers a documented path-redirection rejection candidate, but has a newer OS floor and does not replace handle identity

Microsoft's CreateFile3 documentation introduces FILE_FLAG_DISALLOW_PATH_REDIRECTS (0x00010000), described as preventing paths from being redirected by reparse points or symbolic links. CreateFile3 reports ERROR_PATH_REDIRECTED when lpFileName was redirected. This is materially stronger than relying only on FILE_FLAG_OPEN_REPARSE_POINT for the final lock-file component: it is an explicit path-redirection rejection mechanism for the supplied path. The CreateFile3 contract also documents OPEN_ALWAYS, so the existing create-if-missing lock-file disposition has a corresponding API value. See Microsoft CreateFile3 and CREATEFILE3_EXTENDED_PARAMETERS documentation.

The compatibility cost is substantial and must be explicit: Microsoft lists the minimum supported client as Windows 11 24H2 and minimum supported server as Windows Server 2025. The repository's current Rust CI includes windows-2025, which is a useful test host, but that does not establish that NeuralCore's public runtime support floor is Windows 11 24H2. Cargo.toml currently declares Rust 1.100 as rust-version and does not declare a Windows OS minimum. The existing Store uses std::fs path APIs and tempfile/path-based replacement, not CreateFile3; adopting this candidate only for lock acquisition would leave slot, temporary-file, cleanup, and publication path resolution on their current APIs. It therefore cannot be credited as a complete Store-wide path policy without a comprehensive Windows backend migration.

CreateFile3's documented path-redirection flag also does not by itself pin later operations to the same directory object if an ordinary directory rename/replacement changes what a pathname resolves to without using a reparse point. The existing path-based Store would still need either a retained directory-handle design for identity-sensitive operations or a clearly documented ACL/trust boundary preventing untrusted rename/replacement of the Store directory and its ancestors. Do not describe FILE_FLAG_DISALLOW_PATH_REDIRECTS as a general defense against all namespace mutation, nor infer atomic race behavior beyond the published contract.

Planning choices: (1) preserve a broad Windows OS support floor and explicitly define a stable-directory/ancestor ACL trust boundary, using final-component no-follow plus same-handle validation for the lock leaf; or (2) raise the Windows minimum to Windows 11 24H2 / Server 2025 and evaluate a CreateFile3-based backend for every security-sensitive path operation, while separately proving directory-object identity against ordinary rename/replacement. A hybrid must state which threat classes it covers and fail closed on unsupported OS versions; no silent downgrade to CreateFileW for a policy that requires path-redirection rejection. The current repository has not selected an OS floor or committed to this API.

SNP-ALLOC-077 must test CreateFile3 availability and runtime behavior on the minimum supported client/server, rejection of final and ancestor reparse redirection (including ERROR_PATH_REDIRECTED), OPEN_ALWAYS existing/missing lock-file cases, no-delete sharing, and the same-handle metadata/lock sequence. It must also test ordinary ancestor directory rename/replacement separately, because path-redirection rejection is not a directory-handle identity guarantee. Run the full Store operation matrix—not only lock open—before claiming Store-wide coverage. This remains source/documentation research; no Windows runtime experiment was executed. No Rust source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §122 — Windows handle-relative primitives exist, but the current Store path pipeline is not anchored to one directory handle

A second pass over the current Windows Store backend confirms that its sensitive operations use several independent pathname APIs: acquire_lock() uses std::fs::OpenOptions::open; inspect_slot() performs symlink_metadata(path) and then File::open(path); tempfile::Builder::tempfile_in() creates the temporary file from the directory pathname; cleanup_stale_temps() uses read_dir(directory), symlink_metadata(entry.path()), and remove_file(path); and replace_slot() publishes through MoveFileExW(source_path, destination_path, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH). SnapshotStore::open() canonicalizes the root once but stores only PathBuf. These are concrete source facts, not a demonstrated exploit.

The Windows API surface offers useful building blocks, but they solve different parts of the lifecycle. GetFileInformationByHandleEx supports directory enumeration using a directory handle and FILE_ID_BOTH_DIR_INFO. SetFileInformationByHandle can change information on an already-open file handle; FILE_RENAME_INFO accepts a RootDirectory handle for a relative destination name, and FILE_DISPOSITION_INFO can mark the opened object for deletion. CreateFile3 can reject reparse/symbolic-link redirection for the supplied pathname, while DeleteFile2 and CreateDirectory2 expose their own path-redirection flags. These APIs do not make the existing std::fs/tempfile/MoveFileExW pipeline handle-relative by themselves.

Important remaining seam: CreateFile3 still accepts lpFileName rather than a parent-directory RootDirectory handle. The currently documented Win32 primitives reviewed here therefore do not yet establish a single, simple, stable, handle-relative replacement for every child-open/create operation in this Store. Do not infer that a retained directory handle automatically makes a later absolute pathname operation relative to that handle. Native NT APIs or other mechanisms must not be accepted as a portable contract without an explicit supported-version, filesystem, and runtime test matrix.

Publication has a separate semantic constraint. The current Windows path uses MoveFileExW with MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH. A candidate handle-relative rename through SetFileInformationByHandle / FILE_RENAME_INFO must prove replacement behavior and the required publication/durability semantics; do not assume it is equivalent to MOVEFILE_WRITE_THROUGH. Likewise, a handle-based deletion/enumeration design must preserve cleanup's current filename filtering, regular-file-only policy, and exclusive-lock timing.

Decision boundary is now clearer: (A) retain broad Windows compatibility and make the canonical Store directory plus every ancestor a private/stable ACL trust boundary for the Store lifetime, while hardening the lock leaf and documenting hostile namespace mutation as unsupported; or (B) design a complete handle-anchored Windows backend, with each operation mapped to an API and exact semantics, and prove it on the declared minimum OS/filesystem. CreateFile3 can be one component of B, not the entire design. If B cannot anchor child creation/open without path re-resolution, record that limitation rather than claiming full directory identity.

SNP-ALLOC-078 specifies the operation-by-operation API/semantics matrix, directory-handle rename/replacement tests, slot and lock same-handle checks, cleanup enumeration/deletion tests, temporary-file creation tests, atomic replacement tests, and explicit WRITE_THROUGH-equivalence/durability evidence. This is documentation/source audit only; no Windows runtime test was executed. No Rust source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §123 — Windows publication durability labels must not exceed the documented MoveFileExW contract

The current Windows replace_slot() calls MoveFileExW with MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH and reports DurabilityConfirmation::WindowsMoveFileExWriteThrough after a successful return. Microsoft's documented contract says the function does not return until the file is actually moved on disk; it specifically states that the flag guarantees flushing before return when the move is performed as a copy-and-delete operation. That wording must be preserved exactly: it is not a blanket statement that every same-volume rename has been proven power-loss durable on every filesystem, controller, storage cache, or virtualized environment. Nor does the API page establish a universal post-power-loss guarantee for the complete two-slot protocol.

SetFileInformationByHandle with FILE_RENAME_INFO.RootDirectory can request a relative rename and replacement, but the documented structure describes naming/replacement semantics, not a MOVEFILE_WRITE_THROUGH equivalent. FILE_RENAME_INFO and FILE_RENAME_INFO_EX must not be treated as durability flags. A successful handle-relative rename therefore cannot inherit the current WindowsMoveFileExWriteThrough confirmation label merely because it replaced the destination. A candidate backend must identify the documented flush operation(s), their ordering relative to file-content flush and rename, the exact failure point after publication, and the scope of the resulting confirmation.

The existing Windows code also differs from Linux's explicit parent-directory sync_all() path: Windows replace_slot() returns immediately after successful MoveFileExW; it has no separately represented post-publication directory-flush failure state. Do not claim cross-platform identical durability semantics. The public meaning of DurabilityConfirmation must be limited to what each platform API actually establishes, and crash/power-loss guarantees require a stated filesystem/storage test matrix rather than extrapolation from CI success.

SNP-ALLOC-079 must compare (a) current same-volume MoveFileExW replacement, (b) cross-volume behavior if it can occur under the Store contract, and (c) candidate handle-relative SetFileInformationByHandle rename. Record Windows build, filesystem, volume topology, source file flush, destination replacement, return/error behavior, fault-injection boundaries, and recovery after process crash and controlled VM/power-loss testing where available. Explicitly distinguish API-return confirmation, process-crash consistency, OS-crash consistency, and physical power-loss durability. The fixture fails if a new backend claims the old confirmation label without evidence for the same documented semantics. This is source/API documentation review only; no Windows runtime, crash, or power-loss experiment was executed. No Rust source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §124 — The current Windows publisher is same-directory/same-volume; cross-volume copy is not part of its contract

A further source-level check narrows the §123 publication matrix. save_internal() creates the temporary file with tempfile::Builder::tempfile_in(&self.directory), writes the complete encoded snapshot, calls sync_all() on that temporary file, and then converts it to a TempPath. The destination is self.slot_path(target), which is also self.directory.join(...). The Windows replace_slot() supplies only MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH; it does not supply MOVEFILE_COPY_ALLOWED. Microsoft's MoveFileExW documentation says a destination on another drive requires MOVEFILE_COPY_ALLOWED. Therefore, under the current implementation, the temp and destination are intended to be siblings in the same Store directory and a cross-volume copy is not a supported publication path; if an unexpected cross-volume condition occurs, the operation should fail rather than silently become copy/delete.

The MoveFileExW documentation has two distinct statements that must both be retained: MOVEFILE_WRITE_THROUGH makes the function wait until the file is actually moved on disk; it additionally guarantees a flush before return for a move performed as copy-and-delete. Do not incorrectly narrow the first statement to copy/delete only, and do not expand the second into a blanket physical power-loss guarantee for same-volume rename. Because the current call omits MOVEFILE_COPY_ALLOWED, the copy/delete clause is not the expected normal path. The exact persistence meaning of a successful same-volume rename still needs a documented platform contract and crash evidence; it must not be guessed from the cross-volume clause.

The temp file's sync_all() occurs before publication and is a distinct content-flush step. It does not by itself prove that the subsequent namespace replacement is durably committed. Conversely, the post-publication MoveFileExW result must not be described as though it were an explicit parent-directory FlushFileBuffers call: Microsoft documents FlushFileBuffers on an open file handle and, for flushing every open file on a volume, a volume handle requiring administrative privileges. The reviewed documentation does not establish a general unprivileged directory-handle flush recipe equivalent to Linux directory sync_all(). Do not invent one.

Correct SNP-ALLOC-079 accordingly: exercise the actual same-directory/same-volume path, prove that no COPY_ALLOWED flag or cross-volume fallback is introduced, and compare only the current supported publisher against the candidate handle-relative rename. Treat cross-volume behavior as a negative control (must fail / not copy), not as a normal durability test. Preserve separate evidence levels for API return, process crash, OS crash, and physical power loss. This remains source/API documentation review only; no Windows runtime or crash experiment was executed. No Rust source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §125 — Linux post-rename uncertainty is explicit; Windows API-failure classification is not yet proven

The current source distinguishes publication outcomes on Linux. replace_slot() first performs fs::rename(); failures there are ReplaceFailure::BeforePublish. After rename succeeds, an injected after_replace_before_directory_sync failure or parent-directory open/sync_all() failure becomes ReplaceFailure::AfterPublish. Both save_internal() and migrate_to_current() translate that state into CommitDurabilityUncertain { generation, slot, source }. The inactive target slot has already been replaced, while the previous active slot remains untouched. The existing Linux tests verify that a post-rename error is returned while load() selects the new generation and the old slot still contains the previous complete generation. This is a known-published / durability-unconfirmed result, not a rollback.

The Windows path is materially different. MoveFileExW returning nonzero produces a CommitReport or MigrationCommitReport with WindowsMoveFileExWriteThrough. A zero return currently becomes ReplaceFailure::BeforePublish and then a generic SnapshotStoreError::Io. However, the existing windows_movefileex and replace_operation failpoints execute before the API call; the current Windows failure test therefore verifies only a pre-call interruption, not a real MoveFileExW failure. Microsoft's API page documents the BOOL return and GetLastError retrieval but does not, in the reviewed contract, establish that every zero return proves the destination was not changed. The source-level BeforePublish classification is consequently stronger than the executed test evidence and must remain an open contract question, not be treated as proven atomic failure behavior.

CommitReport and MigrationCommitReport are success-only reports: each is constructed only after replace_slot() returns a DurabilityConfirmation. They do not encode an unknown publication outcome. Linux has a separate CommitDurabilityUncertain error for a known post-publication sync failure; Windows currently has no equivalent post-call/ambiguous-outcome representation. Do not claim that the two platforms expose identical failure semantics merely because their success reports share the same enum.

SNP-ALLOC-080 now requires separate tests for (1) failures before publication, (2) known publication followed by failed durability confirmation, and (3) a platform API returning failure where publication outcome is not established by the API contract. On Windows, tests must exercise genuine MoveFileExW failure conditions rather than only failpoints before the call, capture the exact OS error, inspect both slots and temp/source identities after the call, and prove whether the destination remained unchanged. If that cannot be proven for all supported failure cases, the public error must represent an unknown publication outcome rather than assert BeforePublish. Apply the same contract to save and migration. Verify that successful CommitReport and MigrationCommitReport values are returned only after the platform-specific confirmation step, and document their platform-scoped meaning.

This is source and API-contract review only. No new Rust source/test/Cargo/runtime changes and no new Windows runtime test were executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §126 — Recovery after an ambiguous Windows publish result must happen under the exclusive lock

The current Store already has a two-slot recovery rule: inspect both slots, reject unsupported format/schema versions, select the highest valid generation, reject conflicting bytes at an equal generation, and report a valid slot when the other is invalid. For ordinary save/migration, the target is the inactive slot, so the source active slot is left untouched. This provides a recovery anchor if the target's publication outcome is uncertain.

There is an important ordering constraint. Both save_internal() and migrate_to_current() acquire the exclusive lock and call cleanup_stale_temps() before inspect_slots(). The temporary is a TempPath; when it leaves scope, its Drop cleanup removes the path if it still exists. Therefore an ambiguous Windows MoveFileExW failure cannot safely be treated as a generic BeforePublish error and deferred to a later load: the temporary evidence may be removed on return, and a later mutating call performs stale-temp cleanup before slot inspection. A recovery design must inspect the target slot while the exclusive lock is still held and before TempPath cleanup or any retry/cleanup operation.

The source slot is the preservation boundary: for an existing Store, never overwrite or repair the source slot while resolving an uncertain target. For a first-ever save there is no prior valid slot, so recovery may find either a complete generation 1 in slot A or no valid snapshot; the caller can retry from its still-live in-memory state, but the API must not claim a commit if no valid target is found.

Proposed Windows post-call classification, performed under the same exclusive lock:
- If the destination slot's exact bytes match the just-encoded envelope (including generation and digest), publication is confirmed at the namespace/content-observation level, but the failed API return did not provide the expected durability confirmation. Return a published-but-durability-unconfirmed result; do not return a successful CommitReport.
- If the destination remains byte-for-byte equal to its pre-call state (or remains missing for an initial save), and the temporary path still contains the exact staged envelope, the observed state is pre-publication; return a pre-publication error only after this state is verified.
- If neither state can be proven (destination changed to unexpected bytes, source disappeared without an exact destination match, read/identity inspection fails, or another state is observed), return a distinct publication-outcome-unknown error carrying generation, target slot, and original OS error. Preserve the old source slot and prohibit automatic retry, target repair, or temp cleanup until recovery inspection is complete.

The two-slot selector remains the authoritative recovery decision after inspection: a complete higher-generation target is selected; otherwise the complete source generation remains selected; conflicting same-generation bytes and unsupported versions remain fail-closed. Never infer success merely from the API error code, nor infer failure merely from a missing temp pathname. Apply the same classification to save, save_with_plasticity, and migration. SNP-ALLOC-081 captures this under-lock recovery protocol and the initial-save/no-prior-slot case.

This is source-derived planning only. No Windows runtime experiment, implementation, or new test was executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §127 — Dual-slot generation ordering and fail-closed boundary audit

Source review of `select_active()`, `save_internal()`, `migrate_to_current()` and the current `store.rs` tests confirms the ordinary two-slot write order is safe when both slot states are inspectable: the highest valid generation is selected, and the next write targets only the other slot. If slot A is active, B is the target; if B is active, A is the target. A complete higher-generation publication is therefore selected on the next load, while an invalid target leaves the untouched valid source selectable. A later write may replace that invalid/older inactive slot only after selection has established the active source.

Boundary behavior is intentionally fail-closed: two valid slots with equal generation and identical envelope bytes select A; equal generation with different bytes returns `ConflictingGeneration`; an unsupported format/schema in either slot aborts selection even if the other slot is valid; and no valid slot with any non-missing state returns `NoValidSnapshot`. This means an unsupported future slot is not treated as ordinary corruption and cannot be silently overwritten. `checked_add(1)` prevents generation wraparound; at `u64::MAX`, save/migration return `GenerationExhausted` before creating or replacing a target. Existing migration tests cover newest-generation selection, source-slot preservation, migration overflow and unsupported schema. Existing tests also cover corrupt-slot fallback and Linux post-replace uncertainty.

Coverage gap: the reviewed `store.rs` test inventory has no focused regression test proving equal-generation/different-byte rejection, equal-generation/identical-byte deterministic A selection, unsupported-format fail-closed behavior when the peer slot is valid, or save-path generation overflow. These are selector/write-boundary contracts and should be pinned independently rather than inferred from migration or generic corruption tests. Add fixtures for both slot orientations (A newer and B newer), invalid inactive target, and both initial-save and existing-store generation exhaustion. Keep the tests independent of implementation-generated M07 digest goldens.

This audit does not change the §126 Windows ambiguous-publication finding: cleanup/TempPath lifetime still has to be fixed before any unknown-publication evidence can be retained. It also does not authorize source/test changes before Planning Gate acceptance. Source review only; no new tests executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §128 — Corrected Windows ambiguous-publication recovery conclusion

A second pass narrows the §126 conclusion. The current implementation does have a caller-outcome classification defect on Windows: `MoveFileExW` returning FALSE is mapped to `ReplaceFailure::BeforePublish`, although the API documentation does not establish that every failed return proves the destination was unchanged. The `TempPath` then drops on return and may remove a still-existing staged file. However, this does **not** by itself establish loss of the only recoverable snapshot or unsafe slot overwrite. Under the exclusive Store lock, the previous active slot is the other slot and remains untouched. A subsequent `load()` does not clean temporary files; it inspects both snapshot slots and selects the highest valid generation. A subsequent save/migration first removes matching temp files, then inspects both slots, and still chooses the highest valid supported generation before targeting the other slot.

Therefore the two-slot recovery outcomes are: (a) if the destination contains the complete higher-generation envelope, it is selected; (b) if the destination remains old/missing/invalid, the preserved previous source is selected (or an initial save sees an empty store); and (c) if slot contents form a conflict or unsupported-version state, selection fails closed. The staged temp is not part of recovery selection, so its removal does not erase a snapshot slot. For initial save, there is no prior persisted generation to preserve; a published complete generation 1 is selectable, otherwise the store remains empty and can be retried from caller-owned state.

The remaining defect is narrower but still important: the current caller receives an ordinary I/O error even when the publication result may be ambiguous, so it cannot distinguish a proven pre-publication failure from a possibly published commit. This can lead to incorrect retry/reporting decisions at the API boundary even though the two-slot selector protects the prior persisted generation. The existing Windows `windows_movefileex` failpoint fires before the API call; its test proves pre-call failure preservation only and does not simulate a false return after destination mutation. Required Windows-specific evidence is a controlled adapter/fault harness that can produce both destination-unchanged and destination-replaced states while returning failure, then verify exact destination bytes, source preservation, subsequent load selection, retry generation/target, and first-save behavior. Do not claim that the existing test proves ambiguous-return recovery.

Correction to §126/§127: retaining a staged temp file is not required for two-slot snapshot recovery and the earlier wording that TempPath cleanup itself threatens the only recoverable generation was too strong. The staged bytes may still be useful to classify the caller-visible outcome before Drop, but slot recovery is determined by the two persistent slots. No source/tests/Cargo/runtime changes were made; this is a planning correction only. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §129 — Windows replacement test seam must model post-call state, not just pre-call failure

A focused source re-read confirms the current Windows replace_slot() sequence: the windows_movefileex and replace_operation test failpoints both run before the UTF-16 path buffers are passed to MoveFileExW. The real call is then made directly; a FALSE result is immediately converted to ReplaceFailure::BeforePublish(io::Error::last_os_error()). The existing windows_movefileex_failure_preserves_the_previous_generation test launches a child with the pre-call failpoint and checks that generation 1 remains loadable. It does not intercept the OS return, does not execute a replacement and then return FALSE, and does not inspect the destination after an actual failed API call. This is a deterministic pre-call failure test only.

The current test failpoint mechanism is an environment-variable switch inside the same production function, with child-process isolation used by the test. It is not an injectable replacement-operation adapter: it cannot provide a controlled post-call filesystem state or independently choose the return value after a destination mutation. No existing adapter, function-pointer seam, trait seam, or Windows API shim was found in the reviewed store.rs source. This finding is limited to that source file and its test module; it is not a claim that no such helper exists elsewhere in the repository.

A future implementation/test design needs a narrow seam around the replacement operation whose production implementation performs exactly one MoveFileExW call and whose test implementation can deterministically: (a) return an error without touching the target; (b) write/replace the target with the exact expected complete envelope and then return an error; and (c) produce an unclassifiable target state or an inspection error. The seam must preserve the real call's immediate GetLastError capture and must not add a second production publication attempt. The classification and exact destination inspection must happen while the exclusive Store lock is still held and before TempPath Drop can remove staged evidence. A test-only closure/adapter is a design candidate, not an accepted implementation choice.

Required test evidence extends SNP-ALLOC-083: both active-slot orientations; existing save and migration; initial save; exact source and destination bytes/existence before and after; exact expected envelope; selected slot/generation on subsequent load; retry target/generation; and proof that ambiguous states do not trigger automatic retry, stale cleanup, or repair. The test must distinguish a real Windows API call failure from a simulated adapter result; adapter coverage proves classification logic, while a separate real-OS integration test is needed for actual Windows API behavior. No Windows runtime experiment was performed in this audit.

This is source/test-inventory analysis only. No Rust source, tests, Cargo, runtime or CI files were changed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 remain PROVISIONAL / NOT FROZEN; Planning Gate remains BLOCKED.


## §131. Store-open admission must include native resolver stack usage — 2027-01-01

The corrected glibc 2.39 model in §130 exposes a second accounting omission: the Store-open formula currently includes heap Layout peaks but has no explicit term for the resolver's additional stack usage. The glibc per-symlink `__alloca(path_max)` buffers and reusable `extra_buf` are stack allocations, not native allocator requests; the Rust 384-byte `run_path_with_cstr` workspace and Windows 512-u16/fallback buffers are also stack-resident. A malloc/GlobalAlloc recorder cannot establish their peak. Counting them inside `store_open_path_scratch_bytes` would mix unlike accounting domains and make the heap proof opaque.

ADR-024 §27 and SNP-ALLOC-051/052/053 now separate:
- `store_open_path_scratch_bytes`: simultaneous Rust/native heap requested Layouts during canonicalization, excluding retained canonical PathBuf backing;
- `store_open_path_stack_bytes`: additional live stack usage of the canonicalization call chain, including adapter and native resolver frames/buffers;
- `store_open_metadata_path_scratch_bytes`: heap path-conversion Layouts during the subsequent metadata call;
- `store_open_metadata_path_stack_bytes`: additional stack usage during that metadata path-conversion call.

The phase formula is now `store_handle_live_charge + max(store_open_path_scratch_bytes + store_open_path_stack_bytes, store_open_metadata_path_scratch_bytes + store_open_metadata_path_stack_bytes) + 65,536 B`. The retained canonical PathBuf/Store owner remains common to both phases and is charged once; canonicalization and metadata scratch/stack peaks are sequential alternatives. Stack high-water must be measured or conservatively derived from the pinned compiler/runtime and pre-admitted before invoking the path operation. The 172,032-byte glibc alloca candidate from §130 is not an accepted bound and excludes call-frame/compiler overhead.

This is a documentation/accounting correction only. No runtime stack probe, allocator recorder, tests, benchmarks or measurements were run. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §130 — glibc 2.39 canonicalization model corrected against the pinned source — 2027-01-01

A direct source check of the exact glibc 2.39 tag at stdlib/canonicalize.c found that §§102–103 had attributed a later implementation to 2.39. The prior three-scratch_buffer model (rname/extra/link), final-strdup description, null-output PATH_MAX claim and 417,792-byte heap-scratch candidate are withdrawn. The pinned 2.39 implementation instead owns a heap rpath (initial malloc(path_max), possible realloc, and returned as the native result), a per-symlink __alloca(path_max) buffer, and one reusable extra_buf __alloca(path_max) buffer. num_links is checked after allocating the per-link buffer, so K+1 stack buffers may be allocated before ELOOP is returned. The null-output branch may grow rpath; it does not call a final strdup. It still uses path_max for the initial buffer and symlink-target/suffix checks.

The corrected resource model separates native heap, native stack and Rust allocations. The candidate native stack component is (K+2) × path_max (K+1 per-link buffers plus one extra buffer) before function-frame/compiler overhead; with path_max=4096 and K=40 this arithmetic is 172,032 bytes, not an accepted ceiling. The rpath maximum/realloc peak still needs exact derivation and runtime evidence. On successful return, native rpath overlaps the Rust output Vec copy; the per-link/extra stack allocations have ended. Rust's 384-byte run_path_with_cstr threshold and input CString lifetime remain unchanged.

Evidence anchors: [Rust 1.100.1 Unix canonicalize](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/unix.rs), [Rust 1.100.1 small_c_string.rs](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/helpers/small_c_string.rs), [glibc 2.39 canonicalize.c](https://git.zx2c4.com/glibc/tree/stdlib/canonicalize.c?h=glibc-2.39), and [glibc 2.39 eloop-threshold.h](https://git.zx2c4.com/glibc/tree/sysdeps/generic/eloop-threshold.h?h=glibc-2.39). The procfs/FUSE readlink-source checks remain useful for resolution correctness and truncation behavior, not for a nonexistent glibc 2.39 heap link buffer. No runtime libc/allocator/stack probe, tests, recorder, benchmark or measurement was performed. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model source audit only; no independent-verifier claim.


## §132. Conditional glibc 2.39 rpath realloc ceiling derived from Linux pathname lookup — 2027-01-01

The remaining glibc 2.39 heap question can be narrowed under an explicit x86_64 Linux GNU premise. The pinned glibc source starts `rpath` at `malloc(path_max)`. When appending a component would reach/exceed that buffer limit and `resolved == NULL`, it computes a new capacity by adding either the component length plus NUL or another `path_max`, then calls `realloc`. The source calls `__lxstat64` on the newly extended `rpath` immediately after appending that component. On x86_64 glibc 2.39, `__lxstat64` uses the Linux `lstat` system call.

Linux v6.8 defines `PATH_MAX=4096` including the NUL terminator. Its pathname-copy path copies at most `PATH_MAX` bytes and returns `ENAMETOOLONG` if no NUL was found within that bound; the `lstat` syscall's VFS pathname lookup uses that same kernel path-length enforcement. Therefore, under the same 4096-byte path limit, a component append that triggers `rpath` growth has produced a pathname payload of at least 4096 bytes, and the immediately following `__lxstat64` cannot succeed. The function exits through its error path before another component append/realloc. A successful canonical result must fit in at most 4095 payload bytes plus NUL and does not require an `rpath` growth.

Rust 1.100.1 `CString::new(&[u8])` uses a byte-slice specialization that requests `Vec::with_capacity(bytes.len() + 1)`, so a caller-input cap of P-1 bytes gives a P-byte CString request. If the caller input is pre-capped at 4095 encoded bytes and every actual symlink target read by glibc is also proven to be at most 4095 bytes (so no readlink truncation occurs), then every component length plus NUL is at most `path_max`. For `path_max=P=4096`, the only possible growth request is therefore `P+P=8192` bytes. The worst moving-realloc requested-allocation overlap is old `P` plus new `2P` = `3P`; with a maximum Rust input CString request of `P`, the conditional canonicalization heap-scratch candidate is `4P=16,384` bytes. This is a conservative source-level requested-Layout candidate, not an accepted budget or allocator measurement. It excludes allocator metadata/arenas and still requires exact libc build, compiler, path_max and allocator behavior evidence. The returned PathBuf backing is excluded from this scratch term and charged once in `store_handle_live_charge`; on a successful path, native `rpath` remains live while Rust creates that retained Vec.

The stack candidate remains separate: K+1 per-symlink `__alloca(P)` buffers (the K+1th is allocated before ELOOP) plus one reusable `extra_buf` `__alloca(P)`, and the Rust 384-byte input stack workspace for the short-input branch. At P=4096 and K=40 this is `(K+2)P + 384 = 172,416` bytes of explicit buffers before function frames, alignment and compiler spills. This too is only a source-level candidate; stack high-water/disassembly evidence is required.

**Required controls:** prove the 4095-byte accepted kernel path and 4096-byte payload rejection; force the rpath growth branch and assert the exact 8192-byte realloc request followed by ENAMETOOLONG; prove no second growth; exercise moving realloc where possible; test the successful 4095-byte canonical result with no rpath realloc; cap and verify actual symlink targets to prevent silent truncation; and assert the input CString and returned PathBuf owner lifetimes. If the selected glibc/kernel/filesystem contract cannot guarantee these premises, do not use the 16,384-byte heap or 172,416-byte stack candidates as accepted bounds.

Evidence anchors: [glibc 2.39 canonicalize.c](https://git.zx2c4.com/glibc/tree/stdlib/canonicalize.c?h=glibc-2.39), [Linux v6.8 PATH_MAX definition](https://github.com/torvalds/linux/blob/v6.8/include/uapi/linux/limits.h), [Linux v6.8 getname_flags/path length handling](https://github.com/torvalds/linux/blob/v6.8/fs/namei.c), and [Linux v6.8 lstat syscall/path lookup](https://github.com/torvalds/linux/blob/v6.8/fs/stat.c), [glibc 2.39 x86_64 lstat wrapper](https://github.com/bminor/glibc/blob/glibc-2.39/sysdeps/unix/sysv/linux/lxstat64.c), and [Rust 1.100.1 CString implementation](https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/ffi/c_str.rs). Source-level derivation only; no runtime allocator/stack probe, tests, benchmarks or measurements. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §133. Windows Rust 1.100.1 canonicalization heap/stack lifetime audit — 2027-01-01

The exact Rust 1.100.1 Windows source was checked at `library/std/src/sys/fs/windows.rs`, `library/std/src/sys/pal/windows/mod.rs`, `library/std/src/sys/pal/windows/api.rs`, and `library/std/src/sys/path/windows.rs`. This is a source audit, not a runtime measurement.

**Canonical path path.** `std::fs::canonicalize` enters `sys/fs/windows.rs::canonicalize`, opens the target with `FILE_FLAG_BACKUP_SEMANTICS`, then calls `get_path`. The primary `get_path_canonical` path calls `GetFinalPathNameByHandleW(VOLUME_NAME_DOS)` through `fill_utf16_buf`. That helper begins with a stack `[MaybeUninit<u16>; 512]` (1,024 bytes of explicit buffer payload) and an empty heap `Vec<MaybeUninit<u16>>`. If the API reports insufficient space or a required length beyond the current buffer, it reserves heap capacity, sets the initialized-length view to that capacity, and retries. Capacity is allocator-selected because `reserve`, not `reserve_exact`, is used. The conversion closure executes before `fill_utf16_buf` returns, while the selected stack or heap scratch buffer is still live. `OsString::from_wide` then constructs the returned path representation; the scratch buffer and returned owner overlap. Therefore the output PathBuf backing must be excluded from the transient scratch term and charged once to the retained Store owner, while the fill buffer's actual requested Layout/capacity and output construction overlap are measured separately.

**Fallback path.** Only `ERROR_INVALID_FUNCTION` from the DOS-volume query selects `get_path_fallback`. It obtains an NT-volume path through a second `fill_utf16_buf` call, then declares `[0_u16; MAX_PATH]` for `QueryDosDeviceW` (the exact fixed stack payload is `MAX_PATH * sizeof(u16)`; pin the target constant rather than assuming a numeric value). The per-drive device-name array is three UTF-16 units. `query_dos_device` returns `None` when the API returns zero; this helper does not grow/retry the fixed MAX_PATH buffer. The fallback then constructs a byte Vec with a capacity hint based on the verbatim prefix plus NT suffix length, converts the suffix with `OsString::from_wide`, and consumes the result into the final OsString/PathBuf. The transient NT fill buffer, fixed QueryDosDevice stack buffer, suffix conversion and output Vec/OsString lifetimes must be recorded as distinct overlapping owners. Do not assume the fallback's device query succeeds for every possible device-name length, or use its fixed buffer as a general long-path bound.

**Subsequent metadata conversion.** Rust 1.100.1 `sys/fs/mod.rs::metadata` routes through `sys/path/windows.rs::with_native_path`. Its Windows conversion path uses `maybe_verbatim`; the conversion calls `to_u16s`, which allocates `Vec<u16>` with a capacity hint of `OsStr::len() + 1`, then appends the UTF-16 encoding and NUL. This is path-length-dependent heap scratch even when the canonical PathBuf is retained. If `maybe_verbatim` takes a long/non-verbatim normalization branch, it also calls `fill_utf16_buf`; that helper adds the 512-u16 stack workspace and potentially a heap spill buffer while its result-conversion closure runs. The fixture must exercise the actual canonical output's verbatim/long-path branch and record conversion buffers and their overlap; do not presume that canonicalize always returns a representation that bypasses the conversion branch.

**Budget conclusion.** The Windows heap terms are dynamic requested Layouts/capacities and cannot be assigned a numeric maximum from the 512-u16 stack starter or MAX_PATH fallback array. The canonicalization stack term includes at least the 1,024-byte explicit fill buffer in the non-spill path, or the fixed fallback MAX_PATH array when fallback is entered, plus compiler frames/alignment; these explicit buffers are not additive unless the measured call path proves they overlap. The metadata phase has its own stack and heap terms. Keep the existing sequential-phase formula unchanged: retained Store/path owner plus the maximum of (canonicalization heap + canonicalization stack) and (metadata conversion heap + metadata conversion stack), plus the fixed 65,536 B metadata/error reserve. No Windows path bound is accepted until the supported UTF-16 resolved-path ceiling, verbatim/long-path mode, API behavior, allocator capacity growth and fallback reachability are pinned and tested.

**Required controls (SNP-ALLOC-086):** record exact Rust requested Layouts and capacities for the fill spill Vec, `OsString::from_wide`, fallback output Vec and metadata `to_u16s`; instrument stack high-water separately; test canonical DOS success, `ERROR_INVALID_FUNCTION` fallback, insufficient-buffer growth at each fill iteration, paths below/at/above the supported UTF-16 ceiling, non-ASCII/surrogate-pair names, long/verbatim paths, MAX_PATH device-query boundary and zero-return behavior, and metadata conversion of the returned canonical PathBuf. Assert phase overlap, retained backing counted once, pre-admission before canonicalize/metadata, and limit+1 rejection before any path API call. No runtime Windows test, allocator recorder, stack probe or measurement was run. ADR-024 remains PROPOSED / NOT ACCEPTED; PV-45/PV-47/PV-50 OPEN; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

Evidence anchors: [Rust 1.100.1 Windows filesystem implementation](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/windows.rs), [Windows fill_utf16_buf and to_u16s](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/pal/windows/mod.rs), [QueryDosDeviceW wrapper](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/pal/windows/api.rs), [Windows path conversion](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/path/windows.rs), and [filesystem metadata dispatch](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/mod.rs).


## §134. Critical correction: exact glibc 2.39 release-tag canonicalize source — 2027-01-01

A fresh check against the annotated release tag, not a moving branch, disproves the source model used in §§102–104 and §132. Tag object 9609a435f3f9a07c1cf607ad5821b12f735abd69 targets commit ef321e23c20eebc6d6fb4044425c00e6df27b05f. The exact release-tag source is [glibc 2.39 canonicalize.c](https://github.com/bminor/glibc/blob/ef321e23c20eebc6d6fb4044425c00e6df27b05f/stdlib/canonicalize.c); its scratch-buffer definition and growth implementations are [scratch_buffer.h](https://github.com/bminor/glibc/blob/ef321e23c20eebc6d6fb4044425c00e6df27b05f/include/scratch_buffer.h), [scratch_buffer_grow.c](https://github.com/bminor/glibc/blob/ef321e23c20eebc6d6fb4044425c00e6df27b05f/malloc/scratch_buffer_grow.c), and [scratch_buffer_grow_preserve.c](https://github.com/bminor/glibc/blob/ef321e23c20eebc6d6fb4044425c00e6df27b05f/malloc/scratch_buffer_grow_preserve.c).

The exact annotated glibc-2.39 release tag (target commit ef321e23c20eebc6d6fb4044425c00e6df27b05f) uses three scratch_buffer instances (rname, extra, link), each with 1,024-byte inline stack storage. rname and extra grow-preserve (doubling; later growth via realloc); link growth frees the previous heap allocation before allocating double capacity. readlink retries when n >= bufsize-1 rather than consuming the first full-buffer result. Successful realpath(path,NULL) makes a final strdup while rname scratch remains live, then releases all scratch buffers before returning. Rust's output Vec copy overlaps the returned native result. This source model invalidates the former per-link __alloca(PATH_MAX) model, K+2 PATH_MAX stack candidate and 16,384-byte heap candidate; all are withdrawn. No runtime allocator or stack measurement has run.

Each scratch_buffer starts with a 1,024-byte inline array. Thus the explicit inline scratch storage in the three objects is 3,072 bytes plus struct metadata and ordinary frame/call-chain overhead—not K+2 buffers of PATH_MAX. rname and extra use grow_preserve: first growth allocates 2,048 bytes and copies inline contents; subsequent growth doubles through realloc, with possible moving-realloc overlap. link uses grow: it frees prior heap storage before allocating the doubled capacity, so its old and new requested allocations are not simultaneously live by source ordering. The readlink loop retries whenever n is at least bufsize-1. The successful resolved==NULL path duplicates rname using strdup before scratch buffers are freed; Rust's returned Vec is then created while that native duplicate remains live.

**Supersession:** this section supersedes contradictory glibc 2.39 claims in §§102–104 and §132, including the 16,384-byte heap candidate, 172,032/172,416-byte stack candidates, no-final-duplicate claim, and no-growable-link-buffer claim. Linux PATH_MAX and Rust CString facts remain independent facts but do not validate the withdrawn glibc allocation model.

**Required evidence:** pin built libc identity and distro patches; instrument malloc/realloc/free for rname, extra, link and final strdup; record requested sizes, actual capacities, free order and simultaneous owners; measure stack high-water/disassembly; test readlink returns at 1022/1023/1024 and each doubling boundary, allocation failures, filesystem symlink-target limit/+1, and K traversal boundary. No runtime tests, allocator recorder or stack probe were run. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## §135. glibc 2.39 scratch-buffer lifetime overlap and readlink boundary clarification — 2027-01-01

The source ordering in §134 gives a more precise recorder target, without yet giving a numeric peak:

1. **Canonicalization active:** rname, extra, and link scratch objects all exist. Any heap-backed storage retained by each object is live concurrently until __realpath cleanup. rname and extra can each retain their latest doubled heap capacity; link can retain its latest capacity after its own free-before-malloc growth.
2. **Native result creation:** strdup(rname) runs before realpath_stk returns, so the final native result allocation overlaps every currently heap-backed scratch buffer. This is a critical simultaneous-live set and must be measured as such; summing only the largest individual buffer is insufficient.
3. **After __realpath cleanup:** link, extra, and rname heap buffers are freed before the C call returns. The native strdup result remains live while Rust copies it into the returned Vec. The Rust Vec and native result therefore overlap, but the three scratch heap buffers do not overlap this later copy phase.
4. **Stack:** the three inline 1,024-byte arrays belong to the realpath_bufs object in the __realpath call chain. The 3,072-byte explicit inline payload is not the total stack high-water; include object alignment, other frames, compiler spills, libc wrapper and Rust frames in measurement.

For a 1,024-byte initial link buffer, the first readlink request is 1,023 bytes. A return of 1,022 is below the requested capacity and is consumed; a return of 1,023 triggers growth and retry. The test must distinguish the first syscall return from the eventual successful retry, and record the actual retry size after each doubling. The 1,024 case is not a separate success threshold for the first call because the first call's count argument is 1,023. Exercise exact boundaries and injected allocation failures; do not assume a filesystem can create a target of every requested length.

**Budget consequence:** the source-derived heap expression must include the concurrent requested capacities of all live scratch owners plus final strdup at result-creation time, and separately the native-result/Rust-Vec overlap after scratch cleanup. Actual allocator usable sizes are diagnostic; the budget must state whether it charges requested Layout sizes, allocator usable sizes, or both. No bound can be accepted until runtime instrumentation confirms the implementation and platform configuration.


## §136. glibc 2.39 allocation-failure cleanup state machine — 2027-01-01

The pinned release-tag implementations expose distinct failure semantics that the recorder must test, not collapse into a generic “allocation failed” case:

- **rname/extra first grow-preserve:** while still inline, the helper requests malloc(2 × 1,024). If that allocation fails, the object remains in its inline state; it has no heap owner to release.
- **rname/extra later grow-preserve:** once heap-backed, the helper requests realloc(old, 2 × old_length). If realloc fails, it explicitly frees the old heap block and reinitializes the scratch object to its inline state before returning false. The caller immediately returns NULL from realpath_stk; the common __realpath epilogue still frees the other scratch objects.
- **link grow:** the helper first frees the previous heap block (if any), then requests malloc(2 × old_length). If malloc fails, it reinitializes the object to inline state and returns false. The caller immediately returns NULL; common cleanup still releases rname and extra.
- **final strdup:** if strdup(rname) fails, realpath_stk returns NULL while all scratch objects are still owned by the caller. __realpath then frees link, extra and rname in that order.

Therefore, failure tests must verify both the failed owner's post-failure state and cleanup of every other still-live owner. A failed realloc is not “old allocation remains live” in this implementation: the helper frees it and resets the object. Conversely, successful realloc may move storage, so successful-growth overlap accounting remains a separate concern. The cleanup epilogue is shared across the early NULL returns from scratch growth and final-result allocation; tests must prove no leak, double free, stale pointer use or accidental result publication for every failure point.

**Required failure matrix:** inject failure at first and subsequent growth of rname; first and subsequent growth of extra; first and subsequent growth of link; and final strdup. For each case capture allocation/free event order, object data pointer class (inline/heap), length, remaining live owners at the instant of failure, errno, returned result, and final live-allocation count. Include mixed states where the other two buffers are heap-backed when one growth fails. Verify that cleanup is idempotent only in the documented free-able state; do not call cleanup twice as a substitute for checking ownership transitions.

Evidence: exact glibc 2.39 release-tag sources linked in §134 (canonicalize.c, scratch_buffer.h, scratch_buffer_grow.c, scratch_buffer_grow_preserve.c). Source-derived test design only. No allocator fault injection, runtime tests or measurements were run. SNP-ALLOC-089 is PROPOSED / NOT EXECUTED; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §137. Explicit disposition of superseded glibc 2.39 budget records — 2027-01-01

A consistency sweep found that the earlier source model remained visible in historical sections and in the older SNP-ALLOC-052/SNP-ALLOC-085 descriptions, even though §134 corrected the exact release-tag source. The authoritative source model for upstream glibc 2.39 at commit ef321e23c20eebc6d6fb4044425c00e6df27b05f is now §§134–136 and fixtures SNP-ALLOC-087/088/089.

**Do not use** the rpath malloc/realloc plus per-link alloca(PATH_MAX) model, K+1 stack-link buffers, the 16,384-byte heap candidate, or the 172,032/172,416-byte stack candidates for this pinned glibc 2.39 implementation. Those claims in §§102–105 and §130–132 are withdrawn as superseded historical audit text. The old no-final-duplicate claim is also withdrawn: realpath(path, NULL) creates the final strdup(rname) while scratch owners remain live. The corrected model is three scratch_buffer owners, their possible heap growth and overlap, final strdup overlap, then the later Rust Vec/native-result overlap after scratch cleanup.

SNP-ALLOC-052 and SNP-ALLOC-085 retain some useful generic admission/recorder controls, but their glibc-specific source-model paragraphs and candidate numeric values are not authoritative. Use SNP-ALLOC-087 for exact source ownership/growth/readlink behavior, SNP-ALLOC-088 for simultaneous-live successful-path recording, and SNP-ALLOC-089 for allocation-failure cleanup. Any remaining references to the old figures must be read only as withdrawn historical material, never as accepted bounds or benchmark targets.

The raw exact-tag source was re-fetched during this sweep: canonicalize.c contains struct realpath_bufs with rname, extra and link; scratch_buffer.h defines the 1,024-byte inline array; scratch_buffer_grow.c frees before allocating the doubled replacement; and scratch_buffer_grow_preserve.c uses malloc for first growth and realloc thereafter. This source check confirms §§134–136. No runtime allocator, stack probe, fault injection or benchmark was run. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## §138. Linux v6.8 symlink-target syscall ceiling versus mounted-filesystem readlink results — 2027-01-01

A targeted source check narrows, but does not universally prove, the readlink target-length premise used by earlier Linux candidate calculations. In Linux v6.8, symlink() and symlinkat() pass the user-supplied target (oldname) through getname() before do_symlinkat. getname_flags documents that PATH_MAX includes the NUL terminator and returns -ENAMETOOLONG when the copied length reaches PATH_MAX. With the v6.8 PATH_MAX=4096, a target submitted through these syscalls is therefore limited to 4,095 bytes excluding NUL before the VFS symlink operation. The destination pathname is independently processed through getname() as well.

This establishes a syscall-input ceiling for symlinks created through these Linux v6.8 entry points; it does not establish a universal ceiling for every object later exposed through readlink(2). do_readlinkat passes the caller's buffer size to vfs_readlink, and the VFS dispatches to the inode's readlink operation. The inspected path does not apply the getname() input ceiling to the returned target. Mounted/network filesystems, imported filesystem state, or nonstandard inode implementations must not be silently assumed to obey the local symlink() creation limit. Thus the earlier premise “every actual readlink target <= PATH_MAX-1” remains conditional and requires filesystem-scope evidence or runtime testing.

For the specific local-syscall-created 4,095-byte boundary, glibc 2.39's initial link scratch capacity is 1,024 and the first readlink count is 1,023. A 4,095-byte target cannot fit in that request; after growth to 2,048, the request is 2,047 and still fills the request, triggering another growth. At capacity 4,096 the request is 4,095, which again triggers growth because glibc retries when n >= bufsize-1; the next capacity is 8,192 and can consume the 4,095-byte result. This is a source-derived capacity-path expectation, not a measured allocator peak or proof for all mounted filesystems.

**Required disposition:** SNP-ALLOC-090 separates (a) syscall-created local symlink target lengths 4,094/4,095/4,096, including the expected 4,096-byte to 8,192-byte link-buffer transition at the maximum accepted target, from (b) mounted-filesystem/readlink results whose lengths and behavior must be established for each supported filesystem. The 4,096-byte syscall input must be rejected before VFS creation; test the exact errno and verify no link was created. Do not use the local syscall ceiling as a universal readlink bound. Keep allocator recorder and stack-high-water evidence separate.

Evidence anchors: [Linux v6.8 limits.h](https://github.com/torvalds/linux/blob/v6.8/include/uapi/linux/limits.h), [Linux v6.8 namei.c — getname_flags and symlink entry points](https://github.com/torvalds/linux/blob/v6.8/fs/namei.c), and [Linux v6.8 stat.c — do_readlinkat](https://github.com/torvalds/linux/blob/v6.8/fs/stat.c). Source audit only; no syscall boundary test, mounted-filesystem test, allocator recorder, stack probe or benchmark was run. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §139. Linux v6.8 readlink truncation semantics and glibc retry signal — 2027-01-01

The v6.8 VFS source adds a precise distinction to §138. The default readlink_copy() obtains the link string length, copies min(strlen(link), buflen) bytes, and returns the copied count. It does not append a NUL. Therefore, when the link body is at least as long as the userspace buffer, the syscall returns exactly buflen; callers cannot distinguish “exactly filled” from “truncated” from that return value alone. The vfs_readlink() default path delegates to this helper after obtaining the link body. However, when an inode does not use IOP_DEFAULT_READLINK and provides its own i_op->readlink, VFS calls that implementation directly; its behavior must be verified per provider rather than inferred from readlink_copy().

This explains the glibc 2.39 canonicalize loop: it asks for bufsize - 1, then grows and retries whenever n >= bufsize - 1. With the default Linux VFS implementation, a full return means either exact fit or truncation, so retrying is conservative and resolves the ambiguity by requesting a larger buffer. A custom readlink implementation may have different return conventions, so supported provider tests must verify that the glibc retry condition remains valid.

Boundary interpretation for a scratch capacity C: syscall count argument is C-1. A return of C-2 is consumed; a return of C-1 triggers growth, regardless of whether the underlying target is exactly C-1 bytes or longer. This is why tests must record actual target length separately from syscall return count and must include exact-fit and one-byte-over cases. Do not describe a C-1 return as proof that the target is longer than the buffer.

Evidence: [Linux v6.8 namei.c — readlink_copy/vfs_readlink](https://github.com/torvalds/linux/blob/v6.8/fs/namei.c), [Linux v6.8 stat.c — do_readlinkat](https://github.com/torvalds/linux/blob/v6.8/fs/stat.c), and [glibc 2.39 canonicalize.c](https://github.com/bminor/glibc/blob/ef321e23c20eebc6d6fb4044425c00e6df27b05f/stdlib/canonicalize.c). Source audit only; no kernel/provider runtime tests were run. SNP-ALLOC-090 is refined below in the fixture/benchmark documents; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.

## §140. Linux v6.8 VFS readlink dispatch and provider-specific contract — 2027-01-02

A follow-up inspection of the exact v6.8 `fs/namei.c` confirms the dispatch boundary behind §139. `vfs_readlink()` first checks `IOP_DEFAULT_READLINK`. If that flag is not set and the inode supplies `i_op->readlink`, VFS returns that callback's result directly; it does not pass the result through `readlink_copy()`. If no custom callback exists, VFS validates that the dentry is a symlink, sets `IOP_DEFAULT_READLINK`, obtains the link body from `i_link` or `i_op->get_link()`, and then calls `readlink_copy()`. The default helper copies at most `buflen` bytes and returns the copied count without appending NUL.

This means the default exact-fit/truncation ambiguity in §139 is established only for the default VFS copy path. For a custom callback, the syscall's positive return value, truncation behavior, and error conventions are owned by that provider implementation. Do not assume that every custom callback returns `buflen` on truncation, that it reports the full target length, or that its behavior matches `readlink_copy()` without source and runtime evidence. Also distinguish a callback returning a negative errno from a callback returning a short positive count; glibc's retry logic only observes the resulting `readlink()` return value.

**Required provider evidence:** for each filesystem/provider admitted to the supported-platform matrix, identify whether its inode operation uses the default VFS path or a custom `readlink` callback; pin the kernel/provider version and relevant mount/configuration; inspect the callback's return and copy semantics; then run actual syscall tests with target lengths at request-1, request, and request+1 where the provider can construct or expose those lengths. Record target length independently from syscall return, errno, bytes written, and whether a retry occurred. Include error injection/permission or transient-provider failures only where the provider exposes a deterministic test mechanism. If a provider cannot produce a requested target length, record that as an unavailable case rather than treating it as a pass.

The audit does not currently identify a complete supported-filesystem inventory or establish custom-callback semantics for every provider. Therefore SNP-ALLOC-090 remains provider-scoped and cannot be closed by the default VFS source review alone. Evidence: [Linux v6.8 fs/namei.c, vfs_readlink/readlink_copy](https://github.com/torvalds/linux/blob/v6.8/fs/namei.c) and [Linux v6.8 include/linux/fs.h, IOP_DEFAULT_READLINK](https://github.com/torvalds/linux/blob/v6.8/include/linux/fs.h). Source audit only; no provider runtime tests, allocator recorder, stack probe or benchmark were run. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

§141. Linux v6.8 candidate filesystem symlink-operation classification — 2027-01-02

A source inventory pass now classifies the symlink inode operations for the three local filesystems currently named only as candidates in the proposed Linux admission policy. In the pinned Linux v6.8 sources, ext4's encrypted, regular and fast symlink inode-operation tables provide `get_link` callbacks; XFS's symlink inode-operation table provides `get_link = xfs_vn_get_link`; and Btrfs's symlink inode-operation table provides `get_link = page_get_link`. None of these inspected tables supplies a custom `i_op->readlink` callback. For these implementations, VFS therefore obtains the link body through `get_link` and uses the default `readlink_copy()` path described in §§139–140. This classification is specific to the inspected v6.8 source and does not prove runtime behavior for another kernel build, vendor patch set, filesystem version or mount configuration.

The same inventory confirms an important exception: procfs `proc_pid_link_inode_operations` and `proc_map_files_link_inode_operations` provide `readlink = proc_pid_readlink`, so they take the custom callback path. This is consistent with §104's source-level bound for procfs textual links, but it remains a distinct provider contract and must not be grouped with the ext4/XFS/Btrfs default-VFS classification. FUSE's symlink inode operations provide `get_link = fuse_get_link` rather than a custom `readlink` callback; the default VFS copy semantics apply after FUSE supplies the link body. The FUSE response bound previously recorded in §104 remains conditional on the pinned kernel implementation and 4 KiB base-page premise.

**Admission and test consequence:** ext4, XFS and Btrfs can now be marked `default-VFS-readlink` in the Linux v6.8 source classification table, but remain filesystem candidates only—not an accepted allowlist. For each actual supported runner, capture kernel release/build, filesystem implementation/version, mount identity/options and whether the resolved path crosses mounts; run request-1/request/request+1 tests on each filesystem that can be provisioned. Procfs must be marked `custom-readlink` and tested separately if it is in scope; FUSE must be separately classified as `get_link` plus its FUSE-specific target limit and must remain rejected under the current conservative candidate policy unless the product deliberately changes that policy and validates the exact daemon/kernel/mount combination. NFS, CIFS/SMB, OverlayFS, vendor/unknown filesystems remain unclassified by this source pass and are not admitted by inference. A path may traverse more than one mount, so a final Store-directory `fstatfs()` alone does not establish the provider set for every component traversed by a path-based canonicalizer. This strengthens the case for either enforcing a complete mount/path admission policy before canonicalization or using the proposed symlink-rejecting dirfd admission route; it does not close PV-47.

Evidence anchors: [Linux v6.8 ext4/symlink.c](https://github.com/torvalds/linux/blob/v6.8/fs/ext4/symlink.c), [Linux v6.8 XFS/xfs_iops.c](https://github.com/torvalds/linux/blob/v6.8/fs/xfs/xfs_iops.c), [Linux v6.8 Btrfs/inode.c](https://github.com/torvalds/linux/blob/v6.8/fs/btrfs/inode.c), [Linux v6.8 proc/base.c](https://github.com/torvalds/linux/blob/v6.8/fs/proc/base.c), [Linux v6.8 FUSE/dir.c](https://github.com/torvalds/linux/blob/v6.8/fs/fuse/dir.c), and [Linux v6.8 fs/namei.c](https://github.com/torvalds/linux/blob/v6.8/fs/namei.c). Source audit only; no filesystem runtime tests, allocator recorder, stack probe or benchmark were run. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §142. Linux openat2 mount-crossing semantics and scope correction — 2027-01-02

The follow-up to §141 distinguishes two different admission policies that must not be conflated. Linux openat2(2) RESOLVE_NO_SYMLINKS rejects symbolic-link traversal in every pathname component and implies RESOLVE_NO_MAGICLINKS. It does not prohibit mount-point or bind-mount traversal. RESOLVE_NO_XDEV is the separate flag that rejects mount crossings, including bind mounts. openat2 first appeared in Linux 5.6. The kernel UAPI header defines these as distinct resolution bits; the man-pages description documents their different effects and the EXDEV result for a RESOLVE_NO_XDEV crossing.

**Correction to §141's path-provider wording:** the concern that a final fstatfs() cannot enumerate every filesystem traversed is valid for a path-based canonicalizer that follows symlinks and then depends on every provider's readlink semantics. It must not be carried over unchanged to the proposed openat2 + retained-dirfd design. With RESOLVE_NO_SYMLINKS, no symlink target is followed during initial resolution, so intermediate mount providers are not consulted to expand symlink targets. After a successful open, the retained directory FD identifies the actual Store directory; fstatfs(fd) classifies the filesystem on which subsequent dirfd-relative Store operations execute. Thus the readlink-provider inventory in §§138–141 is relevant to the legacy canonicalize()/realpath() path and its test matrix, but is not a prerequisite for the no-symlink dirfd path. This does not make mount crossings harmless or prove durability: the final Store filesystem and effective storage contract still require admission and crash/locking tests.

**Two distinct API contracts remain open for product decision:**

1. **Existing absolute-path API / mount crossings allowed:** open with openat2(AT_FDCWD, absolute_path, O_RDONLY|O_DIRECTORY|O_CLOEXEC, RESOLVE_NO_SYMLINKS). Do not add RESOLVE_NO_XDEV indiscriminately: an absolute path begins resolution at /, and ordinary paths commonly cross mounts such as /home or /var. After opening, validate directory type and final filesystem on that exact FD, then retain it and perform all namespace operations relative to it. This contract intentionally allows mount crossings during initial resolution, but the Store itself is anchored to the final opened directory.
2. **Trusted-base relative API / mount crossings forbidden:** require a pre-opened trusted base directory FD and a relative path, then use RESOLVE_BENEATH | RESOLVE_NO_XDEV | RESOLVE_NO_SYMLINKS. RESOLVE_BENEATH constrains resolution beneath the supplied dirfd; RESOLVE_NO_XDEV rejects mount and bind-mount crossings below it. This is stricter and changes the API contract; the caller must establish and retain the trusted base FD safely. It must not be silently substituted for the existing absolute-path API.

**Required fixture delta:** test (a) absolute path whose legitimate traversal crosses the normal root-to-home/data mount and succeeds under contract 1; (b) the same path with an intermediate symlink and verify ELOOP/failure with no Store admission; (c) a trusted-base relative path with no mount crossing succeeds under contract 2; (d) a bind mount and ordinary mount crossing beneath that base fail with EXDEV under RESOLVE_NO_XDEV; (e) .. escape and absolute-path injection are rejected under RESOLVE_BENEATH; (f) mount topology changes/races during open are retried or rejected only according to documented kernel semantics, never by falling back to unrestricted open()/canonicalize. Record exact errno, kernel build, flags, dirfd identity and resulting FD fstat/fstatfs data. After successful admission, verify all Store operations remain dirfd-relative and do not reopen the original pathname.

Evidence: [Linux man-pages openat2(2)](https://man7.org/linux/man-pages/man2/openat2.2.html), [Linux UAPI openat2.h](https://github.com/torvalds/linux/blob/v6.8/include/uapi/linux/openat2.h), and [Linux v6.8 openat2 implementation](https://github.com/torvalds/linux/blob/v6.8/fs/open.c). Source/document review only; no openat2 mount-topology runtime tests, race tests or filesystem durability tests were run. SNP-ALLOC-062..070 remain proposed/unexecuted; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §143 — rustix 1.1.6 openat2 wrapper and unsupported-kernel failure contract

**Scope:** source/API audit only. The current Cargo.lock resolves rustix 1.1.6 transitively through tempfile 3.27.0; Cargo.toml does not declare rustix as a direct dependency. The crate's documented `fs` feature exposes `rustix::fs::openat2`, which accepts an `AsFd` dirfd, a path argument, `OFlags`, `Mode` and `ResolveFlags`, and returns `io::Result<OwnedFd>`. This is an I/O-safe wrapper suitable for retaining the admitted directory FD; it is not currently an application dependency or an implemented NeuralCore path.

The rustix 1.1.6 crate documentation explicitly states that it does not dynamically detect openat2 support and that callers must handle `NOSYS`. Therefore the admission layer must classify `ENOSYS` as unsupported-kernel failure and stop. It must not retry through `openat`, `open`, `std::fs::canonicalize`, or any path-based fallback that drops the requested resolution restrictions. This is a mandatory fail-closed rule, not an optional compatibility fallback.

The Linux openat2 ABI is available from Linux 5.6. The rustix API exposes the supported resolution flags, including `BENEATH`, `NO_XDEV` and `NO_SYMLINKS`; the exact chosen combination remains contingent on the unresolved absolute-path versus trusted-base API decision in §142. Expected rejection classes to pin in tests include `ELOOP` for symlink traversal blocked by `NO_SYMLINKS`, `EXDEV` for mount crossings blocked by `NO_XDEV` and escapes blocked by `BENEATH`, `EAGAIN` for a kernel-detected `BENEATH` race that cannot be proven safe, and `ENOSYS` when the syscall is unavailable. Record actual errno rather than assuming every rejection maps identically across every race/topology case.

**Dependency boundary:** rustix is currently only a transitive lockfile dependency of tempfile; relying on that transitive presence is not an acceptable API contract. If the eventual accepted design uses rustix, declare it directly with the `fs` feature and an explicit version policy, then verify the selected backend/target compilation. rustix's filesystem APIs are not a Windows portability layer; the openat2 path is Linux-specific and must be conditionally compiled. No Cargo.toml/Cargo.lock changes are authorized during this planning audit.

**Required source/runtime verification:** pin the exact rustix 1.1.6 crate checksum already present in Cargo.lock; verify the compiled Linux target and selected backend; exercise kernel 5.5 (or an equivalent environment where the syscall is absent) for `ENOSYS`; exercise supported kernels for each approved flag combination; record `OwnedFd` identity/lifetime, exact errno, kernel build, path and dirfd. Test that every unsupported-syscall/unsupported-flag/error path returns failure without any unrestricted retry. Also test concurrent rename/mount topology races separately from ordinary deterministic rejection. The wrapper/API inspection does not prove the runtime kernel behavior, filesystem durability, locking, atomic publication or crash consistency.

Evidence: [rustix 1.1.6 crate documentation](https://docs.rs/crate/rustix/1.1.6), [rustix openat2 API](https://docs.rs/rustix/1.1.6/rustix/fs/fn.openat2.html), [Linux openat2(2)](https://man7.org/linux/man-pages/man2/openat2.2.html). Source/API review only; no compile test, kernel matrix, syscall test or benchmark was run. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §144 — open_how ABI size negotiation and errno classification

Linux v6.8 UAPI defines `struct open_how` as three consecutive `__u64` fields: `flags`, `mode`, and `resolve`. Its ABI size is therefore 24 bytes with 8-byte alignment. rustix's public `openat2` interface accepts these three semantic values and constructs the kernel structure internally; the syscall size is derived from the wrapper's compiled structure, not supplied by NeuralCore as a separate parameter. The exact rustix 1.1.6 crate checksum in this repository's Cargo.lock is `e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa`.

Linux's extensible-structure contract distinguishes three cases: a userspace structure shorter than the kernel's minimum known version returns `EINVAL`; a userspace structure shorter than a newer kernel's structure is accepted with omitted trailing fields treated as zero; a userspace structure larger than the kernel's structure is accepted only when the unknown trailing bytes are all zero, otherwise it returns `E2BIG`. The kernel also bounds the supplied size (v6.8 rejects sizes larger than PAGE_SIZE with `E2BIG`). All userspace fields and padding must be initialized deterministically; zero-initialize the complete structure before assigning fields. Do not pass uninitialized padding or future extension bytes.

Do not classify `E2BIG` as synonymous with `ENOSYS`: it can indicate nonzero unknown extension bytes or an excessive structure size. Do not classify `EINVAL` as proof that the syscall is absent: it can indicate a too-small structure, invalid open flags, invalid resolve flags, or an invalid mode/flag combination. `ENOSYS` indicates that the syscall number is not implemented by the running kernel; `EPERM` may instead indicate seccomp or another policy denial. Both `ENOSYS` and `EPERM` must fail closed, but must be recorded as different environmental outcomes. A kernel older than Linux 5.6 normally lacks openat2, but a seccomp filter can mask the result with `EPERM`; therefore a version label alone is not sufficient evidence of the observed errno.

**Required ABI fixtures:** (1) exact 24-byte structure on the pinned v6.8 UAPI; (2) shorter-than-minimum size -> `EINVAL`; (3) forward-compatible shorter structure against a newer kernel with omitted trailing fields zero; (4) larger structure with zero extension bytes accepted; (5) larger structure with nonzero unknown tail -> `E2BIG`; (6) size above PAGE_SIZE -> `E2BIG` on the pinned v6.8 implementation; (7) invalid flag/mode/resolve bits -> record actual `EINVAL`; (8) unavailable syscall -> `ENOSYS`; (9) seccomp-denied syscall -> `EPERM`. For rustix, verify the compiled 1.1.6 wrapper's exact OpenHow layout and size for both selected backends/target configurations. The public API's three arguments do not expose arbitrary structure-size negotiation; do not imply that application code can vary size through this wrapper without a lower-level syscall path.

**Policy:** the accepted application path must use a known, fully initialized ABI structure and supported flags. Any `E2BIG`, `EINVAL`, `ENOSYS`, `EPERM` or other error is a hard admission failure unless a narrowly specified and separately proven retry rule applies. Never respond by dropping resolve flags or falling back to unrestricted path resolution.

Evidence: [Linux openat2(2) extensibility and errors](https://man7.org/linux/man-pages/man2/openat2.2.html), [Linux v6.8 openat2 UAPI](https://github.com/torvalds/linux/blob/v6.8/include/uapi/linux/openat2.h), [Linux v6.8 syscall implementation](https://github.com/torvalds/linux/blob/v6.8/fs/open.c), [rustix 1.1.6 documentation](https://docs.rs/crate/rustix/1.1.6). Source/API review only; no ABI probe, compile, seccomp, kernel matrix or runtime test was run. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §145 — rustix backend selection, target coverage and exact-version evidence boundary

The current repository lockfile pins rustix 1.1.6 (checksum `e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa`), linux-raw-sys 0.12.1 (checksum `32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53`) and libc 0.2.192 (checksum `8cccbe505377e09edd634cc071be482879f2a2c6e8503a71693da34dba924308`). These are presently transitive dependencies, not an application-level backend contract.

The rustix 1.1.6 release README documents two selectable backends: `linux_raw` uses raw Linux syscalls and is enabled by default on its supported Linux architecture set (x86-64, x86, aarch64, riscv64gc, powerpc64le, ARM v5+, mipsel and mips64el); `libc` is selected with the `use-libc` feature or `--cfg=rustix_use_libc`. The same release README explicitly says rustix does not dynamically detect `openat2` availability and that callers must handle `NOSYS`. Backend selection is therefore a build configuration decision, not a runtime capability fallback. A target outside the documented `linux_raw` set must not be assumed to use that backend.

The public `fs::openat2` API accepts a directory handle, path, open flags, mode and resolve flags, returning `OwnedFd`; the `fs` feature is required. The API's documented error contract requires the caller to handle `NOSYS`. This does not authorize retrying with `open`, `openat`, canonicalization, or weaker resolve flags.

**Exact-version source limitation:** the repository lockfile establishes the exact rustix 1.1.6 package identity, and its release README establishes the backend-selection and capability-detection statements above. The browsable backend source currently available for inspection is not demonstrably the exact 1.1.6 crate archive. It shows a Linux-raw implementation issuing `__NR_openat2` with an initialized `open_how` and its structure size, and a separate libc-backend source mirror showing a Linux-kernel-gated direct `SYS_OPENAT2` syscall path. Those source snapshots are useful leads, but must not be represented as a verified source audit of the exact locked 1.1.6 artifact. In particular, the exact 1.1.6 backend syscall mapping, cfg gates and error conversion remain to be checked against the checksum-pinned crate archive before accepting rustix as the production wrapper.

**Required backend fixture SNP-ALLOC-093:** for each actual NeuralCore Linux CI target, record the exact target triple, rustix version/checksum, enabled Cargo features, selected backend and compiler cfg. Compile the direct wrapper with `fs` under the default backend and, where supported, the explicit `use-libc` backend. Verify that both backend configurations reach the kernel `openat2` operation (not a compatibility emulation), preserve the requested `open_how` fields/size, and surface `ENOSYS` and policy-denial errors without silently switching APIs. Add a syscall-trace or controlled-kernel assertion that no unrestricted `open`/`openat`/canonicalize fallback occurs after a failed `openat2`. Also verify that unsupported target/backend combinations fail at build/configuration time rather than silently changing the security contract. The exact 1.1.6 source archive must be checked before marking the source-review subcase complete.

**Decision:** rustix remains a plausible safe API wrapper, not yet an accepted dependency or backend choice. NeuralCore must select and pin its Linux target/backend deliberately; runtime probing must remain fail-closed. This is a documentation/source review only: no crate extraction, compile, syscall trace, kernel test, source change, Cargo change or benchmark was performed.

Evidence: [rustix 1.1.6 release README](https://docs.rs/crate/rustix/1.1.6/source/README.md), [rustix openat2 public API](https://docs.rs/rustix/latest/i686-unknown-linux-gnu/rustix/fs/fn.openat2.html), [Linux-raw backend source snapshot](https://docs.rs/rustix/latest/src/rustix/backend/linux_raw/fs/syscalls.rs.html), [libc backend source mirror](https://embarkstudios.github.io/rust-gpu/api/src/rustix/backend/libc/fs/syscalls.rs.html). The two backend source snapshots are explicitly not treated as exact-version 1.1.6 evidence. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §146 — NeuralCore's actual Linux target and CI backend coverage

The current workspace manifest declares only `tempfile = "=3.27.0"` as a dependency that brings rustix transitively; NeuralCore does not directly declare rustix. Cargo.lock records tempfile 3.27.0 depending on rustix 1.1.6. The workspace manifest has no Linux target-specific dependency declaration or explicit rustix feature/backend selection.

The repository's current `.github/workflows/rust-ci.yml` pins the Linux CI target to `x86_64-unknown-linux-gnu` on `ubuntu-24.04`; its other matrix entry is `x86_64-pc-windows-msvc` on `windows-2025`. Thus the currently evidenced Linux target set is one target triple, not the full architecture list rustix supports. Do not require a speculative cross-architecture matrix unless NeuralCore formally expands its supported targets.

The CI workflow runs formatting, workspace check/clippy/tests/docs/build and demos/benchmarks with `--locked`, but it does not explicitly declare rustix as a direct dependency, select `use-libc`, or run a dedicated `openat2` target/backend test. `--all-features` applies to workspace package features; it is not proof that every feature of every transitive dependency is activated. The passing general Rust CI therefore validates the repository's existing workspace under its current dependency graph, not the proposed direct rustix/openat2 integration or alternate libc backend.

**Required scope correction:** SNP-ALLOC-093's immediate acceptance matrix is narrowed to the currently declared Linux target `x86_64-unknown-linux-gnu`, with default `linux_raw` as the first candidate. Add a separate explicit `use-libc` compile/runtime lane only if that backend is intended to be supported in production. Windows remains a separate Store implementation and is not a rustix/openat2 target. If future supported Linux targets are added, extend the matrix at that time.

**Required fixture SNP-ALLOC-094:** build an explicit minimal Linux probe against the exact direct rustix dependency and `fs` feature intended by the accepted design. Record target triple, rustc version, dependency feature tree, selected backend and crate checksums. Exercise successful `openat2`, symlink rejection, selected mount policy, ENOSYS and EPERM; trace the syscall sequence and prove there is no weaker fallback. If `use-libc` is not a production-supported backend, mark it unsupported rather than implying CI covers it. The general workspace CI passing on its current HEAD is not a substitute for this probe.

Evidence: repository `Cargo.toml`, `Cargo.lock`, and [Rust CI workflow](https://github.com/seacanfly/NeuralCore/blob/main/.github/workflows/rust-ci.yml); workflow target matrix is x86_64 Linux and x86_64 Windows. This is a source/configuration audit only. No feature-tree command, direct dependency build, openat2 probe, syscall trace, runtime test or benchmark was run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## §147 — exact rustix 1.1.6 openat2 syscall and errno conversion audit

**Scope and exact source identity:** the annotated upstream tag `v1.1.6` resolves to rustix source commit `4a563ad698b2c20ff848515821023d2265a788d0` (tag object `fbbbe8d85fb0b3ae7aad2518f048d0149cadaa38`). The release-tag source was inspected, including `src/backend/linux_raw/fs/syscalls.rs`, `src/backend/linux_raw/io/errno.rs`, `src/backend/libc/fs/syscalls.rs`, `src/backend/libc/io/errno.rs` and `src/weak.rs`. This establishes the source at the official release tag. It does not independently prove byte-for-byte identity between the Git tag tree and the checksum-pinned crates.io archive in Cargo.lock; that archive-to-tag checksum comparison remains outstanding.

**linux_raw backend:** the release-tag `openat2` implementation calls `syscall_readonly!(__NR_openat2, ...)` and passes an initialized `open_how` containing flags, mode and resolve plus `size_of::<open_how>()`; the result is passed to `ret_owned_fd`. The raw Linux errno decoder recognizes the kernel error range `-4095..0`, decodes the negated code into `Errno`, and returns it as an `io::Result` error. `NOSYS` and `PERM` are distinct constants backed by `ENOSYS` and `EPERM`. The implementation contains no retry or alternate open-family call in this `openat2` path.

**libc backend on Linux:** the release-tag `backend/libc/fs/syscalls.rs` has a Linux-kernel-gated `openat2` implementation that declares syscall number `SYS_OPENAT2 = 437` and invokes the `syscall!` macro. On `linux_kernel`, `src/weak.rs` expands this macro to a direct `libc::syscall` call; it is not the `weak_or_syscall!` macro. `ret_owned_fd` treats the libc syscall failure sentinel `-1` as an error and reads the thread-local OS errno. The libc Errno representation retains the positive OS error value; `NOSYS` and `PERM` are distinct constants. This `openat2` path does not fall back to `openat`, `open`, canonicalization or a weaker resolution request. Do not generalize from unrelated libc APIs that deliberately use `weak_or_syscall!` or contain their own `NOSYS` fallback branches.

**Conclusion:** for both release-tag backend implementations, syscall absence (`ENOSYS`) and policy denial (`EPERM`) remain separately observable, and the `openat2` call path itself does not perform a weaker fallback. This closes the exact-release-tag source-review subcase left open in §145, but does not close the archive checksum cross-check, Cargo backend selection, compilation, kernel/seccomp runtime tests or syscall-trace evidence. The current NeuralCore target remains `x86_64-unknown-linux-gnu`; `linux_raw` is the immediate candidate. `use-libc` remains a separately conditional lane only if accepted as a supported production backend.

**Required fixture SNP-ALLOC-095:** on the actual target and each backend explicitly supported by the accepted design, record rustix 1.1.6 tag/source identity and Cargo archive checksum, target triple, compiler, Cargo feature tree and selected backend. Force an unsupported-syscall environment and a seccomp-denied environment; assert that the public result is respectively `Err(Errno::NOSYS)` and `Err(Errno::PERM)` (or the exact documented public error representation), with no conflation. Trace both failed calls and assert that no `open`, `openat`, canonicalize, reduced-resolve or other fallback syscall follows. Also exercise an ordinary kernel `openat2` success and an ordinary policy/flag rejection to ensure the observed errno comes from the actual syscall path. Record syscall number, arguments, open_how bytes/size, return register or libc errno, and FD ownership on success. No retry may discard resolve flags.

**Evidence:** [rustix v1.1.6 annotated release tag](https://github.com/bytecodealliance/rustix/tree/v1.1.6), [release-tag Linux-raw openat2 implementation](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/backend/linux_raw/fs/syscalls.rs), [release-tag Linux-raw errno conversion](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/backend/linux_raw/io/errno.rs), [release-tag libc openat2 implementation](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/backend/libc/fs/syscalls.rs), [release-tag syscall macro](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/weak.rs). Source review only; no crate archive hash comparison, compile, kernel/seccomp test, syscall trace, runtime test or benchmark was run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## §148 — rustix 1.1.6 release-tag versus Cargo archive identity boundary

The §147 audit now has a verified upstream Git release-tag source identity: annotated tag object `fbbbe8d85fb0b3ae7aad2518f048d0149cadaa38` resolves to commit `4a563ad698b2c20ff848515821023d2265a788d0`. NeuralCore's Cargo.lock independently pins rustix 1.1.6 to the crates.io package checksum `e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa`. These facts establish the source tag and the expected package archive digest separately; they do not prove that the published archive was built from that exact tag commit.

Attempts in this review environment to retrieve the `rustix-1.1.6.crate` archive from `static.crates.io` failed, and the crates.io API/sparse-index endpoints were not directly retrievable through the available fetch path. Therefore no local SHA-256 was computed and no byte-for-byte archive-to-tag source comparison was performed. Do not mark the package-archive identity check passed based only on Cargo.lock, a matching checksum copied from another lockfile, docs.rs metadata, or a Git tag.

**Required verification procedure SNP-ALLOC-096:** on a normal Rust build runner with crates.io access:
1. Run `cargo fetch --locked --target x86_64-unknown-linux-gnu` using the repository's committed Cargo.lock.
2. Locate the cached archive `rustix-1.1.6.crate` under Cargo's registry cache and compute SHA-256; compare exactly with the Cargo.lock checksum above.
3. Unpack that exact archive into a temporary directory. Inspect `.cargo_vcs_info.json` if present and record its Git SHA; do not assume the metadata exists.
4. Compare the relevant published source files (`src/backend/linux_raw/fs/syscalls.rs`, `src/backend/linux_raw/io/errno.rs`, `src/backend/libc/fs/syscalls.rs`, `src/backend/libc/io/errno.rs`, `src/weak.rs`) with the corresponding files at the official release-tag commit. Record exact file hashes and any packaging-generated or intentionally omitted files.
5. Verify the archive's embedded package version is 1.1.6 and preserve the archive digest, source commit, target triple, Cargo version and command output as CI artifacts or audit evidence.
6. If the archive hash does not match Cargo.lock, stop and investigate registry/cache/proxy integrity; do not substitute a different archive or silently update the lockfile.

**Pass criteria:** the locally downloaded archive's SHA-256 equals the lockfile checksum; its embedded package version is 1.1.6; the relevant backend files are byte-identical to the inspected release-tag source (or every difference is explained by packaging metadata); the result is reproducible on a clean runner. This procedure is an evidence-collection task, not authorization to change Cargo.toml/Cargo.lock or to add a direct rustix dependency.

Current status: NOT VERIFIED. The source-level conclusions in §147 remain limited to the official Git release tag. No archive was downloaded, no checksum computed, no extracted-source comparison, build, runtime test or benchmark was performed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §149 — rustix openat2 OwnedFd boundary and SnapshotStore path-operation closure audit

The exact rustix v1.1.6 release-tag public wrapper at commit `4a563ad698b2c20ff848515821023d2265a788d0` defines `fs::openat2<Fd: AsFd, P: path::Arg>(dirfd, path, oflags, mode, resolve) -> io::Result<OwnedFd>`. It converts the path argument to a C string, borrows the supplied descriptor through `AsFd`, calls the backend syscall, and returns an owned descriptor on success. The generic `AsFd` parameter does not itself prove that the supplied descriptor is a retained directory FD: rustix's `fs/at.rs` documentation also describes the special CWD and ABS dirfd values for *at APIs. The caller must deliberately retain the successful `OwnedFd`, open the target with directory semantics, and verify the opened object with descriptor-based metadata before treating it as the Store root.

The same `fs/at.rs` source exposes descriptor-relative operations including `openat`, `mkdirat`, `unlinkat`, `renameat`, `readlinkat` and related *at calls, all parameterized by `AsFd`. The important contract is not merely “call openat2 once”: every later Store filesystem operation must be rooted in the retained directory FD, and each operation's path/leaf semantics must be constrained. `openat2` admission alone does not automatically make later path-based `std::fs` calls relative to that FD.

A source audit of current `main` `src/persistence/store.rs` confirms that the existing Store remains path-based after admission:
- `SnapshotStore::open` canonicalizes a `PathBuf`, then separately calls `fs::metadata`.
- `acquire_lock` builds a lock-file path and uses `OpenOptions::open`.
- `inspect_slot` calls `symlink_metadata(path)`, then separately `File::open(path)`; the metadata check and open are distinct path resolutions.
- `cleanup_stale_temps` uses `read_dir(directory)`, `entry.path()`, `symlink_metadata(path)` and `remove_file(path)`.
- save/migration create temporary files with `tempfile::Builder::tempfile_in(&self.directory)`, write and sync them, then convert to a temporary path.
- Linux publication calls `fs::rename(temporary_path, destination_path)`, then reopens the parent path with `File::open(parent)` for directory sync.
These are not claims that current behavior has been changed; they identify the complete migration surface that a future retained-dirfd implementation must cover.

**Security/semantic boundary:** an open directory FD pins the opened directory object for subsequent descriptor-relative operations; renaming or replacing the pathname later does not retarget that already-open FD. It does not guarantee that the directory remains at the same pathname or remains beneath its former parent if another actor with sufficient permissions can rename it. The accepted contract must therefore state whether the Store promises stable object identity only, or also requires namespace immobility/ownership controls. A one-time `RESOLVE_BENEATH` check constrains that resolution; it is not a perpetual guarantee against later renames of the opened directory. Likewise, a dirfd does not make arbitrary multi-component child paths safe by itself. Prefer validated single-component Store leaf names for the fixed lock/slot/temp names; use constrained `openat2` for any future nested relative path. Avoid a metadata-then-open pair on the same untrusted pathname; open first with no-follow/appropriate nonblocking semantics, then validate the resulting FD with descriptor metadata.

**Required future closure:** keep the root `OwnedFd` alive for the complete Store lifetime and use its borrowed FD for lock, slot, temp, cleanup, replace and directory-sync operations. Preserve the existing same-directory temp publication and crash-durability sequence: create unique temp relative to the root, write, sync the temp file, atomically rename within that same root, then sync that same directory FD. Do not close the temp file and return to path-based rename. Preserve OS-lock identity and ensure every error path releases owned descriptors/locks exactly once. Any directory iteration and stale-temp removal must operate on entries from the retained directory and unlink by validated leaf name, not by a reconstructed absolute path.

**Evidence:** [rustix v1.1.6 public openat2 wrapper](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/fs/openat2.rs), [rustix v1.1.6 *at API definitions and dirfd contract](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/fs/at.rs), [NeuralCore current-main Store implementation](https://github.com/seacanfly/NeuralCore/blob/main/src/persistence/store.rs). This is source/API and operation-inventory review only. No code changes, compile, race test, descriptor-leak test, syscall trace, runtime test or benchmark was performed. The archive-to-tag identity check in §148/SNP-ALLOC-096 remains NOT VERIFIED. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §150 — rustix directory iteration API and stale-temp cleanup race boundary

The exact rustix v1.1.6 source at release commit `4a563ad698b2c20ff848515821023d2265a788d0` provides `fs::Dir::read_from<Fd: AsFd>(&fd)`. Both the Linux-raw and libc backend implementations create an independent directory-stream descriptor rooted at the supplied directory FD (the inspected implementations obtain `openat(fd, ".")` with close-on-exec; the libc backend explicitly explains why it avoids sharing mutable directory-stream file-description state). `Dir::read()` yields `DirEntry`; `file_name()` returns a `CStr`, while `file_type()` is derived from the directory-entry type field. This gives a supported descriptor-rooted replacement for the current `fs::read_dir(&self.directory)` enumeration without reconstructing an absolute directory path.

The API inventory in the same exact release includes `openat`, `statat`, `unlinkat`, and `renameat` with `AsFd` directory descriptors. These primitives can keep the operation anchored to the retained root FD. However, anchoring every call to the same FD does not make a multi-step name check atomic:
- A directory entry can be replaced after enumeration and before metadata inspection.
- A name can be replaced again after metadata inspection and before `unlinkat`.
- `DirEntry::file_type()` is an enumeration hint derived from dirent metadata, not a stable opened-object identity.
- `statat(..., SYMLINK_NOFOLLOW)` followed by `unlinkat(name)` still has a check/use race if an actor can concurrently mutate the directory.
- `unlinkat` operates on the directory entry currently bound to the supplied name; it does not accept the previously checked FD as an object identity token.

Current-main `cleanup_stale_temps` enumerates with `fs::read_dir`, converts each name to a lossy string, reconstructs `entry.path()`, calls `symlink_metadata`, then calls `remove_file(path)`. A future dirfd conversion should use the CStr leaf name directly (with exact byte-prefix/suffix matching, not lossy Unicode conversion), reject empty, `.`, `..`, slash-containing or otherwise invalid leaf names, and call `unlinkat(root_fd, leaf, empty_flags)` only under a deliberately accepted cleanup threat model. The use of a single-component leaf prevents path traversal but does not eliminate concurrent same-directory replacement.

**Unresolved threat-model decision:** the current source describes the Store directory as application-controlled, but that phrase does not establish ownership/mode requirements or exclude another process running as the same user from mutating it. The planning contract must decide whether concurrent untrusted writers to the Store directory are out of scope and how that premise is enforced (directory ownership/permissions and deployment assumptions), or whether a stronger design is required. A process-local/cooperative OS lock is not proof that every actor with directory write permission honors the lock. Do not claim that dirfd-relative cleanup alone makes check-then-unlink race-free. If same-user hostile mutation is in scope, the design must state the residual race and a safe containment strategy rather than implying that a metadata check binds the later unlink to the same inode.

**Required future cleanup controls:** (1) enumerate via `Dir::read_from(&root_fd)`; (2) match raw CStr bytes against the exact generated temp-name grammar; (3) record `d_type` only as a hint; (4) use a descriptor-relative no-follow inspection policy if required; (5) test replacement between enumeration, inspection and unlink; (6) prove that even raced names cannot escape the Store root or delete outside the allowed temp-name namespace; (7) test directory removal/rename while the iterator is alive; (8) define whether concurrent same-user directory writers are excluded by the accepted threat model. Directory enumeration and deletion must remain rooted in the retained FD.

**Evidence:** [rustix v1.1.6 directory iterator Linux-raw source](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/backend/linux_raw/fs/dir.rs), [rustix v1.1.6 directory iterator libc source](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/backend/libc/fs/dir.rs), [rustix v1.1.6 descriptor-relative APIs](https://github.com/bytecodealliance/rustix/blob/4a563ad698b2c20ff848515821023d2265a788d0/src/fs/at.rs), [NeuralCore current-main Store implementation](https://github.com/seacanfly/NeuralCore/blob/main/src/persistence/store.rs). Source/API and threat-model review only. No code changes, compile, race test, runtime test, syscall trace or benchmark. SNP-ALLOC-097 remains a future fixture; new SNP-ALLOC-098 records the cleanup replacement race. SNP-ALLOC-096 archive-to-tag identity remains NOT VERIFIED. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §151 — SnapshotStore lock-file identity, lifetime and pathname replacement

Current-main `src/persistence/store.rs` was inspected at blob `ce54d23756a37ef21e049c3207474144faebe0d9` (lines 556–581, 697–707). `acquire_lock` constructs `directory/.neuralcore-snapshot.lock`, opens it with read+write+`create(true)` and `truncate(false)`, then calls `File::try_lock` or `try_lock_shared`. `SnapshotLock` owns the `File`; its `Drop` explicitly calls `unlock()` and ignores the result. Thus lock lifetime is tied to the opened file handle plus the explicit unlock path, not to a continuously re-resolved pathname. The source comment says explicit unlock is intended to release even if duplicated/inherited descriptors still refer to the same open file description.

Rust's documented platform mapping is currently Unix `flock(LOCK_EX/LOCK_SH | LOCK_NB)` and Windows `LockFileEx` with fail-immediately semantics. On Linux, `flock` locks are associated with the open file description: unlinking or renaming the lock-file directory entry does not retarget the holder's FD. If another actor replaces the pathname with a new file, a later Store instance can open and lock the new inode while the first instance still holds the old inode's lock. Both calls can therefore report successful exclusion while protecting different objects (split-brain coordination). The lock is advisory on Linux; actors that ignore it can still write Store files. Do not extrapolate Linux inode semantics to Windows or remote filesystems without platform-specific evidence.

The current path open also follows a final-component symlink under ordinary `OpenOptions` behavior, and it does not validate the opened object as a regular file before attempting the lock. The documented application-controlled-directory premise does not itself prove ownership, permissions, absence of hostile same-user writers, or stable lock-file identity. The design must decide whether hostile mutation is excluded and how; otherwise it must define a stronger stable coordination mechanism. A descriptor-relative open alone prevents parent-path substitution but does not prevent unlink/replacement of the lock leaf by an actor with directory write permission.

**Required design controls:** retain the Store root FD; open the lock leaf relative to that FD with an explicit no-follow policy; validate the opened FD's type and identity; define creation/initialization race behavior; keep the lock file persistent and prohibit cleanup/rotation while any Store may be active; establish owner/mode and deployment assumptions or explicitly accept hostile same-user replacement risk. Preserve shared/exclusive nonblocking behavior and `StoreBusy` mapping. Explicit unlock errors must not silently become an unexamined durability/security assumption; decide whether Drop can only best-effort unlock or whether lifecycle guarantees need a stronger owner wrapper.

**Required future tests:** (1) two independent processes, shared/shared success and shared/exclusive plus exclusive/exclusive contention; (2) holder keeps FD/lock while the pathname is unlinked/replaced, then a second process attempts lock through the replacement; record device/inode (or Windows file identity), handle identity and both outcomes; (3) symlink, dangling symlink, FIFO, directory, device/special-file and hard-link cases, with no unintended blocking or external-file lock; (4) lock-leaf replacement during open/create and immediately after acquisition; (5) drop, explicit unlock, duplicated/inherited descriptor and process-exit lifetime; (6) Linux, Windows and each admitted filesystem/backend separately; (7) non-cooperating writer behavior, since advisory locks do not enforce exclusion against it.

**Evidence:** [Rust `File` lock API and platform mapping](https://doc.rust-lang.org/std/fs/struct.File.html), [Linux `flock(2)` open-file-description semantics](https://man7.org/linux/man-pages/man2/flock.2.html), current [SnapshotStore source](https://github.com/seacanfly/NeuralCore/blob/main/src/persistence/store.rs). Source/API and threat-model review only. No lock-race test, multi-process test, runtime test, syscall trace or benchmark was run. New SNP-ALLOC-099 records these controls. SNP-ALLOC-097/098 remain future/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §152 — Store root admission does not enforce the “application-controlled” directory premise

Current-main `src/persistence/store.rs` blob `ce54d23756a37ef21e049c3207474144faebe0d9`, lines 218–252, shows `SnapshotStore::open` validating limits, calling `fs::canonicalize(directory)`, then separately calling `fs::metadata(&directory)` and checking only `metadata.is_dir()`. The method does not create the directory (the doc says it must already exist), inspect owner/group/mode/ACL, reject a shared-writable directory, retain an opened directory handle, or bind the metadata check to the object later used by Store operations. The canonicalize and metadata operations are separate pathname resolutions. The source's phrase “application-controlled local directory” is therefore an assumption, not an enforced admission condition.

This gap interacts with §§149–151: later Store operations are path-based; a future retained root FD would pin the opened directory object, but would not itself prove that the directory was safely established, private to the application, or immune to same-UID writers. On Unix, mode bits and owner/group are useful evidence but do not protect against another process running under the same UID; ACLs and supplementary groups may also affect effective access. On Windows, a meaningful policy needs DACL/security-descriptor evaluation, not a Unix-style mode-bit translation. A check performed once can also become stale if the directory or an ancestor can be renamed/replaced by an actor with sufficient permissions.

**Design decision required:** define the adversary and deployment model before choosing permission checks. At minimum distinguish (A) unrelated users/processes with different credentials, (B) processes sharing the same UID/account, (C) privileged administrators/root, and (D) network/remote filesystem administrators or servers. State which are in scope. If same-UID hostile processes are excluded, say so explicitly: ordinary owner/mode checks cannot distinguish trusted from hostile processes sharing that identity. If they are in scope, file permissions alone are not a sufficient boundary; use a stronger process/service boundary or explicitly accept residual mutation risk. Do not claim that `canonicalize + metadata.is_dir`, a retained FD, or a cooperative lock establishes private ownership.

**Required admission evidence:** on Unix, record opened-object device/inode, uid/gid, mode, ACL/effective access context, ancestor ownership/write permissions and mount/filesystem; on Windows, record volume/file identity and effective DACL access for the service/application principal. Define whether symlinked input paths are accepted or rejected, and make root resolution plus validation refer to the same opened object. Verify directory and ancestor rename/replacement windows. Keep platform policies distinct and document network filesystem exclusions/acceptance explicitly.

**Required future tests:** (1) owned private directory; (2) wrong owner; (3) group/other writable modes and ACL grants; (4) same-UID concurrent writer, including lock-leaf replacement and temp-entry replacement; (5) ancestor directory writable by another principal; (6) symlinked root and path replacement between canonicalization and open/metadata; (7) directory rename while retained FD remains open; (8) Windows DACL allow/deny inheritance and reparse-point cases; (9) admitted local vs network filesystems. Tests must verify the actual opened directory object, not only the original path string.

**Evidence:** current [SnapshotStore::open source](https://github.com/seacanfly/NeuralCore/blob/main/src/persistence/store.rs); Rust [filesystem metadata and permissions API](https://doc.rust-lang.org/std/fs/struct.Metadata.html). Source review only. No permission/ACL probe, path-race test, runtime test, syscall trace or benchmark was run. SNP-ALLOC-100 records this admission contract. SNP-ALLOC-097/098/099 remain future/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §153 — Snapshot slot metadata check and open are not bound to the same file object

Current-main `src/persistence/store.rs` blob `ce54d23756a37ef21e049c3207474144faebe0d9`, lines 590–647, was re-read. `inspect_slot` first calls `fs::symlink_metadata(path)`, rejects a symlink/non-regular entry and checks the reported length, then separately calls `File::open(&path)` and reads through that handle. The metadata result is therefore about the directory entry observed by the first pathname resolution; it does not prove the object subsequently opened is the same object. Ordinary `File::open` follows a final-component symlink. If a directory writer replaces the slot between the two operations, the open can follow a newly installed symlink or open a different file type/object. This is the same class of name-to-object race already identified for the lock leaf, but it directly affects snapshot payload input.

The subsequent `take(max_envelope_bytes + 1)` does provide a hard read-count bound for bytes consumed from the opened handle, so a concurrent growth does not make this particular read unbounded. It does not bind the prior type/length check to that handle, prove the opened object is a regular file, or prevent an unexpected open from blocking/triggering special-file behavior. The pre-open metadata length can also become stale if the entry is replaced or modified. Do not claim the current metadata check is a race-free symlink defense.

**Required design controls:** open each slot relative to the retained Store root FD with an explicit no-follow policy; obtain metadata from the resulting opened FD and validate that exact object is a regular file before reading; preserve the existing max+1 bounded-read rule and error/recovery semantics. Consider special-file open behavior before choosing flags: an FD-based post-open type check alone may be too late if opening a substituted FIFO/device can block or have side effects. The accepted design must specify safe open flags/ordering per platform and must not silently fall back to path-based `File::open`. Keep the existing policy that a symlink/non-regular slot is invalid or rejected, but define its exact error/recovery mapping.

**Required future tests:** (1) ordinary regular slot and exact max/max+1 lengths; (2) replace regular slot with symlink between metadata and open, targeting an external valid snapshot; assert external bytes are never consumed; (3) replace with dangling symlink, FIFO, directory, device/special file and hard link; assert no unintended block, external read or mutation; (4) replace with another regular file and mutate/grow/shrink between metadata and open/read; assert opened-FD metadata controls admission and max+1 remains the memory/read ceiling; (5) race slot A/B inspection while a cooperative writer holds the lock and while a non-cooperating directory writer ignores it; (6) verify two-slot fallback, unsupported-version handling and recovery reporting remain unchanged; (7) Linux and Windows separately, including reparse-point semantics on Windows.

**Evidence:** current [SnapshotStore::inspect_slot source](https://github.com/seacanfly/NeuralCore/blob/main/src/persistence/store.rs). Source review only. No race harness, special-file probe, multi-process test, runtime test, syscall trace or benchmark was run. New SNP-ALLOC-101 records the opened-object identity and special-file controls. SNP-ALLOC-097..100 remain proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §154 — Snapshot publication durability claims differ across Linux and Windows

Current-main `src/persistence/store.rs` lines 452–520 and 789–847 show the common publication sequence: encode and validate the envelope, create a same-directory temporary file, write all bytes, call `sync_all()` on the temporary file, then consume it into a path (closing the handle) and call platform-specific replacement.

**Linux path:** `fs::rename(temporary, destination)` performs the namespace replacement. On success, the code then reopens `destination.parent()` by pathname and calls `sync_all()` on that directory. The code distinguishes failure before rename from failure after rename: post-rename failure is reported as `CommitDurabilityUncertain`, which correctly avoids claiming that the commit was not published. Linux rename semantics document atomic replacement of an existing destination for concurrent pathname observers; that atomicity is distinct from crash durability. The explicit directory sync is required because syncing the file alone does not necessarily persist the containing directory entry. However, the current parent-directory reopen is pathname-based, not tied to a retained root FD; it can resolve a different parent if the directory namespace is concurrently changed. §§149 and 152–153 therefore remain prerequisites for a complete identity guarantee.

**Windows path:** the code calls `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH` after closing the temporary file handle. Microsoft documents `MOVEFILE_REPLACE_EXISTING` as replacing an existing destination subject to ACL requirements. Microsoft documents `MOVEFILE_WRITE_THROUGH` as not returning until the move is actually moved on disk, and specifically guarantees flushing when the operation is performed as a copy-and-delete; the documentation does not describe it as the same explicit file-handle-plus-parent-directory flush sequence used on Linux. It must not be described as equivalent to Linux `fsync(file) + rename + fsync(directory)`, nor as a universal hardware/power-loss guarantee. The current code maps a successful call directly to `WindowsMoveFileExWriteThrough`, while a failed call is classified as pre-publication; the exact failure/publication boundary and filesystem behavior require platform testing rather than assumption.

**Required design clarification:** define what the public `DurabilityConfirmation` values promise: atomic visibility, OS-requested flush completion, crash-recovery expectation under a named filesystem/storage stack, or a stronger guarantee. Keep these concepts separate. Do not call a successful Windows flag result equivalent to Linux directory fsync. For Linux, use the retained root directory handle for post-rename sync once the FD-rooted operation design is accepted; do not reopen the parent path. Define behavior for unsupported directory sync, sync errors after publication, and filesystems that reject or weaken these operations. For Windows, pin OS build, filesystem, volume type, storage stack and relevant cache/flush behavior; test replace-existing, sharing/ACL denial and post-success restart/power-loss recovery. Same-directory temporary creation is important to prevent an unintended cross-volume copy path, but verify the actual source and destination volume identity.

**Required future tests:** (1) inject failure before temp write, during partial write, after file sync, before replacement, after successful Linux rename but before directory sync, and during directory sync; verify old/new slot visibility and `CommitDurabilityUncertain` generation/slot reporting; (2) Linux crash/reboot recovery tests on every admitted filesystem, with file sync and directory sync traced separately; (3) Windows same-volume replacement, destination absent/present, ACL denial, sharing violation, local fixed disk and any admitted remote/removable volume cases; (4) record exact Win32 error and resulting source/destination state after failure—do not infer failure means not published without evidence; (5) verify same-directory temp and source/destination volume identity; (6) test concurrent root/ancestor rename and ensure Linux directory sync is on the same retained root object used for publication; (7) define what the API reports after post-publication uncertainty and how callers recover by reloading generation/hash.

**Evidence:** [Linux rename(2) semantics](https://man7.org/linux/man-pages/man2/rename.2.html), [Linux fsync(2) directory-entry durability note](https://man7.org/linux/man-pages/man2/fsync.2.html), [Microsoft MoveFileExW flags](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw), current [SnapshotStore publication source](https://github.com/seacanfly/NeuralCore/blob/main/src/persistence/store.rs). Source and documentation review only. No crash/reboot test, storage fault injection, syscall trace, Windows volume test or benchmark was run. New SNP-ALLOC-102 records cross-platform publication semantics and fault controls. SNP-ALLOC-097..101 remain proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 155. Named temporary-file ownership and destructor cleanup are pathname-based

Current-main `save_internal` and `migrate_to_current` create a named temporary file with `tempfile::Builder::tempfile_in`, write and sync it, then call `into_temp_path()` before replacement. The pinned dependency is `tempfile = 3.27.0`. The browsable tempfile 3.27.0 source snapshot shows `TempPath::drop` calling `fs::remove_file(&self.path)` and discards the result; explicit `close()` also removes by pathname. Thus the post-close cleanup owner is a pathname, not a retained file identity or directory-relative leaf operation.

This creates a distinct lifecycle question from stale-temp enumeration (§150): after the original temp entry is removed/replaced by another actor, a later `TempPath` destructor can unlink the replacement at that name. The tempfile documentation also describes named-temp cleaners removing a pathname and a later path operation reaching an attacker-created replacement. The Store's same-directory location avoids the system-wide temp-directory case, but it does not itself prove that its directory cannot be modified by another same-UID process. The current threat model in §152 must explicitly decide whether such writers are excluded or defended against.

The normal success path renames the temp name into the inactive slot; the subsequent `TempPath` drop attempts to remove the old name and silently ignores the expected not-found result. Pre-replacement errors after `into_temp_path` rely on the same silent destructor cleanup. A process exit/crash bypasses Rust destructors, leaving a named temp for later stale cleanup. These are separate outcomes and must not be conflated.

**Required future contract:** keep temp ownership bound to the created object while its handle is open; perform publication and failure cleanup relative to the retained Store directory FD; never let a destructor perform an unchecked path-based delete in a directory where replacement is in scope. Specify whether successful rename consumes/disarms cleanup ownership, how a failed publication removes only the original entry, how cleanup errors are surfaced or recorded, and how crash-orphaned temps are handled on the next exclusive open. Do not assume `TempPath` drop is identity-safe. Any alternative must be justified against the checksum-pinned crates.io tempfile 3.27.0 archive and platform behavior. NeuralCore main Cargo.lock pins tempfile 3.27.0 to crates.io checksum `32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd`; the published docs.rs 3.27.0 source view and its version-labelled package metadata corroborate the version, and a separate published Cargo.lock view shows the same checksum. The actual `.crate` archive bytes have not yet been downloaded and hashed in this environment, so byte-for-byte archive verification remains open.

SNP-ALLOC-103 now pins normal success, every pre-publish failure, replacement failure, post-publish durability uncertainty, process termination without destructors, same-name substitution before cleanup, and subsequent stale-temp recovery. Source/API review only. No runtime race, destructor, crash, fault-injection or benchmark test was run. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 156. Store root is described as application-controlled but that trust boundary is not established

Current-main `SnapshotStore::open` documents that the caller must provide an existing, application-controlled local directory. The implementation canonicalizes the supplied path, calls `fs::metadata`, and verifies only that the resulting target is a directory. Canonicalization and metadata follow path resolution; the implementation does not retain a directory handle, inspect owner/ACL/mode, reject group/world-writable roots, or establish that the directory cannot be modified by another process. This is a caller precondition, not an enforced property.

That distinction controls the interpretation of §§149–155. Descriptor-relative operations can anchor later lookup to the opened directory object, but they do not prevent another actor with directory write permission from renaming entries, replacing names, or changing the namespace. A cooperative advisory lock does not constrain a non-cooperating writer. Conversely, same-UID processes ordinarily share the user's discretionary access rights; a design cannot claim protection against an actively malicious same-UID process merely because the root directory is mode 0700 if that process runs as the same owner.

**Required decision:** state the exact supported threat model for the Store root: (a) trusted application-private directory and cooperative processes only; (b) hostile different-UID writers excluded by verified OS permissions/ACLs; and/or (c) hostile same-UID writers explicitly out of scope. If stronger protection is claimed, specify how owner, permissions/ACL inheritance, reparse points/mounts, ancestor replacement and directory-handle identity are verified on each platform. Do not imply `SnapshotStore::open` currently enforces these conditions.

**Required tests:** roots that are private, group/world writable, wrong-owner where testable, symlink/reparse-point supplied, renamed after open, and replaced at the original pathname; concurrent same-UID and different-UID writers where the platform test harness permits. Verify both the documented rejection/acceptance contract and whether subsequent descriptor-relative operations remain bound to the opened directory object. Tests must distinguish path rename from mutation within the retained directory.

SNP-ALLOC-104 records this trust-boundary matrix. Source review only; no permission/ACL, multi-user, root-rename or runtime test was run. SNP-ALLOC-097..103 remain proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §157 — Temp cleanup's same-object guarantee exceeds name-based unlink semantics

The cross-check of SNP-ALLOC-098, SNP-ALLOC-103 and SNP-ALLOC-104 found an acceptance-contract contradiction. SNP-ALLOC-103 currently says failure cleanup must never delete a substituted entry and its Pass condition says cleanup cannot delete a substituted entry. Yet the proposed descriptor-rooted cleanup path in SNP-ALLOC-098 uses `unlinkat(root_fd, leaf)`. On Linux, `unlinkat` resolves the current directory entry named by `leaf` relative to `dirfd`; it removes a name, not a previously inspected inode/object identity. A prior `statat(..., NOFOLLOW)` cannot make a later unlink conditional on that same object. The Linux man-pages describe `unlinkat` as deleting a name and resolving relative paths against `dirfd` ([unlink(2)/unlinkat(2)](https://www.man7.org/linux/man-pages/man2/unlinkat.2.html)). Directory-FD anchoring prevents path escape but does not close the same-name replacement window.

This is not merely a missing test. If a hostile same-UID process can mutate the Store directory between identity check and unlink, the proposed POSIX name-based operation cannot honestly promise that cleanup will remove only the original inode. The trust boundary in §156 already recognizes that mode/owner checks do not isolate a malicious process sharing the application's UID. Therefore the contract must be conditional: either (a) exclude hostile same-UID directory mutation through an explicit process/deployment trust boundary and enforce the different-UID ACL/permission boundary; then the implementation may rely on cooperative Store operations within that declared model; or (b) if hostile same-UID mutation is in scope, provide a platform-specific primitive/design that actually closes the replacement race, or explicitly accept and document the residual race. Do not claim that comparing inode/device immediately before `unlinkat` makes the unlink atomic.

**Required correction:** SNP-ALLOC-105 is the canonical resolution fixture. Reconcile the Pass wording of SNP-ALLOC-103 and the race semantics of SNP-ALLOC-098 with the chosen threat model. Separate (1) guaranteed behavior under the admitted threat model, (2) adversarial same-UID characterization tests that demonstrate the residual limit, and (3) any stronger platform-specific design that is independently proven. Windows deletion/rename semantics must be audited separately; do not assume POSIX behavior or promise equivalence.

**Required tests:** force a same-leaf replacement after no-follow inspection but before cleanup; record the exact object removed and whether the replacement survives. Run this as a characterization test even if same-UID writers are excluded from production scope. For the admitted production model, prove the directory write boundary prevents untrusted principals from executing that replacement. Test crash-orphan cleanup separately from live temp-owner cleanup, and ensure an uncertain post-publication outcome never triggers cleanup of the destination slot.

**Evidence and limits:** Linux man-pages define `unlinkat` as name-relative deletion, not object-handle deletion. Source/API and contract review only. No race harness, runtime test, syscall trace, Windows deletion test or benchmark was run. SNP-ALLOC-105 is proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §158 — Windows has handle-bound deletion candidates, but API/volume contract is not yet closed

The current-main Store implementation is still path based on Windows: stale-temp cleanup uses `fs::read_dir`, `symlink_metadata(path)` and `fs::remove_file(path)` (see `src/persistence/store.rs` cleanup implementation); slot publication calls `MoveFileExW(temporary_path, destination_path, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`. No retained Store directory HANDLE or handle-based deletion is currently used.

Microsoft documents several building blocks for a future Windows-specific design:

- `CreateFileW` with `FILE_FLAG_OPEN_REPARSE_POINT` opens the reparse point itself rather than following it; the returned HANDLE can therefore be inspected before any deletion decision. Without this flag, opening a symbolic link opens its target. See https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew.
- `GetFileInformationByHandleEx(FileIdInfo)` returns `FILE_ID_INFO`; Microsoft says the volume serial number plus 128-bit file ID can be compared to determine whether two open handles refer to the same file. See https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_id_info.
- The `FILE_INFO_BY_HANDLE_CLASS` enumeration includes `FileDispositionInfoEx` and `FileRenameInfoEx`. See https://learn.microsoft.com/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class.
- `FILE_DISPOSITION_INFORMATION_EX` defines `FILE_DISPOSITION_DELETE` and `FILE_DISPOSITION_POSIX_SEMANTICS`; the latter removes the link from the visible namespace when the delete handle is closed while existing handles may continue accessing data. See https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/ns-ntddk-_file_disposition_information_ex.
- `FILE_RENAME_INFO.RootDirectory` allows a relative destination name to be resolved against a directory HANDLE. See https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_rename_info.
- `NtCreateFile` documents a `RootDirectory` handle for opening a name relative to that directory. This is a lower-level native API candidate, not yet an accepted dependency or portability contract. See https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile.

**Important documentation gap:** the current `SetFileInformationByHandle` page's valid-class table lists `FileDispositionInfo` but does not list `FileDispositionInfoEx`, while the enum page lists `FileDispositionInfoEx` and the driver protocol documentation specifies its flags. This discrepancy must be resolved against the exact supported Windows SDK/runtime and file-system matrix before selecting the user-mode call path. Do not infer universal support merely from the enum member's existence, and do not silently fall back to legacy deletion if the stronger semantics are required. See https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle.

**Candidate cleanup protocol, not accepted:** enumerate a directory through a retained directory HANDLE and obtain per-entry identity (for example, `FileIdBothDirectoryInfo` where supported); open the candidate without following reparse points; inspect attributes/type and volume+file ID on the opened HANDLE; compare with the enumerated identity; only then apply a supported handle-based disposition to that same HANDLE. A replacement after open cannot redirect a disposition operation away from the opened file object. A replacement before open must be detected by the identity comparison. Directory-relative open, file-ID stability, hard-link behavior, reparse-point deletion, and remote/third-party filesystem support still require proof. A path-based open without a pre-observed identity is not sufficient to prove that the opened object was the entry previously enumerated.

This does not make a malicious same-UID directory writer harmless: such a writer can mutate names and can race before the first open; the threat-model boundary in §156/SNP-ALLOC-104 remains required. Handle-bound deletion narrows the post-open race but does not itself enforce the directory's ACL or prevent namespace changes.

**Required Windows tests:** same-name replacement before open and after open; compare volume+128-bit file IDs; regular file, symlink/junction/mount-point and other reparse tags; hard links; read-only attribute; open handles with each share-mode combination; mapped views; deletion pending/close timing; directory rename/replacement; local NTFS and ReFS plus every admitted removable/network filesystem; exact Windows build and SDK; verify FileDispositionInfoEx behavior and unsupported-class error handling. Test relative open against retained directory HANDLE and prove no path escape. Test handle-based rename publication separately from deletion, including destination replacement, ACL denial, sharing violation and same-volume constraints.

**Evidence and limits:** official Microsoft API/protocol documentation review and current-main source inspection only. No Windows runtime test, NTFS/ReFS/SMB test, race harness, syscall/API trace, Rust implementation or benchmark was run. SNP-ALLOC-106 is proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §159 — SnapshotStore cross-platform acceptance must be one end-to-end contract

The cleanup findings in §§155–158 expose a broader acceptance risk: root trust, slot inspection, locking, temporary ownership, cleanup, publication and durability are coupled namespace operations. Passing each API in isolation is insufficient if one stage re-resolves a path, switches directory objects, or assumes stronger identity/durability semantics than the next stage provides. SNP-ALLOC-107 now owns a single end-to-end acceptance matrix across Linux and Windows.

**New Windows documentation evidence:** Microsoft documents `FILE_ID_EXTD_DIR_INFO` as directory enumeration data containing a 128-bit `FileId`, returned by `GetFileInformationByHandleEx` for `FileIdExtdDirectoryInfo` / restart. The enum page states this class is unavailable before Windows 8 / Windows Server 2012; the structure page lists Windows Server 2012 for desktop apps. Microsoft also documents `GetFileInformationByHandleEx` support for ReFS and SMB 3.0 variants. These facts establish an enumeration/identity candidate, not handle-relative leaf-open or delete support. See https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_id_extd_dir_info, https://learn.microsoft.com/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class, and https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex.

The `SetFileInformationByHandle` discrepancy remains unresolved: the enum lists `FileDispositionInfoEx`, but the function's valid-class table lists only `FileDispositionInfo` among disposition classes. Do not infer that enumeration support implies extended disposition support, and do not claim ReFS/SMB enumeration support proves the whole cleanup protocol works on those filesystems. Exact user-mode SDK declarations, OS build, filesystem driver behavior, error codes and same-handle disposition must be independently demonstrated.

**End-to-end invariants required before acceptance:**
1. Root admission identifies the exact directory object and enforces the selected owner/permission/ACL threat boundary. Retain that object for the Store lifetime; a canonical path string alone is not identity.
2. Every lock, slot, temporary, cleanup and publication operation is rooted in that retained object. No later path-based reopen may silently switch to a renamed/replaced root.
3. Slot metadata and bytes must come from the same opened regular-file object; reject symlinks/reparse points and special objects before unbounded read or side effect.
4. Lock acquisition must identify and lock the intended lock-file object; test replacement while held and multi-process split-brain behavior on each platform.
5. Temporary creation must bind cleanup ownership to the created object. Failure cleanup, publication handoff, process termination and stale-orphan recovery are separate lifecycle cases.
6. Cleanup semantics must state whether deletion is name-bound or object-bound. Linux `unlinkat(dirfd, leaf)` remains name-bound; Windows handle disposition remains a candidate pending proof. Never claim a cross-platform atomic identity-conditional unlink.
7. Publication must define same-directory/same-volume constraints, replacement behavior, destination identity, ACL/sharing errors and what happens after publication but before directory durability confirmation.
8. Durability must define file-data flush, namespace/directory flush (or platform-specific equivalent), crash points and the externally reported uncertain-commit state. Atomic visibility is not by itself crash durability.
9. The supported OS/build/SDK/filesystem matrix must be explicit. Unsupported or uncharacterized environments must fail closed or be explicitly excluded; do not silently fall back to weaker path operations.
10. Recovery must prove generation/hash selection and preservation of the last valid slot across every injected failure boundary.

**Required integrated tests:** run the full sequence—not just individual API probes—under root rename/replacement, same-name slot/lock/temp substitution, symlink/reparse and special-file injection, competing cooperative processes, excluded/adversarial writers, sharing/ACL failures, abrupt process termination, and injected flush/rename failures. Record platform, OS build, filesystem, SDK, identity/ACL, API flags, exact error, syscall/API trace, resulting directory entries, reload generation and content hash. Run on every admitted filesystem; do not extrapolate from NTFS to ReFS/SMB or from ext4 to other Linux filesystems.

**Evidence and limits:** current-main source inspection, earlier Linux/Windows API audits and Microsoft documentation review only. No integrated race harness, multi-process test, crash/power-loss test, syscall/API trace, filesystem matrix or benchmark was run. SNP-ALLOC-107 is proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §160 — Lock identity and Windows publication failure semantics remain unproven

Current-main inspection confirms `acquire_lock()` opens `.neuralcore-snapshot.lock` by pathname with read/write/create and then calls `File::try_lock()` or `try_lock_shared()`. The returned `SnapshotLock` retains the opened `File` and explicitly unlocks it on Drop. This preserves the lifetime of the opened lock object, but it does not prove that the pathname still names that object or that a later Store instance opens the same object. If the lock pathname is replaced while process A holds a lock, process B may open the replacement object and acquire an independent lock. The Store's cooperating-process guarantee therefore depends on a stable, trusted lock-file namespace and must be tested under replacement.

Linux man-pages documents that `flock()` locks are associated with an open file description; separately opened descriptors for the same pathname are independent lock instances, and the locks are advisory. On network filesystems, behavior differs: NFS may emulate flock using whole-file fcntl locks; SMB behavior changed in Linux 5.5 and can become mandatory-like for separate descriptors. These details make the admitted filesystem and actual Rust standard-library backend part of the contract, not incidental deployment metadata. See https://man7.org/linux/man-pages/man2/flock.2.html.

Windows `LockFileEx` locks a byte range through a supplied HANDLE; shared/exclusive flags, failure behavior, process termination cleanup and mapped-view limitations are documented. The API page also lists ReFS and SMB 3.0 support. This is relevant platform evidence, but current source uses Rust `File::try_lock`, not a direct `LockFileEx` call. Do not claim that the current Rust implementation maps to `LockFileEx` without pinning the Rust toolchain and auditing its exact standard-library backend. In particular, the documented mapped-view caveat means byte-range locks alone do not protect memory-mapped writes. See https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-lockfileex and https://learn.microsoft.com/windows/win32/fileio/locking-and-unlocking-byte-ranges-in-files.

Current Windows publication calls `MoveFileExW(temporary_path, destination_path, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`. Microsoft documents success/failure return values and the WRITE_THROUGH behavior, including its explicit guarantee for copy-and-delete moves. The page does not establish a general transactional guarantee that every FALSE return proves no namespace mutation occurred, nor does WRITE_THROUGH alone define the same file+parent-directory sync protocol as Linux. Therefore, a failed call must not be classified as definitely pre-publication without evidence. The Windows contract needs a failure-state table that checks source/destination identity and generation after each error class, and specifies when the outcome must be reported as durability/commit uncertain rather than safely retryable. See https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw.

**Required tests and decisions:**
1. Pin the exact Rust toolchain and inspect the platform implementation behind `File::try_lock` / `try_lock_shared`; record syscall/API, flags, lock range, blocking/nonblocking behavior, sharing mode and release semantics.
2. Open and lock the lock file in process A; replace the lock pathname; start process B and prove whether it can acquire a separate lock. The accepted threat model must either prevent this replacement or fail closed after detecting identity mismatch.
3. Test same-file separate opens, duplicated/inherited handles, process exit, explicit unlock, lock-file deletion/recreation, symlink/reparse and special-file substitution, and same-UID/different-identity writers.
4. Test every admitted local/network filesystem independently. Linux NFS/SMB lock semantics and Windows ReFS/SMB behavior must not be inferred from local ext4/NTFS.
5. On Windows, test `LockFileEx`-relevant mapped-view behavior if that is the selected backend; otherwise document the actual backend's equivalent semantics.
6. For Windows publication, inject/induce ACL denial, sharing violations, destination conflicts, source disappearance/replacement and failures around the API call. After each failed call, inspect both names by identity and reload both generations/hashes. Prove which errors are definitely pre-publication; classify unresolved outcomes as uncertain. Test same-volume constraints and confirm the configured flags never silently permit copy/delete fallback.
7. Test process termination at pre-call, in-call (where safely injectable), and post-success/pre-return or post-return/pre-reopen boundaries; distinguish atomic namespace visibility from durable recovery.

**Evidence and limits:** current-main source inspection and official Linux/Microsoft API documentation only. No multi-process lock-replacement test, mapped-view test, network filesystem test, Windows API failure injection, crash test, syscall/API trace or benchmark was run. SNP-ALLOC-108 is proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §161 — SNP-ALLOC-109: two-slot recovery selector coverage and generation monotonicity

Current-main review of `src/persistence/store.rs` found explicit selector behavior in `select_active`: strictly newer generation wins; identical generation plus identical full envelope bytes deterministically selects A; identical generation with different valid bytes returns `ConflictingGeneration`; a single valid slot is selected over a missing/invalid peer; both missing returns None; no valid slot with any non-missing state returns `NoValidSnapshot`; unsupported format/schema in either slot is returned before selecting a valid peer. `save_internal` derives the next generation from the selected valid slot and writes the opposite slot.

Existing source tests do provide meaningful but partial evidence:
- returned failpoints preserve generation 1 before publication;
- Linux post-rename/pre-directory-sync returned error is treated as uncertain, and a subsequent same-OS load observes generation 2 while generation 1 remains in the other slot;
- subprocess termination at selected pre-publish and post-rename boundaries is followed by load and a subsequent save;
- initial-save crash tests cover empty-before-publish and visible-after-rename states;
- migration has corresponding pre/post publication checks.

However, the current `store.rs` test inventory does not directly exercise the full two-slot selector matrix, including a valid older slot with a corrupt newer peer, equal-generation identical/different envelopes, unsupported-version precedence with a valid peer, and generation monotonicity after fallback. The Windows MoveFileEx failpoint fires before the API call; it does not simulate an API failure with potentially ambiguous post-call namespace effects. Existing process-exit tests are not power-loss tests.

**Required:** implement SNP-ALLOC-109's exact A/B matrix as executable tests, assert both slot bytes/hashes and RecoveryReport, then save/reload after fallback and prove the generation increases without overwriting the only valid source before publication. Run the matrix on every admitted platform/filesystem. Keep process termination, kernel/power-loss simulation, and filesystem journal recovery as distinct evidence classes. No test was executed in this audit.

**Disposition:** planning gap recorded; SNP-ALLOC-109 proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## §162 — SNP-ALLOC-110: PV-45 golden-generation circular dependency

Repository-tree review of current `main` found no M07 structural-plasticity runtime module and no independent canonical-digest reference encoder. The existing `scripts/validate_docs.py` is a documentation validator, not a digest oracle. Canonical-fixtures §§29–48 contain useful provisional byte/hash micro-oracles, but their own status statements explicitly say they are not accepted-implementation outputs, executable goldens or frozen fixtures.

PV-45's current direction to generate literal goldens from the first accepted implementation conflicts with the rule that no M07 implementation may begin before Planning Gate acceptance, if those same goldens are required to close PV-45 before the gate. That is a circular acceptance dependency and cannot be resolved by relabelling provisional hashes as frozen.

**Resolution proposed in SNP-ALLOC-110:** split evidence into (A) pre-implementation specification closure using an independent, reproducible, review-only reference encoder plus exact payload/hash-input/final-envelope bytes, independent hash recomputation and reviewer sign-off; and (B) post-gate Rust implementation conformance against immutable Phase-A fixtures, including Ubuntu/Windows equality. Phase B is a release gate, not a prerequisite for authorizing the first implementation. The reference encoder must be independent of the future Rust runtime and its expected constants must not be self-generated from the same implementation under test.

Required coverage includes all nine families, M06 absent/present, exact M06 JSON bytes, non-empty candidates/evidence/retention/audit, all event kind/reason/Option variants, ordering permutations, mutation controls and internally consistent whole-snapshot final digests. Fixture provenance must record source hash and toolchain/invocation. No reference encoder or hash verification was executed in this audit.

**Disposition:** acceptance-order gap recorded; SNP-ALLOC-110 proposed/unexecuted. PV-45 remains OPEN until Phase A; Phase B remains a mandatory post-gate release condition. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## §163 — Independent utility recomputation of existing PV-45 composite bytes

The §38 provisional G6 composite oracle was checked at the byte/hash-input layer without using a Rust implementation. The complete documented final-digest input hex decodes to exactly 439 bytes; GNU coreutils `sha256sum 9.7` returns `b6dee20b94983f8611673ced77083652a98a8b883ae9b9db19f933a8ae7468b7`, matching the documented final digest. The documented 204-byte retention-cooldown payload plus its exact family domain prefix produces a 248-byte hash input; `sha256sum 9.7` returns `a33b1c9cc2fed010fdc529a96b9e2a884911c3ee02f7bfc5345b4c7bb5739fdd`, matching the documented family digest.

**Evidence boundary:** this is an independent SHA-256 utility check of bytes already printed in the provisional fixture, not an independent derivation of those bytes. It does not verify the other eight family encoders, M06 JSON serializer bytes, G6 semantic-to-wire mapping, field ordering, or all family inputs. It therefore cannot promote §38 to an accepted/frozen golden and does not close PV-45. A complete Phase-A reference encoder and a second reviewer remain required. No Rust source/tests/Cargo/runtime/CI changes; no implementation or cross-platform test ran.


## §164 — Semantic reconstruction of all nine §38 G6 family payloads

A standalone review-only encoder was added at `tools/review/m07_g6_reference_encoder.py`. In a separate Python semantic reconstruction, the reviewer rebuilt each §38 family from G6 state and the field-level benchmark schema rather than reading the existing family payload hex. All nine byte lengths and family SHA-256 values matched the provisional §38 values. The 439-byte final-digest input independently reconstructed from those family digests also matched `b6dee20b94983f8611673ced77083652a98a8b883ae9b9db19f933a8ae7468b7`.

This advances PV-45 beyond the prior utility-only hash check: topology, allocator, pending-events, policy-config, empty candidate-evidence, retention-cooldown, empty structural-audit, counters and absent-M06 family payloads were semantically reconstructed. The checked-in script is review-only and covers only this single G6 initial-state vector; its clean-environment invocation is still pending. It does not cover non-empty family variants, all event/reason/Option combinations, M06-present JSON bytes, all SP vectors or cross-platform runtime output. No independent second reviewer has signed off, and no fixture is frozen.

**Disposition:** partial Phase-A progress only. PV-45 remains OPEN; PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No Rust source/tests/Cargo/runtime/CI changes; no runtime tests or benchmark ran.


## §165 — M06-present STDP-only DTO JSON reconstructed independently (2027-01-03)

Extended the review-only reference encoder with the §39 STDP-only M06-present state. Python's compact UTF-8 JSON construction from the explicit DTO fields/order yields exactly 372 bytes, matching the complete documented §39 JSON stream. With the present tag, the 373-byte M06 family hash input produces the provisional family digest e08a3b76ce0f072a8bc6be5ec82355198101c73d4d75c143542299f82dee9af5; the nine-family final digest is dd17c111e8fbd6c32338da49d248af480ef5dbeed9757204fcf382721bb4a17a.

Evidence boundary: this verifies an independent Python reconstruction against the explicit DTO schema and fixture JSON. It does not prove byte identity with the Cargo.lock-pinned Rust serde_json 1.0.157 serializer, coordinator restore validity, or runtime conformance. The checked-in encoder has not been executed in a clean environment in this step; a second reviewer and broader Combined/non-empty M06 vectors remain outstanding. PV-45 Phase A remains OPEN; Planning Gate remains BLOCKED. No Rust source/tests/Cargo/runtime/CI changes.
