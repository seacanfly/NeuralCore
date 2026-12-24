# M07-001 Third Planning Verifier Review — 2026-12-25

- Status: **BLOCKED — NOT A PLANNING GATE ACCEPTANCE**
- Reviewed PR: #73, `plan/M07-structural-plasticity-v2`
- Exact reviewed head: `3e2a37ca5d8c5248c73683eff3b8a77abfd4ddc4`
- Main baseline observed: `5f44e1b68ef651188bcf3da5c49b98db6e22f622`
- Scope: read-only review of the proposed ADR, vector inventory, canonical fixtures, benchmark, traceability, task brief, checkpoint and prior verifier findings.
- CI at review time: Documentation CI #51644700345 PASS on the exact head; Rust CI #51644700267 was still in progress. Re-fetch exact-head checks before any later decision.
- Limitation: same-model review; no independent second-agent execution environment was available. This is disclosed and is not represented as independent verification.

## 1. Decision

M07 remains planning-only. No source implementation, Cargo changes, runtime behavior changes, merge, or Planning Gate acceptance is authorized.

The documents contain substantial proposed resolutions for several earlier findings (including f64 nanoamp weights, separate topology revision, reuse of the existing graph identity token, per-record evidence provenance, Homeostasis-only bounds, proposal selection, graph-step matching, empty-delta handling, continuation checks and staged prepared-batch IDs). However, documentary presence is not equivalent to complete canonical fixture coverage or executable proof. PV-16..PV-46 are not collectively closed by this review.

## 2. New blocking findings

### PV-47 — Snapshot entry-count ceilings do not bound decoded allocation memory

The proposed SnapshotLimits permit 100,000,000 retention entries. The decoded Vec element storage alone is at least 8 bytes per entry for the SynapseId, so this count can imply at least 800,000,000 bytes of element storage; the proposed RetentionSnapshot has many additional fixed-width fields and optional provenance/digest fields, so its actual decoded allocation is substantially larger. The existing 512 MiB limit is an encoded-input/output byte ceiling, not a decoded-memory ceiling, and therefore does not prevent this allocation amplification. The proposed 10,000,000 region entries and other independently maximal arrays add further decoded allocations. **Follow-up proposal added, not closed:** ADR-024 §19 now defines a 1 GiB aggregate snapshot working-set budget, a platform-independent per-entry charge table covering graph DTOs and rebuilt indexes, allocator/M05/M06/M07 arrays and nested evidence, owned strings, a fixed reserve, checked arithmetic, preflight/error order and encode/decode/migration/store requirements. Canonical-fixtures §10 adds SNP-ALLOC-001..010. These are documentary proposals only; the charge table has not yet been independently validated against every concrete restore allocation and no source implementation/test exists. PV-47 remains OPEN pending verifier review.

Define a deterministic aggregate decoded-allocation budget in addition to the encoded payload cap. The streaming preflight must count all graph, allocator, M06 and M07 arrays and compute a conservative platform-independent allocation charge for every fixed-size entry and nested collection using the canonical DTO schema; it must reject before typed Vec/BTreeMap allocation when the cumulative charge exceeds the budget. Per-array ceilings remain independent hard ceilings, not a promise that all maxima fit simultaneously. Specify the exact charge table, checked arithmetic, preflight order/error precedence, and demonstrate that SnapshotCodec and SnapshotStore recovery use the same configured limits. This finding blocks PV-21 and the Planning Gate.

### PV-48 — Canonical fixture index omitted SP-140..SP-144 — RESOLVED DOCUMENTARILY AFTER REVIEWED HEAD

At the reviewed head, the canonical-fixtures §1B mapping table omitted SP-140..SP-144 and did not describe the prepared-batch lifecycle for SP-144. Follow-up commit `da1d0ab8697a2c121eca8aa23bc8bc6a270caf02` adds explicit SP-140..SP-144 mappings and §9 ordered setup/action/expected-state fixtures for graph-step mismatch, empty topology delta with M06, active continuation, post-M06-commit rejection, and prepared graph-batch ID prediction/drop-on-stage-failure/success paths. This closes the specific missing mapping/lifecycle finding at the documentary planning level only; no corresponding M07 source implementation or test has been run. PV-45 remains open for a complete exact per-vector oracle matrix across SP-001..SP-144, and the new fixture section remains PROPOSED / NOT FROZEN.

