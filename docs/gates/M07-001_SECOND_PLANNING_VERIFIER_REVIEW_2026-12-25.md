# M07-001 Second Planning Verifier Review — 2026-12-25

- Task: M07-001 — Structural Plasticity Planning.
- Reviewed PR: #73, branch `plan/M07-structural-plasticity-v2`.
- Exact reviewed head: `b76da0c35a93bf4e3a4a4fcc6f5a19c0875d0351`.
- Review mode: read-only second-pass consistency review by the same model/runtime. This is not an independent second agent or external verifier.
- Exact-head CI: Rust CI #51617049616 PASS; Documentation CI #51617049549 PASS (Ubuntu and Windows).
- Verdict: **BLOCKED / NOT READY FOR PLANNING GATE**. The previous PV-01..PV-15 topics are represented in the proposal, but the second pass found additional unresolved algorithm, API, lifecycle, stress-fixture and traceability contracts. No implementation is authorized.

## 1. Confirmed status

- PR #73 remains Draft and mergeable; it is 197 commits ahead of main and 0 behind at review time.
- SP-001..SP-102 are present exactly once, with no missing numeric IDs.
- The current 102 rows are mostly scenario/outcome summaries. They do not yet constitute frozen executable vectors with canonical input fixtures, exact expected state/digest values and named FR/FTS/NFR mappings.
- The Planning Audit Guide has 24 unchecked acceptance items. That is consistent with its draft status; it is not evidence that the Gate passed.
- ADR-024 §17-18 is still explicitly Proposed. Its remaining-decisions section still lists several topics already described as decided elsewhere, so the document has contradictory status.

## 2. New blocking findings

### PV-16 — Evidence aggregation, decay and threshold arithmetic are not executable

ADR-024 names Q16.16 scores, confidence basis points, a decay factor, evidence window and formation threshold, but does not define the exact recurrence or evaluation algorithm. It must freeze:
- confidence adjustment formula and integer intermediate width;
- Q16.16 multiply/divide rounding (including negative values);
- decay over elapsed simulation steps (including deterministic exponentiation / bounded work);
- active-window inclusion boundary and TTL expiry boundary;
- whether distinct episodes are keyed globally or by (provider, episode);
- exact score recomputation order and overflow behavior;
- the exact point at which a candidate qualifies and whether evidence is retained after a rejected proposal.
Without this, equal evidence streams can produce implementation-dependent scores and no meaningful exact vector oracle.

### PV-17 — Retention scoring and window transitions are underspecified

The four named weights and normalized inputs do not yet define a complete executable pruning rule. Freeze the exact fixed-point equation, clamp/rounding behavior, treatment of missing/stale RetentionEvidence, per-window state update, consecutive-window reset rule, minimum-age boundary, protection-window boundary and the relationship between `prune_threshold_q16` / `keep_threshold_q16`. The exact deterministic test values and expected retained/pruned scores must be in vectors.

### PV-18 — API field inventory and configuration semantics disagree

ADR-024 §18 contains several conflicting/incomplete inventories:
- `max_delay_steps` appears in one StructuralBudgetConfig listing but is missing from the later “Complete proposed field/type inventory”.
- Candidate cooldown is mentioned in the initial StructuralEvidenceConfig description, while the exact field list omits it and StructuralPruningConfig separately owns `cooldown_steps` as post-prune pair cooldown. Choose one unambiguous owner/meaning.
- Candidate, evidence and retention batch capacities need a complete per-call bound; a bounded persisted vector does not by itself bound caller-supplied slices.
- The process-boundary report's M06 count source and exact handling of a missing PlasticityStepReport need to be explicit.
- Error/reason/event variants must be exhaustive and each rejection path mapped to one stable reason.
- GraphStructuralBatch must define the exact removal/addition command DTOs, conflict normalization and returned IDs; the current compact prose is not a complete compilable signature contract.
- `selected_weight_bounds()` and staged topology reconciliation are proposed additions to the existing M06 coordinator. Their additive API compatibility and exact ownership must be explicit without changing M06 runtime semantics.
The exact field inventory must be made a single canonical source and all repeated summaries reconciled to it.

### PV-19 — Graph identity, region-map replacement and external graph mutation lifecycle need a complete contract

The proposal requires an opaque graph-instance token but does not specify how SparseGraph creates, owns and compares it, or how a restored graph gets a new token. It must not serialize pointer identity. It also needs explicit behavior for:
- direct external graph mutations after engine construction (revision mismatch);
- graph mutation revision wrap/overflow;
- installing a new complete RegionMap and policy version;
- clearing or retaining candidates, retention state and cooldowns on region-map replacement;
- validation cost without a public canonical neuron iterator.
A viable sparse validation proof can be: RegionMap is an ordered map with unique keys; every key is checked live through graph lookup; its length equals graph.stats().neuron_count. This should be made an explicit contract and vector.

