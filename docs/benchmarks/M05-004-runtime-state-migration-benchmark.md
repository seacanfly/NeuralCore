# M05-004 — Runtime State Migration Benchmark Specification

- Benchmark ID: M05-RSM-BENCH-001
- Milestone / task: M05 / M05-004
- Version: 0.1.0
- Status: FROZEN; benchmark executed successfully on Ubuntu 24.04 and Windows 2025 at exact PR head 60d6390867574b8b8bd57dc71a8b6ed7337e7ff9.
- Requirement: FR-017 runtime state migration foundation.
- Frozen before implementation: planning review only; no benchmark has run.

## Hypothesis

A pure, sequential, bounded state-schema migration primitive can transform small-to-medium opaque module-state payloads deterministically with cost that scales with payload bytes and number of migration steps, without mutating the source package.

## Dataset and provenance

- Synthetic payloads only; no user data, external dataset or license dependency.
- Fixture generator: deterministic opaque byte payload with fixed seed 0x4E43524D; byte at index i is (i × 31 + 0x4D) modulo 256. Migration step k (1-based) XORs every byte with the frozen constant 0xA4 + k (so step 1 uses 0xA5 and step 8 uses 0xAC). This measures bounded byte transformation without introducing JSON parsing or filesystem I/O.
- Payload sizes: 1 KiB, 64 KiB and 1 MiB.
- Path lengths: 0 (validated no-op), 1, 4 and 8 one-step migrations.
- Each fixture stores exact input SHA-256, expected output SHA-256 and byte length in the benchmark source/docs.
- No train/validation/holdout split is applicable; this is a systems benchmark, not a learning-quality benchmark.

## Frozen fixture SHA-256 values

| Payload bytes | Input SHA-256 | Steps | Expected output SHA-256 |
|---:|---|---:|---|
| 1,024 | e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f | 0 | e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f |
| 1,024 | e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f | 1 | 51b718b7eb44d5b97606df8de90672345d1bb5f0b2ed7b9a60b397c5d6182db4 |
| 1,024 | e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f | 4 | 7a21c30b677b952b16bdf516bc07fe8224aaa851ccc71abedd1aa271ff8121f2 |
| 1,024 | e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f | 8 | e035d799885b255124f766a88c51656bacc055e7a42de440709b4a6762110268 |
| 65,536 | f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c | 0 | f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c |
| 65,536 | f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c | 1 | a5c4b967a1dad7efd5b11b8beac032b9cdbe6724d8f826268728e62edf1bebdd |
| 65,536 | f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c | 4 | 936a3f20ca1009c4403e106b521001b39df89adc402f76a3710af00d8eba5be4 |
| 65,536 | f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c | 8 | 09b55b6c22da03b589994d253ef45f345a26d7a3a92a18bb8ce9ccd358b40e6f |
| 1,048,576 | 1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190 | 0 | 1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190 |
| 1,048,576 | 1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190 | 1 | 56d52970ca7c826d0cde612264051338e66911f4d02d5579baf0a2f76cb3209a |
| 1,048,576 | 1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190 | 4 | 012b074bad381f860a97e39a6f4ebd8d3fb94f43e54923fcfedb8a612144024a |
| 1,048,576 | 1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190 | 8 | 1d6457ccbc53b92ee05db09afa29705cae971dbae45de3fdb186172feb233926 |
- Fixture generation and migration functions are deterministic and contain no wall-clock or environment-dependent payload fields.

## Environment

- OS matrix: Ubuntu 24.04 and Windows 2025.
- Rust: pinned repository toolchain from rust-toolchain.toml.
- Build: cargo bench --bench runtime_state_migration_baseline --locked.
- CPU/RAM and exact Rust version must be recorded from each CI runner; do not invent hardware values.

## Procedure

1. Generate and checksum all deterministic fixtures before timing.
2. Verify source and expected target hashes before the measured loop.
3. Run 5 warm-up iterations per case.
4. Run 100 measured iterations per case in release mode.
5. Verify every output digest and source byte-for-byte immutability outside the timed region.
6. Report p50/p95 latency, payload sizes, path length, platform and toolchain.
7. Benchmark no-op and migration paths separately; do not combine file I/O or snapshot-store durability cost.

