# M06-003 Deterministic Benchmark Specification — Frozen Specification

Status: ACCEPTED / FROZEN by ADR-023 Planning Gate on 2026-12-24. No random source is used.

## Deterministic graph and population generator

- Create N neurons in ascending index order; retain their NeuronIds in ascending index order. The benchmark population is the complete sorted set except MB-006, whose population is exactly [neuron 0, neuron 1].
- Insert directed edges in ascending (source_index,target_index) order, skipping self-edges, until E is reached.
- Polarity is inhibitory iff (source_index*31+target_index) mod 7 = 0; otherwise excitatory. Initial weight is 1.0 nA and delay is 1.
- The generated fixture sizes use N values for which gcd(997,N)=1, so the activity index sequence is unique for j in [0,K).
- For generated workloads, processed SimSteps start at 0 and are consecutive. At step s, choose K=ceil(p*N) distinct neuron indices: index_j=(s*131+j*997) mod N for j=0..K-1; sort the resulting NeuronIds before passing the spike set. Percentages are exact rational values, not floating-point inputs.
- Each measured iteration starts from a newly constructed graph and coordinator; warm-ups cannot carry weights, traces, counters or log state into measured iterations.

## Fixture matrix

| ID | Graph | Activity | Steps | Population |
|---|---:|---:|---:|---|
| MB-001 | 128 neurons / 512 synapses | 1% (K=2) sparse | 100 | all 128 |
| MB-002 | 1,024 / 8,192 | 5% (K=52) sparse | 100 | all 1,024 |
| MB-003 | 4,096 / 65,536 | 20% (K=820) target-rate workload | 100 | all 4,096 |
| MB-004 | 4,096 / 65,536 | 50% (K=2,048) moderate-dense | 100 | all 4,096 |
| MB-005 | 4,096 / 65,536 | 80% (K=3,277) dense | 100 | all 4,096 |
| MB-006 | 512 / 4,096 | hand-authored overlapping rule sequence | 10 | neurons [0,1] |
| MB-007 | 1,024 / 8,192 | 5% (K=52) over two complete windows | 20 | all 1,024 |
| MB-008 | 512 / 4,096 | 100% (K=512) every step; log-overflow workload | 20 | all 512 |
| MB-009 | 10,000 / 100,000 | 5% (K=500) scale workload | 100 | all 10,000 |

### MB-006 exact overlapping-rule fixture

The graph generator makes edge neuron 0 → neuron 1 the first edge; its polarity is excitatory under the formula above. Initial weight is 1.0 nA. Use STDP config (a_plus=0.1, a_minus=0.1, tau_pre=1, tau_post=1, w_min=0, w_max=2), Hebbian config (eta=0.1, w_max=2), and Homeostasis config (target=0.2, eta=0.5, factor bounds [0.5,1.5], weight bounds [0,2]). Process this exact sequence:

- step 0: [0]
- step 1: [1]
- step 2: [0,1]
- step 3: []
- step 4: [1]
- steps 5..9: []

The target neuron fires on steps 1, 2 and 4 (3/10); its homeostasis factor at the step-9 boundary is 0.95. This fixture forces STDP and Hebbian to touch the same edge and exercises the Homeostasis boundary. All other population and edge behavior follows the graph generator.

## Measurement protocol

- Pinned Rust toolchain, release profile and locked dependencies.
- MB-001..008: 5 warm-ups + 30 measured iterations. MB-009: 3 warm-ups + 10 measured iterations.
- Report median/p95, processed steps/s, traversed synapses/s, changed weights/s, event records/s, peak RSS when available, OS/CPU/RAM/compiler/commit.
- Record topology, final-weight and event-log SHA-256, processed steps, spike count, changed weights, dropped events and per-rule invocation counts.
- Repeated runs on one platform must match exactly; canonical deterministic output digests must match Ubuntu 24.04 and Windows Server 2025.
- MB-008 must demonstrate log overflow (retained records never exceed 32 and dropped count is non-zero). Exact output digests and counts are recorded in the implementation benchmark report after full cross-platform runs.

## Complexity and memory acceptance

- Worst-case per processed step is O(E+P+L): STDP examines live synapses (E), window/population work is bounded by P, and log work is proportional to emitted events L. Homeostasis runs once per ten successful calls; its O(E+P) window-boundary work is amortized over the window.
- No full graph clone is allowed. The composition overlay contains only touched/changed synapse weights and is bounded by the graph's live synapse count.
- Retained log memory is bounded by configured capacity; no O(total historical events) growth.
- Throughput is reported, not gated by an arbitrary hardware-independent ops/s number. Any future absolute target requires a separate ADR supported by measurements.
