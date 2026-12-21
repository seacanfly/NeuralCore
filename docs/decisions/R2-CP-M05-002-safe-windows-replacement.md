# R2 Change Proposal — M05-002 Safe Windows Atomic Replacement

- Status: PROPOSED; implementation remains paused until read-only Verifier PASS.
- Date: 2026-12-21
- Affected decision: ADR-018, sections 6, 8, 9 and 11
- Affected task: M05-002 Atomic Two-Slot Durable Snapshot Store
- Branch: feat/M05-002-atomic-two-slot-store-impl
- Parent: planning PR #52 merged at b2f4b1a9d6f806f3a928b284a410207e17c008aa

## 1. Problem

The accepted ADR-018 implementation plan called for a direct Windows MoveFileExW call through windows-sys, isolated in one unsafe wrapper. The actual crate root still declares #![forbid(unsafe_code)]. A local #[allow(unsafe_code)] cannot override forbid, and weakening the crate lint would change a repository-wide safety policy. Repository change control also requires an R2 proposal for unsafe and forbids an AI from unilaterally approving its own unsafe design.

No source code has been written. The implementation branch is clean at the merged planning baseline.

## 2. Decision proposed

Keep #![forbid(unsafe_code)] unchanged and use the safe tempfile::NamedTempFile::persist API for same-directory replacement on both Linux and Windows.

- Create the temp file in the same directory as the inactive slot.
- Write the complete validated envelope and call sync_all on the temp file.
- Call NamedTempFile::persist(target); this safely delegates to std::fs::rename.
- Linux continues to sync the containing directory after rename. A directory-sync failure remains CommitDurabilityUncertain.
- Windows records WindowsRenameCompleted when the operation returns success. Do not claim universal hardware power-loss durability; the untouched prior slot remains the recovery floor and the newest generation may roll back after OS/power failure.
- No unsafe block, direct windows-sys call, or crate-level lint relaxation is permitted.

Rust's official std::fs::rename documentation states that it replaces an existing destination and uses MoveFileExW with a SetFileInformationByHandle fallback on Windows. This keeps platform-specific unsafe details inside the standard library while preserving a safe API boundary. NamedTempFile::persist is the chosen safe owner of the temp-path lifecycle.

## 3. Alternatives considered

| Alternative | Decision | Reason |
|---|---|---|
| Direct MoveFileExW wrapper; change crate lint from forbid to deny and locally allow unsafe | Reject | Weakens crate-wide policy and requires an unsafe design review that this agent cannot self-approve. |
| Add a separate local helper crate containing unsafe Windows FFI | Reject | Adds crate/maintenance complexity while retaining the same unsafe approval requirement. |
| Safe NamedTempFile::persist / std::fs::rename | Select | Preserves #![forbid(unsafe_code)], avoids direct platform FFI, provides same-volume replacement semantics, and is directly testable on Windows CI. |

## 4. Impact

- Public SnapshotStore API and SnapshotCodec v1 wire format do not change.
- Linux behavior remains same-directory rename followed by parent-directory sync.
- Windows no longer claims MOVEFILE_WRITE_THROUGH; its report variant becomes WindowsRenameCompleted, with the already-documented power-loss caveat retained.
- Direct dependencies reduce to tempfile = 3.27.0; no direct windows-sys dependency. A windows-sys package may appear transitively through tempfile.
- src/lib.rs remains unchanged with #![forbid(unsafe_code)].
- Fault vector F-10 becomes a safe persist/rename failure injection. Windows CI must verify replacement of an existing inactive slot and preservation of the active slot on failure.

## 5. Compatibility, migration and rollback

- No on-disk format, generation rule, slot naming, recovery policy or public API migration is required.
- Existing files written by SnapshotCodec v1 remain byte-compatible.
- Rollback is a code/ADR revert only; no data migration or destructive cleanup is required.
- If safe persist/rename cannot satisfy the Windows replacement tests, stop and reopen an R2 proposal. Do not silently reintroduce unsafe FFI or weaken forbid.

## 6. Required verification

1. Read-only Verifier PASS on this R2 proposal and amended ADR/Task Brief.
2. Documentation CI and Rust CI on Windows 2025 and Ubuntu 24.04.
3. Windows integration test: replace an existing inactive slot with a synced temp file; active slot remains unchanged.
4. Windows injected replace failure: prior active slot remains loadable and temp cleanup is reported correctly.
5. Linux integration test: persist/rename followed by parent-directory sync.
6. Static check: src/lib.rs still contains #![forbid(unsafe_code)]; no unsafe block or direct windows-sys call is introduced in NeuralCore.
7. Re-run deterministic 100-fixture store round-trip/continuation and the F-01..F-23 fault matrix.

## 7. Official references

- Rust std::fs::rename: https://doc.rust-lang.org/std/fs/fn.rename.html
- tempfile NamedTempFile::persist: https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html
- Repository safety policy: 14_CHANGE_CONTROL_AND_AGENT_SAFETY.md, sections 2 and 7.

## 8. Proposal decision

PROPOSED. No source implementation may begin until a separate read-only Verifier records PASS. If accepted, ADR-018 and the M05-002 Task Brief are amended as described above; the M05-002 Planning Gate remains accepted, with this R2 amendment as the new implementation precondition.
