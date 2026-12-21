# M05-002 Implementation Verifier Review — 2026-12-21

- Review type: independent read-only implementation verification
- Repository: seacanfly/NeuralCore
- PR: #53 — feat/M05-002: implement atomic two-slot durable snapshot store
- Exact reviewed head: ac1fe8562ffe8f8fa1443e839bc995c1255a6c98
- Base main: b2f4b1a9d6f806f3a928b284a410207e17c008aa
- Rust CI: #50833460821 — PASS, Ubuntu 24.04 and Windows 2025
- Documentation CI: #50833460782 — PASS
- Decision: **PASS**

## 1. Review scope

Read-only review covered the complete PR changed-file list, including:
- src/persistence/store.rs, src/persistence/mod.rs, src/persistence/snapshot.rs, src/lib.rs
- Cargo.toml and Cargo.lock
- tests/persistence_store.rs and tests/persistence_store_fixtures.rs
- benches/persistence_store_baseline.rs and Rust CI workflow
- ADR-018, Task Brief, frozen fault-vector manifest, operation guide, implementation report, workstream checkpoint, ledger, feature catalog and requirements traceability.

No source or workflow mutation was made as part of the verifier pass.

## 2. Correctness and safety findings

1. **Known-good slot preservation:** save selects the inactive/older slot. The active generation is never the replacement target. Initial save uses A; subsequent commits alternate A/B.
2. **Generation semantics:** increment uses checked_add; u64::MAX returns GenerationExhausted. Equal-generation byte-identical envelopes select A deterministically; different validated envelope bytes return ConflictingGeneration.
3. **Recovery semantics:** corruption/invalid entries can fall back to the other valid slot with RecoveryReport. Both invalid slots return NoValidSnapshot. Future format/schema versions fail closed and do not silently downgrade.
4. **Bounded reads:** SnapshotLimits validate before path/slot inspection. Metadata size is checked before allocation; the reader is capped at max-envelope + 1 bytes and has a test vector for growth after metadata inspection.
5. **Path safety:** symlink_metadata rejects symlink/non-regular slot entries before opening them. Tests verify valid-alternate fallback and no-valid-slot fail-closed behavior. The documented application-controlled-directory/non-cooperating-writer boundary is appropriate.
6. **Concurrency:** shared load and exclusive save locks are non-blocking; incompatible contention returns StoreBusy. Tests cover reader/writer compatibility, writer/writer contention and process-exit lock release.
7. **Commit sequence:** same-directory randomized tempfile, complete write, file sync, close-before-replace, atomic inactive-slot replacement. Linux performs parent-directory sync and maps post-rename sync failure to CommitDurabilityUncertain. Windows MoveFileExW uses REPLACE_EXISTING + WRITE_THROUGH, captures last_os_error immediately, and is isolated to one function.
8. **Unsafe boundary:** crate root retains deny(unsafe_code). The only allow(unsafe_code) attribute is on the Windows replace_slot wrapper; the sole unsafe block has a pointer lifetime/NUL termination/API contract Safety comment. No other unsafe occurrence was found in the PR source.
9. **Test hooks:** failpoint environment handling and the bounded-growth mutation are cfg(test)-only. Production builds contain no environment-controlled failpoint path.
10. **Compatibility:** SnapshotCodec v1 encoding/decoding behavior, envelope layout and M05-001 golden fingerprint are unchanged; snapshot.rs changes only the visibility of the existing SnapshotLimits validator to pub(crate).
11. **Dependencies:** tempfile 3.27.0 and windows-sys 0.61.2 are exact-pinned. Cargo.lock resolves one windows-sys line. The newly resolved transitive closure was reviewed in ADR-018 §12; licenses are permissive MIT/Apache-2.0 alternatives, with the LLVM exception on rustix/linux-raw-sys. No copyleft package was found.
12. **Scope:** no M05-003 schema migration, M05-004 runtime migration, cloud sync, encryption or distributed coordination was introduced.

## 3. Executable evidence

- 56 Linux / 55 Windows library unit tests passed.
- 18 persistence-store integration tests passed on both platforms.
- 100 deterministic SplitMix64 fixtures, each continued for eight steps after save/load, passed. The test compares event delivery order, graph statistics/current step, complete SnapshotCodec state bytes and envelope hashes.
- Private failpoint and child-process tests passed, including initial-save crash windows, update crash windows, post-rename uncertain commit, lock release, Windows MoveFileExW error injection, and bounded file growth.
- Existing M05-001 snapshot/restore and full workspace test suites passed.
- fmt, check, Clippy with warnings denied, docs, build/demo and the disk benchmark all passed on the exact reviewed head.
- Benchmark ran five warm-ups and 100 measured save/load cycles per 1k/10k fixture on Ubuntu ext4 and Windows NTFS. Results are informational only; no unsupported latency SLA is inferred.

## 4. Explicit limitations retained

- Hosted child-process termination does not simulate kernel crash or physical power loss.
- Linux post-rename parent-directory sync and Windows MoveFileExW WRITE_THROUGH semantics are documented separately.
- Windows API completion is not represented as a universal hardware/controller power-loss guarantee.
- Network filesystems, multi-host writers and non-cooperating external writers remain unsupported.
- SHA-256 is an integrity checksum, not an authentication mechanism.

## 5. Verifier conclusion

A follow-up fix added an explicit File::unlock RAII guard after a Linux process-exit test exposed a flaky lock-release observation. The guard was reviewed at ac1fe8562ffe8f8fa1443e839bc995c1255a6c98; the full subprocess crash suite and exact-head CI now pass on both platforms. No blocking implementation defect, requirement omission or unsafe-scope violation was found at the reviewed head. The frozen M05-002 implementation scope and its test/CI evidence are satisfied. The separate Implementation Gate records ACCEPTED at 36a30e9b94010dd7bb8ee4474889f54b455eea37. The subsequent documentation-only synchronization through this verifier/gate evidence commit does not change reviewed source files; exact-head Rust and Documentation CI must pass again before marking PR #53 ready and merging.