### PV-20 — M06 staging and graph transaction API require a compilable ownership design

The existing `PlasticityCoordinator` is not Clone and owns private STDP/Hebbian/Homeostasis engines. ADR-024 currently says staging returns a new `PlasticityCoordinator`, but does not explain how it is constructed without cloning or mutating live state. Define a dedicated staged topology-reconciliation object or a narrowly scoped staged STDP state, with all fallible work before graph commit and an infallible installation afterward. Also define the exact new graph error variants, one-pass pending-event scan implementation contract, and checked mutation-revision increment. The existing graph mutation revision currently uses wrapping arithmetic in its bump path; the M07 batch must not silently wrap.

### PV-21 — Snapshot v4 limits and SnapshotStore recovery need byte-level feasibility evidence

The proposed array ceilings include 100m retention entries and 10m region entries under a 512 MiB payload ceiling. These independent maxima cannot all be assumed simultaneously feasible. Freeze per-field encoded byte bounds, aggregate payload accounting, preflight ordering before allocation, and lower-limit behavior. Verify v3→v4 migration, v4 encode/decode and SnapshotStore two-slot recovery using a concrete bounded fixture. Reconcile the claimed event ceiling with the existing M06 event-log cap and ensure no duplicated resource state.

### PV-22 — 100,000-operation stress and false-connection statistics lack a canonical schedule

The benchmark document states 100,000 committed operations and 20 replays but does not define the exact initial topology, region partition, per-step schedule, growth/prune ratio, number of candidates/evidence records, operation count derivation, or final expected digests. It also names both FPR and FDP but does not provide a labelled truth table with exact TP/FP/TN/FN counts and denominators. Freeze a reproducible schedule that stays within configured budgets at every intermediate state and produces exactly 100,000 successful commits, plus explicit positive and negative labels.

### PV-23 — Requirement-to-vector traceability is not complete

The Catalog and planning documents refer to SP-001..SP-102 as a range, but do not map each FR-006 and FTS-003 criterion, NFR-007 trace field, NFR-008 determinism requirement and relevant NFR-001/002/003/005/006/008 acceptance to exact vector IDs and future executable test names. Add a traceability table with no unmapped requirement and no orphan vector. The old Planning Audit remains entirely unchecked until evidence exists.

### PV-24 — ADR acceptance status is internally contradictory

ADR-024 §17 says its recommendation set closes PV-01..PV-13, although PV-14 and PV-15 were added later. Its “Remaining decisions” repeats evidence scoring, regional membership, retention formula, audit capacity and stress definitions even though earlier sections state some of them as fixed. Reconcile every decision as FROZEN, PROPOSED, DEFERRED (with owner/dependency), or OUT OF SCOPE; no item may simultaneously be decided and listed as unresolved.

### PV-25 — Synapse weight representation must match the live source API

A source-level recheck found that the graph stores `Synapse.weight_na: f64` in `src/domain/graph.rs`, `SparseGraph::add_synapse` validates an f64 weight, and M06 `StdpConfig.w_min_na/w_max_na` plus `HebbianConfig.w_max_na` are f64. The earlier proposed f32 WeightBounds/SynapseProposal was therefore incorrect. The canonical contract is now `WeightBounds { min_na: f64, max_na: f64 }`, `SynapseProposal.initial_weight_na: f64`, and `PendingSynapseAddition.initial_weight_na: f64`, with inclusive finite nonnegative bounds compared to active M06 intervals by f64 `to_bits()`. SP-102 and the stress fixture must use f64 nanoamp units. This correction is present in the post-review ADR/vector/benchmark commits; verify no stale f32 M07 reference remains before Gate acceptance.

### PV-26 — Aggregate structural audit must preserve every contributing evidence provenance

A single `provider_id`/`episode_id` pair on CandidateAccepted or SynapseCreated cannot represent a candidate formed from multiple independent episodes. NFR-007 requires the complete input-to-output provenance path, not only one selected episode. The proposed fix emits one `EvidenceAccepted` event per accepted evidence record, with provider/episode/source/target, and attaches a SHA-256 digest of the full sorted evidence set to CandidateAccepted and SynapseCreated. SP-122 specifies rollback emits no evidence/decision events. Stress and negative-control event totals must include these additional records; all remain under the bounded audit FIFO/snapshot limits.

