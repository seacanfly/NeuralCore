# ADR-017 — Versioned Snapshots, Atomic Two-Slot Persistence and Recovery

- Status: ACCEPTED for M05-001 planning — M05 Planning Gate PASS
- Date: 2026-12-21
- Scope: M05 persistence foundation
- Requirements: FR-013; FR-017 foundation; NFR-002; NFR-005; NFR-006; NFR-008
- Supersedes: none

## 1. Context

NeuralCore currently has independent stateful components rather than one owning network container:

- `SparseGraph` owns generation-safe neuron/synapse IDs, topology, last-spike markers, simulation step, event IDs and a pending-event queue.
- `LifNeuron` owns validated parameters and dynamic membrane/refractory/spike state.
- M04 `ActivationContinuation` owns partial activation frontier, trace, budgets and policy/gate fingerprints; it is intentionally in-memory only.
- `NeuralCore` is currently a minimal configuration/health context, not a network container.

Persistence must preserve future deterministic behavior, not just visible graph counts. In particular, allocator generations/free-list order and pending event IDs/order are part of the authoritative state.

## 2. Decision summary

1. Use a platform-neutral binary envelope with a UTF-8 JSON payload.
2. Hash the exact payload bytes with SHA-256; checksum is for corruption detection, not authenticity.
3. Persist only authoritative state; rebuild derived graph indexes and counters during restore.
4. Snapshot graph plus supported LIF model state in one validated `NetworkSnapshot` payload.
5. Use a two-slot generation store. Never overwrite the only known-good generation.
6. Restore into a new isolated state and publish it only after full decode, validation and migration succeed.
7. M04 continuations are not serialized. Snapshot capture is rejected while a continuation lease is active; pending graph events are serialized.
8. Schema migration is explicit, ordered, bounded and transactional. Never guess or silently downgrade.

## 3. Snapshot envelope and payload

### 3.1 Binary header

The v1 envelope is fixed-width and little-endian:

| Field | Size | Meaning |
|---|---:|---|
| Magic | 10 bytes | ASCII `NCORE`, NUL, ASCII `SNAP` |
| Format version | 2 bytes | Envelope parser version |
| Schema version | 2 bytes | Payload schema version |
| Generation | 8 bytes | Monotonic store generation |
| Payload length | 8 bytes | Exact byte length of JSON payload |
| SHA-256 | 32 bytes | Digest of exact payload bytes |
| Payload | bounded | UTF-8 JSON |

No native structs, pointers, `usize`, host-endian memory dumps, paths or process-local identities are serialized. Reject unknown format versions, unsupported schema versions, length overflow/mismatch, truncated header/payload, trailing bytes and checksum mismatch before decoding the payload.

### 3.2 Payload v1

Payload records are explicit DTOs with arrays sorted by stable IDs. Do not serialize derived indexes.

- Optional validated core configuration.
- SparseGraph authoritative state:
  - current step and next event ID;
  - each live neuron ID (slot + generation) and last-spike step;
  - each live synapse ID, endpoints, polarity, finite non-negative weight and positive delay;
  - pending event ID, source, target, SynapseId, emitted step, delivery step and signed current;
  - neuron and synapse allocator slot generations, occupied/retired flags and exact free-list order.
- LIF model records keyed by NeuronId:
  - model descriptor and model-state version;
  - all validated LifParameters;
  - membrane voltage, simulation time, refractory deadline and spike count.

Restore rebuilds outgoing/incoming adjacency, edge index, pending-event count and other derived counters from validated records. The restored graph receives a new in-memory identity and mutation revision; stale pre-restore continuations cannot be reused.

### 3.3 Validation invariants

- Every live ID matches exactly one occupied allocator slot and generation.
- Every occupied slot has exactly one live entity; every reusable free slot appears exactly once in the free list; retired slots are never reusable.
- Synapse IDs and directed endpoint pairs are unique; endpoints are live; weights are finite/non-negative; delays are non-zero.
- Pending event IDs are unique and below next_event_id; source/target/synapse references are live and consistent; emitted step is not in the future; delivery step is strictly after current step.
- LIF model keys are unique and reference live graph neurons; descriptor/version is supported; parameters/state are finite and pass the model's validation rules.
- Enforce maximum file size and entity/event/model counts before large allocations.
- Decode and validate the entire payload before constructing the returned restored state. No partial mutation of an existing graph.

## 4. Quiescence and continuation contract

- M04 ActivationContinuation and its partial frontier/trace/budget state remain non-serializable.
- M04 continuation owns an RAII lease registered with its SparseGraph. Snapshot capture checks the active-lease count in O(1) and fails with `ActiveContinuation` while any continuation is outstanding.
- Completion or dropping the continuation releases the lease. A failed resume that returns the continuation retains the lease.
- Pending graph events are still snapshot data; an event queue may be non-empty at a quiescent activation boundary if no M04 continuation is outstanding.
- Capture requires the caller to stop all concurrent mutation for the duration of capture. The API's exclusive graph borrow enforces this for graph mutations.

## 5. Encoding, checksum and resource bounds

- `serde` + `serde_json` define explicit DTO encoding; arrays are sorted before encoding for deterministic bytes.
- `sha2` computes SHA-256 over the exact payload bytes.
- Hard resource ceilings (callers may lower limits, never raise them): payload 512 MiB; neurons 10,000,000; synapses 100,000,000; pending events 100,000,000; LIF models 10,000,000. Encode and decode enforce these ceilings before large allocations.
- Reject NaN/Infinity and any value not accepted by the corresponding domain/model validator before encoding and after decoding.
- SHA-256 does not authenticate a snapshot against an attacker who can replace both payload and digest. Authentication/encryption are out of M05 scope.

