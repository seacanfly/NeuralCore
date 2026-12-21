# M05-001 Implementation Verifier Review — 2026-12-21

- Task: M05-001 — Versioned State Snapshot and Restore
- Reviewed PR: #50 — feat(M05): implement versioned in-memory snapshot and restore
- Exact source/test revision: 7e73936f2cd9778527bb16872a6d35c7662d8eb1
- Exact-head Documentation CI: [#50753403855](https://github.com/seacanfly/NeuralCore/actions/runs/50753403855) — Windows 2025 / Ubuntu 24.04 PASS
- Exact-head Rust CI: [#50753403874](https://github.com/seacanfly/NeuralCore/actions/runs/50753403874) — Windows 2025 / Ubuntu 24.04 PASS
- Workspace tests: 100 passed, 0 failed on each platform
- Verifier method: separate read-only evidence pass; no source edits during this review
- Verifier limitation: no separate second-model/agent execution runtime was available. This same-assistant read-only fallback is disclosed and follows the previously accepted M00/M04 verifier precedent; it is not represented as an external-provider review.

## 1. Review scope

The review evaluated only the frozen M05-001 implementation slice in the Task Brief and ADR-017. M05-002 atomic disk storage, M05-003 schema migration and M05-004 runtime migration foundation were not included and are not accepted here.

Evidence inspected: Task Brief, ADR-017, snapshot codec, graph snapshot DTO/restore, sparse graph, slot allocator, LIF restore validation, activation continuation lease, integration/unit tests, verification guide, exact-head Actions jobs and logs.

## 2. Mandatory criteria review

| Criterion | Evidence and read-only finding | Result |
|---|---|---|
| Deterministic fixture preserves IDs/generations, allocator history, synapses, pending events, counters and LIF state | Canonical M05-SNAP-001 fixture asserts exact 2,660-byte payload and SHA-256 `ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d`; round-trip and allocator tests cover free-list order, retired slots and next ID reuse. | PASS |
| Restored execution matches uninterrupted graph/event/model behavior | Integration test drains the same delivery steps, compares event delivery order, applies delivered currents to both LIF model maps, compares exact resulting model states and checks the next event ID/order. | PASS |
| Active continuation blocks capture; dropping it releases the lease | RAII ContinuationLease increments/decrements the graph-scoped counter; integration test rejects capture while suspended and allows it after drop while preserving pending graph events. | PASS |
| Malformed envelope and schema are rejected | Tests cover magic, format/schema version, truncated header/payload, declared length, checksum, trailing bytes, unknown mandatory fields and non-numeric payload values. | PASS |
| Invalid graph, allocator, event and LIF records are rejected | Tests cover duplicate IDs/edges/events, stale references, allocator/free-list inconsistency, invalid event references/order/IDs, invalid weights/delays, unsupported model descriptors and non-finite LIF state. | PASS |
| Resource ceilings are checked before large collection materialization | Decode uses streaming DeserializeSeed/IgnoredAny preflight before typed DTO vectors. Follow-up adds encode-side allocator slot-count checks before SparseGraph::snapshot clones slot/free-list arrays; regression proves rejection after all live entities have been deleted. | PASS |
| Restore and stale continuation failures do not mutate an existing live graph | Decode constructs a new graph off to the side and exposes it only on success; stale pre-restore continuation is rejected with ContinuationGraphMismatch and target graph stats/current step remain unchanged. | PASS |
| Exact Windows/Linux build and regression matrix | Exact source/test SHA above passed fmt, workspace check, both Clippy modes, 100 tests, docs, build, demos and benchmark smoke on Windows 2025 and Ubuntu 24.04. | PASS |

## 3. Code-level findings

- Envelope uses a fixed 62-byte little-endian header, explicit format/schema versions, generation, payload length and SHA-256 of exact JSON payload bytes.
- DTOs use ordered records; graph/model maps and event ordering are deterministic. Derived indexes are rebuilt rather than serialized.
- Allocator validation preserves occupied/retired state and exact LIFO free-list order, and rejects inconsistent slots before publishing a graph.
- Pending events preserve emission-time signed current and delivery step even when the live synapse is later updated.
- LIF restoration reuses domain validation for parameters and dynamic state.
- Graph identity, mutation revision, continuation objects, locks, pointers and platform paths are not serialized.
- SHA-256 is correctly documented as corruption detection, not authenticity.

No unresolved M05-001 mandatory defect was found in the reviewed source/test baseline.

## 4. Test and benchmark evidence

The exact-head Rust CI run reports 100 tests passed and 0 failed on each OS. The new allocator-history encode regression is included in the seven-test integration target.

Informational in-memory benchmark (five repetitions; not a performance threshold):

| OS / CPU | Neurons / synapses / LIF models | Encoded bytes | Median encode | Median decode | Peak working set |
|---|---:|---:|---:|---:|---:|
| Ubuntu 24.04 / Intel Xeon 6975P-C | 1,000 / 1,000 / 1,000 | 713,928 | 1,992 µs | 2,572 µs | 5,550,080 B |
| Ubuntu 24.04 / Intel Xeon 6975P-C | 10,000 / 10,000 / 10,000 | 7,184,929 | 23,488 µs | 26,387 µs | 29,159,424 B |
| Windows 2025 / AMD EPYC 9V45 96-Core | 1,000 / 1,000 / 1,000 | 713,928 | 3,648 µs | 3,409 µs | 7,933,952 B |
| Windows 2025 / AMD EPYC 9V45 96-Core | 10,000 / 10,000 / 10,000 | 7,184,929 | 32,137 µs | 35,600 µs | 32,460,800 B |

The benchmark covers in-memory encode/decode only. It provides no disk durability, crash recovery or atomic-write evidence.

## 5. Explicit limitations

- No filesystem writes, atomic two-slot commit, file/directory sync or crash fault injection; these belong to M05-002.
- No migration registry, golden migration chain or rollback; these belong to M05-003.
- No runtime no-host-restart migration; this belongs to M05-004 / later runtime integration.
- No authentication or encryption; SHA-256 does not provide malicious-tamper authenticity.
- No separate second-model/agent verifier runtime was available; the fallback method is disclosed above.

## 6. Verifier decision

**PASS — M05-001 implementation criteria are met.**

This decision applies only to the M05-001 in-memory snapshot/restore task. It does not accept the complete M05 milestone or authorize claims that atomic disk persistence or schema migration already exists. The AI Gate Manager may now record the M05-001 task Gate decision. PR #50 merged at 19221969a951dd88eefa6fd8519a6b1228259350. Post-merge Documentation CI #50754702903, Rust CI #50754703040 (100 tests per OS) and Repository Backup #50754702923 all PASS.