### PV-49 — The prior review used an obsolete SP-001..SP-143 range — RESOLVED AFTER REVIEWED HEAD

At the reviewed head, the second verifier review and ADR-024 contained obsolete SP-001..SP-143 terminal ranges. They were corrected in follow-up commits `f868342d287740eb753f6362b85416ae67263195` (second verifier review) and `168b5773527685e09bbfcc23b3870578179d86b2` (ADR-024). A repository scan of all 12 M07/catalog markdown and workflow files on the current planning branch found no stale SP-001..SP-143 terminal range; this report's historical finding description is the only remaining textual occurrence. PV-49 is closed as a documentation correction, not as evidence that the associated vectors are implemented.

### PV-50 — Proposed resource-limit language does not define a single authoritative aggregate budget

The Task Brief, ADR, benchmark and canonical fixture documents previously repeated individual SnapshotLimits ceilings without one aggregate formula. Follow-up ADR-024 §19 now defines one aggregate working-set formula and fixed charge table across graph, allocator, M05, M06 and M07 collections, while retaining 512 MiB as the separate encoded-payload cap. It also defines per-array hard ceilings, checked aggregate arithmetic, fixed schema error precedence, encode preflight before DTO cloning, decode preflight before typed allocation, migration validation and shared SnapshotStore recovery limits. SNP-ALLOC-001..010 cover equality, +1 overflow, per-array limits, nested evidence, map counts, key-order-independent errors, migration/store parity and encode-side early rejection. This is a documentary resolution candidate only: PV-50 remains OPEN until a verifier confirms the charge table against the full DTO and restore implementation.

## 3. Cross-document checks observed

- Weight values are consistently proposed as f64 nanoamps in the inspected canonical vectors, benchmark fixture and ADR API contract.
- The proposed design reuses the existing `Arc<u8>` graph identity token and separates `mutation_revision` from `topology_revision`.
- The proposed audit model distinguishes per-record digests from aggregate evidence-set digests and records provider/episode provenance.
- The proposed M06 integration uses an opaque staged trace delta and a prepared graph batch exposing predicted IDs before an infallible commit.
- The stress workload specifies 50,000 growth plus 50,000 prune operations, 20 replays and a 400,000-event expected audit stream. Its final digest schema is proposed, not yet implemented or independently executed.
- The labelled classification fixture specifies 1,000 positive and 1,000 negative pairs with exact expected TP/FP/TN/FN counts. It is still a proposed fixture, not an observed result.
- The planning audit checklist remains unchecked; that is appropriate while its evidence requirements are unresolved.

These observations do not close PV-16..PV-46. In particular, the exact per-vector fixture/oracle matrix, verifier acceptance of the new byte-feasible snapshot working-set budget, M06 prepared-batch ownership proof, complete digest encoding and exact-head CI remain gate requirements.

## 4. Required next actions

1. Independently review ADR-024 §19 and canonical-fixtures §10 against every current graph/M05/M06 DTO and graph restore index; correct any undercharged allocation or omitted nested collection. Only then may PV-47/PV-50 be closed.
2. Complete PV-45's exact canonical input/action/expected-state oracle matrix for every SP-001..SP-144 vector; PV-48's SP-140..SP-144 mapping and PV-49's stale-range correction have documentary follow-up fixes.
3. Reconcile all ADR decisions and traceability rows against the updated snapshot resource contract; keep all proposals marked PROPOSED until Gate acceptance.
4. Reconcile every ADR decision as PROPOSED, FROZEN, DEFERRED (with owner/dependency), or OUT OF SCOPE; no proposal may also be listed as a settled decision.
5. Re-run the full read-only verifier against the then-current exact PR head and update the Planning Audit only where documentary evidence exists.
6. Require exact-head Documentation and Rust CI PASS on Ubuntu and Windows before any Planning Gate review.

## 5. Explicit restrictions

- Do not begin source implementation or change Cargo/runtime behavior.
- Do not merge PR #73.
- Do not mark ADR-024 or SP vectors frozen.
- Do not mark M07 READY, ACCEPTED or COMPLETE.
- Preserve the same-model/no-second-agent limitation in all future verifier and Gate reports.
