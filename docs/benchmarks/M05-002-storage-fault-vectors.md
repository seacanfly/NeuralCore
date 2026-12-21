# M05-002 Storage and Crash-Recovery Reference Vectors

- Version: 1.0.0
- Task: M05-002
- Parent format: M05-001 SnapshotCodec v1; do not change its envelope or golden fingerprint
- Generator: deterministic SplitMix64; no external RNG dependency
- Base seed: 0x4E4353304D303532
- Fixture count: 100
- Generator manifest identity: NeuralCore:M05-002:SplitMix64:v1:seed=0x4E4353304D303532:count=100:neurons=1..24:synapses=0..48:pair-attempts=128:weight=100..10000/10000:delay=1..5:pending=0..min(10,n):lif=M02-001-canonical:dt1ms:tau10ms:restreset-65mV:threshold-50mV:R100MOhm:refractory2ms:initial-65mV-at-0ms:continuation=8steps:external-current=-1000..1000-centi-nA
- SHA-256 of the exact manifest identity string (UTF-8, no trailing newline): b1ab58ef80acab1ea00d05955271ba5d989f1f10efae133e522734de0716f5e7

## 1. Deterministic fixture generator

For fixture index i in [0, 99], initialize SplitMix64 state to BASE_SEED XOR i. Each next_u64 operation uses wrapping u64 arithmetic:

1. state = state + 0x9E3779B97F4A7C15
2. z = state
3. z = (z XOR (z >> 30)) * 0xBF58476D1CE4E5B9
4. z = (z XOR (z >> 27)) * 0x94D049BB133111EB
5. output = z XOR (z >> 31)

Fixture construction order and draw rules:
1. Add neurons in ascending fixture-local index order.
2. requested_synapse_count = next_u64() mod 49.
3. For each requested edge, make at most 128 candidate attempts. Each attempt draws source = next_u64() mod neuron_count and target = next_u64() mod neuron_count. Reject self edges and duplicate directed pairs. If no pair is accepted after 128 attempts, stop adding edges for this fixture.
4. After accepting a pair, draw polarity from the low bit of next_u64(); draw weight as (100 + next_u64() mod 9901) / 10000.0; draw delay as 1 + next_u64() mod 5.
5. pending_count = next_u64() mod (min(10, neuron_count) + 1). Select unique event source neurons in ascending acceptance order using at most 128 draws per source; if a new unique source cannot be found within 128 draws, stop adding pending sources. Schedule each accepted source at simulation step 0.
6. Create one LIF model per live neuron using M02-001 canonical parameters: dt=1 ms, tau=10 ms, resting/reset=-65 mV, threshold=-50 mV, resistance=100 MΩ and refractory=2 ms. Initial voltage/time are -65 mV/0 ms.
7. For continuation steps 1 through 8, in ascending neuron ID order draw one external current per neuron: convert (next_u64() mod 2001) to signed i64, subtract 1000, then divide by 100.0 to obtain nA. Drain events due at that step, add each signed event current to its target neuron's external current, then step each LIF model exactly once in ascending ID order. Schedule a graph spike for each model that emits a spike at that step.
8. Compare exact delivered event order, graph current step/statistics, next event ID, pending-event state and every LIF dynamic state after each step.

The fixture generator must never use wall-clock time, OS randomness, unordered-map iteration or platform-dependent float formatting. Use BTreeSet/BTreeMap for deterministic uniqueness and traversal. All PRNG arithmetic uses wrapping u64 where specified. Weight is computed from the integer numerator before conversion to f64; external-current subtraction is performed after conversion to signed i64.

## 2. Required store round-trip matrix

