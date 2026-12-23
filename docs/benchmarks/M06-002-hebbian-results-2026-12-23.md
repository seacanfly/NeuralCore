# M06-002 Hebbian Benchmark Results — 2026-12-23

- Reviewed implementation commit: `0cff2d2857590c7ea1a9851fdff0ed405072608b`.
- Rust CI: [#51339882736](https://github.com/seacanfly/NeuralCore/actions/runs/51339882736) — PASS on Ubuntu 24.04 and Windows 2025.
- Documentation CI: [#51339882976](https://github.com/seacanfly/NeuralCore/actions/runs/51339882976) — PASS on Ubuntu and Windows.
- Command: `cargo bench --bench hebbian_baseline --locked`.
- Toolchain: Rust/Cargo 1.100.1.
- Workload: 5 warm-up + 100 measured steps; all nine frozen fixtures; two executions per fixture for replay equality.
- All canonical input byte lengths, spike counts, co-active edge event counts, post-only edge event counts and SHA-256 hashes matched the frozen v1.0.0 specification.
- All nine final topology digests matched their pre-run topology digests.
- All nine final-state SHA-256 digests were identical between Ubuntu and Windows.
- Peak working-set memory was captured on both platforms. Timing and throughput are hosted-runner observations, not a hardware-independent SLA.

## 1. Cross-platform result matrix

| Fixture | Canonical input SHA-256 | Final-state SHA-256 (both OS) |
|---|---|---|
| H1-01 | `738a00b2d8741c372b890755b16ed2bfe437fb515e0bedcca2bbc240a926002e` | `917165dd0b005cea31d604fa3f7a40360bd54c779764eb43ba29573e0bf187f2` |
| H1-10 | `75e68bc1eb1dfec8749eefa44f058de4136cb0ccf9d1c8996399a2e65c1db23e` | `a385f62038cb9bf76faec4058631eeefc31b27ba4d74fe481a7b1961ae1a8862` |
| H1-50 | `cb7eda7ffbddafbab9803e8f44efe96dfddc7a96a40512d86786e063750bc467` | `e65f2c3f46765732518be09e4ae3df8ea13cbe2672467d28d8db3bbed7a340d8` |
| H2-01 | `27f3b3b1f45d9590df65b36c746e454da0fe39711fb7b3ab40fbf84d4b09c784` | `00960da7dbcf0061c7b788d7585902b4936258b3a2f86d71cfdb6abb827a4938` |
| H2-10 | `dceb49140591c3a119db24eb25818988bd48ef3f87c1ff71f0a2ac4353703de8` | `bcd81df4be4da9f7a03c176a758aee960495284733ca1ef2cdba79ae6faf786d` |
| H2-50 | `02df9c0f3eecb0797e209224676ad058304d48dd398046c3eeb317e1669ae6e` | `b32c0f287b8e08378aa32bd653c625c8f9f70753509d47b2571c5ee0ae39742b` |
| H3-01 | `cdc09a80a7a260e2840d05c754f9a0b884dd77b52b6f6b9407c83ef88c4d4be3` | `db5925f2a17a86c683c9c2444395572286e607a2cbf4d727a118ba05fb3f6c1d` |
| H3-10 | `fb3f53ddd5d0c3aaec4d367099283b63615607af1312f9cd6a3dfcdac08dc4c2` | `6ba8ef502dbe25acccc98ef2b20f6869f41a733b4ca3803874242105fa1819cf` |
| H3-50 | `7fe30ec6962cfc5a9b29e94d50a0086eb12f4af71232578fef542147201919fe` | `96e27676553a050c3f23df0d5dbc7b2efa67a1e758e90dd0f3ac43818bd0cacd` |

## 2. Measured performance

p50/p95 are per-step milliseconds. Throughput is processed incoming excitatory edges per second. Peak working set is bytes. Hosted runner CPU models differ, so do not compare absolute timings as a product-level performance claim.

| Fixture | Ubuntu p50 / p95 ms | Ubuntu edges/s | Ubuntu peak bytes | Windows p50 / p95 ms | Windows edges/s | Windows peak bytes |
|---|---:|---:|---:|---:|---:|---:|
| H1-01 | 0.004868 / 0.014605 | 1,977,999 | 2,891,776 | 0.003400 / 0.010500 | 2,585,104 | 5,173,248 |
| H1-10 | 0.051918 / 0.089056 | 1,950,876 | 2,969,600 | 0.042100 / 0.085600 | 2,257,322 | 5,484,544 |
| H1-50 | 0.249431 / 0.293296 | 2,009,924 | 3,170,304 | 0.165400 / 0.203700 | 3,073,738 | 5,656,576 |
| H2-01 | 0.059979 / 0.086974 | 1,630,217 | 5,382,144 | 0.040300 / 0.061600 | 2,418,898 | 8,626,176 |
| H2-10 | 0.599092 / 0.685757 | 1,672,536 | 5,693,440 | 0.442800 / 0.566300 | 2,266,255 | 8,876,032 |
| H2-50 | 3.006292 / 3.168433 | 1,658,982 | 6,672,384 | 2.108200 / 2.221500 | 2,367,446 | 10,719,232 |
| H3-01 | 0.692174 / 1.049008 | 1,412,216 | 28,483,584 | 0.430200 / 0.629400 | 2,252,614 | 32,096,256 |
| H3-10 | 7.364246 / 8.495935 | 1,372,723 | 30,601,216 | 5.244900 / 6.139300 | 1,908,881 | 32,649,216 |
| H3-50 | 35.239508 / 38.025613 | 1,413,619 | 34,533,376 | 28.567700 / 34.591500 | 1,717,836 | 39,542,784 |

## 3. Acceptance

- [x] Nine canonical fixture SHA-256 hashes, input lengths and event counts match.
- [x] Two repeated executions per fixture produce identical final state and topology digests.
- [x] Ubuntu 24.04 and Windows 2025 final-state digests match exactly.
- [x] Topology digests remain unchanged before/after learning.
- [x] p50/p95, measured duration, processed-edge throughput and peak working-set data are recorded.
- [x] Timings are explicitly informational; no performance SLA is claimed.
