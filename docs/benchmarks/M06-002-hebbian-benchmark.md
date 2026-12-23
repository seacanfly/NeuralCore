# M06-002 Hebbian Benchmark Specification

- Version: 1.0.0 (FROZEN).
- Task: M06-002.
- Accepted rule: ADR-022.
- Frozen vectors: docs/benchmarks/M06-002-hebbian-reference-vectors.md.

## 1. Purpose

Measure deterministic Hebbian update cost as graph size, active-target density, co-activity density and incoming fan-in vary. The accepted Oja-style rule visits incoming excitatory edges only for active targets; the benchmark measures fan-in scaling. The benchmark is informational; it is not a hardware-independent latency SLA.

## 2. Frozen deterministic fixtures

All nine fixtures use:
- seed: `0x48454242` (decimal 1,212,498,498);
- warm-up: 5 steps; measured: 100 steps; total serialized steps: 105;
- initial excitatory weight: 0.5 nA; delay: 1;
- activity density: 1%, 10%, 50%;
- two identical executions per fixture for replay digest verification.

Graph construction:
- H1: 100 neurons, 1,000 directed excitatory synapses, in-degree 10.
- H2: 1,000 neurons, 10,000 directed excitatory synapses, in-degree 10.
- H3: 1,000 neurons, 100,000 directed excitatory synapses, in-degree 100.
- For each target slot (t=0..N-1), add incoming edges for offsets (o=1..K), with source slot ((t + o) % N). Synapse slot is (tK+(o-1)); all generations are zero. No self-loop occurs because (0<K<N).
- Canonical graph line: `S,{synapse_slot},0,{source_slot},0,{target_slot},0,EXCITATORY,0.5000000000000000,1\n`.

Deterministic activity generator (all arithmetic is unsigned 64-bit wrapping):
```text
z = seed XOR (step * 0x9E3779B97F4A7C15) XOR (neuron * 0xBF58476D1CE4E5B9)
z = (z XOR (z >> 30)) * 0xBF58476D1CE4E5B9
z = (z XOR (z >> 27)) * 0x94D049BB133111EB
z = z XOR (z >> 31)
neuron spikes iff (z % 100) < activity_density_percent
```
For each step 0..104, append `P,{step},{neuron_slot}\n` for every spiking neuron in ascending slot order.

Canonical UTF-8/LF serialization begins with:
```text
NC-HEBB-BENCH-v1
seed=1212498498;neurons=N;synapses=N*K;indegree=K;warmup=5;measured=100;density_percent=P
```
It is followed by all graph lines in target/offset order, then all spike lines in step/neuron order. SHA-256 is computed over the exact bytes including the final newline. Fixture hash includes both topology and the complete 105-step input stream.

| Fixture | Density | Input bytes | Total spike events | Co-active edge events | Post-only edge updates | Canonical SHA-256 |
|---|---:|---:|---:|---:|---:|---|
| H1-01 | 1% | 50,633 | 106 | 8 | 1,052 | `738a00b2d8741c372b890755b16ed2bfe437fb515e0bedcca2bbc240a926002e` |
| H1-10 | 10% | 58,373 | 1,088 | 1,134 | 9,746 | `75e68bc1eb1dfec8749eefa44f058de4136cb0ccf9d1c8996399a2e65c1db23e` |
| H1-50 | 50% | 91,336 | 5,288 | 26,713 | 26,167 | `cb7eda7ffbddafbab9803e8f44efe96dfddc7a96a40512d86786e063750bc467` |
| H2-01 | 1% | 535,989 | 1,040 | 105 | 10,295 | `27f3b3b1f45d9590df65b36c746e454da0fe39711fb7b3ab40fbf84d4b09c784` |
| H2-10 | 10% | 619,359 | 10,477 | 10,494 | 94,276 | `dceb49140591c3a119db24eb25818988bd48ef3f87c1ff71f0a2ac4353703de8` |
| H2-50 | 50% | 989,889 | 52,384 | 261,152 | 262,688 | `02df9c0f3e0ecb0797e209224676ad058304d48dd398046c3eeb317e1669ae6e` |
| H3-01 | 1% | 5,376,191 | 1,040 | 1,018 | 102,982 | `cdc09a80a7a260e2840d05c754f9a0b884dd77b52b6f6b9407c83ef88c4d4be3` |
| H3-10 | 10% | 5,459,561 | 10,477 | 104,677 | 943,023 | `fb3f53ddd5d0c3aaec4d367099283b63615607af1312f9cd6a3dfcdac08dc4c2` |
| H3-50 | 50% | 5,830,091 | 52,384 | 2,613,054 | 2,625,346 | `7fe30ec6962cfc5a9b29e94d50a0086eb12f4af71232578fef542147201919fe` |

The fixture hashes, byte lengths and event counts are frozen constants. The implementation must reproduce the canonical serialization and every SHA-256/count before any performance claim.

## 3. Required measurements

- OS, architecture, CPU model, total RAM, Rust toolchain and Cargo versions.
- Fixture ID, neuron/synapse counts, in-degree, activity fractions, seed, canonical fixture SHA-256 and topology SHA-256.
- Warm-up and measured step counts.
- p50 and p95 step duration.
- Measured wall-clock duration and processed incoming-edge updates per second.
- Number of co-active potentiations, postsynaptic-only depressions and visited incoming edges.
- Final topology digest and final weight-state SHA-256.
- Same-platform replay digest equality.
- Peak working-set memory where supported; otherwise explicitly unavailable.

## 4. Acceptance

- All fixture input hashes and event counts match frozen constants.
- Repeated runs produce identical final-state and topology digests on the same platform.
- Ubuntu 24.04 and Windows 2025 final-state digests match for the frozen numeric fixtures (using pre-frozen tolerance or canonical quantization rules).
- No benchmark may silently skip a fixture or report zero throughput as a pass when the measured workload is empty; empty-activity fixtures are controls and must be labelled separately.
- Timing values are informational and must not be used to claim a performance improvement without a same-machine baseline.

## 5. Implementation command

`cargo bench --bench hebbian_baseline --locked`

The benchmark target is implemented at `benches/hebbian_baseline.rs`, registered in `Cargo.toml` and invoked by `.github/workflows/rust-ci.yml` on Ubuntu and Windows. Exact results are recorded in `docs/benchmarks/M06-002-hebbian-results-2026-12-23.md`.