### PV-27 — General mutation revision is not a topology revision

The existing `SparseGraph::mark_mutated` advances `mutation_revision` for neuron/synapse changes, M06 weight updates, spike scheduling and event delivery. Therefore comparing that value as a topology fingerprint would falsely reject normal M06/runtime progress. M07 must add a separate process-local `topology_revision`, advanced only by neuron/synapse add/remove and structural batch commits. The batch checks `expected_topology_revision` and checked overflow of both revision counters; successful batch advances both exactly once. M07 stores graph identity plus expected topology_revision. Audit events record both revisions; snapshot restore creates a new graph identity and rebinds to the restored graph's current topology_revision while preserving historical audit revisions. SP-111..SP-125 cover these semantics.

### PV-28 — Reuse the graph's existing identity token rather than adding a duplicate

The source already defines `SparseGraph.identity: Arc<u8>`, creates a fresh token in `Default`/restore, and exposes `identity_token() -> Arc<u8>` for `Arc::ptr_eq`. ADR-024 must reuse this exact existing mechanism; adding a second `Arc<()>` token would duplicate identity state and create unnecessary coupling. The ADR and SP-126 now specify reuse of the existing token.

### PV-29 — Pruning decisions must preserve retention-evidence provenance

The original `RetentionEvidence` DTO contained normalized signals and a SynapseId but no provider/episode identity or evidence digest. A `SynapsePruned` event therefore could not trace which source episode supplied the retention decision. The contract now requires `provider_id` and `episode_id` on every RetentionEvidence; the engine computes (not caller-supplies) its SHA-256 digest. Each accepted record emits `RetentionEvidenceAccepted`, RetentionSnapshot retains the last provenance/digest, and SynapsePruned carries it. SP-108/SP-127 and the 100k benchmark event totals cover this path. Confirm the audit FIFO and snapshot ceilings remain sufficient.

### PV-30 — Homeostasis-only mode is a weight-changing rule and must expose its bounds

The proposed `PlasticityCoordinator::selected_weight_bounds()` returned None for HomeostasisOnly, but `HomeostasisConfig` has explicit `weight_min_na` and `weight_max_na` and the engine changes excitatory synapse weights within that interval. M07 would therefore fail to validate new-edge weights against the active M06 rule in HomeostasisOnly mode. The M06 API must return the HomeostasisConfig interval. It must also avoid an M06→M07 dependency on M07's WeightBounds type; a primitive tuple or shared lower-level domain type is appropriate. Add an exact accept/mismatch vector.

### PV-31 — Retention protection needs persisted positive-feedback time and monotonic use state

A boolean `protected` and `last_observed_step` cannot prove expiry of a positive-feedback protection window after later neutral evidence or snapshot/restore. RetentionSnapshot needs `last_positive_feedback_step`; define exactly which accepted signal sets it, how neutral/missing evidence preserves it, inclusive expiry, and how the explicit provider protection flag is cleared. Also define observed-step freshness and prevent `last_used_step` from regressing. Add snapshot/replay boundary vectors.

### PV-32 — The false-connection confusion matrix lacks a concrete graph and operation fixture

The 1,000-positive/1,000-negative description did not specify neuron IDs, region mapping, candidate pair stream, graph/degree/synapse budgets, proposal attachment, or final allocator/state. Provide a deterministic disjoint-pair graph and exact all-at-one-boundary input, with sufficient batch and audit capacity, exact positive/negative terminal outcomes and expected SynapseIds/counters.

### PV-33 — M07-DIGEST-v1 needs complete family tags and field-order serialization

Fixed-width encodings and enum codes alone do not define canonical bytes. Freeze exact family tags/domain separators, final-digest composition, field order for each family/record, allocator free-list ordering, M06 snapshot representation and the effect of schema changes. No HashMap or Debug-string serialization is allowed. Add a canonical serialization vector.

### PV-34 — Bounded audit FIFO must not evict records from the same atomic decision batch

If one process_boundary emits more audit records than StructuralAuditConfig.capacity, FIFO eviction can discard the earliest evidence records from that very batch, breaking NFR-007 provenance. Preflight the complete newly generated event count and reject atomically if it exceeds capacity; otherwise all current-batch records must survive and only older events may be evicted. Add an exact boundary vector.

### PV-35 — Snapshot fixture and restore validation must cover every live synapse's retention state

The engine seeds retention state for every live synapse, but the G6 snapshot fixture included only S3. Make the fixture contain exactly S0..S3 and define restore checks for missing/duplicate/stale retention IDs, candidate aggregate consistency, cooldown expiry, monotonic retention timestamps and audit sequence/drop-counter consistency.