For each of the 100 fixtures:
1. Create a fresh temporary store directory.
2. Save the initial network; expect generation 1 in slot A.
3. Before save, record the snapshot-envelope SHA-256 and core graph statistics. Load; compare all M05-001 authoritative state, the identical snapshot-envelope SHA-256, core statistics and RecoveryReport selected slot/generation.
4. Apply the frozen continuation sequence to original and loaded state; require exact event/model state equality and identical per-step graph current step/statistics, pending events, next event ID and LIF state.
5. Save the continued state; expect generation 2 in slot B.
6. Load again; expect generation 2, identical snapshot-envelope SHA-256 and exact state equality.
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
| S-09 | valid gen 2 envelope X | valid gen 2 envelope Y (different bytes) | ConflictingGeneration | no write |
| S-10 | byte-identical valid gen 2 | byte-identical valid gen 2 | select A deterministically | gen 3 -> B |
| S-11 | valid gen u64::MAX | missing | load gen max | GenerationExhausted; no write |
| S-12 | oversized slot | valid older slot | bounded rejection + fallback report | target only invalid slot |
| S-13 | missing | corrupt | NoValidSnapshot | no write |
| S-14 | valid gen 2 | unsupported future format | fail closed; no downgrade | no write |
| S-15 | valid gen 2 | symlink/non-regular entry | gen 2 + fallback report | no symlink follow; next save targets only invalid entry |
| S-16 | valid envelope at max_payload_bytes | load succeeds | bounded read accepts max payload plus 64-byte overhead |
| S-17 | envelope exceeds max_payload_bytes + 64 | bounded rejection | no unbounded allocation; fallback only if other slot is valid |
| S-18 | caller supplies any SnapshotLimits field above its hard ceiling | open returns InvalidLimits | no slot inspection, file read or allocation occurs |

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
| F-08 | Linux child process exits after rename, before parent-directory sync | process exits | generation 2 is visible as a complete slot after process-only restart; generation 1 remains untouched in the other slot |
| F-09 | Linux parent-directory sync returns error | CommitDurabilityUncertain | previous slot untouched; next load accepts whichever complete generation is visible |
| F-10 | Windows MoveFileExW fails | typed platform error | previous active slot remains loadable |
| F-11 | process exits while holding exclusive lock | child exits | OS releases lock; next writer can acquire it |
| F-12 | second writer calls try_lock while first holds exclusive lock | StoreBusy | no second writer touches either slot |
| F-13 | two shared readers hold lock concurrently | both succeed | neither mutates slot files |
| F-14 | stale exact-prefix temp file exists | next save cleanup succeeds | only matching regular temp file removed; unrelated files/slots untouched |
| F-15 | Initial save crashes before atomic replace | process exits | no slot is published; load returns None; retry initializes generation 1 in slot A |
| F-16 | Initial save child process exits after atomic replace but before Linux directory sync | process exits | generation 1 is visible as a complete slot after process-only restart; no partial slot is accepted |
| F-17 | Exact-prefix stale-temp cleanup returns an I/O error | typed cleanup error | no slot is touched; existing active generation remains loadable |
| F-18 | Load attempts shared lock while another handle holds exclusive writer lock | StoreBusy | no slot read occurs until caller retries |
| F-19 | Save attempts exclusive lock while one or more shared readers hold the lock | StoreBusy | no slot is touched; readers complete normally |
| F-20 | A slot path is a symlink or non-regular file while the other slot is valid | fallback with RecoveryReport | symlink/non-regular entry is never followed; valid slot remains loadable |
| F-21 | A slot path is a symlink or non-regular file and no valid other slot exists | fail closed | no write or deletion occurs; unrelated target is untouched |
| F-22 | temp-file creation in the existing store directory returns an I/O error | typed I/O error | no slot is touched; existing active generation remains loadable |
| F-23 | slot file grows after metadata length check but before/during read | bounded rejection | reader consumes at most configured max + 65 bytes; no unbounded allocation; valid other slot may be used for fallback |

Crash points F-01/F-02/F-03/F-06/F-08/F-11/F-15/F-16 must use a child process terminated at the failpoint, not only a returned error. These prove process-crash behavior only; they do not simulate kernel crash or power loss. Returned-error injection alone does not prove process-termination cleanup behavior. For update cases, seed a valid generation 1 before injecting failure into generation 2; for initial-save cases, explicitly assert the empty-store/retry behavior.

## 5. Directory-open and file/path safety vectors

- SnapshotStore::open validates all SnapshotLimits fields before calculating `max_payload_bytes + 64`; an invalid limit returns InvalidLimits before any slot file is inspected or allocated.

- O-01: opening a directory that does not exist returns a typed path/I/O error and does not create any directory component. The caller must create and durably establish the store directory first.
- Inspect slot paths with symlink_metadata (not metadata); reject symlinks and any non-regular entry without following it. If the other slot is valid, return it with a RecoveryReport; if no valid slot exists, fail closed without modifying the path.
- Reject file length above configured max_payload_bytes + 64-byte envelope overhead before allocating a full buffer (SnapshotCodec v1 header is 62 bytes); bounded read must also cap bytes at max+1 if the file grows after metadata inspection.
- Ignore all files except the two exact slot names.
- Temporary cleanup may match only .neuralcore-snapshot-*.tmp regular files while holding the exclusive lock.
- Never delete the persistent lock file or either slot as generic cleanup.
- Network filesystems and non-cooperating external writers are unsupported and must be stated in API docs.