## Executed results — exact implementation head

- Exact commit: `60d6390867574b8b8bd57dc71a8b6ed7337e7ff9`.
- Rust CI: #51129191904 PASS on Ubuntu 24.04 and Windows 2025.
- Documentation CI: #51129192105 PASS on Ubuntu and Windows.
- Rust toolchain: rustc 1.100.1 (20ddd0171 2026-11-25).
- Linux runner: AMD EPYC 9V45 96-Core Processor; total memory 16,760,320,000 bytes.
- Windows runner: AMD EPYC 9V45 96-Core Processor; total memory 17,174,360,064 bytes.
- Warm-ups: 5; measured iterations: 100 per case.
- All 24 cases matched their frozen input/output SHA-256 values; source payload remained byte-identical after all runs.

| Payload bytes | Steps | Ubuntu p50/p95 (µs) | Windows p50/p95 (µs) |
|---:|---:|---:|---:|
| 1,024 | 0 | 2 / 2 | 4 / 4 |
| 1,024 | 1 | 2 / 2 | 5 / 5 |
| 1,024 | 4 | 2 / 2 | 6 / 6 |
| 1,024 | 8 | 3 / 3 | 7 / 8 |
| 65,536 | 0 | 61 / 71 | 85 / 91 |
| 65,536 | 1 | 62 / 67 | 106 / 120 |
| 65,536 | 4 | 65 / 70 | 108 / 120 |
| 65,536 | 8 | 68 / 74 | 113 / 178 |
| 1,048,576 | 0 | 975 / 985 | 1,146 / 1,171 |
| 1,048,576 | 1 | 1,593 / 1,646 | 1,380 / 1,454 |
| 1,048,576 | 4 | 1,601 / 1,671 | 1,991 / 2,024 |
| 1,048,576 | 8 | 1,117 / 1,136 | 2,870 / 2,939 |

Interpretation: timing is informational and runner-specific. The non-monotonic Linux 1 MiB eight-step sample is retained as observed rather than normalized or hidden; no absolute latency SLA or cross-platform speed claim is made. The benchmark has no filesystem I/O and does not measure runtime activation.

## Metrics and exact formulas

| Metric | Formula / implementation | Threshold | Mandatory? |
|---|---|---:|---|
| Output correctness | exact output SHA-256 equals frozen target digest | 100% | YES |
| Source immutability | source bytes/hash after all runs equal pre-run source | 100% | YES |
| p50 migration latency | median of 100 measured wall-clock durations | report only | NO |
| p95 migration latency | nearest-rank 95th percentile of 100 durations | report only | NO |
| Throughput | input bytes / elapsed seconds, separately per fixture/path | report only | NO |
| Determinism | all output digests identical for a fixture/path | 100% | YES |

## Baselines and controls

- Control: validated no-op with identical source/target schema version.
- Positive: one-step, four-step and eight-step migration chains.
- Negative correctness is covered by RSM vectors and tests; invalid cases are not timed as performance baselines.
- No existing runtime-state migration implementation baseline exists; no speedup claim is made.

## Repetitions, statistics and tolerance

- 5 warm-ups + 100 measured iterations per fixture/path.
- Report median and nearest-rank p95; no numeric tolerance for bytes/hashes.
- Timing is descriptive only; no absolute SLA is set before production module-state workloads exist.

## Failure conditions

- Any output hash mismatch, source mutation, non-deterministic output, path overrun or resource-limit bypass fails the benchmark.
- Missing runner, unsupported target or absent pinned toolchain is NOT RUN/BLOCKED, never PASS.
- No threshold may be changed after observing benchmark results without a versioned proposal and independent review.

## Evidence artifacts

- CI workflow run IDs and exact commit SHA.
- Machine-readable JSON/CSV result with fixture hash, path length, input/output bytes, p50/p95, CPU/RAM, OS and Rust version.
- Source code and frozen fixture hashes.

## Change policy

This specification and fixture hashes must be frozen before source implementation and before timing results are observed. Any change requires a versioned ADR/vector revision, rationale, new hashes and read-only verifier review.