## 6. Atomic storage: two-slot commit protocol

Store two generation files in one directory: `snapshot.a.ncs` and `snapshot.b.ncs`.

1. Read and validate both slots; select the highest valid generation. If one is corrupt, keep the other as the known-good source and report recovery.
2. Choose the inactive/older slot. Encode and validate the complete next generation before touching the destination slot.
3. Create a temporary file in the same directory/filesystem, write the complete envelope and call `File::sync_all`.
4. Atomically replace only the inactive slot:
   - Linux: same-filesystem rename, then open and sync the parent directory.
   - Windows: `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`.
5. Report success only after the platform durability step succeeds. If durability confirmation fails after replacement, return a typed uncertain-commit error; both slots remain independently validated and recoverable.
6. The previous active slot is never modified during this commit. Retention is exactly two generations for M05 v1; no cleanup may delete the only valid slot.

Load validates both slots independently and selects the highest valid generation. If the newest slot is corrupt, return the previous valid generation plus a structured fallback/recovery report. If both are invalid, fail closed.

### 6.1 Platform evidence and implementation constraints

- Rust `NamedTempFile::persist` documents atomic replacement, but explicitly does not synchronize file contents or the containing directory. Therefore M05 must not treat `persist` alone as a durable commit.
- Rust `File::sync_all` attempts to sync OS-internal file content and metadata.
- Rust `std::fs::rename` has platform-specific Windows behavior; the Windows implementation uses explicit `MoveFileExW` flags instead of assuming identical semantics on all Windows/filesystem versions.
- Linux `fsync(2)` explicitly notes that syncing the file does not necessarily persist the containing directory entry; the parent directory must also be synced.
- Windows `MoveFileExW` documents `MOVEFILE_REPLACE_EXISTING` and `MOVEFILE_WRITE_THROUGH`; the latter waits until the move is flushed to disk.

Official references:
- Rust tempfile `NamedTempFile::persist`: https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html
- Rust `File::sync_all`: https://doc.rust-lang.org/std/fs/struct.File.html
- Rust `std::fs::rename`: https://doc.rust-lang.org/std/fs/fn.rename.html
- Microsoft `MoveFileExW`: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw
- Linux `fsync(2)`: https://www.man7.org/linux/man-pages/man2/fsync.2.html

## 7. Schema migration and rollback

- Schema versions are explicit and independent of crate version.
- A registry maps `from_version -> to_version` migration functions; only an explicit supported chain may run.
- Migration runs on a detached in-memory payload, then full current-schema validation runs before any store write.
- Commit migrated state to the inactive slot using the same two-slot protocol; old slot remains untouched until durable commit.
- Unknown future versions, missing migration edges, lossy conversions without an explicit approved policy, and validation failures fail closed.
- Rollback means selecting/restoring the prior valid generation; never overwrite the old generation before new validation and commit.

## 8. Dependency and module boundaries

Planned dependencies, subject to exact Cargo lockfile and license review:

- `serde` with derive and `serde_json`: explicit versioned DTO encoding.
- `sha2`: SHA-256 checksum.
- `tempfile`: secure same-directory temporary file creation.
- Windows-only `windows-sys` features for `MoveFileExW` and required constants.
- No database, async runtime, cloud SDK, encryption, or migration framework dependency.

Keep persistence in a dedicated module; graph and neuron modules expose narrow snapshot conversion/validation APIs. Do not derive Serialize/Deserialize on live runtime objects or expose private allocator internals as general public API.

## 8.1 M05-002 exact dependency approval

The M05-002 Planning Gate and ADR-018 preflight approve the following implementation dependencies for the local durable store:

- `tempfile = \"=3.27.0\"` as a general dependency for secure same-directory temporary files (MIT OR Apache-2.0; MSRV 1.63).
- Windows-only `windows-sys = \"=0.61.2\"` with `Win32_Foundation` and `Win32_Storage_FileSystem` for the single MoveFileExW wrapper (MIT OR Apache-2.0; MSRV 1.71).
- These exact pins are below the project's Rust 1.100 MSRV and are recorded in ADR-018. Cargo.lock's complete resolved dependency tree is subject to implementation CI and license review. No fs2 or other locking dependency is approved.

## 9. M05 task sequence

- M05-001: snapshot DTOs, graph/LIF state round-trip, validation and active-continuation guard.
- M05-002: two-slot durable store, Windows/Linux atomic commit and fault-injection recovery.
- M05-003: schema migration registry, golden fixtures and rollback.
- M05-004: state-migration capability contract for future FR-017 integration; runtime host no-restart proof remains M13/M14.

## 10. Consequences

Positive:
- Preserves deterministic future graph behavior, not merely visible topology.
- Restore is all-or-nothing and cannot partially mutate a live graph.
- Two-slot commit preserves a known-good generation across failed writes.
- Windows/Linux durability semantics are explicit and tied to official platform documentation.

Trade-offs:
- Two snapshots consume additional disk space.
- JSON payloads are larger/slower than a compact binary codec; M05 benchmark will measure this before considering a future schema version.
- M05 v1 supports LIF model state only; other model descriptors require explicit future schema extensions.
- M04 continuation cannot be serialized; callers must reach a completed/quiescent activation boundary.