## 6. Power-loss recovery model (not directly simulated by hosted CI)

- P-01 — Linux update: power loss after inactive-slot rename but before parent-directory sync. The previously active slot was never targeted and must remain the recovery floor; after reboot the inactive slot may reflect its previous or newly published complete state. Load must recover at least the previous complete generation; it must never accept partial bytes.
- P-02 — Linux initial save: power loss after generation-1 rename but before parent-directory sync. With no prior slot, reboot may show an empty store or a complete generation 1; partial/corrupt data is never accepted.
- P-03 — Windows update/initial save: MoveFileExW WRITE_THROUGH success is recorded as API-reported completion, not a universal hardware guarantee. The untouched previous slot is the recovery floor for updates; the newest generation may roll back after OS/power failure. Initial save may recover as empty or generation 1. Hardware/controller cache behavior is outside hosted CI proof.

## 7. Benchmark vectors

Use the existing M05-001 1,000 and 10,000 neuron/synapse/LIF ring fixture shapes. For each size, run 5 warm-up cycles followed by at least 100 measured save/load cycles. Calculate p95 using nearest-rank selection (`ceil(0.95 * n)`, one-based) after sorting. Record:
- OS, runner CPU, filesystem type and mount location;
- encoded bytes, configured read ceiling and maximum temp-file size;
- save median and p95, including file sync and platform durability step;
- load median and p95, including both slot validation and lock acquisition;
- peak working set if available.

Baseline: no pre-existing disk-store implementation exists; M05-001 in-memory codec timings are not comparable and must not be used as a disk baseline. The first successful M05-002 run establishes a descriptive disk baseline.

Threshold: N/A. The M05 requirements specify correctness, atomicity and recoverability but no disk-latency SLA. Record save/load median and p95 without a pass/fail latency threshold. Any future numeric SLA must be introduced by a versioned R2 Change Proposal before implementation/results, not retrofitted afterward.


## 8. Implementation coverage recorded on 2026-12-21

The implementation branch adds executable coverage for the frozen fault matrix. The following test names are the evidence anchors:

| Vector group | Executable evidence |
|---|---|
| F-01..F-03, F-06, F-08, F-11, F-15, F-16 | `subprocess_termination_releases_lock_and_preserves_complete_generations`; `initial_save_process_crash_before_replace_leaves_empty_retryable_store`; Linux-only `initial_save_process_crash_after_replace_leaves_complete_generation_one` |
| F-04, F-05, F-07, F-17, F-22 | `returned_failpoints_preserve_the_previous_generation` |
| F-08/F-09 uncertain post-rename state | Linux-only `post_replace_sync_error_is_an_uncertain_commit_and_keeps_old_slot` |
| F-10 Windows MoveFileExW error | Windows-only `windows_movefileex_failure_preserves_the_previous_generation` |
| F-12/F-13/F-18/F-19 lock compatibility/contention | `exclusive_lock_contention_returns_store_busy_without_reading_slots`; `shared_lock_contention_allows_another_shared_reader`; `save_returns_store_busy_while_another_writer_holds_the_exclusive_lock`; `save_returns_store_busy_while_a_shared_reader_holds_the_lock` |
| F-14 stale temp cleanup | `stale_exact_prefix_temp_files_are_removed_but_unrelated_files_are_kept` |
| F-20/F-21 symlink/non-regular paths | `non_regular_slot_is_rejected_without_following_it`; `symlink_without_any_valid_other_slot_fails_closed_without_following_target` (Unix-only symlink cases) |
| F-23 file growth after metadata | `bounded_reader_rejects_a_slot_that_grows_after_metadata_inspection` |
| S-01..S-18 selection and bounds | `tests/persistence_store.rs` selection, overflow, future-version, conflict, invalid-limits, oversized-slot and fallback tests |
| 100 deterministic continuation fixtures | `one_hundred_frozen_seed_fixtures_round_trip_and_continue_identically` |

All test-only failpoint hooks are behind `cfg(test)`; production builds do not read failpoint environment variables. Child-process exit vectors prove process-crash behavior only, not kernel crash or physical power loss. P-01..P-03 remain the conservative platform recovery model and are not claimed as directly simulated.
