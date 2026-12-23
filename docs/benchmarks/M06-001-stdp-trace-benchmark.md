# M06-001 STDP Benchmark Specification

- Version: 0.1.0.
- Status: FROZEN; implementation benchmark executed successfully on Ubuntu 24.04 and Windows 2025 in Rust CI #51159590480 (schema-v2 trace snapshots).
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

## 5. Observed CI results

- Exact source/test/benchmark head: \`65aee78c4b0dfe0afb271be79abea0de9481c243\`.
- Rust CI: [run #51159590480](https://github.com/seacanfly/NeuralCore/actions/runs/51159590480), Ubuntu 24.04 and Windows 2025 both PASS, including all 9 fixture hash/count assertions, deterministic replay checks, topology preservation and the complete benchmark matrix.
- Documentation CI: [run #51159590356](https://github.com/seacanfly/NeuralCore/actions/runs/51159590356), Ubuntu and Windows both PASS.
- Toolchain on both runners: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05).
- Linux runner: AMD EPYC 7763 64-Core Processor; total RAM 16,760,315,904 bytes.
- Windows runner: AMD EPYC 7763 64-Core Processor; total RAM 17,174,360,064 bytes.
- Seed printed by harness: 1,398,031,440 (0x53544450); 5 warm-up and 100 measured steps per fixture.
- All nine input fixture hashes and event counts matched the frozen table in §3.
- Final topology hashes were identical before/after learning; final state digests (including the schema-v2 \`traces_initialized\` bit) were identical between Linux and Windows and repeated same-platform runs.

| Synapses | Density | Linux p50 / p95 ms | Linux events/s | Windows p50 / p95 ms | Windows events/s | Final state SHA-256 |
|---:|---:|---:|---:|---:|---:|---|
| 1,000 | 1% | 0.188291 / 0.213168 | 53,019 | 0.202600 / 0.247100 | 47,823 | \`7414518648da78d9f8782095462487c90bc09abf0dcf73f70018a2c00bd3d4f9\` |
| 1,000 | 10% | 0.294609 / 0.310068 | 337,145 | 0.344900 / 0.437000 | 279,240 | \`ba385064ecbf84422f27ea99c2b4bf7a8cc7e967aad309ff75ce56027a82a61\` |
| 1,000 | 50% | 0.607032 / 0.752434 | 808,712 | 0.792500 / 0.851400 | 625,807 | \`dfa77cc3cd7fa8c05eda0f3a1159ddf4fe74da57ef2e0aa57da850d781e7e3e7\` |
| 10,000 | 1% | 2.144649 / 2.537742 | 45,019 | 2.410600 / 2.809900 | 40,545 | \`fe41042602f67202e27f9682d2dfe6e65d57d29edd554b812fd654802010a160\` |
| 10,000 | 10% | 3.378431 / 3.551664 | 294,313 | 3.866600 / 4.257900 | 256,714 | \`a4a0e677a76aa19e2241221146cb6c433c0462a47948083a6273080f762649f7\` |
| 10,000 | 50% | 6.679207 / 6.922881 | 744,050 | 8.517700 / 9.029000 | 584,308 | \`25cb4758d6bfe132657df2bc88eb368fbe63b88089c7c5d3715c0276289efe3f\` |
| 100,000 | 1% | 27.208495 / 28.584210 | 36,552 | 31.883100 / 33.833400 | 30,947 | \`6b2eeac3aead06d9e6d0fa12560ca2cdb180f41721431adf1592b7e951a95756\` |
| 100,000 | 10% | 45.625790 / 49.865495 | 217,088 | 54.668600 / 60.220800 | 181,906 | \`170afb6311dda50a05d9db5092df81f7ff56cceb5adffb66d042bc96d9d8978d\` |
| 100,000 | 50% | 92.674679 / 96.688916 | 538,536 | 118.579700 / 124.565200 | 419,668 | \`937806f49be31e87ed7a6943f05d2cf274b45057948c8cd00517dac3ab946aef\` |

Throughput is measured spike events divided by the actual summed wall time of the 100 measured steps (not inferred from p50). These are hosted CI runner observations, not production hardware guarantees or a performance SLA.

## 6. Interpretation

- This is an informational systems benchmark, not an ML quality benchmark.
- No absolute latency SLA is defined before real production workloads and target hardware exist.
- Compare only like-for-like runner OS/toolchain/CPU; report variance rather than hiding outliers.
- If fixture SHA-256 or final-state determinism checks fail, the benchmark is FAIL regardless of latency.