### PV-36 — FTS-003 clause-level ownership and deferred evidence-provider integration are unclear

The traceability table maps only the broad FTS-003 row. It does not distinguish growth, strengthen/weaken, pruning, false-connection controls, bounded growth and audit. Strengthen/weaken are already owned by M06 STDP/Hebbian/Homeostasis, while M07 only consumes the same-step report and reports those counts. The first M07 evidence source is caller-supplied; the first live production provider is deferred to M11. Explicitly map each clause to M06/M07 vectors and tests, and do not claim final FTS-003 end-to-end completion before a real provider is integrated.

### PV-37 — The process-boundary API has no clear state owner and proposal attachment is underspecified

The ADR named `StructuralPlasticityCoordinator::process_boundary` without a receiver or engine parameter, while the state owner was `StructuralPlasticityEngine`. Also, `StructuralEvidenceRecord.proposal` is optional but fixtures described a separate proposal, without identifying which record carries it or how multiple proposals are ordered. Make the stateful method belong to the engine, define first non-None proposal selection in canonical order, conflict handling, and atomic behavior when a qualified candidate has no proposal.

### PV-38 — Record-level and aggregate evidence digest semantics are incomplete

The audit schema has one `evidence_digest`, but the exact canonical bytes for an individual formation record, retention record and sorted aggregate set must be defined. Specify domain separators, field order, and which event kinds carry record versus aggregate digests. CandidateRejected/Expired/Evicted and budget/topology decisions must preserve the full evidence-set path, not only successful growth.

### PV-39 — Candidate/evidence capacity behavior needs deterministic overflow semantics

The candidate cap mentions deterministic eviction, but does not say whether the incoming candidate participates in the ranking. Per-candidate and total-evidence caps also need explicit reject-versus-evict behavior. Define the exact ranking tuple and ensure evidence is never silently truncated.

### PV-40 — Cooldown map runtime capacity must be enforced before pruning

SnapshotLimits caps cooldown entries at 1,000,000, but the runtime prune path must not create an unbounded cooldown map or prune without recording a required cooldown. When cooldown_steps>0 and the hard live-cooldown ceiling is reached, the structural boundary must reject atomically; cooldown_steps=0 must not allocate an entry.

### PV-41 — Structural process step must be paired with the graph's actual step

The stateful process_boundary accepts an explicit SimStep, but no invariant stated that it equals `SparseGraph::current_step()`. A caller could submit stale/future evidence or a report that matches the supplied step but not the graph's actual boundary. Require `step == graph.current_step()` before any state change, with a typed MismatchedGraphStep error and an atomic no-change vector.

### PV-42 — Evidence-only boundaries must not commit an empty graph batch

A boundary can accept/expire/evict candidates, update retention windows, append audit events or aggregate M06 report counts without adding/removing a synapse. The ADR must specify that an empty topology delta skips GraphStructuralBatch and M06 trace staging; graph mutation/topology revisions and trace IDs remain unchanged while validated M07-only state can commit. Otherwise an empty batch may spuriously advance revisions or fail as invalid.

### PV-43 — Active continuation must block even evidence-only boundaries

The quiescent-boundary rule must apply before any candidate/retention/audit update, not only when a non-empty GraphStructuralBatch is submitted. Otherwise an empty-topology boundary could mutate M07 state while an activation continuation is outstanding. Require zero active continuation leases before all process_boundary work and add a no-op-topology rejection vector.

### PV-44 — Atomic transaction scope must distinguish the already-committed M06 step

M06 weight updates and its learning-event log are committed before process_boundary produces PlasticityStepReport. A later M07 validation/batch failure cannot roll those prior M06 changes back. State the precise boundary: M07 rejection preserves graph/M06 state as it existed on entry to process_boundary; the atomic transaction covers topology delta, staged M06 trace reconciliation and M07 candidate/retention/audit state only. Add a fault-boundary vector proving the prior M06 report/event log remains while staged trace changes are discarded.

### PV-45 — Canonical fixture coverage is not yet complete for every SP vector

The current canonical-fixtures document defines G6, several boundary fixtures, the snapshot fixture, the stress workload and the labelled classification graph, but it explicitly states that exact input/output fixtures for the remaining SP rows are still unfrozen. A Planning Gate cannot accept 143 one-line scenario descriptions as if they were executable oracles. Provide a fixture-to-vector coverage matrix for every SP-001..SP-143 with exact starting graph/state, parameter overrides, ordered input records/actions, expected typed result/error, unchanged-state or exact final-state/counter oracle, and applicable digest family. Golden SHA-256 values may be generated by the first accepted implementation, but the canonical bytes and non-hash expected state must be frozen before the Gate.

