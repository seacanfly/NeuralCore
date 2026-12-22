# M05-004 — Runtime State Migration Benchmark Specification

- Benchmark ID: M05-RSM-BENCH-001
- Milestone / task: M05 / M05-004
- Version: 0.1.0
- Status: FROZEN for implementation; benchmark NOT RUN until the implementation task is authorized.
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
