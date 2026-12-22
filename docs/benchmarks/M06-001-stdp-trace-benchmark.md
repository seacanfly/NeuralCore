# M06-001 STDP Benchmark Specification

- Version: 0.1.0.
- Status: FROZEN; implementation benchmark harness added, exact fixture hashes and event counts are asserted at runtime; benchmark NOT YET RUN.
- Task: M06-001.
- Benchmark: benches/stdp_baseline.rs.
- Purpose: measure deterministic per-step STDP update cost and state growth, not biological learning quality.

## 1. Frozen workload

- Synapse counts: 1,000 / 10,000 / 100,000.
- Topology: directed ring; synapse i is neuron i → neuron (i+1) mod N.
- Initial synapse state: generation 1, weight 1.0 nA, excitatory polarity, delay 1 step.
- Spike event densities: 1% / 10% / 50% of neurons per step.
- Steps per fixture: 105 (5 warm-up + 100 measured).
- Fixed seed: 0x53544450.
- Spike selection uses xorshift64* with wrapping u64 arithmetic:
  1. x = seed XOR (step × 0x9E3779B97F4A7C15) XOR neuron_slot.
  2. x ^= x >> 12; x ^= x << 25; x ^= x >> 27.
  3. x *= 0x2545F4914F6CDD1D.
  4. Include the neuron if x mod 100 < density_percent.

## 2. Canonical fixture encoding

UTF-8 text with LF line endings and no locale-dependent formatting:

- Header: NC-STDP-BENCH-v1
- Metadata: seed={seed};synapses={N};steps=105;density_percent={D}
- Each synapse line: S,{slot},1,{pre_slot},1,{post_slot},1.0000000000000000,EXCITATORY,1
- Each spike line: P,{step},{neuron_slot},1
- Synapse lines are emitted in ascending slot order; spike lines are emitted in ascending step then neuron slot order.
- SHA-256 covers the complete canonical fixture bytes, including header and metadata.

## 3. Frozen input fixture hashes

| Synapses | Density | Spike events | SHA-256 |
|---:|---:|---:|---|
| 1,000 | 1% | 1,069 | c2be6bc19d5ff24dffcf19f6935c51a9d1599dabbabd734c4c303ab88d3c4e47 |
| 1,000 | 10% | 10,449 | fedb53dad385e268cb410fe2e0ea95e20635477c2b709594db79f12f35cefb22 |
| 1,000 | 50% | 52,467 | a938c99d18c0eb1998bddc98d698b11e0fd2b9591b5840a26164b437d14ef256 |
| 10,000 | 1% | 10,463 | c069be5f635e32343ae7409a067b67b0983975018d02816c4422800604adb24c |
| 10,000 | 10% | 104,814 | 4f1ea3527de03ff5b1bf68e1449240f1b6d727bfbab78599666130c5bb3f40a4 |
| 10,000 | 50% | 524,917 | 07dc96a00f1e95a2603b0cc99df0a244ec8d5e9b0d3c0fd868008d2c323b2cc6 |
| 100,000 | 1% | 104,930 | e9babd783d0e07bb873759a4aec35a62d555124415672b78df9b9688ccf35550 |
| 100,000 | 10% | 1,049,423 | d3385078646e00584f75dc1a109c62d5fe25de12b89ec2089d184cc648a740de |
| 100,000 | 50% | 5,249,772 | 1a2ad76d771920816e63cfbd5f683585bbe2f3c74474f6721c34fcca59683db9 |

## 4. Measurement protocol

- 5 warm-up steps followed by 100 measured steps per case.
- Report p50/p95 latency per step, event throughput, CPU model, total RAM, OS, architecture and exact Rust toolchain.
- Record final graph topology hash, synapse count, trace-entry count and a canonical digest of the final state.
- Assert all weights remain within configured bounds, traces remain finite/non-negative, graph topology/IDs/polarity/delay remain unchanged and repeated same-platform runs produce identical final-state digest.
- Fixture generation and graph construction are excluded from timed regions.
- No filesystem persistence, host activation or module loading is included.

## 5. Interpretation

- This is an informational systems benchmark, not an ML quality benchmark.
- No absolute latency SLA is defined before real production workloads and target hardware exist.
- Compare only like-for-like runner OS/toolchain/CPU; report variance rather than hiding outliers.
- If fixture SHA-256 or final-state determinism checks fail, the benchmark is FAIL regardless of latency.
