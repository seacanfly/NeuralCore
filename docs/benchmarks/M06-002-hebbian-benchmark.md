# M06-002 Hebbian Benchmark Specification

- Version: 0.1.0 (PROPOSED; NOT FROZEN).
- Task: M06-002.
- Rule candidate: ADR-022.
- Vectors candidate: docs/benchmarks/M06-002-hebbian-reference-vectors.md.

## 1. Purpose

Measure deterministic Hebbian update cost as graph size, active-target density, co-activity density and incoming fan-in vary. The candidate Oja-style rule visits incoming excitatory edges only for active targets; the benchmark measures fan-in scaling. The benchmark is informational; it is not a hardware-independent latency SLA.

## 2. Candidate frozen fixtures

| Fixture | Neurons | Directed excitatory synapses | In-degree | Warm-up steps | Measured steps |
|---|---:|---:|---:|---:|---:|
| H1 | 100 | 1,000 | 10 | 5 | 100 |
| H2 | 1,000 | 10,000 | 10 | 5 | 100 |
| H3 | 1,000 | 100,000 | 100 | 5 | 100 |

Candidate topology: deterministic directed regular graph; each target receives the fixture's declared number of unique source edges selected by fixed modular offsets (10 for H1/H2, 100 for H3). No self-loop unless a separate self-loop fixture is added. Each fixture must have a canonical input serialization and SHA-256 hash.

Candidate activity generation:
- derive each step's unique spike set deterministically from (seed, step, NeuronId) using a frozen integer hash; no runtime RNG or platform-dependent iteration order;
- target/overall neuron activity density: 1%, 10%, 50%;
- record actual co-active incoming-edge fraction and postsynaptic-only depression count for every fixture; these are measured outputs, not assumed input percentages;
- deterministic seed: 0x48454242;
- two identical executions per fixture for replay digest verification.

The final fixture generator, integer hash, canonical serialization, hashes and event counts must be frozen before implementation.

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

## 5. Candidate exact command

`cargo bench --bench hebbian_baseline --locked`

The benchmark target and command do not exist until implementation is authorized.