### PV-46 — M06/M07 staging needs the exact allocated SynapseIds before graph commit

The proposed sequence stages M06 trace reconciliation before committing the graph batch, but the old `apply_structural_batch` API returned newly allocated SynapseIds only after commit. If M06 staging then failed, topology could not be rolled back; if staging happened after commit, it could fail after mutation. Use a two-phase prepared graph batch: prepare performs all fallible validation/allocation and exposes an immutable predicted report with exact added/removed IDs while holding an exclusive graph borrow; M06 and M07 stage from that report; infallible commit installs the prebuilt graph state; then M06/M07 staged state is installed by infallible moves. Dropping the prepared object on any staging error must leave graph unchanged. Add an exact ID/reuse/fault vector.

## 3. Required resolution before a Planning Gate

1. Publish one canonical API/config inventory with every field, type, default/required rule, bound and owner.
2. Freeze deterministic evidence and retention equations, including all rounding, decay, window, overflow and tie-break behavior.
3. Define graph identity/revision and region-map lifecycle, plus the exact M06 staged-commit ownership model.
4. Freeze snapshot resource preflight and prove a bounded SnapshotStore recovery fixture.
5. Resolve PV-45 by providing exact canonical input/action/expected-state fixtures for every SP-001..SP-143; golden digest values may be implementation-generated later.
6. Freeze the 100,000-operation schedule, 20-replay digest contract and labelled FP/FN/TP/TN negative/positive controls.
7. Map FR-006, FTS-003 and applicable NFR requirements to vector IDs and future test names; reconcile all ADR decision statuses.
8. Resolve PV-25 by verifying the f64 nanoamp contract is consistent across ADR, vectors, benchmark, Task Brief, Catalog and Ledger; no stale f32 weight reference may remain in M07 planning.
9. Resolve PV-26 by verifying every accepted evidence record is auditable and aggregate events bind the full sorted evidence set; update the stress/negative fixture event counts.
10. Resolve PV-27 by proving ordinary M06/event mutations do not invalidate topology binding and external topology changes do; verify both revision counters and snapshot rebind behavior.
11. Resolve PV-28 by confirming the existing identity_token() Arc<u8> mechanism is reused without a duplicate token.
12. Resolve PV-29 by verifying retention provenance survives event export, snapshot/restore and bounded FIFO eviction accounting.
13. Resolve PV-30 by checking Homeostasis-only M06 bounds and the no-reverse-dependency API.
14. Resolve PV-31 by checking positive-feedback timestamp persistence, explicit protection and monotonic retention time.
15. Resolve PV-32 by checking the exact graph/pair/budget/proposal and confusion-matrix fixture.
16. Resolve PV-33 by checking every M07 digest family byte schema and M06 snapshot encoding.
17. Resolve PV-34 by checking per-boundary audit-capacity preflight and rollback.
18. Resolve PV-35 by checking exact live-synapse retention coverage and all snapshot invariants.
19. Resolve PV-36 by checking clause-level traceability and the M06/M07/M11 scope boundary.
20. Resolve PV-37 by checking engine-owned process_boundary and canonical proposal selection.
21. Resolve PV-38 by verifying record/aggregate digest domain separation and event-kind binding.
22. Resolve PV-39 by verifying candidate eviction ranking and atomic evidence-cap rejection.
23. Resolve PV-40 by verifying the hard cooldown-map ceiling and prune rollback.
24. Resolve PV-41 by checking process step against graph.current_step before any state mutation.
25. Resolve PV-42 by proving empty topology deltas skip graph batch/M06 trace staging and preserve both graph revisions.
26. Resolve PV-43 by checking active continuations before all boundary state changes, including empty topology deltas.
27. Resolve PV-44 by proving the M07 transaction preserves already-committed M06 weights/events while rolling back only staged M06 trace/M07 state.
28. Resolve PV-45 by proving every SP vector has an exact canonical input, action, typed result/error and expected state/counter oracle.
29. Resolve PV-46 by proving the prepared graph plan exposes exact IDs before commit, and dropping it on M06/M07 staging failure leaves graph unchanged.
30. Re-run the verifier and update the audit checklist only where evidence exists. Keep same-model/no-second-agent limitation disclosed.

No M07 source implementation, Cargo manifest change, runtime behavior change, PR merge or Planning Gate acceptance is authorized by this review.
