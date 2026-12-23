# M06-003 Deterministic Benchmark Specification — Proposal

Status: PROPOSED / UNFROZEN until ADR-023 Planning Gate acceptance. No random source is needed.

## Deterministic generator

Create N neurons in ascending index order. Insert directed edges in ascending (source_index,target_index) order, skipping self-edges, until E is reached. Polarity is inhibitory when (source_index*31+target_index) mod 7 = 0; otherwise excitatory. Initial weight 1.0 nA; delay 1.

For processed step s, choose K distinct indices by (s*131+j*997) mod N for j=0..K, with K/N selected so indices are unique. Sort IDs before processing. MB-006 uses a fixed hand-authored spike sequence to force overlapping STDP/Hebbian changes.

## Fixture matrix

| ID | Graph | Workload |
|---|---:|---|
| MB-001 | 128 neurons / 512 synapses | 1% sparse activity; low event path. |
| MB-002 | 1,024 / 8,192 | 5% activity; typical sparse composition. |
| MB-003 | 4,096 / 65,536 | 20% target-rate activity. |
| MB-004 | 4,096 / 65,536 | 50% moderate-dense activity. |
| MB-005 | 4,096 / 65,536 | 80% dense activity. |
| MB-006 | 512 / 4,096 | Hand-authored overlapping STDP/Hebbian updates on shared edges. |
| MB-007 | 1,024 / 8,192 | Ten-step windows and two consecutive boundaries. |
| MB-008 | 512 / 4,096 | Log capacity 32; production exceeds capacity to exercise eviction. |
| MB-009 | 10,000 / 100,000 | Scale fixture for memory/allocation/throughput. |

## Measurement

Pinned Rust toolchain, release profile, locked dependencies. MB-001..008: 5 warm-ups + 30 measured iterations; MB-009: 3 warm-ups + 10 measured iterations. Report median/p95, steps/s, synapse updates/s, event records/s, peak RSS when available, OS/CPU/RAM/compiler/commit.

Record topology, final-weight and event-log SHA-256, processed steps, changed weights, dropped events and rule invocation counts. Repeated runs on one platform must match; canonical output digests must match Ubuntu 24.04 and Windows Server 2025.

Hard complexity/memory acceptance: O(E+P+L) per step (E traversed synapses, P population, L emitted events); no full graph clone; retained log memory bounded by capacity; no O(total historical events) growth. Throughput is reported, not gated by an arbitrary hardware-independent ops/s number. Any future absolute target requires a separate ADR supported by measurements.
