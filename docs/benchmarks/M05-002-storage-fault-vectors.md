# M05-002 Storage and Crash-Recovery Reference Vectors

- Version: 1.0.0
- Task: M05-002
- Parent format: M05-001 SnapshotCodec v1; do not change its envelope or golden fingerprint
- Generator: deterministic SplitMix64; no external RNG dependency
- Base seed: 0x4E4353304D303532
- Fixture count: 100
- Generator manifest identity: NeuralCore:M05-002:SplitMix64:v1:seed=0x4E4353304D303532:count=100:neurons=1..24:synapses=0..48:pending_events=0..10:lif_models=per_live_neuron
- SHA-256 of the exact manifest identity string (UTF-8, no trailing newline): 764a3bf1564850d0ad0a98f8a379fd6098c55aa93e22eb7e4bd47c27f34d0615

## 1. Deterministic fixture generator

For fixture index i in [0, 99], initialize SplitMix64 state to BASE_SEED XOR i. Each next_u64 operation uses wrapping u64 arithmetic:

1. state = state + 0x9E3779B97F4A7C15
2. z = state
3. z = (z XOR (z >> 30)) * 0xBF58476D1CE4E5B9
4. z = (z XOR (z >> 27)) * 0x94D049BB133111EB
5. output = z XOR (z >> 31)

Fixture shape:
- neuron count: 1 + next_u64() mod 24
- requested synapse count: next_u64() mod 49; actual count is bounded by the available unique directed non-self pairs
- each synapse uses a unique directed source/target pair, finite positive weight in [0.01, 1.00], polarity from one PRNG bit and delay in [1, 5]
- pending scheduled spikes: 0 through min(10, neuron_count), selected deterministically from the generator
- one supported LIF model per live neuron, using valid frozen parameters; dynamic state is advanced only through deterministic input/event sequences
- after restore, run the same 8-step continuation sequence on original and restored states; compare exact event order, graph stats, next event IDs and LIF dynamic state

The fixture generator must never use wall-clock time, OS randomness, unordered-map iteration or platform-dependent float formatting. All graph construction order is deterministic.

## 2. Required store round-trip matrix

For each of the 100 fixtures:
1. Create a fresh temporary store directory.
2. Save the initial network; expect generation 1 in slot A.
3. Load; compare all M05-001 authoritative state and RecoveryReport selected slot/generation.
4. Apply the frozen continuation sequence to original and loaded state; require exact event/model state equality.
5. Save the continued state; expect generation 2 in slot B.
6. Load again; expect generation 2 and exact state equality.
7. Save generation 3; expect slot A to be replaced while generation 2 in slot B remains valid until the replacement is durable.
8. Verify only the two slot files are considered candidates; temp and lock files are not snapshots.

## 3. Slot-selection vectors

| Case | Slot A | Slot B | Expected load | Expected next save |
|---|---|---|---|---|
| S-01 | missing | missing | None | generation 1 -> A |
| S-02 | valid gen 1 | missing | gen 1 | gen 2 -> B |
| S-03 | valid gen 1 | valid gen 2 | gen 2 | gen 3 -> A |
| S-04 | valid gen 3 | valid gen 2 | gen 3 | gen 4 -> B |
| S-05 | corrupt | valid gen 4 | gen 4 + fallback report | gen 5 -> A |
| S-06 | valid gen 4 | corrupt | gen 4 + recovery report | gen 5 -> B |
| S-07 | corrupt | corrupt | fail closed | no write |
| S-08 | valid gen 2 | unsupported future schema | fail closed; no downgrade | no write |
| S-09 | valid gen 2 digest X | valid gen 2 digest Y | ConflictingGeneration | no write |
| S-10 | identical valid gen 2 | identical valid gen 2 | select A deterministically | gen 3 -> B |
| S-11 | valid gen u64::MAX | missing | load gen max | GenerationExhausted; no write |
| S-12 | oversized slot | valid older slot | bounded rejection + fallback report | target only invalid slot |

A slot with an unsupported format/schema is not ordinary corruption. It must not be silently ignored in favor of an older version.

## 4. Fault-injection matrix

| ID | Injected interruption/failure | Expected save result | Required recovery invariant |
|---|---|---|---|
| F-01 | Crash before temp creation | process exits | both existing slots unchanged |
| F-02 | Crash after temp creation, before write | process exits | temp ignored; old active slot loadable |
| F-03 | Crash after partial temp write | process exits | partial temp ignored; old active slot loadable |
| F-04 | write_all returns error | typed I/O error | no slot replaced; old active slot loadable |
| F-05 | temp File::sync_all returns error | typed I/O error | no slot replaced; old active slot loadable |
| F-06 | Crash after file sync, before replace | process exits | old active slot loadable; temp ignored |
| F-07 | atomic replace fails | typed replace error | old active slot remains loadable |
| F-08 | Linux crash after rename, before parent-directory sync | process exits | previous slot untouched; after restart at least one complete supported generation loads |
| F-09 | Linux parent-directory sync returns error | CommitDurabilityUncertain | previous slot untouched; next load accepts whichever complete generation is visible |
| F-10 | Windows MoveFileExW fails | typed platform error | previous active slot remains loadable |
| F-11 | process exits while holding exclusive lock | child exits | OS releases lock; next writer can acquire it |
| F-12 | second writer calls try_lock while first holds exclusive lock | StoreBusy | no second writer touches either slot |
| F-13 | two shared readers hold lock concurrently | both succeed | neither mutates slot files |
| F-14 | stale exact-prefix temp file exists | next save cleanup succeeds | only matching regular temp file removed; unrelated files/slots untouched |
| F-15 | Initial save crashes before atomic replace | process exits | no slot is published; load returns None; retry initializes generation 1 in slot A |
| F-16 | Initial save crashes after atomic replace but before Linux directory sync | process exits | no prior generation exists; after restart load returns either None or a complete valid generation 1, never a partial slot; retry follows the observed state |

Crash points F-01/F-02/F-03/F-06/F-08/F-11 must use a child process terminated at the failpoint, not only a returned error. Returned-error injection alone does not prove process-termination cleanup behavior.

## 5. File and path safety vectors

- Reject a slot path that is not a regular file; never follow symlinks as slot contents.
- Reject file length above header + configured maximum before allocating a full buffer; bounded read must also cap bytes if the file grows after metadata inspection.
- Ignore all files except the two exact slot names.
- Temporary cleanup may match only .neuralcore-snapshot-*.tmp regular files while holding the exclusive lock.
- Never delete the persistent lock file or either slot as generic cleanup.
- Network filesystems and non-cooperating external writers are unsupported and must be stated in API docs.

## 6. Benchmark vectors

Use the existing M05-001 1,000 and 10,000 neuron/synapse/LIF fixture shapes. Record:
- OS, runner CPU, filesystem type and mount location;
- encoded bytes;
- save median and p95, including file sync and platform durability step;
- load median and p95, including both slot validation and lock acquisition;
- peak working set if available.

The benchmark is informational; no cross-runner latency threshold is frozen. The acceptance target is correctness, durability ordering and recoverability, not a universal disk-speed number.
