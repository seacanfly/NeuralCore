## 1. 當前 repository 與 active workstream 索引

> 本表只索引工程狀態與持久化 task checkpoint，不是功能進度表。功能狀態唯一見 docs/FEATURE_VERIFICATION_CATALOG.md。每次任務開始都要重新 fetch live refs；這裡記錄的 SHA／CI 是本次更新時核實的快照，不可未核對就複用。

| 項目 | 本次已核實結果 |
|---|---|
| Repository | seacanfly/NeuralCore（Public），default branch main |
| Live main SHA observed 2026-12-24 | `5f44e1b68ef651188bcf3da5c49b98db6e22f622`; M06 closeout PR #72 merged. Post-merge Rust #51602438214, Documentation #51602438126 and Backup #51602438108 all PASS. Backup artifact 17775525636 independently verified and clean-restored; bundle SHA-256 `75d6dbeb182a93a788fdc2cda240c5789ec00dd4841ca9833da310ecaa898228`. |
| Main branch protection | protected=false；依 GOV-EXC-001 豁免，必須執行 PR／CI／Verifier／Integrator 補償流程 |
| Latest main Documentation CI | [Run 51602438126](https://github.com/seacanfly/NeuralCore/actions/runs/51602438126) PASS on M06-003 merge commit. |
| Latest main Rust CI | [Run 51602438214](https://github.com/seacanfly/NeuralCore/actions/runs/51602438214) PASS on Ubuntu / Windows on M06-003 merge commit. |
| Latest main Repository Backup | [Run 51602438108](https://github.com/seacanfly/NeuralCore/actions/runs/51602438108) PASS; artifact 17775525636 SHA-256 and clean restore independently verified. |
| Active workstream | M05 Aggregate Gate ACCEPTED; M05-001..004 COMPLETE / ACCEPTED / MERGED. M06-001..003 COMPLETE / ACCEPTED / MERGED. Active task M07-001 structural-plasticity planning on `plan/M07-structural-plasticity-v2`, PR #73 OPEN / DRAFT / mergeable (not merged). Pre-Ledger-sync head `49f7704746f7f97cb46ded9cfdfa189e0a7db2ff`, 733 ahead / 0 behind `main` at last compare before this Ledger refresh; exact-head CI to be re-fetched. Pre-slice head `ce0efe9bc6ffdc7ca86d76def7a57e125716d75b` had Rust CI #1572 and Documentation CI #1615 SUCCESS. ADR-024 Proposed; SP-001..SP-144 provisional; PV-45/PV-47/PV-50 open; Planning Gate blocked. No M07 source implementation authorized. Unique checkpoint `workstreams/M07-001.md`. Re-fetch live refs after this Ledger commit. |
| Last completed PR | PR #70 M06-003 planning proposal MERGED; ADR-023 and Planning Gate ACCEPTED 2026-12-24. PR #71 implementation MERGED at `a4dbae31`; closeout PR #72 MERGED at `5f44e1b`; M06-003 final exact-head and post-merge Rust/Docs/Backup all PASS. Benchmark-tested head 5bb4db56893bf9e4fd9e888f57c949491f844502: Rust CI #51448472726 and Documentation CI #51448472742 PASS on Ubuntu/Windows; MB-001..009 full matrix and cross-platform digest equality PASS.  Prior PR #65 M06-002 Hebbian implementation MERGED via squash at 7bc80723fa73a759939a13b06a79af277b91cb94; post-merge Rust #51342672717, Docs #51342672589 and Backup #51342672549 PASS; artifact 17665838334 verified. Prior PR #63 M06-001 STDP implementation MERGED via squash at 327d6e275e76b714b71babdeb57d242da101ca01; exact-head Rust #51167370179 and Docs #51167370359 PASS on Ubuntu/Windows; post-merge Rust #51326148705, Docs #51326148578 and Backup #51326148507 PASS; artifact 17659971286 (1,077,886 bytes), SHA-256 c54ca445a2340129d21f22d142e1fb7e3353526bb01fbdcd8385d62e0de773a verified/restored. Prior PR #61 M05-004 implementation MERGED via squash at b02eee08a83837b05a284e48dd337e01cd3fe708; post-merge Rust #51132366042, Docs #51132366337 and Backup #51132366210 PASS; backup artifact 17577114148 verified and restored. Prior M05-003 PR #58 remains merged at 03423b5b425bb45f88c4110fab89053b10921fb0. Final exact-head Rust #51085507567 and Docs #51085507551 PASS on 8a2d5cf5461f999e9defa4d01df54bc961264d3c; post-merge Rust #51086421879, Docs #51086421893 and Repository Backup #51086421858 PASS. Backup artifact 17556709657 (901,562 bytes) created, verified and restored. Read-only AI Implementation Verifier PASS and Implementation Gate ACCEPTED; no separate second-agent runtime was available and limitation is recorded. Dedicated migration benchmark, 100-fixture migration continuation, strict v1/future-version, all resource-limit, newest-v1 slot and generation-overflow tests PASS. PR #59 duplicate branch was verified superseded and is CLOSED. PR #57 is closed/superseded. PR #56 docs reconciliation merged at efe5391b189743a980bfbf430ff34443db1ebf9b; automated PR CI not triggered, manual docs-only exception recorded. PR #55 planning merged at 06e03d61591e2c8743f16a49be387bf2aa3ddbfd; PR #54 duplicate planning closed. PR #51 remains optional and separate. M05-002 PR #53, M05-001 PR #50, M05-002 planning PR #52 are merged. |
| PR #14 historical integration | histories diverged；原 PR／branch 保留且未合併；PR #45 已合併；PR #37、#39–#44 均關閉且分支保留，不可另行合併；PR #47 closeout docs merged |
| M04 exact-head CI | PR #44 exact head cdf65d2: Docs #50642924793、Rust #50642924727 Windows／Ubuntu PASS；PR #45 final head e729b57: Docs #50643383164、Rust #50643383064 Windows／Ubuntu PASS；21 tests、Demo、Benchmark PASS；post-merge main CI／Backup 全部 PASS |
| Local Owner clone／working tree | UNKNOWN；AI 不可推斷 Owner 電腦的未提交狀態 |
| Release / tags | 尚無正式產品 release |
| License | 未選擇；不得自行新增或宣稱開源 |

### Active task pointer

- **M04-001** — COMPLETE / ACCEPTED / MERGED（PR #45；merge commit ce733cda；post-merge Documentation/Rust CI and Repository Backup PASS）。
- **M05-001** — COMPLETE / ACCEPTED / MERGED（PR #50; merge 19221969a951dd88eefa6fd8519a6b1228259350; post-merge Docs #50754702903, Rust #50754703040 and Backup #50754702923 PASS; 100 tests per OS）。
- **M05-002** — COMPLETE / ACCEPTED / MERGED（PR #53 merge a5de16cb5c0ace9cda3d275be1445b0339751f2f；post-merge Rust/Docs/Backup PASS）。
- **M05-003** — COMPLETE / ACCEPTED / MERGED（Planning Gate #55 and Implementation Gate ACCEPTED; PR #58 squash-merged at 03423b5b425bb45f88c4110fab89053b10921fb0; final exact-head Rust/Docs CI #51085507567/#51085507551 PASS; post-merge Rust/Docs/Backup #51086421879/#51086421893/#51086421858 PASS; backup artifact 17556709657 verified; MIG-001..MIG-023 mapped to executable tests; 100 fixed-seed continuation fixtures; 1k/10k migration benchmark; verifier same-agent/no-second-agent limitation disclosed in docs/gates）。
- **M05-004** — COMPLETE / ACCEPTED / MERGED（PR #61 squash merge b02eee08a83837b05a284e48dd337e01cd3fe708; Implementation Gate and M05 Aggregate Gate ACCEPTED; exact-head Rust/Docs #51131486813/#51131486788 PASS; post-merge Rust/Docs/Backup #51132366042/#51132366337/#51132366210 PASS; backup artifact 17577114148 verified, clean-restored and docs validation PASS; 26 RSM tests and cross-platform benchmark PASS）
- **M06-001** — COMPLETE / ACCEPTED / MERGED（Planning PR #62 merged at 104500b; Implementation Gate ACCEPTED; PR #63 squash-merged at 327d6e275e76b714b71babdeb57d242da101ca01; final-head Rust #51167370179 and Docs #51167370359 PASS; post-merge Rust #51326148705, Docs #51326148578 and Backup #51326148507 PASS; backup artifact 17659971286 verified/restored; 28 STDP integration tests, graph atomic-batch test and 9-fixture benchmark PASS on Ubuntu/Windows; closeout checkpoint workstreams/M06-001.md）
- **M06-002** — COMPLETE / ACCEPTED / MERGED（PR #65 at 7bc80723; HB-001..015 and nine-fixture benchmark PASS; post-merge Rust #51342672717, Docs #51342672589 and Backup #51342672549 PASS; verifier limitation disclosed; checkpoint workstreams/M06-002.md）
- Latest completed checkpoint：workstreams/M06-003.md（M06-003 closeout）。Active planning checkpoint：workstreams/M07-001.md。
- Completed M05-001 checkpoint：workstreams/M05-001.md
- Recovery policy：docs/AI_INTERRUPTION_RECOVERY.md
- Active Task Brief：tasks/M07-001-structural-plasticity-planning.md
- Completed M05-002 Task Brief：tasks/M05-002-atomic-two-slot-store.md
- M05-002 operation guide：docs/verification/M05-002-atomic-two-slot-store.md
- M05-002 implementation report：docs/verification/M05-002-implementation-report-2026-12-21.md
- Completed M05-001 Task Brief：tasks/M05-001-versioned-state-persistence.md
- M04 final merged PR：https://github.com/seacanfly/NeuralCore/pull/45
- Historical PR #14：https://github.com/seacanfly/NeuralCore/pull/14 (diverged; do not merge as-is)
- M05-001 closeout：workstreams/M05-001.md；Task Brief：tasks/M05-001-versioned-state-persistence.md；Gate docs in docs/gates/.
- M05-002 closeout：workstreams/M05-002.md；PR #53 merged at a5de16cb5c0ace9cda3d275be1445b0339751f2f；post-merge Rust CI #50834958665, Docs CI #50834958729 and Backup #50834958608 PASS.
- M05-003 implementation record：Planning Gate ACCEPTED; ADR-019 and MIG-001..MIG-023 vectors frozen; PR #58 merged at 03423b5b425bb45f88c4110fab89053b10921fb0. Final exact-head Rust/Docs CI #51085507567/#51085507551 and post-merge Rust/Docs/Backup #51086421879/#51086421893/#51086421858 all PASS; backup artifact 17556709657 verified. Read-only AI Implementation Verifier PASS and Implementation Gate ACCEPTED; same-agent/no-second-agent limitation disclosed. Detailed tests, benchmark and operation evidence are in workstreams/M05-003.md and docs/operations/M05-003-schema-migration-verification.md.
- M05 Planning Gate：docs/gates/M05_PLANNING_GATE_REVIEW_2026-12-21.md — PASS。
- M05-001 merged PR：https://github.com/seacanfly/NeuralCore/pull/50
- Optional AI Auto Resume PR #51 remains open; it is not a prerequisite for M05-003 and is not included in this workstream.
- Verification guide：docs/verification/M05-001-versioned-snapshot.md
- Recovery audit: active checkpoint validation and Ledger/checkpoint status consistency are enforced. Owner 固定口令「上次中斷了，現在繼續」會觸發唯讀 live-ref reconciliation，再從唯一 active checkpoint 的下一個安全動作續做；不要求 Owner 重述任務，也不從聊天最後一句猜測。PR #51 的外部 Provider endpoint 自動執行屬可選方案，不是本口令續接的必要條件。
- PR #50 source/test baseline: `7e73936f2cd9778527bb16872a6d35c7662d8eb1`；Documentation CI #50753403855／Rust CI #50753403874 PASS Windows／Ubuntu；100 tests per OS. Latest docs/Gate synchronization commit a35ffb92b8e18d95086c0b26885b565ae8c6cfbf: Documentation CI #50754116111 PASS; Rust CI #50754116231 was in progress at checkpoint time and must be re-fetched before merge. PR #50 was ahead 136 / behind 0 against main `ea3c6eaf492ad471542caf514de52dd15b5a7a15` at the time of this checkpoint; always re-fetch refs.
- M05-001 closeout: PR #50 merged at 19221969a951dd88eefa6fd8519a6b1228259350; post-merge Documentation CI #50754702903, Rust CI #50754703040 (100 tests per OS) and Repository Backup #50754702923 all PASS. The in-memory SnapshotCodec and bounded encode/decode resource limits are accepted; M05-002 is now the active durable-store planning task. PR #51 remains optional and not required for manual recovery.
- M05-001 historical source/test baseline `bc97f0c145cd13aa3ae06b196ebfaeed628359ba` passed Documentation/Rust CI on Windows 2025 and Ubuntu 24.04. Final PR #50 head `80f9825` was merged at 19221969a951dd88eefa6fd8519a6b1228259350; post-merge Docs #50754702903, Rust #50754703040 and Backup #50754702923 passed. PR #51 remains optional and is not required for manual recovery.
- 下一個動作：run post-Gate exact-head Rust/Documentation CI for the Gate-decision/checkpoint commits; if both pass, mark PR #61 ready, merge, then verify post-merge Rust/Docs/Backup.

### M06-003 latest recovery snapshot — 2026-12-24

- Active task: M06-003 implementation; unique checkpoint `workstreams/M06-003.md`; Task Brief `tasks/M06-003-homeostasis-composition-audit.md`.
- Planning PR #70 is MERGED; ADR-023 and Planning Gate ACCEPTED. Implementation PR #71 is OPEN / DRAFT on `feature/M06-003-homeostasis-composition`, base `main`.
- Benchmark-tested PR #71 head: `5bb4db56893bf9e4fd9e888f57c949491f844502`; Rust CI #51448472726 and Documentation CI #51448472742 PASS on Ubuntu 24.04 / Windows Server 2025.
- HC-001..039 pass in workspace CI on both platforms. MB-001..009 full matrix passes on both platforms; topology, fixture, final-weight, event-log and final-state digests match for every fixture. Report: `docs/benchmarks/M06-003-full-results-2026-12-24.md`.
- Later report, source-comment, verification-guide, Task Brief, checkpoint and Catalog commits are newer than the benchmark-tested SHA. Re-fetch PR #71 live head and require exact-head CI after documentation synchronization.
- Read-only verifier PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION; Implementation Gate ACCEPTED WITH THE SAME DISCLOSED LIMITATION. Reports: docs/gates/M06-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-24.md and docs/gates/M06-003_IMPLEMENTATION_GATE_REVIEW_2026-12-24.md. Post-merge Rust, Documentation and Repository Backup remain mandatory. Owner local clone/worktree state remains UNKNOWN; do not infer it.

## 2. 最終目標與已接受架構基線



- 核心語言：Rust stable；第一個神經元模型為可替換的 LIF 基線。
- 系統目標：稀疏、動態、可塑神經圖與持續學習；最終能力涵蓋概念形成、回憶、預測、泛化、多模態和受控自主評估。
- 外部 AI／模型供應商只可透過版本化 adapter 接入；不可把供應商 SDK 或專有資料型別滲入核心。
- 知識主張保留來源、上下文、不確定性和矛盾狀態；共同激活不等於事實或因果。
- ADR-011 與 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` 是全系統模組化／熱替換標準；registry、plugin loader、state migration 和 hot-swap runtime 尚未實作。
- H0–H2 相容替換以不中止 host process 為目標；H3 host/runtime/ABI 不相容更新可採受控重啟或 rolling replacement。
- ADR-012、`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md` 委派所有日常 Git/GitHub、開發整合、備份／恢復和 evidence-based Gate 給 AI；Owner 只接收進度、功能、測試、證據、手動驗證和風險報告。
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md` 追蹤 FR-001..017、FTS-001..008、NFR-001..010，連接模組、依賴、測試和最終 Gate。
- M00–M17 是可調整的規劃索引，不是固定線性合同；真實依賴決定 Gate 解鎖，互不依賴的工作可隔離並行。

## 3. M00-002 / 模組化熱替換架構完成證據

| 項目 | 證據／結果 |
|---|---|
| Task | `tasks/M00-002-modular-hot-swap-architecture.md` — VERIFIED / MERGED |
| PR | [PR #2](https://github.com/seacanfly/NeuralCore/pull/2) |
| Merge commit | `f46124649eca5610001f692078c1a081fcd367de` |
| Final PR head | `42b46496ca190d19c5d88e7df5c60b543f3fb0f2` |
| AI Verifier | PASS for architecture specification |
| Exact-head CI | Run `50521886175`；Ubuntu／Windows success |
| Main push CI | Run `50521947610`；Ubuntu／Windows success |
| Scope | Documentation and docs validator only; runtime hot-swap not implemented |

## 4. M00-003 / AI-owned Git、adaptive roadmap 和需求追蹤完成證據

| 項目 | 證據／結果 |
|---|---|
| Task | `tasks/M00-003-ai-owned-git-and-adaptive-roadmap.md` — VERIFIED / MERGED |
| PR | [PR #5](https://github.com/seacanfly/NeuralCore/pull/5) |
| Merge commit | `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff` |
| Final PR head | `e0bc4b21da50bf5c4c936bec43eafca89556dba8` |
| AI Verifier | PASS；review record `6425753675` |
| Exact-head CI | [Run 50526926199](https://github.com/seacanfly/NeuralCore/actions/runs/50526926199)；Ubuntu／Windows success |
| Main push CI | [Run 50527229776](https://github.com/seacanfly/NeuralCore/actions/runs/50527229776)；Ubuntu／Windows success |
| Delivered | AI-owned Git lifecycle, owner progress/test/manual-validation report contract, adaptive dependency Gates, FR/FTS/NFR traceability, synchronized templates/docs, read-only repository backup automation |
| Scope | Documentation, governance, templates, validator and GitHub Actions workflow; no Rust or neural feature implementation |

## 5. Backup and recovery evidence

### 5.1 Historical M00-003 backup baseline

| 項目 | 已驗證結果 |
|---|---|
| Workflow | `.github/workflows/repository-backup.yml` |
| Run | [50527229691](https://github.com/seacanfly/NeuralCore/actions/runs/50527229691)；completed/success |
| Source main commit | `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff` |
| Artifact ID | `17324609397` |
| Artifact ZIP SHA-256 | `0bd22ed6a075abb262999c727e24b3bf11c8dc9f90865d15c73695226750a21c` |
| Bundle SHA-256 | `ec5887335a9f428df6dbac1d64e83c6ef9b7a7dc4351d0d4a899c5df69d7a4e3` |
| Bundle verify / clean restore / restored docs validator | PASS；restored HEAD exact match `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff` |

This is the historical recovery evidence used for the M00-003 baseline; it is not the latest main backup.

### 5.2 Latest verified main backup after M02 planning integration

| 項目 | 已核實結果 |
|---|---|
| Run | [50533147905](https://github.com/seacanfly/NeuralCore/actions/runs/50533147905)；completed/success |
| Source / restored HEAD | `3359de5639bbf5da4b532b7f77847f472f94f901` |
| Artifact ID | `17327632295` |
| M01 post-merge Documentation CI | [Run 50532117959](https://github.com/seacanfly/NeuralCore/actions/runs/50532117959)；Ubuntu／Windows success on M01 merge tree |
| M01 post-merge Rust CI / clean-checkout repeat | [Run 50532117464](https://github.com/seacanfly/NeuralCore/actions/runs/50532117464)；Ubuntu／Windows success on M01 merge tree |

The backup workflow restored the bundle to the exact source commit. Artifact retention is 90 days in GitHub Actions; this is not a cross-provider/offline disaster-recovery copy.

## 6. M00 Gate and AI decision record

- Overall M00: **ACCEPTED** by AI Gate Manager under GOV-AUTONOMY-001.
- AI Verifier: PASS for M00 mandatory criteria; the read-only pass checked M00-002 architecture, M00-003 policy and traceability, repository settings, exact-head and main CI, backup workflow, downloaded artifact and clean restore evidence.
- Verifier limitation: no separate second-model/agent execution environment was available; verification was performed as a separate read-only evidence pass against GitHub PR, CI and artifact evidence.
- Acceptance record: `docs/gates/M00_GATE_REVIEW_2026-12-20.md`; this Ledger/Gate acceptance update is integrated by its own PR. No Owner code review or routine Gate sign-off is required.
- M01-001 is ACCEPTED and merged by PR #7 at main commit `e12782434aad2f23e4991b818457162fd6c47c1b`; exact-head PR CI and post-merge CI passed.
- M01 branch IMPLEMENTED artifacts: Cargo workspace, pinned toolchain, library/CLI smoke API, validated config/error, health contract, deterministic unit/integration tests, Rust CI workflow, build guide, ADR-013 and frozen benchmark v1.0.0.
- M01 PR-head CI passed on `fdc0f53eafc514e3f155a044d57ed75f7766a872`: Documentation CI run `50532012945` and Rust CI run `50532012808` (Ubuntu/Windows both success). Post-merge clean-checkout repeat passed on main commit `e12782434aad2f23e4991b818457162fd6c47c1b`: Documentation CI run `50532117959`, Rust CI run `50532117464`, and Repository Backup run `50532117387` (artifact `17327710578`). The PR head and main merge commit have identical Git tree SHA `fdbce07334daace57c0e7978899981c007722242`, so the post-merge fresh checkout is a repeat of the same source tree. Each Rust CI run executed fmt/check/Clippy/test/doc/build/CLI smoke on both OS; tests reported 9 passed and 0 failed per OS. Rust/Cargo are not installed in the current agent runtime, so local Rust commands are NOT RUN; CI is the execution evidence. Gate Review `docs/gates/M01_GATE_REVIEW_2026-12-20.md` records M01 ACCEPTED.
- M02-001 LIF implementation is ACCEPTED and merged by PR #9; exact-head CI, Gate, post-merge Windows/Linux CI and Repository Backup passed. M03-001 implementation is ACCEPTED and merged by PR #11; post-merge Windows/Linux CI and Repository Backup passed.

## 7. Owner reporting and AI operating model

Owner does not review source diffs, run Git commands, create branches, commit, push, open/merge PRs or approve routine technical/Gate decisions.

AI owns daily Git/GitHub: live ref inspection, isolated branches/worktrees, commit, task-branch push, PR lifecycle, exact-head CI, independent verification, merge, post-merge CI, backup/restore and ledger/status maintenance. AI never writes directly to main. Platform protection remains waived, `protected: false`.

Reports must prioritize:
1. current progress and actual working features;
2. status: PLANNED / IMPLEMENTED / VERIFIED / ACCEPTED / BLOCKED;
3. test content, purpose, fixtures/data/seeds, exact commands, OS/toolchain/hardware;
4. PASS / FAIL / BLOCKED / NOT RUN, exit codes, measurements and evidence links;
5. practical manual validation steps and expected results only when real user device/GUI/external environment testing is necessary;
6. limitations, risks and next action.

Owner-reserved actions remain as defined in GOV-AUTONOMY-001: final-goal changes, visibility/access/credentials/secrets, billing, licensing/legal, irreversible destruction of unique data/backups, shared-history rewrite and external side effects.

## 8. Active workstreams and next evidence

### M06 — Fixed-Topology Synaptic Plasticity

- M06-001 STDP: COMPLETE / ACCEPTED / MERGED (PR #63).
- M06-002 Hebbian: COMPLETE / ACCEPTED / MERGED (PR #65 at 7bc80723); post-merge Rust #51342672717, Docs #51342672589 and Backup #51342672549 PASS. Detailed closeout: workstreams/M06-002.md.
- M06-003 Homeostasis / rule composition / bounded event log: COMPLETE / ACCEPTED / MERGED (PR #71 at a4dbae31); final exact-head and post-merge Rust/Docs/Backup PASS; artifact 17773270655 independently restored and docs-validated. M06 closeout docs PR #72 merged at 5f44e1b68ef651188bcf3da5c49b98db6e22f622.

### M04-001 — Selective sparse activation

所有詳細執行狀態、分支／PR compare、已完成工作、驗收缺口和下一個安全動作只記錄在 workstreams/M04-001.md；本節只作索引。

- Execution status: COMPLETE；M04 Gate ACCEPTED and PR #45 merged to main at ce733cda74b59abf6f1c3c9fa0b15ed43ed0f667. Post-merge Documentation CI #50643688296、Rust CI #50643688300、Repository Backup #50643688280 all PASS. 21 tests, demo and benchmark passed on Windows/Ubuntu.
- Feature status: 以 docs/FEATURE_VERIFICATION_CATALOG.md 的 M04-001 唯一列為準；ACCEPTED／MERGED。
- PR #14 historical head: bc35bc520d6d557d8766e40c57966a854817024e；不可直接合併。
- PR #34 code-verification head: c6f852e2049cb534bf1f22abd616504690ba30fe；based on main 350dddf with 0 behind at verification.
- Historical exact-head CI：Rust #50616938288、Docs #50616938272 在該 head 的 Windows／Ubuntu PASS。這些結果不可用來替同步後的新 head 背書。
- M04 closeout is COMPLETE; this historical section has no pending M04 action. M05 next action is indexed in the active workstream above and in workstreams/M05-002.md.
- Do not mark M04 VERIFIED／ACCEPTED before its final implementation Gate.

### M05 — Persistence

M05 Aggregate Verifier PASS WITH EXECUTION-INDEPENDENCE LIMITATION and M05 Aggregate Gate ACCEPTED in docs/gates/M05_AGGREGATE_*_REVIEW_2026-12-23.md. M05-001 #50, M05-002 #53, M05-003 #58 and M05-004 #61 are COMPLETE/ACCEPTED/MERGED. M05-004 main merge b02eee08a83837b05a284e48dd337e01cd3fe708; post-merge Rust #51132366042, Docs #51132366337 and Backup #51132366210 PASS. Backup artifact 17577114148 (986,691 bytes), SHA-256 3157902a7ee531334b3b9b98c74d7b3e0e0ed34a77ade64be856a219237b5009; bundle verification, clean restore and restored docs validation PASS. M05 is COMPLETE at its defined scope; live hot-swap remains M13/M14.

## 9. AI task checkpoint 與交接政策

- 每個 active task 只有一份 workstream checkpoint：workstreams/<TASK-ID>.md。
- 任務開始、每個完整邏輯切片、長時間／高風險操作前、測試／CI／PR 狀態變化後、上下文將滿或可能 timeout 前，都要更新並 push checkpoint。
- Checkpoint 保存最後安全 commit、遠端 branch／PR、exact-head CI、已完成工作、未提交／local-only 狀態、阻塞和唯一下一步。
- PROJECT_LEDGER 只索引 active checkpoint、依賴、PR／CI／Gate／backup 事件，不複製完整任務執行紀錄。
- HANDOFF 模板只指向 checkpoint。聊天摘要不構成持久化證據。
- 工具/API timeout 後先查 GitHub live refs、PR 和 Actions，確認遠端是否已完成操作，再決定重試。
- 詳細程序見 docs/AI_INTERRUPTION_RECOVERY.md。

## 10. Historical accepted capability and CI evidence

- M00–M03 capabilities are ACCEPTED and merged. 各能力功能範圍、現行狀態及測試入口只看 docs/FEATURE_VERIFICATION_CATALOG.md。
- M01/M02/M03 的歷史 Gate Review、exact-head CI、post-merge CI 和 Backup 證據保留於對應 docs/gates/ 和歷史 PR／Actions URL；不把歷史 run 當作當前 main 的 CI。
- Latest main CI／backup 的即時 pointer 在本 Ledger 第 1 節，下一次任務開始仍必須重新從 GitHub 讀取。
- AI Technical Lead owns implementation and technical choices within the delegated scope. Owner does not review source code or perform routine Git operations/merge approvals.



### M06-003 implementation gate handoff — 2026-12-24
- Live PR #71 head: `27d9e6792fddb82dfc0be10925588df160b1c872` (OPEN / DRAFT, mergeable); benchmark-tested code head remains `5bb4db56893bf9e4fd9e888f57c949491f844502`.
- Full MB-001..009 results: `docs/benchmarks/M06-003-full-results-2026-12-24.md`; both-platform exact tested-head Rust/Docs CI PASS, all five digest families match.
- Bounded self-audit: `docs/gates/M06-003_IMPLEMENTATION_SELF_AUDIT_2026-12-24.md` — no blocking issue identified, but NOT independent.
- Gate review: `docs/gates/M06-003_IMPLEMENTATION_GATE_REVIEW_2026-12-24.md` — BLOCKED. Final exact-head CI on the latest documentation commit and independent verifier evidence are mandatory. Do not mark PR ready or merge.


### M06-003 latest verifier / Gate handoff — 2026-12-24
- Live PR #71 head before this Ledger update: `75fc973b45113a9a3d516ac703f3689946b0d49c`; base `main` `e5d303795d52d5623cbcbd644ce5d853696114db`; OPEN / DRAFT; compare status ahead / behind=0; mergeable true after refresh.
- Verifier-reviewed head `a5130969703956945d74c89d96bb6e3c4dffe2a1`: Rust CI #51582355582 and Docs CI #51582355700 PASS on Ubuntu/Windows.
- Implementation Verifier PASS WITH DISCLOSED SAME-MODEL / NO-SECOND-AGENT LIMITATION; Implementation Gate ACCEPTED WITH THE SAME DISCLOSED LIMITATION. This is consistent with prior accepted M06-002 / M05-004 verifier and Gate precedent; it is not a claim of separate-agent execution.
- Verifier report: `docs/gates/M06-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-24.md`; Gate report: `docs/gates/M06-003_IMPLEMENTATION_GATE_REVIEW_2026-12-24.md`.
- Latest documentation synchronization commits after the reviewed head require exact-head Rust and Documentation CI. Re-fetch PR #71 after this Ledger commit, wait for both checks to complete PASS, then mark Ready and merge only after live base/head/mergeability recheck.
- Post-merge Rust, Documentation and Repository Backup are mandatory. Catalog remains IN_PROGRESS until all three and backup artifact verification pass.


### Latest verified recovery snapshot — 2026-12-24 (supersedes older M06-003 snapshots)

- Live main after M06 closeout PR #72: `5f44e1b68ef651188bcf3da5c49b98db6e22f622`.
- M06-003 PR #71 MERGED at `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`; closeout docs PR #72 MERGED at `5f44e1b68ef651188bcf3da5c49b98db6e22f622`.
- Final PR exact-head Rust / Documentation CI #51588769857 / #51588769893 PASS on Ubuntu and Windows.
- Post-merge Rust / Documentation / Repository Backup for PR #72 commit #51602438214 / #51602438126 / #51602438108 all PASS.
- Backup artifact 17775525636 (1,273,353 bytes) independently verified: bundle SHA-256 `75d6dbeb182a93a788fdc2cda240c5789ec00dd4841ca9833da310ecaa898228`; Git bundle integrity PASS; clean restore to exact main SHA; restored docs validator PASS (79 required files, M00–M17 sequence, internal links).
- M06-003 COMPLETE / ACCEPTED / MERGED. Full implementation, benchmark, verifier limitation and scope limits are recorded in the Catalog, Task Brief, runbook and workstream closeout.
- Next planning area: M07 structural plasticity (synapse formation, strengthening/weakening, pruning and capacity limits). No M07 implementation branch is active yet. Start by reconciling M07 requirements, dependencies, ADR candidates, frozen vectors and a self-contained planning gate; do not treat M07 as implementation-ready until its planning gate is accepted.
- Owner local clone/worktree remains UNKNOWN.


### M07-001 active planning task — 2026-12-24

- Active task: M07-001 Structural Plasticity Planning; Task Brief tasks/M07-001-structural-plasticity-planning.md; unique checkpoint workstreams/M07-001.md.
- Planning branch plan/M07-structural-plasticity-v2. No implementation branch is authorized.
- M07 depends on M06 ACCEPTED, now satisfied by M06-003 merge and post-merge checks.
- Source review confirms immediate single-edge graph mutations, generation-safe slot allocator, pending-event cancellation on removal, no atomic mixed structural batch, no native region membership, and SnapshotCodec v3 after M06.
- Current verifier state: BLOCKED. PV-45 remains open for the complete SP-001..SP-144 executable-oracle matrix and implementation-generated digest goldens; PV-47/PV-50 remain open for independent verification of the aggregate snapshot working-set charge against concrete DTO/restore allocations. PV-48 and PV-49 were corrected documentarily after their reviewed head. Earlier PV-01..PV-46 findings still require consolidated disposition in the final verifier; do not infer closure from later vector notes. Latest exact-head CI for `1edad9fa175c50d3b55edfeb096cd8d4fa011fa8`: Documentation CI #51758219529 and Rust CI #51758219546 PASS on Ubuntu and Windows. PR #73 remains OPEN / DRAFT / unmerged; 569 ahead / 0 behind; 18 Markdown files only. No source implementation is authorized.

- M07 planning artifacts (draft): Proposed ADR-024, SP-001..SP-144 vector inventory, canonical G6 fixture catalog, benchmark protocol, requirement traceability, options inventory and Planning Gate audit guide are committed on plan/M07-structural-plasticity-v2; none is accepted/frozen and no source implementation is authorized.

- Source review findings now tracked in ADR-024 / proposal / task brief / vectors: STDP stale-trace cleanup on edge pruning; immediate zero-trace initialization on new edges when STDP is already enabled and initialized; active-continuation-safe commit boundary; fixed-population neuron budgets and complete region mapping; explicit self-loop/cycle policy; M06 vs M07 audit count attribution; future M11 evidence-provider boundary. All remain open design items, not accepted implementation decisions. Batched pruning must scan pending events once per batch (not once per removed edge) and advance graph mutation revision exactly once; SP-089..SP-094 cover cancellation complexity, revision, STDP restore, graph-instance identity and immediate post-growth snapshot restore.

- PR #72 post-merge backup artifact 17775525636 for main commit 5f44e1b68ef651188bcf3da5c49b98db6e22f622: ZIP digest `sha256:53d6d01e0e03e38174df39449f93f174464404efc19a50773a7eb4ba3ddab5f5`; bundle SHA-256 `75d6dbeb182a93a788fdc2cda240c5789ec00dd4841ca9833da310ecaa898228`; checksum, bundle verify, clean restore and docs validation PASS. Post-merge Rust CI #51602438214 also PASS on Ubuntu / Windows.

- **M07-001** — IN_PROGRESS（Structural Plasticity Planning only; PR #73 DRAFT; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Verifier BLOCKED. First/second/third same-model reviews are recorded in docs/gates/M07-001_PLANNING_VERIFIER_REVIEW_2026-12-24.md, docs/gates/M07-001_SECOND_PLANNING_VERIFIER_REVIEW_2026-12-25.md and docs/gates/M07-001_THIRD_PLANNING_VERIFIER_REVIEW_2026-12-25.md. PV-45, PV-47 and PV-50 remain open; PV-48/PV-49 are documentary corrections only; PV-16..PV-46 require consolidated final disposition. No implementation authorized; checkpoint workstreams/M07-001.md）


### M07-001 exact-head recovery snapshot — 2026-12-25

- Live task branch HEAD: `ea157f2eab2db61de43053066f4892369b6a99e4`; PR #73 OPEN / DRAFT / unmerged.
- Exact-head Documentation CI #51761493269 PASS on Ubuntu and Windows; Rust CI #51761493123 PASS on Ubuntu 24.04 and Windows Server 2025. Both Rust quality jobs completed with no failed steps.
- Compare against `main`: 571 ahead / 0 behind. PR diff: 18 Markdown files only. Main unchanged; no M07 source, tests, Cargo or runtime changes.
- Third verifier review is recorded but is same-model, not independent. PV-45, PV-47 and PV-50 remain OPEN; PV-48/PV-49 are documentary corrections only; PV-16..PV-46 still need consolidated disposition.
- ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation or merge authorized. M06-003 MB-001..009 full benchmark matrix is not claimed as run by these CI checks.
- Durable checkpoint: `workstreams/M07-001.md`, §44. This is a status synchronization only; any future documentation commit requires new exact-head Documentation and Rust CI.


### M07-001 PV-45 ownership correction — 2026-12-25

- Corrected test-family ownership for SP-135, SP-136 and SP-140..SP-144 in the reference-vector inventory and requirement traceability matrix.
- SP-135 is canonical digest/determinism, not stress; SP-136 is candidate evidence, not pruning; boundary/transaction vectors are assigned to transaction/M06 integration modules rather than audit as their sole owner.
- This does not close PV-45 or change vector semantics. Full per-vector oracle review and implementation-generated digest goldens remain outstanding; no M07 implementation authorized.
- Previous exact head `ac6c2e49d64d4c893bb9451fa9c4c8a21ab69e9b` passed Documentation CI and Rust CI on Ubuntu/Windows. New correction head requires fresh exact-head CI.


### M07-001 canonical evidence ordering correction — 2026-12-25

- Exact predecessor head `39a52df52f7af86d321e23b35e1047428ee669c7` passed Documentation CI #51764586778 and Rust CI #51764586729 on Ubuntu and Windows; both Rust quality jobs succeeded without failed steps.
- A cross-document audit found ADR-024 §18 retained a four-field evidence ordering while §19, Canonical Fixtures and Benchmark Spec specified the six-field canonical order. ADR-024 §18 is corrected to `(observed_step,provider_id,episode_id,kind,source,target)`.
- Rechecked ADR-024, Canonical Fixtures, Benchmark Spec, Reference Vectors, Requirement Traceability, Proposal, Task Brief and Workstream; no remaining conflicting four-field order was found.
- Documentation-only correction; no source/tests/Cargo/runtime changes. Current correction head `c88633fea06f06eb96211940a2872da4f4d2ef6e` requires fresh exact-head Documentation and Rust CI; no green result is claimed for it.
- PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45, PV-47 and PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation authorized.


### M07-001 vector-to-fixture ownership correction — 2026-12-26

- Exact predecessor head `c8414b7f4846e600f2797b0c0fdfd2565f29da63`: Rust CI #51765879952 and Documentation CI #51765880246 both SUCCESS on Ubuntu and Windows.
- Corrected Canonical Fixtures, Reference Vectors and Requirement Traceability so the 100k stress workload, G4000 labelled classification, cycle-policy probes, snapshot preflight and M07-DIGEST-v1 byte contract have distinct, semantically accurate ownership. FR-006's 100k operation criterion no longer includes classification/cycle/preflight vectors.
- Also corrected candidate/retention/snapshot/audit/M06 fixture ownership for SP-096, SP-100, SP-128..SP-133 and SP-138..SP-139.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45, PV-47 and PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation authorized.
- New documentation commit requires fresh exact-head Documentation and Rust CI before validation is claimed.


### M07-001 SP-071..SP-078 oracle responsibility reconciliation — 2026-12-26

- Exact predecessor head `3b9f1caf03f07682643d397d022aa9257358f875`: Rust CI #51819616611 and Documentation CI #51819616643 SUCCESS on Ubuntu and Windows; all four jobs completed without failed steps.
- Reconciled Reference Vectors to exact Canonical Fixtures §20 definitions: SP-071 workload, SP-072 continuous invariants, SP-073 labelled classification, SP-074 negative-only control, SP-075 cycle-search cap, SP-076 snapshot preflight, SP-077 allocator churn, SP-078 20-run cross-platform replay.
- Requirement Traceability no longer misclassifies invariant sampling as replay, classification as growth qualification, or cycle/snapshot/stress cases as false-connection controls. Canonical Fixtures mapping already matched and was left unchanged.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains draft/unmerged; main unchanged. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation authorized. Fresh exact-head CI required.


### M07-001 SP-136 score-oracle correction — 2026-12-26

- The previous SP-136 fixture wording incorrectly reused SP-122's adjusted score while overlooking that SP-122 uses 10,000bp confidence; its actual adjusted total is 131,072. SP-136 now has an independent exact input set at 5,000bp confidence.
- Corrected Canonical Fixtures §1B and SP-136 detail, Reference Vectors SP-136 expected-result row, Task Brief and Workstream §34/§49. The exact terminal case is all-RepeatedAssociation with raw scores +32,768/+32,768/+65,536, confidence 5,000bp and provider/episode keys 1/7, 1/8, 2/7; adjusted total 65,536, zero positive-value episodes, one CandidateRejected(MissingValueEvidence), no graph/allocator/revision mutation. Three +32,768 records are the 49,152 pending control.
- Documentation-only; no vector IDs, ADR policy, source, tests, Cargo or runtime behavior changed. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation remains disclosed.
- Exact predecessor head `81976e220e2fefc686308bdcf4032316f6bda8cd`: Documentation CI #51843885981 SUCCESS; Rust CI #51843885743 SUCCESS on Ubuntu and Windows. This new docs-only commit requires fresh exact-head Documentation and Rust CI.


### M07-001 PV-45 oracle precision correction — 2026-12-26

- Exact predecessor head `e990df4bfb11870d6dd4eb933b07d80bdf4eb268`: Documentation CI #51845734600 SUCCESS; Rust CI #51845734731 SUCCESS on Ubuntu and Windows, no failed steps.
- Tightened SP-075/081/082/096/099/101/105/138 after identifying missing exact evidence inputs, budget infeasibility in the self-loop control, missing proposal-conflict continuation state, and SP-105's accidental decay below threshold. Canonical Fixtures, Reference Vectors and Benchmark Spec G1000-SPARSE now share exact inputs/actions/expected outputs; SP-101 pins the full 1,000-ring workload and 10-pair control.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45 remains OPEN pending full per-vector/digest applicability closure and implementation-generated goldens; PV-47/PV-50 remain OPEN. ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation disclosed.
- Fresh exact-head Documentation and Rust CI are required for this commit.


### M07-001 temporal/cooldown oracle reconciliation — 2026-12-26

- Exact predecessor head `60bedb3643ac9e94e19dcc14a292b6679ce1b53f`: Documentation CI #51846552488 and Rust CI #51846552511 both SUCCESS on Ubuntu and Windows; no failed steps.
- Tightened SP-118/121/127/129/138/139: aligned evaluation boundaries/minimum age/grace windows with the exact test steps; pinned cooldown prune/rejection/expiry/regrowth at100/199/200; defined deterministic one-million-entry cooldown keys; and added incoming-candidate self-eviction coverage.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Fresh exact-head CI required.


### M07-001 graph-budget and M06 fixture reconciliation — 2026-12-26

- Exact predecessor head `164b8892d648ac442839e2ab50fa05bc0b894786`: Documentation CI #51847148436 and Rust CI #51847148445 both SUCCESS on Ubuntu and Windows, no failed steps.
- Corrected SP-079/083/084/086/094/096/119/120 for measured degree, live M06 SynapseIds, regional incident quota headroom, exact replacement RegionMap populations, and proposal/report continuation inputs.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Fresh exact-head CI required.


### M07-001 Combined M06 report/audit-order oracle correction — 2026-12-26

- Exact predecessor head `5deac615ad1d78b86c8770e6ff3b0245b9e38b2a`: Documentation CI #51847936247 and Rust CI #51847936251 SUCCESS on Ubuntu and Windows, no failed steps.
- Added a separate G6-M06-COMBINED fixture and corrected SP-067/SP-086 from source formulas: six current-step M06 events are generated by STDP S0/S3, Hebbian S0/S1 and Homeostasis S1/S2; four unique SynapseIds are atomically committed. `committed_weight_updates=4`, not6. SP-086 now specifies eight M07 audit records across step9/step10 in ADR cross-kind order.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Fresh exact-head CI required.


### M07-001 M06 aggregation/FIFO and M07 determinism taxonomy audit — 2026-12-26

- Exact predecessor head `4066b90fb29364871b240b5fc173873e89d86c87`: Documentation CI #51849349271 and Rust CI #51849349226 SUCCESS on Ubuntu and Windows, no failed steps.
- Reclassified SP-067/SP-068 as M06 current-step report aggregation and historical FIFO semantics, separate from M07 audit serialization/replay. Canonical Fixtures now uses G6-M06-COMBINED (§6A), G6-M06-FIFO (§6B), and G6-AUDIT for SP-061..066/SP-069..070. Requirement Traceability now maps the FR-006 20-run topology/statistics replay to SP-078, the complete 100k stress replay, and removes M06-only vectors from M07 deterministic digest/provenance ownership.
- Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation disclosed. Fresh exact-head CI required.


### M07-001 canonical fixture primary-ownership audit — 2026-12-26

- Exact predecessor head `f9f93360e54e47d3b5a9e0ee89579548d9bbec1f`: Documentation CI #51850963332 and Rust CI #51850963307 SUCCESS on Ubuntu and Windows; all Rust steps completed without failures.
- Canonical Fixtures §1 mapping normalized to one primary fixture per vector. Range expansion verified SP-001..SP-144 exactly once, zero duplicate or missing mappings. SP-119 G6-M06; SP-120/SP-123..126 G6-IDENTITY; SP-122 G6-CANDIDATE; SP-127/SP-129..130 G6-RETENTION; SP-076 G6-SNAPSHOT. Cross-module side-effect assertions remain in vector definitions.
- Documentation-only; PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN. Same-model/no-second-agent limitation disclosed.


### M07-001 SP-068 unique committed-weight oracle correction — 2026-12-26

- Current `main` source `src/plasticity/coordinator.rs` assigns `committed_weight_updates=final_weights.len()`, the number of unique SynapseIds in the final sparse overlay.
- Corrected SP-068: five current-step event drafts touch S0 twice and S1/S2/S3 once, so exact `committed_weight_updates=4`. The full report still contains all five appended events; the capacity-3 historical FIFO retains seq5..7 and drops four records.
- Canonical Fixtures §6B/SP-068, Reference Vectors SP-068, Task Brief and Workstream §56 synchronized. Documentation-only; no source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Same-model/no-second-agent limitation disclosed. Fresh exact-head Documentation and Rust CI required.


### M07-001 traceability taxonomy correction — 2026-12-26

- Corrected NFR-005/NFR-008 vector mapping to avoid treating stress/resource tests as portability or deterministic-hash evidence. SP-071/SP-072/SP-115 are workload/resource vectors; SP-078 is the 20-run cross-platform replay vector. NFR-008 now points to the actual restore/audit/store replay and record/set/retention digest vectors.
- Canonical digest family index now lists SP-055, SP-069..070, SP-078, SP-095, SP-114, SP-122, SP-127, SP-135 and SP-137; the stress family separately identifies SP-071..072, SP-077 and SP-115.
- Documentation-only. PR #73 remains OPEN / DRAFT / unmerged; main unchanged. Planning Gate BLOCKED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; same-model/no-second-agent limitation disclosed. Fresh exact-head CI required.


### M07-001 PV-45 semantic correction and PV-47/PV-50 source-lifetime audit — 2026-12-26

- Corrected the stale proposal §7 regional quota statement: cross-region edges charge each distinct endpoint region once; same-region edges charge one region once; global count remains one. This now matches ADR-024 §§4/17, task brief and SP-019..SP-026.
- PV-45 recheck confirmed the reference-vector outcome index contains 144 unique SP rows, but explicitly does not claim every detailed fixture/state/digest oracle is closed. PV-45 remains OPEN pending vector-by-vector referenced-fixture and cross-document semantic validation.
- Read-only current-main source audit recorded exact blob SHAs in workstream §61. Confirmed the existing two-buffer encode, owned String allocation in preflight, absent aggregate/string/key budget checks, migration duplicate decode/redundant clone/output decode overlap, and two-slot store retaining both bytes and decoded networks. PV-47/PV-50 remain OPEN; the proposed 1 GiB contract must not be weakened to fit current implementation.
- Latest reviewed planning commit before this ledger update: `8c4092702ed9498383cb243afbd94eceaf8e1768`; PR #73 OPEN / DRAFT / unmerged, 595 ahead / 0 behind main, Markdown-only diff. Latest exact-head workflow result was not yet available at inspection; earlier head `f5a18ce` had Documentation CI SUCCESS and Rust CI IN_PROGRESS, so do not claim both passed for the current head.
- No Rust source, tests, Cargo files, runtime behavior, implementation branch or merge changed. ADR-024 remains PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; same-model/no-independent-second-agent limitation remains disclosed.


### M07-001 PV-45 SP-001..SP-006 vector-index correction — 2026-12-26

- Cross-checking the 144-row reference index against Canonical Fixtures §11 / ADR-024 §20 found that SP-001..SP-006 summary labels had drifted from their exact fixture groupings. Corrected the index: SP-001 corroboration counts; SP-002 confidence/formation threshold; SP-003 windows/decay/TTL; SP-004 candidate/evidence capacities; SP-005 pruning equations/hysteresis; SP-006 topology/budget validation (including the valid CyclePolicy::Allow control).
- This demonstrates that 144/144 ID coverage and unique ownership are insufficient by themselves; PV-45 now explicitly includes semantic summary-row ↔ fixture correspondence. Workstream §62 records the correction.
- Documentation-only; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### M07-001 PV-45 SP-007..SP-052 detailed oracle cross-check — 2026-12-26

- Compared the reference rows with Canonical Fixtures §§12–16 and ADR-024: evidence idempotency/conflict and corroboration; window/TTL and overflow boundaries; candidate-capacity ordering; fixed-population and degree/global/regional budgets; pruning hysteresis/protection/cooldown/tie-breaks; atomic batches, pending-event cancellation and allocator generations.
- No summary-row/fixture mismatch found in this slice. Verified SP-018 evicts the minimum ordered tuple (N0→N5) as specified; SP-047 deliberately sorts cancellation output by event ID despite reverse delivery order; the other cited cancellation fixtures use the stated queue order. No new doc correction was needed.
- Workstream §63 records scope and limitations. This is planning consistency review only; literal digest goldens and runtime execution remain open. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 PV-45 SP-053..SP-078 persistence/audit/stress oracle audit — 2026-12-26

- Found and corrected SP-055's impossible setup sequence: the row mixed an already-step-10 G6-SNAPSHOT with engine construction and retention seeding at graph step0. It now starts from fresh G6 at step0, binds/seeds M07, then advances the same graph through step10 before snapshot/evidence processing.
- Cross-checked SP-053..SP-060/SP-133 migration and snapshot semantics, SP-061..SP-070 audit/FIFO/M06 report contracts, and SP-071..SP-078 benchmark fixture mapping. No other summary-row/fixture mismatch was found in this bounded slice.
- Workstream §64 records the audit. All v4, stress and digest vectors remain proposed/unexecuted; no literal golden digests or benchmark pass are claimed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Documentation-only; no source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 PV-45 SP-079..SP-144 identity/arithmetic/digest/boundary audit — 2026-12-26

- Corrected SP-122's missing required SynapseProposal: the positive PredictiveImprovement record now carries Excitatory / weight 0.5 / delay 10, so its expected CandidateAccepted/SynapseCreated result satisfies ADR-024. The reused SP-122 setup in SP-132/SP-137 is now valid.
- Cross-checked SP-079..SP-144 against Canonical Fixtures §§21–28, benchmark spec and ADR-024. No additional summary-row/fixture mismatch was found in this bounded pass. Workstream §65 records scope and status.
- All vectors remain proposed/unexecuted; digest golden values still require the accepted implementation and independent verification. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Documentation-only; no source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 FR-006 traceability wording audit — 2026-12-26

- Replaced the imprecise “100k update stress” FR-006 description with the exact proposed workload: 100,000 committed topology operations (50,000 growth + 50,000 prune), separate G4000-CLASSIFICATION, 20 complete replays, and named SP budget/digest vectors. Explicitly marked M07-001 planning-only and all evidence proposed/unexecuted pending Planning Gate acceptance and implementation tests.
- Read-only main-source check confirms successful `drain_due` increments mutation_revision once even with an empty queue, consistent with the proposed G1000-STRESS drain arithmetic. Future topology_revision remains a proposal, not current source behavior.
- Workstream §66 records the change. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 requirement matrix and Task Brief status reconciliation — 2026-12-26

- Aligned the summary NFR-005/NFR-008 vector lists in `docs/planning/M07-001-requirement-traceability.md` with their narrower clause-level ownership rows, removing stress/resource-only vectors from portability and deterministic-hash evidence.
- Corrected stale Task Brief statements that claimed NFR-007 was satisfied, stopped snapshot allocation fixtures at SNP-ALLOC-010, said the full SP-007..144 oracle matrix was still absent, and prescribed the superseded two-payload encode reserve. It now accurately records proposed/unverified status, SNP-ALLOC-001..016, all 144 proposed fixtures, PV-45's remaining verifier/digest work, and ADR-024 §19's one-buffer future encode obligation (current main remains two-buffer).
- Workstream §67 records the audit. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Documentation-only; no source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 snapshot-allocation oracle inventory reference correction — 2026-12-26

- Updated the Task Brief's stale SNP-ALLOC-001..010-only progress note to identify the full proposed SNP-ALLOC-001..016 charge/lifetime oracle set, retaining the original 001/002/003 illustrative values and describing later encode, migration, store, decode-lifetime and preflight coverage.
- PV-47/PV-50 remain OPEN; the complete oracle inventory is not independent verification against concrete v4 implementation allocations. Workstream §68 records the correction. Documentation-only; no source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 clause-level requirement coverage audit — 2026-12-26

- A range-expansion audit found SP-081, SP-082 and SP-102 missing from clause-level governing-requirement ownership rows even though broad requirement and test-family indexes covered them. Added FR-006 rows for self-loop/cycle policy with bounded traversal (SP-075/081/082/099) and SynapseProposal weight/delay plus active M06 interval validation (SP-096..102/128).
- Re-ran range expansion: clause-level, broad requirement and future test-family mappings each cover SP-001..SP-144 (144/144), with no missing IDs. This proves mapping presence only, not semantic sufficiency or executable acceptance.
- Workstream §69 records the result. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; vectors PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. Documentation-only; no source/tests/Cargo/runtime changes; no implementation or merge.


### M07-001 clause-level ownership completion — 2026-12-26

- Added explicit FR-006 ownership for self-loop/directed-cycle policy and bounded traversal (SP-075/081/082/099), plus SynapseProposal weight/delay bounds and active M06 interval compatibility (SP-096..102/128). These were the only three IDs absent from clause-level ownership despite appearing in broad and test-family mappings.
- Static range expansion now confirms 144/144 coverage in broad requirement mapping, clause-level ownership mapping and future test-family mapping. This is mapping completeness only, not semantic or implementation verification. Workstream §70 records the result. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; vectors PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No source/tests/Cargo/runtime changes; no implementation or merge.

## 2026-12-26 PV-47/PV-50 encode source/DTO overlap refinement

- Read-only `main` source audit confirmed that graph snapshot vectors/allocator snapshots, LIF model records/copied descriptor strings and M06 snapshot state are materialized while the caller-owned graph, allocator, LIF and coordinator state remain live.
- Clarified ADR-024 §19 that encode charge is total simultaneous working-set accounting, not incremental allocation-only accounting; per-entry/string terms must cover source-plus-DTO overlap exactly once and admission precedes DTO cloning.
- Added canonical SNP-ALLOC-017 and linked it from benchmark/task docs. It is proposed and unexecuted. No source/tests/Cargo/runtime changes.
- PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-26 M07 encode allocation audit checkpoint

- Added ADR-024 §19 encode source/DTO overlap accounting and proposed canonical SNP-ALLOC-017 after inspecting the current main encoder's live-source plus DTO-clone lifetimes. Benchmark, Task Brief, workstream and ledger references are synchronized; the SNP-ALLOC-015/016/017 numbering was rechecked.
- Pre-checkpoint head `ce43034e455628026c45f46a4ee39ae6c8b99753`: Rust CI #51860327475 PENDING; Documentation CI #51860327498 QUEUED. These do not validate the following checkpoint commit.
- No source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-26 PV-47 encode string inventory refinement

- Clarified that decode counts decoded DTO Strings once, while encode must separately count still-live source-owned heap Strings and DTO-owned copies. Current `CoreConfig.instance_name` is copied into the snapshot DTO while the source config remains live; model descriptor IDs/versions are static literals whose DTO copies allocate.
- Added proposed SNP-ALLOC-018 and linked it from the benchmark and Task Brief. It is unexecuted; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN and Planning Gate remains BLOCKED.


## 2026-12-26 M07 encode string fixture boundary

- Verified `CoreConfig` owns a validated 1–64 UTF-8-byte instance name and the snapshot encoder copies it while the source config remains live. Verified model descriptor IDs/versions are static string literals whose DTO copies are owned.
- Corrected SNP-ALLOC-018 to use only valid config names; synchronized Task Brief and benchmark links through SNP-ALLOC-018. The oracle remains proposed/unexecuted. No source/tests/Cargo/runtime changes; PV-45/PV-47/PV-50 remain OPEN and Planning Gate BLOCKED.


## 2026-12-26 M07 encode string inventory checkpoint

- Added proposed SNP-ALLOC-018 for separate encode source String and DTO-copy accounting, corrected its config-name cases to valid 1–64 UTF-8-byte names, and synchronized ADR-024/canonical fixtures/benchmark/Task Brief/workstream/ledger.
- Pre-checkpoint exact-head CI: Rust CI #51861587806 PENDING; Documentation CI #51861587724 QUEUED. Neither passed; the checkpoint commit needs its own CI result.
- No source/tests/Cargo/runtime changes. PR #73 remains open/draft/unmerged; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-26 PV-47 source String capacity refinement

- Found that `CoreConfig::new` stores the incoming String without shrinking excess capacity. Encode source-string accounting must use actual retained capacity, not only UTF-8 length.
- Updated ADR-024 formula and added proposed SNP-ALLOC-019 for identical-content/different-capacity cases, with pre-clone rejection under a lowered budget. Linked from canonical fixtures, benchmark and Task Brief. No source/tests/Cargo/runtime changes; PV-47 remains OPEN.


## 2026-12-26 PV-47 source-capacity observability dependency

- A structure audit moved SNP-ALLOC-019 into canonical-fixtures §10 immediately after SNP-ALLOC-018 and extended the allocation sentinel coverage to 018/019 rejection cases.
- Extended the canonical pre-DTO allocation sentinel coverage to SNP-ALLOC-015..019, including SNP-ALLOC-016's exact string-byte/count charge boundary.
- Reconciled ADR-024 §19 formula prose with the distinct decode and encode string variables; decode byte/count totals are no longer described as the encode source/DTO inventory.
- The current `CoreConfig::instance_name() -> &str` accessor cannot expose retained source String capacity. ADR-024 now requires a crate-private capacity accessor or construction-time canonicalization before capacity-based encode admission can be implemented.
- Recorded in the Task Brief and workstream. No source/tests/Cargo/runtime changes; PV-47 remains OPEN and Planning Gate BLOCKED.



## 2026-12-26 PV-47 restore scratch and M06 event-log capacity audit

- Read current `main` graph/allocator/STDP/homeostasis/M06 event-log source shapes. Graph restore creates derived maps/indexes/adjacency sets and pending-event ID scratch; allocator restore builds a `seen` BTreeSet from free-list entries while slot/free vectors remain live; STDP restore holds the restored trace map plus a cloned all-synapses Vec and two ID BTreeSets. The ADR's allocator and STDP scratch rows name only some of these families or lack a concrete conservative decomposition, so their sufficiency remains unproven.
- Found that M06 `LearningEventLog` stores events in a `VecDeque`; its constructor reserves up to 4,096 slots even for an empty log, and the backing allocation can grow beyond the retained event count. Snapshot capture builds a separate event Vec while the source VecDeque remains live. The public capacity getter is the configured logical limit, not actual backing capacity.
- Added ADR-024 encode term `256 × source_event_log_spare_capacity_slots` based on actual `VecDeque::capacity() - len()`, added proposed SNP-ALLOC-020 for equal event counts/different backing capacities, and synchronized the benchmark and Task Brief. Extended canonical pre-DTO allocation sentinel coverage through SNP-ALLOC-020. The 256 B/slot charge and accessor/canonicalization strategy remain proposed and unverified.
- Workstream §78 records the detailed source evidence and open questions. No source/tests/Cargo/runtime changes; no tests or proposed allocation fixtures executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; no implementation or merge.



## 2026-12-26 PV-47 source Vec spare-capacity inventory

- Extended the read-only allocation audit to every current source vector observed on snapshot capture. `HomeostasisEngine::new` retains a caller-supplied population Vec without shrinking it; `SlotAllocator` retains slot/free-list Vecs; `SparseGraph.pending` retains per-delivery-step event Vecs. Snapshot DTO copies coexist with those source buffers, so logical lengths alone do not describe the full encode working set.
- Generalized ADR-024 encode charge with two source spare-slot totals: 128 B/slot for allocator slot/free-list and M06 homeostasis population vectors; 256 B/slot for graph pending-event vectors and the M06 learning-event VecDeque. Only unused source capacity is charged here; live source/DTO records remain in the existing per-entry rows.
- Added proposed SNP-ALLOC-021 (homeostasis population capacity) and SNP-ALLOC-022 (allocator/free-list and multi-bucket pending-event capacities), advanced the canonical allocation sentinel through SNP-ALLOC-022, and synchronized benchmark/Task Brief/workstream.
- Workstream §79 records the source evidence. Charges and accessors/canonicalization remain unverified; no source/tests/Cargo/runtime changes and no proposed fixtures executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 2026-12-26 PV-47 allocator free-list restore scratch

- Source audit of `SlotAllocator::from_snapshot()` found a temporary `BTreeSet<u32>` named `seen`, populated once per free-list entry while decoded slot/free vectors remain live. The allocator-slot row already covers free-list vector storage, but did not explicitly cover this distinct validation set.
- Added decode/migration-only charge `128 × allocator_free_list_validation_entries`; encode does not build the set. Added SNP-ALLOC-023 and extended the pre-DTO allocation sentinel through SNP-ALLOC-023; synchronized ADR-024, benchmark and Task Brief. Workstream §80 records the evidence.
- 128 B/entry is a proposed policy rate, not a measured allocator size. No source/tests/Cargo/runtime changes and no fixtures executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 2026-12-26 PV-47 allocator charge partition clarification

- Clarified ADR-024's 128 B allocator-slot row to explicitly cover simultaneous caller-owned `SlotState`, `SlotSnapshot` DTO, restored `SlotState`, and worst-case free-list live entries in source and DTO vectors. Unused vector capacities remain separate encode spare-slot terms.
- Free-list live vector storage is not charged twice; the distinct `seen` BTreeSet validation nodes are charged separately at 128 B per free-list entry for decode/migration only. Workstream §81 records the ownership partition. Proposed charge remains unverified; no source/tests/Cargo/runtime changes.



## 2026-12-26 PV-47 allocator scratch peak correction

- Historical refinement of free-list validation lifetime: neuron and synapse `SlotAllocator::from_snapshot()` calls run sequentially and each local `seen` BTreeSet is dropped before the next call. The aggregate peak entry count is `max(neuron_free_list_count, synapse_free_list_count)`, not the sum. The former 128 B byte multiplier is superseded; current bytes use this count × measured `BTreeSet<u32>` node Layout within `decoded_btree_node_charge` (SNP-ALLOC-032).
- Corrected ADR-024 decode/migration formulas and SNP-ALLOC-023, synchronized benchmark/Task Brief, and recorded the lifetime correction in Workstream §82. The 128 B/entry rate remains proposed/unverified; no source/tests/Cargo/runtime changes and no fixture executed.



## 2026-12-26 PV-47 pending-event sort allocation audit

- Read-only `main` source inspection found stable `sort_by_key` on both snapshot capture (one flattened pending-event DTO vector) and restore (each delivery-step bucket). Rust 1.101.0's official slice documentation says stable `sort_by_key` may allocate auxiliary memory proportional to the input slice; the pending-event charge table did not separately identify this transient peak.
- Verified event IDs are allocated globally and monotonically by `SparseGraph::schedule_spike()` using checked arithmetic; restore rejects duplicate event IDs before grouping/sorting. Both persisted sort keys are therefore unique, so `sort_unstable_by_key` preserves exact canonical ordering while the standard library guarantees it is in-place and non-allocating.
- Updated ADR-024 §19 to require in-place unstable ordering or an equivalent verified allocation-free operation; added SNP-ALLOC-024 for exact order/serialized-byte equivalence and sort-specific allocation sentinels. Updated benchmark and Task Brief references through SNP-ALLOC-024; Workstream §83 records the source audit.
- This is documentation-only and remains proposed/unexecuted. Current `main` still has the stable sorts; no Rust source/tests/Cargo/runtime changes. No allocation fixture was run and no charge rate was independently measured. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; no implementation or merge.
- Reference: https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by_key (Rust std 1.101.0, 2026-12-22).



## 2026-12-26 PV-47 SnapshotStore migration source-buffer lifetime audit

- Read-only `main` inspection found `SnapshotStore::migrate_to_current()` retains both results of `inspect_slots()` (both slot byte Vecs and both decoded networks) and then clones the selected slot's full envelope into `source_bytes`. The codec also currently clones the borrowed input into `migrated_bytes`, before a next output envelope is produced.
- This exceeds the proposed migration lifetime of one original input buffer + current intermediate (zero on first edge) + next output and at most one decoded RestoredNetwork at a time. The Store-level clone is separate from the codec-level initial clone and must be eliminated, not hidden in a wider budget assumption.
- ADR-024 §19 now requires sequential slot validation/discard, bounded selection metadata only, one reread of the selected source slot, and a borrowed pass-through of that original buffer into codec migration. The selected slot remains unchanged; the next generation is published to the inactive slot.
- Added SNP-ALLOC-025 for full Store→Codec migration payload/state lifetime and both invalid-slot fallback controls. Updated Benchmark Spec and Task Brief; Workstream §84 records the exact source finding.
- Documentation-only and proposed/unexecuted. No source/tests/Cargo/runtime changes. Current `main` still retains both slot states and the Store-level clone. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; no implementation or merge.



## 2026-12-26 PV-47 envelope writer single-allocation boundary

- Read the current `BoundedVecWriter::new()` in `src/persistence/snapshot.rs`: it reserves only `min(max_payload_bytes, 64 KiB)` and expands during serialization. Even after removing the separate payload/envelope Vec pair, an expanding writer does not itself prove a single-allocation peak across reallocations.
- Tightened ADR-024 §19 and SNP-ALLOC-010 to require one final envelope Vec allocated once at checked capacity `HEADER_LEN + max_payload_bytes`, header reserved, JSON serialized into that same allocation, and no later growth/reallocation or second payload Vec. The encode formula already reserves one max-payload buffer; fixed reserve covers the header.
- Updated Benchmark Spec and Task Brief; Workstream §85 records the evidence. Current `main` remains unchanged and still has its 64 KiB initial writer buffer, growth, and separate final envelope allocation.
- Documentation-only, proposed/unexecuted. No source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



## 2026-12-26 PV-47 M06 event restore buffer-transfer clarification

- Read `LearningEventLog::from_snapshot()` and confirmed `snapshot.events.into()` invokes `From<Vec<T>> for VecDeque<T>`. The Rust standard library guarantees this conversion is O(1), does not reallocate the Vec buffer, and allocates no additional memory.
- Decode therefore transfers the DTO `Vec<LearningEvent>` backing allocation into the restored `VecDeque`; it does not retain a duplicate full-size event array. Clarified the M06 event row in ADR-024 §19. Encode still has simultaneous caller-owned VecDeque and copied DTO Vec storage; its live per-event and spare-capacity terms remain separate.
- Workstream §86 records this source/API lifetime check. This narrows the live-allocation model but does not validate the proposed 256 B/event rate or close PV-47/PV-50. No source/tests/Cargo/runtime changes and no fixture executed.
- Official reference: https://doc.rust-lang.org/std/collections/struct.VecDeque.html. Planning Gate remains BLOCKED; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN.

## 2026-12-26 PV-47 STDP restore validation scratch peak

- Read-only inspection of `main` source found that `StdpEngine::restore()` first holds the temporary `Vec<Synapse>` returned by `SparseGraph::all_synapses()` while collecting a live-ID `BTreeSet`; after the Vec is dropped, it retains that set while constructing a snapshot-ID set from validated STDP traces.
- These are two alternative peak phases, each at most 2 × live graph synapse count: Phase A is temporary Vec + live-ID set; Phase B is live-ID set + snapshot-ID set. Trace IDs reaching Phase B have already passed `graph.synapse(id)`, so the snapshot set cannot exceed the live set. Non-live/excess IDs reject before the set phases; uninitialized STDP creates neither set.
- Historical intermediate STDP scratch proposal: `stdp_restore_validation_scratch_entries` remains an entry count of 2 × graph synapse count only when STDP traces are initialized; the earlier 128 B byte multiplier is superseded. Current decode/migration bytes use this count × measured `BTreeSet<SynapseId>` node Layout within `decoded_btree_node_charge`; encode is unaffected. SNP-ALLOC-032 proves the upper bound on both supported CI targets.
- Added SNP-ALLOC-026 for both peaks, matching/missing/non-live/uninitialized trace controls, exact-budget admission and one-byte-under pre-DTO rejection. Updated the Canonical Fixtures, Benchmark Spec and Task Brief; Workstream §87 records the checkpoint and source evidence.
- A final ADR cleanup moved the pending-event sorting allocation explanation out of the middle of the §19 table so all charge rows render as one table, and removed a duplicated migration-lifetime sentence. Workstream §87 records this non-semantic document correction. The final Canonical Fixtures audit also reordered SNP-ALLOC-025/026 after SNP-ALLOC-024, leaving all 26 allocation fixture rows in exact ascending order with no duplicates.
- Documentation-only. No `src/`, `tests/`, Cargo or runtime changes; fixture not executed. After the ADR table-formatting correction and sequential Canonical Fixtures row reorder, the latest pre-Ledger-sync head was `1f1fd9ea8613d8b6cc7e6bb4cb09a1f28e9426df` (730 ahead / 0 behind). The exact-head Actions query returned no workflow runs at observation time; earlier green runs #1560/#1603 belong to predecessor `aab403a9a626b8718aeb541007d4d0358db07fd5` and do not validate this head. PR #73 remains OPEN / DRAFT / mergeable, not merged.
- PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No implementation branch or merge is authorized.

## 2026-12-27 PV-47 SnapshotStore save-path working-set lifetime

- Read-only current-`main` source audit of `SnapshotStore::save_internal()` found that it calls `inspect_slots()` and retains both old slot states. Each valid slot retains its complete envelope byte Vec and a decoded `RestoredNetwork`. Those allocations remain live while the Store encodes the caller's new graph and then decodes the returned envelope for output validation.
- This is an uncovered save-path peak distinct from slot recovery/migration: accepted save must inspect slots sequentially and retain bounded selection metadata only, dropping old slot bytes and restored networks before the new encode. Preserve newest-generation/invalid-slot/unsupported-version behavior and equal-generation byte-for-byte conflict semantics; use bounded streaming comparison when needed rather than retaining both files.
- During output validation, the caller-owned config/graph/LIF/M06 source still exists alongside the returned envelope and one decoded output state. ADR-024 §19 adds `store_save_validation_working_set_charge` with a separate `source_runtime_live_charge`, decoded-output charge, buffer and bounded metadata. The then-current source partition used spare-slot classes and an extra String-header term; that intermediate proposal is now superseded by ADR-024's exact top-level owner `size_of` layouts, unique Arc control blocks, B-tree node terms and complete Vec/VecDeque/String backing Layout bytes. The full source charge is still admitted before the first DTO clone and excludes DTO/output allocations.
- Added SNP-ALLOC-027 for `save()` and `save_with_plasticity()`, valid/fallback/equal-generation slot combinations, slot discard timing, large source graph + M06 state and output-validation overlap. Updated ADR-024, Canonical Fixtures, Benchmark Spec and Task Brief; Workstream §88 records the source finding.
- Scope is documentation-only; no `src/`, `tests/`, Cargo or runtime changes; SNP-ALLOC-027 is proposed and unexecuted. The source-runtime charge rates remain unmeasured/unverified. Pre-slice PR #73 head `ce0efe9bc6ffdc7ca86d76def7a57e125716d75b` had Rust CI #1572 and Documentation CI #1615 SUCCESS; subsequent exact-head CI must be refreshed after checkpoint commits.
- PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No M07 implementation or merge is authorized.



## 2026-12-27 PV-47 source-runtime census and fixed-cost audit

- Read-only `main` source audit expanded the Store-save source-runtime inventory. `SparseGraph` owns six outer BTreeMaps, neuron adjacency roots, synapse records plus edge-index and two adjacency memberships, pending-event records and delivery-step buckets, and both allocators' `slots`/`free` vectors. The existing snapshot count tuple does not expose pending bucket count or the complete source-only graph index census.
- M06 source owners include STDP trace map entries, scalar-only Hebbian engine state, Homeostasis population Vec and spike-count BTreeMap entries, and the learning-event VecDeque. Caller LIF models are also retained in a BTreeMap. Fixed graph/coordinator/engine/container headers and unique shared Arc control blocks require a separate fixed source charge.
- `CoreConfig::new` preserves the caller-provided String capacity, while its public accessor exposes only `&str`; source admission must account for actual String capacity. Historical checkpoint only: earlier source spare-slot classes were expanded to 128/256/512 B for allocator/Homeostasis, pending/event-log/evidence and audit FIFO. That intermediate policy has since been superseded by the full actual Vec/VecDeque backing Layout term in ADR-024 §19.
- Historical encode formula at this checkpoint used `dto_string_utf8_bytes + 64 × dto_string_count` and source 128/256/512 B spare-slot classes. The current authoritative formula uses `dto_string_buffer_bytes` and the exact source owner/tree/full-backing-buffer partition in ADR-024 §19.
- Added SNP-ALLOC-028 for the full source census, fixed headers/Arc ownership, derived graph indexes and buckets, allocator and M06/M07 live entries, String capacity variation, all spare-capacity classes, and exact-budget/pre-DTO rejection on both Store save APIs. Updated ADR-024, Canonical Fixtures, Benchmark Spec, Task Brief and Workstream §89.
- Scope: documentation/planning only. No source, tests, Cargo or runtime implementation changed. SNP-ALLOC-028 is proposed and unexecuted; source fixed costs and per-entry rates remain unassigned/unverified. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No M07 implementation or merge is authorized.


## 2026-12-27 PV-50 SnapshotCodec preflight source audit

- Current `SnapshotLimits` has the 512 MiB payload cap and existing per-array limits, but no aggregate `max_snapshot_working_set_bytes` field for ADR-024's proposed 1 GiB budget.
- Existing preflight visitors call `map.next_key::<String>()` and skip unknown keys through `IgnoredAny`. Typed v1/v2/v3 DTOs deny unknown fields only after preflight. The scanner currently counts known graph/allocator/LIF/M06 arrays, with no M07 nested evidence/region/budget/retention/cooldown/audit path and no decoded UTF-8 String bytes/count census. It does not compute the checked-u128 aggregate budget or proposed deterministic error precedence.
- Current encode checks graph counts, materializes `graph.snapshot()`, then checks the LIF model count; it materializes LIF DTOs before snapshotting optional M06 state. This does not admit all graph/LIF/M06/M07 families before the first DTO clone.
- ADR-024 §19 now records these current-main gaps. Added SNP-ALLOC-029 for all v4 collection counts, nested evidence, bounded unknown-key/String scanning, escaped/multibyte tokens, deterministic precedence under key-order changes, aggregate exact-boundary checks and pre-DTO allocation sentinels. Updated Canonical Fixtures, Benchmark Spec, Task Brief and Workstream §90.
- Scope: source audit and planning documentation only. No source/tests/Cargo/runtime changes. SNP-ALLOC-029 is proposed and unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No M07 implementation or merge is authorized.


## 2026-12-27 PV-47 exact equal-generation byte identity

- Current `SnapshotStore::select_active()` compares complete envelope byte vectors when both valid slots have equal generations. Exact byte identity selects slot A; unequal bytes return `ConflictingGeneration`.
- A digest match alone cannot preserve this exact rule. ADR-024 now allows a digest only as a fast mismatch prefilter; equal digests must trigger a full bounded streaming byte comparison, and forced digest-match/unequal-byte behavior is added to SNP-ALLOC-027 and Benchmark Spec.
- Documentation-only preservation of current behavior. No runtime or test code changed; fixture proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No M07 implementation or merge is authorized.


## 2026-12-27 PV-47/PV-50 all-schema single-buffer writer requirement

- Current `src/persistence/snapshot.rs` has two-buffer allocation on every existing envelope writer family: the public legacy v1 writer serializes to `BoundedVecWriter`'s payload Vec then allocates a final envelope; v2 migration and current v3 writers use `encode_envelope()` with the same payload-plus-envelope peak.
- The aggregate working-set contract must not apply only to future v4. ADR-024 now requires one reserved-header final-envelope Vec for v1, v2 migration intermediate, v3 compatibility and v4 writers, with pre-DTO admission at each applicable entry point. The single-buffer refactor must preserve frozen v1/v2/v3 bytes, field order and digests exactly.
- Added SNP-ALLOC-030 and Benchmark Spec coverage for all schema writers, one-buffer allocation/no reallocation, exact-budget/pre-DTO rejection and legacy byte-golden compatibility. Updated ADR-024, Task Brief and Workstream §92.
- Documentation-only planning. No runtime or test code changed; SNP-ALLOC-030 is proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED. No M07 implementation or merge is authorized.


## 2026-12-27 PV-47 actual Vec capacity accounting

- Rust std documents that `Vec::with_capacity(n)` supplies at least n elements; its reported capacity can be greater. The one-buffer contract must not assume requested and actual capacity are interchangeable.
- ADR-024 now requires the final envelope buffer's actual `Vec::capacity()` to equal its policy-charged length or to charge the measured excess before DTO construction. Each DTO-owned Vec must have `capacity() == len()` or have a separate pre-admitted spare-capacity term; caller source spare terms do not cover DTO vectors. See official Rust std [`Vec::with_capacity`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity).
- Extended SNP-ALLOC-030/Benchmark Spec for actual envelope/DTO Vec capacity recording. Documentation only; no runtime/test code changed; fixture proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 dynamic String map-key census

- The reviewed v4 schema lists `RegionMap = BTreeMap<NeuronId, RegionId>` and two region-budget `BTreeMap<RegionId, usize>` fields. ADR §18 reuses the existing `crate::domain::RegionId(u32)` from `src/domain/activation.rs`; current main does not derive serde traits for that type, so implementation must add transparent `Serialize`/`Deserialize`. After that prerequisite, budget-map keys are numeric newtypes and are not retained Strings; the preflight scanner must validate them numerically without owned String allocation. RegionMap is persisted as a `Vec<RegionMapEntrySnapshot>` containing nested NeuronId struct values, not as a JSON object keyed by NeuronId. Only future dynamic map keys whose DTO representation retains an owned String add decoded UTF-8 bytes and a 64 B header; fixed DTO field names are not retained Strings.
- ADR-024 and SNP-ALLOC-029 now distinguish RegionId(u32) numeric budget-map keys from retained String values/future String-backed dynamic keys; Benchmark Spec, Task Brief and Workstream §94 synchronized. The RegionId numeric representation is already specified in ADR §18.
- Documentation only, no implementation or tests changed; SNP-ALLOC-029 is proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 RegionMap JSON wire-shape correction

- `NeuronId` in current `src/domain/graph.rs` derives Serialize as a two-field struct; `Cargo.lock` pins serde_json 1.0.157. serde_json's map-key serializer cannot serialize struct keys, so directly serializing `BTreeMap<NeuronId, RegionId>` fails with `key must be a string`. Numeric/newtype scalar map keys are supported.
- ADR-024 now preserves `RegionMap = BTreeMap<NeuronId, RegionId>` as the runtime engine type but serializes the v4 `region_map` field as a sorted `Vec<RegionMapEntrySnapshot>`; it validates ordering, uniqueness and live-ID completeness before rebuilding the map. Numeric RegionId(u32) budget-map objects remain valid JSON object maps once transparent serde derives are added to the existing domain type; they are not currently serializable through serde in main. The M07 region-entry charge row is now required to cover both wire Vec entry and restored BTreeMap node during decode/restore overlap.
- Added SNP-ALLOC-031 and aligned Benchmark Spec / SP-059. It pins the direct-map failure control, canonical entry-array encoding, and numeric budget-key round-trip. This is a schema/docs correction; no code/tests/Cargo changed; fixture proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 RegionId numeric-key deserialization audit

- serde_json 1.0.157's `MapKey` deserializer implements `deserialize_u32` for numeric JSON object keys and delegates `deserialize_newtype_struct` to the wrapped value visitor. With transparent serde derives on the existing `domain::RegionId(u32)`, region-budget map keys can round-trip as numeric keys without a retained String allocation.
- ADR-024 §18 and SNP-ALLOC-031 now require both transparent Serialize/Deserialize derives, canonical decimal key encoding, u32 parsing, invalid/out-of-range rejection and map round-trip. Versioned 1.0.157 serializer/deserializer source links are recorded in ADR.
- Current main still lacks RegionId serde derives; this is a future prerequisite, not an implemented feature. Documentation only, no code/tests/Cargo changes; SNP-ALLOC-031 proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47 BTreeMap/BTreeSet node allocation visibility

- The source runtime uses BTreeMap/BTreeSet in graph indexes and per-neuron adjacency, LIF model storage, M06 STDP/Homeostasis state, and planned M07 maps. These standard collections expose `len()` but no retained-capacity accessor; source counts alone cannot establish live tree-node allocation bytes.
- Extended SNP-ALLOC-028 to capture per-family live requested allocation bytes and peak outstanding bytes from a test allocation recorder (alloc/realloc/dealloc Layout sizes), across identical key sets built with ascending/descending/deterministic-permuted insertion, deletion/reinsertion churn, and node split/merge boundary cardinalities.
- Source fixed/per-entry rates must cover the maximum measured bytes for every supported target/toolchain; RSS-only measurements are insufficient. If an upper bound cannot be demonstrated for the supported standard-library implementation, use a custom deterministic capacity-observable collection/arena or keep PV-47 OPEN. No per-entry rate is assigned by this audit.
- ADR-024, Canonical Fixtures and Benchmark Spec updated. Documentation only, no runtime/tests/Cargo changed; SNP-ALLOC-028 proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 duplicate RegionId budget-key guard

- Serde's default BTreeMap visitor inserts decoded pairs; duplicate keys are last-value-wins and silently replace the earlier value (Serde issue [#2897](https://github.com/serde-rs/serde/issues/2897)). This can collapse repeated numeric RegionId members after preflight has counted them.
- ADR-024 and SNP-ALLOC-031 now require the two budget-map JSON objects to use strictly ascending numeric RegionId keys. Preflight parses each u32 key and checks it against the previous key, rejecting duplicates/descending order in constant scratch before typed map allocation. This matches BTreeMap serialization and keeps root/DTO field ordering independently flexible.
- SNP-ALLOC-031 adds duplicate, descending, leading-zero, escaped-digit, non-numeric and out-of-range controls. Documentation only, no runtime/tests/Cargo changes; fixture proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 canonical numeric RegionId key tokens

- The two budget-map JSON objects require unescaped canonical ASCII decimal u32 key tokens (`0` or nonzero-leading digits, no leading zero), checked u32 range, and strictly ascending numeric order. This matches BTreeMap serialization after transparent serde derives on the existing RegionId type.
- Preflight retains only the previous numeric key and rejects escaped/leading-zero/overflow/duplicate/descending forms before typed map construction, preventing Serde's default last-value-wins duplicate behavior without a temporary set.
- ADR-024, SNP-ALLOC-031 and Benchmark Spec updated. Documentation only; no source/tests/Cargo changed; fixture proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47 type-aware BTreeMap/BTreeSet node charge

- ADR-024 §18 now fixes concrete M07 tree key/value types: CandidateMap `(NeuronId,NeuronId) -> CandidateState`, RetentionMap `SynapseId -> RetentionState`, CooldownMap `(NeuronId,NeuronId) -> SimStep`, RegionMap `NeuronId -> RegionId`, and two RegionId budget maps. The graph/LIF/M06 families and their key/value types are enumerated in §19.
- The generic 128 B per allocator/STDP scratch-entry byte multiplier has been removed. Entry counts remain (`max(neuron_free_count,synapse_free_count)` for sequential allocator validation; `2S` for the two simultaneous STDP BTreeSet<SynapseId> validation sets), but their bytes are now charged through `decoded_btree_node_charge` using their concrete measured node Layouts. The per-entry table excludes all BTree node bytes; node families are charged separately as source/dto/decoded trees, avoiding both undercounting and double counting.
- The pinned Rust 1.100.1 standard B-tree has B=6, node capacity 11, split minimum 5, LeafNode K/V arrays and 12 InternalNode child pointers. Each stable node holds at least one key, so node_count <= entry_count; per concrete K/V family, `entry_count × max(leaf/internal requested Layout)` is a conservative bound. Rust CI supports x86_64 Linux and x86_64 Windows; policy uses maximum measured Layout across both.
- Added SNP-ALLOC-032 to use a test-only per-thread allocation recorder, force leaf and internal nodes (>=12 entries), measure Layout size/alignment on both CI targets for every tree family, and test ascending/descending/permuted insertion, delete/reinsert and split/merge boundaries. It also pins tree instance multiplicity across source, DTO clones, decode/runtime ownership, and derives pending delivery bucket count B from canonical pending-event transitions.
- Updated ADR-024, Canonical Fixtures (SNP-ALLOC-023/026 updated, 032 added), Benchmark Spec, Task Brief and Workstream §100. The older SNP-ALLOC-001..003 pure-helper byte totals and historical 128 B scratch notes are now historical only; they must be recalculated using the current charge partition before PV-47 closure.
- Scope remains documentation/planning only. No `src/`, tests, Cargo or runtime changes; SNP-ALLOC-032 is proposed/unexecuted and exact Layout integers remain test outputs. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## 2026-12-27 PV-47 decode scratch and pending bucket capacity

- Current `StdpEngine::restore()` calls `graph.all_synapses()` and clones S live Synapse records into a temporary Vec while constructing the live-ID BTreeSet. This is a non-tree allocation outside the node charge. ADR-024 now requires a crate-internal borrowed `SparseGraph::synapse_ids()` iterator and requires STDP restore to use it, leaving Phase A with the live-ID set only and Phase B with the two sets (2S maximum) without the cloned Vec.
- Historical checkpoint (superseded): the first pending-bucket draft named a generic `decoded_pending_vec_spare_slots_256` charge. The current ADR-024 formula uses `decoded_pending_vec_spare_bytes`, the exact requested Layout excess for each grouped bucket Vec, or a deterministic pre-admitted upper bound; no fixed 256 B per-slot policy remains.
- Added SNP-ALLOC-033 for exact pending bucket capacity/lifetime and updated SNP-ALLOC-026 for the no-clone STDP iterator. No code/tests/Cargo changed; fixtures proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47 decode scratch and pending Vec capacity closure requirements

- ADR-024 now requires a borrowed, allocation-free `SparseGraph::synapse_ids()` iterator for `StdpEngine::restore()`; current `graph.all_synapses()` clones an S-entry Vec alongside the live-ID BTreeSet. The future restore path must not allocate that Vec. Phase A then holds one ID set and Phase B two ID sets (2S maximum); their bytes use `decoded_btree_node_charge` via the concrete BTreeSet<SynapseId> Layout.
- Current graph restore groups the flat pending event DTO Vec into per-delivery-step Vec buckets. Those newly created Vecs can have unused capacity; SNP-ALLOC-033 requires per-bucket exact group count and `capacity()==len()` on both CI targets. If not exact, the `decoded_pending_vec_spare_bytes` term must be added to decode/migration/Store-save validation as the exact requested Layout excess; do not use a fixed 256 B per-spare-slot rate.
- Synced ADR-024, Canonical Fixtures (SNP-ALLOC-026 and new SNP-ALLOC-033), Benchmark Spec, Task Brief and Workstream §101. Final allocation fixture set is 001–033, contiguous. No source/tests/Cargo changes; SNP-ALLOC-026/032/033 remain proposed/unexecuted. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47 B-tree inline key/value charge ownership

- The measured BTreeMap/BTreeSet node Layout includes all inline K/V bytes and any descriptors embedded in the map value (e.g. outgoing/incoming root BTreeSet descriptors). These bytes are charged only through source/dto/decoded B-tree node terms, never duplicated in per-entry `charge_i`, `source_runtime_charge_i` or fixed source-header charge.
- Per-entry rows now cover DTO/vector backing records and non-tree buffers; tree node charges own inline K/V fields. Nested BTreeSet nodes and candidate evidence Vec buffers are independent allocations and remain separate terms. SNP-ALLOC-032 records exact production K/V Layouts.
- Updated ADR-024, Canonical Fixtures, Benchmark Spec, Task Brief and Workstream §102. Documentation only; no code/tests/Cargo changes; SNP-ALLOC-032 proposed/unexecuted; Planning Gate remains BLOCKED.


## 2026-12-27 PV-47 audit FIFO zero-copy restore

- The proposed snapshot audit field is `Vec<StructuralEvent>` and runtime is `VecDeque<StructuralEvent>`. Rust 1.100.1 guarantees `VecDeque::from(Vec<T>)` O(1), with no reallocation/additional allocation. ADR-024 now requires that direct buffer transfer and forbids element-wise reconstruction into a second deque. Pinned source: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/collections/vec_deque/mod.rs#L4054-L4075.
- Restore must not reserve the full configured audit FIFO ceiling; empty state remains allocation-free. DTO Vec must obey the exact-capacity rule and caller-owned VecDeque backing allocation is charged in full through `source_runtime_vec_buffer_bytes`. Added SNP-ALLOC-034 to test pointer/capacity identity, zero allocator calls and event fidelity.
- Documentation only; no runtime/test/Cargo changes. SNP-ALLOC-034 is proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47 exact source owner and backing-allocation census

- Concrete source structs were inspected. `SparseGraph` includes both SlotAllocator objects, six graph map headers, two Arc handles and scalar fields; `PlasticityCoordinator` includes optional M06 engines plus LearningEventLog/VecDeque descriptors; `CoreConfig` includes its String descriptor. The caller LIF-model BTreeMap header and optional M07 engine are separate top-level owners. Previous piecemeal fixed charges listed some of these nested fields twice.
- ADR-024 now defines `source_runtime_fixed_charge` as the cross-target maximum `size_of::<T>()` sum for distinct top-level owners only, plus unique Arc control-block Layout bytes deduplicated by `Arc::ptr_eq` / stable `Arc::as_ptr` identity. It does not add nested engine, allocator, map, Vec/VecDeque, String or Arc handle descriptors a second time. Source tree nodes stay in `source_btree_node_charge`.
- Source Vec/VecDeque buffers are now charged by complete actual requested Layout bytes (including all retained capacity) rather than 128/256/512 B per spare slot. Source String buffers are charged by actual backing capacity; descriptors are already in their owner/node layout and no extra per-string 64 B header is charged. DTO/decoded String buffers are separately byte-counted, and SNP-ALLOC-035 must prove capacity equals decoded UTF-8 length or define a pre-admitted upper bound.
- Added SNP-ALLOC-035 for owner size/dedup, Arc pointer identity, all source buffer Layouts, CoreConfig excess String capacity, DTO/decode String exact capacity and pre-DTO Store-save admission. This supersedes the earlier spare-slot/string-header policy, which remains only in historical checkpoints. Documentation-only; no source/tests/Cargo changes. SNP-ALLOC-028/032/035 remain proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED; SP-001..144 PROVISIONAL; Planning Gate BLOCKED.


## 2026-12-27 PV-47 decoded DTO Vec and pending bucket spare bytes

- The decode lifetime contains two distinct Vec slack candidates: the typed DTO arrays (including nested candidate evidence) and the per-delivery-step event bucket Vecs reconstructed by SparseGraph. ADR-024 formulas now add `decoded_dto_vec_spare_bytes` and `decoded_pending_vec_spare_bytes` separately to decode/migration/Store-save validation. Both are checked sums of exact requested Layout excess beyond `len`, or proven pre-admitted upper bounds; no generic 256 B/spare slot guess remains.
- Encode-side DTO spare capacity is `dto_vec_spare_bytes` under SNP-ALLOC-030. Full Store-save pre-admission is now `max(store_save_encode_working_set_charge, store_save_validation_working_set_charge)` before any DTO clone. Recovery inherits decode terms; migration includes both decoded spare terms.
- SNP-ALLOC-033 was rewritten with exact byte excess for pending bucket Vecs. Added SNP-ALLOC-036 to inventory all typed DTO Vec arrays across v1/v2/v3/v4, nested evidence, direct decode, migration, recovery and save-output validation. Canonical fixture IDs now cover 001–036 continuously. Documentation only; no source/tests/Cargo changes; fixtures unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47 all-schema typed DTO Vec spare-byte accounting

- Decode may retain unused backing capacity in any serde-created typed DTO Vec, including nested M07 evidence arrays, while runtime graph/M06/M07 collections are built. This is distinct from pending-event bucket Vecs reconstructed during graph restore. ADR-024 now includes `decoded_dto_vec_spare_bytes` and `decoded_pending_vec_spare_bytes` separately in decode/migration/Store-save validation; each is the checked sum of actual requested Layout excess beyond live length, or a deterministic upper bound pre-admitted before typed allocation. No guessed per-spare-slot constants remain.
- Encode has the parallel `dto_vec_spare_bytes` term under SNP-ALLOC-030. Store-save admission is the maximum of encode and output-validation peaks, pre-admitted before the first DTO clone. SnapshotStore recovery inherits decode terms; each migration edge inherits both decoded Vec spare terms.
- Added SNP-ALLOC-036 for all typed DTO Vec families across v1/v2/v3/v4, direct decode, nested evidence, migration, recovery and Store-save output validation; SNP-ALLOC-033 now uses actual `decoded_pending_vec_spare_bytes`. Fixture IDs 001–036 are continuous. Documentation only; no source/tests/Cargo changes; SNP-ALLOC-030/033/036 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## 2026-12-27 PV-50 deterministic typed DTO Vec spare preflight

- Source audit of Cargo.lock and pinned upstream code shows Serde 1.0.230 `VecVisitor` uses `SeqAccess::size_hint()`; serde_json 1.0.157 streaming SeqAccess inherits the default `None`; `cautious(None)` yields zero initial capacity. Rust 1.100.1 RawVec growth starts at 8 elements for size-1 types, 4 for sizes 2..=1024, 1 for larger types, then doubles at each growth. Empty Vecs allocate no backing; zero-sized Vecs may report `capacity() == usize::MAX` but have no backing allocation and contribute zero bytes.
- ADR-024 now defines `decoded_dto_vec_spare_bytes` as the exact preflight sum of `Layout::array::<T>(growth_capacity(n)).size() - Layout::array::<T>(n).size()` for each schema Vec, using cross-target maximum values. SNP-ALLOC-036 tests every concrete array type at each m·2^k boundary and verifies observed capacities on both CI targets; this makes decoded DTO capacity charge computable before typed allocation, rather than measuring after allocation.
- Pinned references to Serde 1.0.230, serde_json 1.0.157 and Rust 1.100.1 are in ADR-024 and Benchmark Spec. A dependency/toolchain upgrade invalidates the formula pending revalidation. No code/tests/Cargo changed; SNP-ALLOC-036 remains proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 production from_slice capacity contract

- The pre-admitted `decoded_dto_vec_spare_bytes` formula is valid only for production streaming `serde_json::from_slice` on bounded payload bytes: serde_json 1.0.157 streaming SeqAccess returns the Serde default no-size-hint, Serde 1.0.230 VecVisitor therefore starts at zero, and pinned Rust 1.100.1 RawVec performs the 8/4/1 initial capacity then doubling growth. This makes capacity derivable from preflight array count and target-specific element Layout before typed allocation.
- `serde_json::Value` followed by `from_value` may expose an exact size hint and change Vec preallocation; it is included only as a negative/control path in SNP-ALLOC-036. Production v1/v2/v3/v4 decoder/migration must retain `from_slice` or define a replacement preflight formula. Updated Task Brief and Workstream §108 to match ADR-024, Canonical Fixtures and Benchmark Spec.
- Documentation only; no source/tests/Cargo changes. SNP-ALLOC-036 remains proposed/unexecuted; PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 PV-50 serde_json escaped-string scratch working-set term

- Source review found `serde_json::Deserializer` owns one reusable `scratch: Vec<u8>` for escaped strings/keys. Unescaped strings use a borrowed path; escaped tokens append decoded bytes. Scratch len is cleared between tokens, but the backing allocation retains maximum capacity until deserializer drop, overlapping DTO String buffers created earlier in the payload.
- ADR-024 now charges `decoded_json_scratch_buffer_bytes` in decode/migration/Store-save validation. Preflight records maximum decoded UTF-8 length D of escaped string tokens; because scratch is Vec<u8>, first capacity minimum is 8 and growth doubles, so charge zero if none escaped or `max(8,2×D)` otherwise. This is distinct from owned String backing buffers.
- Added SNP-ALLOC-037 to pin escaped/unescaped, Unicode/surrogate, field-key, repeated-token, long-then-short and String/scratch overlap behavior. `Value/from_value` remains only a control; production uses `from_slice`. No code/tests/Cargo changes; SNP-ALLOC-037 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 PV-47/PV-50 current snapshot source recheck

- Re-fetched current `main` source blobs: `src/persistence/snapshot.rs` `ddff6fe071c2b82571b336d71a49d03fafe354a3`; `src/graph/sparse.rs` `7779159baebb9fcb584fa1935909233656673736`; `src/graph/ids.rs` `ce041e2d3d68c35a22ba80b4c489b6a9382ccb51`.
- Confirmed current `SnapshotCodec::encode_with_limits` still constructs graph/LIF DTOs and owned model strings before serialization, with no aggregate working-set budget field or complete pre-clone admission. Current graph snapshot still uses iterator-collected DTO Vecs, `Vec::with_capacity(pending_event_count())`, and stable pending-event sort; actual capacities and sort scratch remain unproven. Current restore still builds graph indexes, pending buckets, event-ID and allocator validation trees while DTO records are live; `all_synapses()` still clones an S-entry Vec and the borrowed STDP ID iterator is not present in the audited graph API.
- Workstream §110 records the exact source-lifetime findings. This is confirmation of existing PV-47/PV-50 blockers, not a new implementation regression. No Rust source/tests/Cargo changes. Latest PR #73 remains a draft and unmerged; latest exact-head CI must be rechecked after this documentation commit.


## 2026-12-27 PV-47 encode admission-order finding

- Current `SnapshotCodec::encode_with_limits` and `encode_current_with_plasticity_and_limits` both materialize `graph.snapshot()` before checking `lif_neurons.len() <= limits.max_lif_models`. Thus a known hard-ceiling violation can allocate graph DTO vectors/allocator snapshots before rejection. Move every independent count/owner check ahead of the first DTO clone, then perform complete aggregate admission before cloning.
- The legacy v1 writer also retains a serialized payload Vec while allocating/copying into a second envelope Vec, contrary to ADR-024/SNP-ALLOC-030's one-final-buffer target. No source change made while Planning Gate is blocked. Workstream §111 records the exact call-order evidence. PV-47 remains OPEN; no source/tests/Cargo changes.


## 2026-12-27 PV-47/PV-50 migration and recovery lifetime audit

- Re-fetched current `main` `snapshot.rs` / `store.rs` and traced the actual Store→Codec calls. `SnapshotCodec::migrate_to_current()` performs an initial decode, clones the borrowed input into `migrated_bytes`, then decodes each edge input. The v1→v2 helper independently decodes that same input and validates its output by decoding it again while the outer edge-local decoded network remains in scope; the peak at that point can contain three decoded RestoredNetwork states. The following v2→v3 edge also validates its decoded output before its input network leaves scope. A v1→v3 path makes six full decode calls, not one per edge.
- Current `SnapshotStore::inspect_slots()` retains both valid slots' envelope buffers and decoded networks together. `load()` selects/takes the winning network but the other valid slot remains retained until function exit, contrary to the ADR's sequential one-slot recovery formula. Store migration retains both inspected slot states, clones the selected `active.bytes` into `source_bytes`, then the codec makes another initial full-envelope intermediate clone. The live buffer/state peak therefore exceeds the proposed borrowed-original + current-intermediate + next-output / one-decoded-state model.
- ADR-024 §19 and existing SNP-ALLOC-025 / SNP-ALLOC-036 already specify the required sequential slot inspection, selected-slot reread without cloning, one decoded state per migration edge and exact buffer lifetime instrumentation. This entry records current-source non-conformance; it does not change the proposed policy or claim fixture execution. Required fixes remain blocked pending Planning Gate acceptance.
- Documentation-only audit. No source/tests/Cargo changes; SNP-ALLOC-025/036 remain proposed and unexecuted; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## 2026-12-27 Store migration final-validation lifetime

- Current-main `SnapshotStore::migrate_to_current()` performs a separate `decode_with_limits(&bytes)` after the Codec migration returns and after the Store patches the generation/header. This final decode is necessary to validate the exact bytes about to be committed; it is not the Codec's per-edge output validation.
- With two valid slots and a v1→v3 migration, current observed full decode calls total up to nine: two slot-inspection decodes + six Codec migration decodes + one post-generation-patch Store validation decode. At the last decode, both inspected slot states, their bytes/networks, the Store's cloned source envelope and final migrated bytes remain in scope; the decode creates another restored output network.
- Workstream §113 extends the existing proposed SNP-ALLOC-025 timeline to include generation patch, final validation, hashing and write boundary. The optimization must preserve validation of the post-patch envelope while dropping old slot decoded states and redundant source copies before that final decode. No fixture execution is claimed.
- Documentation-only audit; no source/tests/Cargo/fixture-ID changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## 2026-12-27 Store migration operation-level budget reconciliation

- Audit found ADR-024 §19 defined per-edge codec migration and sequential recovery charges but omitted an explicit Store-operation maximum for the generation-patched final-output decode and source/output hashing phase.
- Added Store migration hash, final-validation and overall max-phase charges to ADR-024 §19. Proposed sequencing hashes the source while available, releases its buffer, then validates the exact generation-patched output; if both payloads overlap during final validation, both must be charged.
- Workstream §114 records the source evidence and extends proposed/unexecuted SNP-ALLOC-025 instrumentation to cover exact byte ownership and pre-work admission.
- Documentation-only; no source/tests/Cargo/fixture-ID changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## 2026-12-27 Store slot-read allocation capacity reconciliation

- Current `inspect_slot()` uses `Vec::with_capacity(metadata.len())` (bounded by max envelope + 1) followed by `read_to_end`; actual capacity may exceed the requested length and a metadata/read race may trigger growth. Logical payload-byte terms did not explicitly include this read-buffer spare allocation.
- ADR-024 now charges actual post-read capacity-minus-length for sequential slot inspections and the selected migration reread. SNP-ALLOC-025/027 now require read-buffer Layout/capacity and growth instrumentation.
- Workstream §115 records the source evidence. Documentation-only; no source/tests/Cargo/fixture-ID changes. Gate remains BLOCKED.


## 2026-12-27 Store slot-selection and read-race peak reconciliation

- The §115 capacity-minus-length term was insufficient when a file grows after metadata inspection: `inspect_slot()` reads at most `max_envelope_bytes + 1`, then rejects the over-limit buffer before SnapshotCodec decode. That rejected path has no decode payload term, so the complete actual read Vec Layout plus bounded read/error scratch must be charged.
- Store save and migration operation maxima also need the sequential slot-selection peak as an independent phase, not only spare-byte additions in later encode/validation formulas. ADR-024 now defines the full read-buffer charge, over-limit rejection charge and slot-selection maximum, and includes that phase in recovery/save/migration formulas.
- Audited and documented current fail-closed unsupported-version precedence: any unsupported slot errors before valid-slot fallback; A is checked before B. Ordinary Invalid slots still permit fallback; equal-generation valid slots require complete byte identity. SNP-ALLOC-027 now pins these cases and the metadata/read race rejection path.
- Workstream §116 records the evidence. Documentation-only; fixture remains proposed/unexecuted; no source/tests/Cargo/fixture-ID changes. Planning Gate remains BLOCKED.


## 2026-12-27 Store slot no-follow open audit

- Current `inspect_slot()` checks `symlink_metadata(path)` and then calls `File::open(path)`. The path can be replaced between those operations; default open follows a final-component symlink, so the earlier check does not bind the non-symlink decision to the file handle read.
- Verified the pinned Rust 1.100.1 platform APIs and Microsoft behavior. ADR-024 now requires Linux/Unix `O_NOFOLLOW` or Windows `FILE_FLAG_OPEN_REPARSE_POINT` with post-open handle-metadata rejection of reparse points, and authoritative file-type/length checks from that same handle before bounded read.
- Added proposed SNP-ALLOC-038 for deterministic path replacement, sentinel-target non-read, pre-existing symlink/reparse point, regular-file replacement and post-open replacement controls on both supported CI targets.
- Workstream §117 records evidence. Documentation-only; no source/tests/Cargo changes. Fixture remains proposed/unexecuted; Planning Gate remains BLOCKED.


## 2026-12-27 Store lock identity and stale-temp cleanup namespace audit

- Current-main audit found `acquire_lock()` opens the lock path with ordinary `create(true)` semantics and no no-follow/handle-type validation. A symlink/reparse point can redirect the open; replacing/unlinking the lock path while an existing handle is locked can let another process lock a different file object, defeating mutual exclusion.
- `SnapshotStore::open()` canonicalizes the directory path but does not pin the directory object. The documented “application-controlled” precondition must mean a private, stable namespace not mutable by untrusted concurrent actors. The lock file must be persistent and never removed/replaced while any store instance may be active. Hostile namespace mutation requires directory-handle-relative operations or fail-closed behavior.
- `cleanup_stale_temps()` uses `symlink_metadata` then `remove_file`; a replacement entry can be unlinked between check and use. The final symlink itself is unlinked rather than followed to its target, but a replacement regular entry can still be removed. Cleanup is restricted to the reserved temp prefix/suffix and regular non-symlink entries.
- ADR-024 now records the lock identity, stable directory trust boundary, cleanup race and platform no-follow/handle validation requirements. Workstream §118 adds proposed SNP-ALLOC-039 for symlink/reparse lock rejection, cross-process lock identity, lock-path replacement, cleanup replacement, symlink-target sentinel and unrelated-entry controls on Linux/Windows.
- Documentation only; no source/tests/Cargo changes. SNP-ALLOC-039 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## 2026-12-27 Store atomic replacement and durability audit

- Linux `replace_slot()` uses same-directory `fs::rename`, then syncs the parent directory. Linux rename is atomic and replaces the destination symlink entry itself rather than following its target. Parent-directory sync is required separately from file sync for durable directory-entry publication. The existing post-rename error path correctly represents publication with uncertain durability.
- Windows closes the temporary handle before direct `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)`. The Microsoft contract distinguishes its WRITE_THROUGH behavior from Linux's explicit file-plus-directory fsync; ADR-024 now prevents treating these confirmations as identical. Destination reparse-point behavior needs a sentinel test because MoveFileExW docs do not fully specify it. Windows default MAX_PATH behavior must be explicit at Store open.
- Added proposed SNP-ALLOC-040 covering atomic visibility, symlink/reparse target safety, sync ordering, post-publish uncertainty, pre-publish failure preservation, long-path policy and prohibition of cross-volume copy/delete fallback.
- Documentation only; no source/tests/Cargo changes. SNP-ALLOC-040 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.



## 2026-12-27 Store OS-lock cooperation boundary audit

- Confirmed current acquire_lock() uses shared locks for load and exclusive locks for save/migration, while SnapshotLock::drop() explicitly unlocks. Rust's File lock contract allows advisory or mandatory locks and platform-specific interaction with ordinary reads/writes; Store locks therefore coordinate cooperating clients but are not a portable access-control barrier against arbitrary external file mutation.
- ADR-024 §20 now limits the concurrency guarantee to participants using the same stable lock-file object and protocol inside the private application-controlled directory. External non-cooperating slot mutation is outside the supported model unless a separate detection/identity design is accepted.
- Workstream §120 records the source and official Rust API contract. Proposed SNP-ALLOC-041 tests cooperating process contention and records non-cooperating direct-write behavior without asserting universal blocking.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-041 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## 2026-12-27 Windows publication crash-coverage audit

- Found a platform coverage asymmetry: Windows MoveFileExW replacement has only a pre-call failure injection point; the existing after-replacement process-crash recovery test is Linux-only. Windows successful publication returns durability confirmation immediately, leaving no test boundary for termination after API success but before the caller receives CommitReport/MigrationCommitReport.
- Added ADR-024 §21 and proposed SNP-ALLOC-042 to exercise that exact Windows process-crash boundary and fresh-process recovery for save and migration, while preserving the original source slot and validating complete target envelopes.
- Explicitly separated process-crash testing from power-loss durability claims; a child-process termination test cannot prove behavior under sudden power loss or physical-media failure.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-042 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.


## 2026-12-27 Windows MoveFileExW durability wording audit

- Current Windows publication uses MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH) after syncing and closing the temporary file; it does not request COPY_ALLOWED. Microsoft's explicit copy/delete flush wording must not be repurposed as proof of an identical same-volume namespace flush contract. The separate CreateFileW FILE_FLAG_WRITE_THROUGH metadata wording is not the flag currently used by this implementation.
- ADR-024 §22 now distinguishes temporary-file data sync, MoveFileExW API success and actual power-loss/physical-media durability. It does not conclude that Windows is defective; it prevents unsupported equivalence claims with Linux's explicit parent-directory sync.
- Workstream §122 records the source/API audit and proposed SNP-ALLOC-043 for exact flag/order/result wording. SNP-ALLOC-042 remains the separate post-success process-crash recovery probe.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-043 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 unmerged.



## 2026-12-27 Snapshot directory permission and filesystem qualification audit

- SnapshotStore::open() checks canonicalized path and directory type only; it does not validate Unix owner/mode, Windows ACL/DACL, directory stability or filesystem type. Private/stable application-controlled directory remains a caller precondition.
- Publication uses tempfile::Builder::tempfile_in() in the Store directory. The tempfile crate documents Unix tempfile mode 0600 subject to umask; Windows file security is subject to security descriptor and parent ACL inheritance. The published slot is the temp file object, so custom per-slot ACL/mode preservation must not be promised. The Windows implementation uses MoveFileExW, not ReplaceFile (whose docs separately describe ACL preservation). Existing lock-file permissions are not validated.
- Linux rename + parent sync and Windows MoveFileExW WRITE_THROUGH do not qualify every filesystem, mount, remote server or cache configuration. MoveFileEx support listings for SMB 3.0/ReFS are not project-specific crash-durability evidence. The code does not identify or reject network/virtual/removable filesystems.
- ADR-024 §23 and Workstream §123 record the caller security boundary, ACL/mode semantics, and requirement to scope durability claims to tested OS + filesystem/volume configurations. Proposed SNP-ALLOC-044 covers Unix modes, Windows DACL inheritance/replacement, lock-file permissions and filesystem metadata capture.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-044 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.



## 2026-12-27 Windows replacement share-mode and delete-access audit

- Current Windows publication calls MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH). Its failure is captured immediately and classified pre-publication. The Store does not control unrelated process share modes or preflight the target's delete ACL.
- Microsoft CreateFileW sharing rules require FILE_SHARE_DELETE on existing handles to permit subsequent delete/rename access. MoveFileExW requires DELETE permission on the file or FILE_DELETE_CHILD on its parent. A deliberately conflicting external handle or restrictive ACL can therefore reject replacement before publication.
- This is an availability/retry boundary: preserve both prior slot byte sequences, clean the temporary file, report ordinary I/O failure (not StoreBusy), and permit retry after releasing the handle or correcting permissions.
- ADR-024 §24 and Workstream §124 record the contract; proposed SNP-ALLOC-045 tests no-delete-share contention, exact Win32 error, ACL alternatives, source/target preservation and retry.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-045 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## 2026-12-27 Temporary-file cleanup error-visibility audit

- Cargo.lock pins tempfile 3.27.0. SnapshotStore currently relies on NamedTempFile/TempPath Drop for cleanup on pre-publication early returns, including failed MoveFileExW replacement. tempfile documents that Drop attempts deletion but does not report failure; explicit close() is required to observe deletion errors.
- If effective ACLs or a live handle prevent temp deletion, a reserved temp can remain although both published slots are intact. The next save/migration runs stale-temp cleanup first and can then fail with TempCleanupFailed, blocking retry until the cause is corrected. This is an availability/storage-leak boundary, not partial publication.
- ADR-024 §24 / SNP-ALLOC-045 now avoid assuming cleanup succeeds under every ACL. ADR-024 §25 and proposed SNP-ALLOC-046 define observable cleanup failure, primary-plus-cleanup error preservation, stale-temp retry and ACL-repair controls.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-046 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains unmerged.


## 2026-12-27 SP-048 canonical fixture chronology correction

- PV-45 review found SP-048 attempted a step3 boundary after describing G6-PENDING as already advanced through step4, an impossible backward step.
- Corrected chronology: G6-PENDING through step2; drain_due(3)+schedule event7; first boundary at step3 with events1..7 and revisions20/10; drain_due(4)+schedule event8; second boundary at step4 with events1..8 and revisions22/10 before the injected staged-M07 failure.
- Workstream §126 records the source-grounded revision derivation. Documentation-only; SP-048 remains proposed/unexecuted; Planning Gate remains BLOCKED.


## 2026-12-27 SP-055 restored-candidate timestamp clarification

- SP-055 now explicitly preserves the third G6-CANDIDATE record's original observed_step=10 when replaying it after drain_due(11) on restored graphs. ADR-024 permits past evidence within the inclusive evidence window and rejects only future-dated evidence; age1 is valid under the default window.
- This pins identical evidence bytes/digests across both restored copies. Workstream §127 records the source-grounded clarification. Documentation-only; no source/tests/Cargo/runtime changes; SP-055 proposed/unexecuted; Planning Gate remains BLOCKED.


## 2026-12-27 Combined M06 retention-only boundary clarification

- G6-M06-COMBINED §6A and SP-086 now state that the step9 M07 retention-only boundary receives `None/None` while the Combined coordinator remains alive, graph-bound and unchanged outside that call. The first low window is below grace_windows2 and cannot create a topology delta; the same coordinator is passed with its exact step10 report for the structural boundary.
- Workstream §128 records the call-boundary rationale. Documentation-only; no source/tests/Cargo/runtime changes; Planning Gate remains BLOCKED.


## 2026-12-27 SP-143 reverse-edge STDP correction

- SP-143 now accounts for both traces created by step9 spike N0: S0 pre-trace causes step10 potentiation; reverse edge S3 post-trace causes step10 depression. The coordinator appends exactly two changed-weight events; S1's zero-delta update is filtered. Both changed weights and both retained events are asserted across M07's later MissingSynapseProposal rejection.
- Workstream §129 records the source-grounded correction. Documentation-only; no source/tests/Cargo/runtime changes; SP-143 proposed/unexecuted; Planning Gate remains BLOCKED.


## 2026-12-27 Snapshot slot-read admission ordering

- Current Store source derives initial slot Vec capacity from path metadata, then calls `read_to_end`; a file that grows after metadata can cause a read-time Vec growth before the post-read limit check. Actual-capacity accounting after the fact is not proof of pre-allocation budget admission.
- ADR-024 §26 and SNP-ALLOC-047 now require no-follow open, authoritative handle metadata, pre-admitted exact-length read buffer, exact read and one-byte stack sentinel for growth detection. SNP-ALLOC-038 remains the path-replacement/no-follow fixture; SNP-ALLOC-027 retains whole-Store peak coverage.
- Workstream §130 records the source audit. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-047 proposed/unexecuted; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 Store read fixture reconciliation

- Aligned SNP-ALLOC-025 (migration reread) and SNP-ALLOC-027 (whole-Store save/recovery) with ADR-024 §26 / SNP-ALLOC-047: pre-admit the opened-handle-length buffer, use exact-length `read_exact`, detect append with a stack sentinel, and fail closed on truncation. Removed stale fixture expectations that the future reader grow its Vec during reading; SNP-ALLOC-027 delegates detailed race and budget controls to SNP-ALLOC-047.
- Preserved the distinction between current-main `read_to_end` source behavior documented in ADR-024 §19 and the proposed replacement contract in §26. Workstream §131 records the reconciliation. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-025/027/047 proposed/unexecuted; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 Exact-layout Store read-buffer correction

- Corrected a feasibility gap in the prior §26 wording: observing a larger Vec capacity after allocation cannot prove that allocation was admitted beforehand. The proposed Store reader now uses an exact-layout fixed byte slice requested as `Layout::array::<u8>(opened_handle_len)`, fills it with `read_exact`, and detects growth with a separate stack sentinel. No growable Vec/read_to_end path is part of the future contract.
- Aligned SNP-ALLOC-025/027/047 to fixed-slice Layout accounting; current-main read_to_end/Vec-capacity descriptions remain source-audit facts only. Workstream §132 records the correction. Documentation-only; no source/tests/Cargo/runtime changes. PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 SNP-ALLOC-047 fixed-slice oracle wording correction

- ADR-024 §26 retained one stale assertion that a pre-admitted Vec capacity must not grow, even though the proposed reader and canonical SNP-ALLOC-047 use an exact-layout fixed byte slice with no Vec.
- Replaced it with the actual oracle: exact equality between pre-admitted and allocator-requested `Layout::array::<u8>(opened_handle_len)`; exact slice length; full initialization by `read_exact` before codec exposure; stack-sentinel append detection; zero SnapshotCodec calls for changed/oversized slots; and no growable Vec/read-to-end or second read-buffer allocation. Truncation fails closed without larger-buffer retry; exact-budget/one-byte-under admission is checked before allocation.
- Canonical SNP-ALLOC-047 already matched the fixed-slice contract. Workstream §133 and the Task Brief record the reconciliation. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-047 proposed/unexecuted; PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 Store budget formula reconciliation — fixed read slice

- ADR-024 §19's proposed Store formulas still added Vec-capacity spare terms after §26 had moved the future reader to an exact-layout fixed byte slice.
- Replaced the future slot buffer term with `Layout::array::<u8>(opened_handle_len)`; successful decode is covered by payload bytes plus the fixed reserve (including the envelope header), while sentinel-append rejection charges the full slice Layout plus bounded read/error scratch. An opened handle already over cap is rejected before allocation. Removed `original_input_read_buffer_spare_bytes` from migration/hash phases because the input is a fixed slice, not a Vec.
- Kept current-main `Vec + read_to_end` capacity/growth as a source-audit fact only. Task Brief and Workstream §134 record the correction. Documentation-only; no source/tests/Cargo/runtime changes. PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 Store migration final-validation fixture alignment

- Aligned ADR-024 §19, canonical SNP-ALLOC-025 and Benchmark Spec with the distinct Store-level `decode_with_limits()` after generation/header patching. The normative sequence hashes the original input and patched output while both buffers exist, releases the original input, then validates the exact final patched output before inactive-slot publication.
- The final-validation working-set charge covers the final output and one decoded output state plus bounded metadata; any implementation that retains the source input must add its full payload to that phase. Canonical fixture now instruments the hash point, input release, final decode and source-slot preservation.
- Workstream §135 and Task Brief record the correction. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-025 remains proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED. Fresh exact-head CI is required after these documentation commits.


## 2026-12-27 decoded runtime fixed-owner budget correction

- Added the missing decoded `RestoredNetwork` root owner layout and unique restore-created Arc control-block allocations to ADR-024 §19 as `decoded_runtime_fixed_charge`. It is included in direct decode, every migration edge, Store migration final validation and Store-save output validation; the 65,536 B fixed reserve is explicitly reserved for schema-root DTO and bounded parser/report/header state, not the returned runtime owner/Arc blocks.
- Added proposed canonical SNP-ALLOC-048 to measure `size_of::<RestoredNetwork>()`, graph identity/continuation Arc requested Layouts, M06/M07 identity sharing, root DTO fixed-reserve sufficiency and exact-budget admission on Linux/Windows. Task Brief and Benchmark Spec are synchronized. Workstream §136 records the audit.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-048 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-27 M06/M07 FIFO transfer and source-rate wording alignment

- Expanded canonical SNP-ALLOC-034 from the M07 structural-audit FIFO alone to both M06 learning-event and M07 structural-audit `Vec<T>` → `VecDeque<T>` ownership transfers. ADR-024 already relied on the M06 transfer being allocation-free; the fixture now verifies pointer/capacity identity and zero allocation/reallocation/copy for both.
- Corrected stale Benchmark Spec paragraphs that still described 128/256 B per-spare-slot and 512 B source spare classes. SNP-ALLOC-020..022 are explicitly historical component probes; current policy charges complete requested source Vec/VecDeque Layouts through SNP-ALLOC-028/035. Workstream §137 and Task Brief record the alignment.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-034 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 String descriptor/backing-buffer charge alignment

- Reconciled canonical SNP-ALLOC-016/018 and Benchmark Spec with ADR-024 §19: String descriptors belong to their containing owner/root DTO/LIF record/B-tree node Layout; String terms charge backing-buffer requested Layouts only. Removed stale 64 B per-String header additions from the normative fixture oracles.
- The LIF 512 B DTO record charge now explicitly includes `model_id` / `model_version` descriptors and excludes only their variable backing buffers. Source CoreConfig and copied DTO String buffers remain separately charged while simultaneously live. Workstream §138 and Task Brief record the correction.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-016/018 proposed/unexecuted; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 preflight String-key descriptor wording

- Aligned ADR-024 preflight key scanning with the final String ownership partition: future String-backed map keys contribute decoded UTF-8 backing-buffer Layout bytes only; their descriptors are already part of the containing DTO record/B-tree node Layout. Removed the stale per-String-overhead wording.
- Workstream §139 and Task Brief record the clarification. Documentation-only; no source/tests/Cargo/runtime changes. PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 decoded fixed-owner term in charge examples

- Updated canonical SNP-ALLOC-001/002 arithmetic examples to include the newly normative `decoded_runtime_fixed_charge` in addition to B-tree node charges. SNP-ALLOC-003's 256 B incremental evidence delta is unchanged because the fixed owner is constant.
- Workstream §140 and Task Brief record the update. No source/tests/Cargo/runtime changes; fixtures remain proposed/unexecuted; PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 runtime pending-event bucket spare-capacity accounting

- Added the missing decode-side spare-capacity term for the per-delivery-step `Vec<ScheduledSynapticEvent>` buffers rebuilt by `SparseGraph::from_snapshot()`. The existing pending-event row covers live elements and `decoded_pending_vec_spare_bytes` covers DTO Vec slack; neither covered runtime bucket Vec slack.
- Added `decoded_runtime_pending_bucket_vec_spare_bytes` to decode, migration and Store validation formulas and canonical SNP-ALLOC-049 to verify the conservative pinned-Vec-growth upper bound on Linux/Windows. M06 restore ownership transfers and STDP BTreeSet scratch were cross-checked; no additional current-main M06 runtime Vec slack family found.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-049 proposed/unexecuted; PV-47/PV-50 OPEN; Planning Gate BLOCKED.

- SNP-ALLOC-049 separately checks that the 256 B pending-event live-element charge covers the combined `PendingEventSnapshot` and `ScheduledSynapticEvent` inline sizes on both targets; the spare-capacity term is not a substitute for this check.

## 2026-12-27 SnapshotStore owner and path-buffer working-set audit

- Current-main `SnapshotStore` retains its canonical directory `PathBuf` and constructs transient lock, slot, cleanup-entry and tempfile paths during Store operations. These allocations were not explicitly included in the Store-specific working-set formulas; the existing 65,536 B reserve was described as bounded metadata/read/error scratch and could not serve as an unproven substitute for the retained Store owner/path buffers.
- Added `store_handle_live_charge` and `store_path_scratch_bytes` to Store recovery, save and migration phases, with pre-admission before path construction, lock open, file read or DTO cloning. Added canonical SNP-ALLOC-050 for requested-Layout/lifetime and cross-target exact-budget instrumentation.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-050 proposed/unexecuted; PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-27 Store path representation census correction

- Source inspection of `cleanup_stale_temps()` found that `to_string_lossy()` may allocate an owned String for invalid-UTF-8 directory-entry names. The Windows `replace_slot()` wrapper also creates two transient UTF-16 `Vec<u16>` syscall buffers. Neither allocation family was explicit in the original PathBuf/OsString-only Store scratch definition.
- Expanded ADR-024 `store_path_scratch_bytes`, SNP-ALLOC-050, Benchmark Spec and Task Brief to include simultaneously live PathBuf/OsString, lossy-name String, platform syscall-encoding buffers (including both Windows UTF-16 vectors), and pinned tempfile-internal path/name buffers. Added invalid-UTF-8 directory-entry coverage where supported; retain pre-allocation admission and exact-budget rejection.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-050 PROPOSED / NOT EXECUTED; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 SnapshotStore construction-path admission correction

- Current-main `SnapshotStore::open()` canonicalizes the caller path before a Store exists and retains the returned PathBuf. Later `store_handle_live_charge` accounts for that retained path, but the prior Store fixture did not account for canonicalization's internal scratch and returned-path peak at construction.
- Added ADR-024 §27 and proposed SNP-ALLOC-051: pre-admit bounded canonicalization scratch, retained path backing Layout, inline Store owner Layout and metadata/error scratch before `canonicalize()`; exclude caller-owned input storage; test symlink/junction resolution that yields a longer canonical path and the selected Windows long-path mode. Separate Store-open construction from SNP-ALLOC-050 post-construction path scratch and prohibit double-counting the retained path.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-051 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Store-open native allocator visibility correction

- Pinned Rust 1.100.1 source audit found a hidden allocation domain in `fs::canonicalize()`: Unix `realpath(path, NULL)` allocates through libc, then Rust copies that buffer into a Vec before freeing it; Windows `fill_utf16_buf` may spill from a 512-u16 stack buffer into a heap Vec and overlaps that buffer with returned OsString construction.
- A Rust global allocator recorder alone cannot validate the complete Store-open peak. ADR-024 §27 now defines combined Rust/native scratch accounting and requires a bounded caller-buffer Unix resolution path or an instrumented, pre-admitted native allocator bound. Added SNP-ALLOC-052 for allocator-domain overlap, Windows growth/conversion, exact-budget and pre-allocation rejection controls.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-051/052 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Store-open metadata path conversion correction

- The pinned Rust 1.100.1 `fs::metadata(&directory)` call after canonicalization has its own path-dependent native-path conversion peak while the canonical PathBuf remains live. Unix uses a 384-byte stack threshold before allocating CString; Windows `with_native_path` allocates a UTF-16 Vec and may enter long-path conversion/growth.
- ADR-024 §27 now separates `store_open_metadata_path_scratch_bytes` from canonicalization scratch, retained canonical path/Store owner and the fixed metadata/error reserve. Added SNP-ALLOC-053 to test the actual canonical path branches and require budget admission before both filesystem calls.
- Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-051/052/053 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Store-open non-directory error allocation correction

- The regular-file branch of SnapshotStore::open() constructs io::Error::new(InvalidInput, "path is not a directory") after metadata succeeds. Rust documents this custom-error constructor as heap-allocating while the canonical PathBuf is still live.
- Extended SNP-ALLOC-053 to measure the non-directory error-path Layouts/overlap against the fixed 65,536 B open metadata/error reserve on Linux and Windows; also added metadata-failure and invalid-limits-before-filesystem controls. Path-length-dependent metadata conversion scratch remains a separate term.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-053 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.

## 2026-12-27 Store-open non-directory error allocation avoidance

- Current io::Error::new(InvalidInput, "path is not a directory") heap-allocates its custom payload. Rust documents io::Error::from(ErrorKind) as an allocation-free alternative. Since the outer SnapshotStoreError::Io already carries static operation context, ADR-024 now prefers the allocation-free representation and requires a zero-allocation fixture assertion; if Error::new remains, its payload must be measured and included in the fixed reserve.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-053 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.

## 2026-12-27 SnapshotStore::open constructor-body audit closure

- Remaining explicit open-path operations were checked: validation/arithmetic are scalar, filesystem error mapping moves the existing io::Error, metadata.is_dir() is a query, and successful Store construction moves the canonical PathBuf without cloning it. The non-directory custom Error::new branch is addressed separately by preferring allocation-free ErrorKind construction.
- Constructor-body source inspection is complete, but Store-open budget acceptance remains blocked on canonicalize/metadata scratch bounds and execution of SNP-ALLOC-051/052/053. Documentation-only; no Rust source/tests/Cargo/runtime changes. PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 SnapshotStore Clone admission finding

- Source audit found `SnapshotStore` derives public `Clone` while owning `directory: PathBuf`; cloning duplicates the path backing allocation while the original remains live. `store_handle_live_charge` is a per-live-handle charge, not a process-wide singleton.
- The type is publicly re-exported. No clone call was found in the audited persistence tests, fixtures or Store benchmark, but external callers can still invoke the derived Clone implementation. Unrestricted Clone cannot pre-admit the additional allocation.
- ADR-024 §28 now prefers removing Clone; any retained clone capability must be explicit, fallible and admission-aware, with release-on-drop. Added proposed SNP-ALLOC-054 and benchmark requirements for two-handle overlap/accounting and public API prevention or exact-budget controls.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-054 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Store cleanup directory-enumeration admission finding

- Pinned Rust 1.100.1 source audit found cleanup's `read_dir()` path has cross-target allocations beyond the caller's obvious `file_name()`/lossy-name/path buffers: Unix native `opendir` state and Arc-backed root ownership; Windows root clone, wildcard path and UTF-16 search conversion; each current DirEntry also owns its native name representation.
- Added a dedicated cleanup phase charge and SNP-ALLOC-055. It must be admitted before `read_dir()`, and Store save/migration max-of-phases formulas must include it. The Unix native allocator domain needs direct instrumentation or a narrowed supported-runtime contract; a Rust global allocator alone is insufficient.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-055 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.



## 2026-12-27 Store tempfile publication admission finding

- Both Store save and migration create a named tempfile through pinned `tempfile 3.27.0` Builder, retain its TempPath through write/sync and close, then create the destination path and call custom atomic replacement. Builder owns randomized OsString and joined PathBuf scratch; TempPath retains a boxed path; the candidate-to-box conversion may cause a reallocating overlap.
- Added a distinct tempfile-name/path scratch term and explicit save/migration publication peaks. The actual output buffer and (for save) source runtime remain live through publication. Existing generic path scratch owns destination/replacement conversion, including Windows source/destination UTF-16 overlap. OS handles and on-disk bytes are not Rust heap Layouts.
- Added SNP-ALLOC-056 for both CI targets, native/Rust allocator separation, retry/failure lifetimes and exact-budget/one-byte-under pre-admission before file creation.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-056 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Store lock-file admission and identity finding

- Current `acquire_lock()` uses `create(true)` then opens the lock path before taking a shared/exclusive OS lock. This follows final-component symlink/reparse points and does not validate the opened handle. Rust 1.100.1 stable OpenOptions has no stable `nofollow()`; metadata-before-open is not race-safe.
- The pinned std lock maps to Unix `flock` and Windows `LockFileEx`. Lock ownership is tied to the opened file object/handle, so the persistent lock entry must never be unlinked/replaced. The private application-controlled directory remains a normative precondition.
- Added lock-open path scratch as a named subcomponent of generic `store_path_scratch_bytes`, plus SNP-ALLOC-057 for no-follow open/handle validation, cross-process shared/exclusive conflict matrix, stable identity, and exact-budget admission.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-057 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Snapshot slot-open identity and bounded-read conformance finding

- Current `inspect_slot()` uses path-based `symlink_metadata()` then ordinary `File::open()`, so final-component no-follow semantics and opened-handle metadata validation in SNP-ALLOC-038 are not implemented. The path metadata and opened object can differ under a replacement race.
- Pinned Rust 1.100.1 Windows source shows `FileType::is_symlink()` recognizes only name-surrogate reparse points, and `is_file()` can therefore accept another `FILE_ATTRIBUTE_REPARSE_POINT` object. Extended SNP-ALLOC-038 to reject the raw reparse attribute from opened-handle metadata.
- The current `take(max+1).read_to_end(Vec)` is byte-bounded but may grow after pre-admission; it does not meet ADR-024 §26/SNP-ALLOC-047 exact-layout fixed-buffer + `read_exact` + stack-sentinel requirements. Existing tests do not cover the path-swap race, Windows non-name-surrogate reparse objects or the exact sentinel protocol.
- No duplicate fixture or additive charge was introduced: updated the existing SNP-ALLOC-038/047 acceptance contract. Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-038/047 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Store slot rejection diagnostic ownership finding

- The Store's fixed literal invalid reasons and integer-only oversized-length message are bounded, but codec errors are not: `SnapshotCodec` stores `serde_json::Error::to_string()` in `SnapshotError::InvalidPayload(String)` and `inspect_slot()` formats that error again into `SlotState::Invalid(String)`.
- Pinned Serde 1.0.230 `unknown_field()` includes the complete field text in its formatted diagnostic; serde_json 1.0.157 stores custom error messages in `Box<str>`. An input-controlled long unknown field/variant may be copied across parser, codec and Store error ownership, so it cannot be covered by the 65,536 B fixed slot-selection reserve. Preflight's `next_key::<String>()` remains separately governed by SNP-ALLOC-029/037.
- `invalid_reason()` clones the full String in one-valid/one-invalid fallback while the original is still live. When both slots are invalid, both diagnostic Strings are retained although the result is only `NoValidSnapshot`.
- Added ADR-024 §33, SNP-ALLOC-058 and benchmark requirements: fixed-size internal reason codes, no input-controlled diagnostic text retained, no heap String clone in selection, and at most one ≤128-byte public reason after successful fallback. Retain the existing reserve only with exact-budget/one-byte-under evidence; no additive/duplicate charge term added.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.


## 2026-12-27 Public persistence API compatibility finding

- Public exports include `SnapshotError`, `SnapshotStoreError` and `RecoveryReport`; public shapes include String-bearing SnapshotError variants, nested SnapshotError Store variants and `RecoveryReport.rejection_reason: Option<String>`.
- Replacing these payload/field types or removing variants is a source-breaking change for downstream exhaustive matches, constructors and field consumers. Current in-repository wildcard-pattern tests do not prove external compatibility.
- M07 should use private fixed-size slot rejection codes and bounded Store diagnostics while preserving public API shapes; at most one static ≤128-byte RecoveryReport reason is materialized after successful fallback. Classify all SnapshotError categories before internal retention. Any public type change requires explicit semver/API approval and migration documentation.
- Added ADR-024 §34 and SNP-ALLOC-059. Documentation-only; no source/API changes or duplicate allocation charge. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PR #73 OPEN / DRAFT / unmerged; Planning Gate BLOCKED.

## 2026-12-27 Structured snapshot-error classification audit

- Traced the remaining non-serde_json snapshot error producers that can reach Store slot inspection. NeuronError carries only static &'static str labels/reasons/operations; SnapshotError::Neuron(String) is bounded and does not echo input IDs or float values. InvalidNeuronModel(String) uses fixed messages and does not interpolate input model IDs/versions.
- GraphSnapshotError contains fixed/static variants plus fixed-width u64 event IDs; SparseGraph::from_snapshot() propagates it into SnapshotError::Graph. Schema-v3 plasticity restore wraps nested coordinator/STDP/Hebbian/homeostasis/event-log/GraphError display text into InvalidPayload(String); the inspected nested errors contain only static labels and fixed-width identifiers, steps and version values, not arbitrary input strings.
- Although these messages are bounded, the current generic inspect_slot() arm still formats and retains them as SlotState::Invalid(String). Extend private fixed-size rejection-code classification to every SnapshotError category; no error Display/format String, input descriptor or payload-derived numeric ID is retained. Preserve the public API and at most one static ≤128-byte RecoveryReport reason after successful fallback.
- Extended existing SNP-ALLOC-058 with LIF, descriptor, graph and v3 plasticity cases; no new fixture ID or additive charge. Encode-only ActiveContinuation is tested outside slot-load cases. Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED; PR #73 remains OPEN / DRAFT / unmerged.

## 2026-12-27 Direct public SnapshotCodec error ownership audit

- Public SnapshotCodec APIs return the public SnapshotError; String-bearing InvalidPayload/InvalidNeuronModel/Neuron variants and their Display behavior remain compatibility surface. Direct callers own the returned String and may request another allocation by formatting it again.
- preflight_payload() converts serde errors to String and returns InvalidPayload(message) except recognized fixed resource markers; typed v1/v2/v3 deserialization also converts serde errors to InvalidPayload(error.to_string()). Long unknown field/variant names may therefore produce input-proportional public error storage up to the configured payload ceiling (default 512 MiB), not the Store's ≤128-byte report limit. The parser's boxed error message and public codec String have separate simultaneous lifetimes.
- Encode paths also map non-limit serializer errors into InvalidPayload(String); LIF validation returns bounded String diagnostics and Graph errors remain typed. Migration propagates codec errors through repeated decode/encode steps.
- Preserve public signatures, variants, String payloads and descriptive Display behavior; no allocation-free or 128-byte claim for direct codec APIs. Store must not reformat/copy the public error String into SlotState. A compact Store-specific path must still account for parser-internal dynamic error storage.
- Extended SNP-ALLOC-059 and benchmark ownership scope. Keep parser/preflight, direct public error and Store selection/report allocations separate and avoid duplicate charging. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-27 Store parser/codec/slot-state lifetime-overlap finding

- Current-main source confirms ordered A-then-B inspection: A's SlotState stays live while B's read buffer and decoder run. Preflight failure returns before typed schema parsing; successful preflight is followed by one typed parse.
- Refined the earlier three-layer shorthand. The parser error object overlaps with the newly created SnapshotError/preflight String; that parser object is dropped before Store creates SlotState::Invalid(String), where the codec String overlaps with the Store String. serde_json custom message construction also has a possible String-to-Box<str> shrink overlap that must be measured.
- A prior invalid slot's String overlaps with B's inspection. Both-invalid retains two Strings without cloning; one-valid/one-invalid currently clones the invalid String while the original remains live and later exposes the clone in RecoveryReport. These are separate sequential peaks, not one combined parser+codec+Store peak.
- The working-set formula and SNP-ALLOC-058 must include prior A state + B inspection, parser-to-codec peak, codec-to-Store peak and final selection/report peak as distinct phases. Preflight key-scanning scratch remains with SNP-ALLOC-029/037. The 65,536 B reserve is only for fixed-size post-redesign codes/selection and one static ≤128-byte public report; a Store-only compact error code does not remove serde_json's parser-side dynamic error by itself.
- Extended ADR-024 §19/§37, canonical fixture SNP-ALLOC-058, benchmark spec, Task Brief and Workstream §159. No new fixture ID or duplicate charge. Documentation-only; no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-27 input-derived wrong-type string diagnostic finding

- Pinned Serde Unexpected::Str Display includes the complete string value, and invalid_type()/invalid_value() format it into the diagnostic. serde_json 1.0.157 peek_invalid_type() passes the decoded input string through Unexpected::Str when a JSON string appears where another type is expected.
- Therefore long wrong-type string values can produce payload-sized parser messages even when all field names are recognized. Escaped input uses serde_json reusable scratch; unescaped slice input may be borrowed, but both paths can feed the full value into error formatting.
- An unknown-key-only preflight or Store-side fixed rejection code does not eliminate this parser allocation; preflight currently skips many nested DTO values via IgnoredAny.
- Extended ADR-024 §38 and existing SNP-ALLOC-058/benchmark acceptance for nested v1/v2/v3 wrong-type strings, escaped/multibyte cases, and custom Unexpected::Other/Error::custom. No new fixture ID or duplicate charge. Documentation-only; no source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 snapshot DTO/preflight diagnostic-source inventory

- Audited current-main v1/v2/v3 persistence DTOs, graph snapshot DTOs, plasticity snapshot DTOs and shared ID/step types. The audited DTO paths use derive-generated Deserialize; no manual Deserialize or deserialize_with hook was found.
- Mapped three input-derived diagnostic families: unknown keys for deny_unknown_fields persistence/graph structs, unknown enum variants, and long JSON strings received by non-string fields (Unexpected::Str invalid_type). Matrix scope includes LIF/model/ModelStateV2, graph/allocator/ID/event, plasticity coordinator/STDP/Hebbian/Homeostasis/event-log, and SimStep/NeuronId/SynapseId.
- Critical wire-compatibility finding: plasticity snapshot structs omit deny_unknown_fields and currently ignore unknown fields; graph and persistence structs reject unknown fields. The bounded design must preserve this distinction.
- Current preflight only counts selected arrays and uses IgnoredAny for array entries, unknown keys and most nested fields. It is not a schema validator, and a long wrong-type string may fail in preflight or later typed decode.
- ADR-024 §39, SNP-ALLOC-058 and benchmark scope now require a per-field schema/preflight matrix, long wrong-type/unknown-key/unknown-variant cases, array-entry coverage, and accepted/rejected parity with main. Schema-aware preflight is the preferred design to evaluate; no implementation decision accepted yet.
- Documentation-only; no source/tests/Cargo/runtime changes. No new fixture ID or duplicate charge. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 field-level snapshot schema/preflight matrix

- ADR-024 §40 now maps exact v1/v2/v3 persistence fields, graph/allocator fields, plasticity coordinator/STDP/Hebbian/Homeostasis/event-log fields, enums and imported ID/step types to JSON kinds and preflight routes.
- Pins absent/null Option semantics, required fields, cardinality limits, ModelStateV2 kind/data shape and enum spellings.
- Preserves current unknown-field behavior: persistence/graph DTO structs and ModelStateV2 reject unknown keys; plasticity snapshot structs and NeuronId/SynapseId ignore them. Do not make the latter stricter.
- Matrix exposes that current CountSeed/nested visitors mostly count arrays and skip entries/fields with IgnoredAny; they are not schema validators.
- Extended existing SNP-ALLOC-058 and benchmark spec only. No new fixture ID, duplicate charge, or Rust changes. Documentation-only; SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-27 bounded Store preflight architecture comparison

- Evaluated custom Serde Visitor preflight, extending the proposed §19 bounded byte scanner, and post-format error truncation.
- Visitor static errors do not eliminate serde_json's escaped-string scratch allocation because the parser decodes the string before calling visit_str; that scratch must be separately admitted.
- Post-format truncation is too late to prevent parser/codec allocations and is rejected.
- Preferred Store prototype: extend the existing §19 bounded scanner to validate every field's JSON kind, enum vocabulary, unknown-field policy, nested array entry, duplicate/missing/Option/tag behavior; reject wrong-type string tokens before decoding; count valid owned strings without allocation; preserve ignored unknown fields; fixed depth/field masks; differential JSON grammar/parity tests against serde_json.
- Keep public SnapshotCodec descriptive errors unchanged; a private Store-only bounded decode path may follow only after scanner parity and allocation evidence. This is a prototype direction, not accepted implementation.
- Extended SNP-ALLOC-058 and benchmark only; no new fixture/charge. Documentation-only; no source/tests/Cargo/runtime changes. ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-27 pinned serde_json scratch/depth source finding

- Current Cargo.toml enables serde_json float_roundtrip only (not unbounded_depth); Cargo.lock pins serde_json 1.0.157. Deserializer starts with recursion depth 128.
- SliceRead borrows unescaped strings, uses its reusable scratch Vec after escapes, and ignore_str skips without decoded scratch. Visitor-only preflight cannot avoid scratch growth for an escaped wrong-type string before visit_str.
- Raw byte scanner should reject wrong-type strings at the opening quote, skip ignored unknown strings without allocation, and match serde_json's depth boundary. Keep typed-pass scratch in decoded_json_scratch_buffer_bytes, no duplicate charge.
- Extended SNP-ALLOC-058/benchmark; no new fixture ID or source changes. Documentation-only; SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; Planning Gate BLOCKED.


## 2026-12-27 bounded scanner state-machine contract

- ADR-024 §43 formalizes the preferred Store-only scanner prototype: fixed explicit nesting frames, single-pass JSON token state machine, schema-directed dispatch, compile-time field bitsets, duplicate/required/Option handling, strict versus default-ignore unknown fields, array-item schemas and adjacent-tag/content rules.
- Pins escape/UTF-8/surrogate handling, decoded String byte counting without allocation, number lexical grammar versus typed numeric range conversion, literal boundaries, whitespace and trailing-data rejection.
- Requires exact differential parity with current serde_json 1.0.157 at mixed-container recursion boundaries; do not infer the accepted nesting count from the raw counter value.
- Separates scanner shape checks from residual typed numeric conversion and semantic restore failures. Store must map all residual errors directly to fixed-size private codes without formatting or retaining parser text.
- Extended SNP-ALLOC-058 and benchmark coverage only; no new fixture ID or duplicate charge. Transition/schema/differential/fuzz/allocation/exact-budget evidence remains PROPOSED / NOT EXECUTED.
- Documentation-only; no Rust source/tests/Cargo/runtime changes. ADR-024 PROPOSED / NOT ACCEPTED; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 serde_json numeric parser scratch finding

- Source audit of serde_json 1.0.157 with the repository's `float_roundtrip` feature found that the Deserializer's reusable scratch Vec is used not only for escaped strings but also for long integer and decimal significands (`parse_long_integer`, `parse_decimal_overflow`, `parse_long_decimal`).
- Long numeric tokens can therefore allocate parser scratch before typed conversion, including an oversized integer eventually rejected by an integer DTO target. This is a scratch-budget gap, not an input-sized diagnostic: numeric range errors remain fixed parser categories.
- ADR-024 §44 corrects the scratch bound: one shared `decoded_json_scratch_buffer_bytes` charge must cover the maximum capacity reached by either string or numeric parsing, including checked partial-significand/synthesized-zero allowance. Do not sum the two paths or add a second numeric charge.
- Extend existing SNP-ALLOC-058/benchmark with all §40 numeric target boundaries, long significands, f32/f64 range behavior, exponent overflow/underflow, negative zero, Option wrappers, mixed string/number ordering and numeric scratch exact-budget / one-byte-under tests.
- No new fixture ID, no duplicate charge, no Rust source/tests/Cargo/runtime changes. SNP-ALLOC-058/059 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


- Numeric scratch bound refined from source: track u64 significand overflow and integer/fraction digit count. Long integer path is bounded by digit_count; fractional-overflow path conservatively by digit_count + 20; exponent digits do not add scratch; non-overflowing numeric tokens are not charged. Rust 1.100.1 RawVec growth supports the checked max(8, 2 × D) upper bound, pending measured validation on both targets.


## 2026-12-28 u64 significand-width correction

- Rechecked pinned serde_json 1.0.157 `parse_decimal_overflow`: the partial significand is a `u64`, whose maximum decimal representation is 20 digits, not 19. Corrected the conservative fractional-overflow scratch allowance to `digit_count + 20` in ADR-024 §44.1, the SNP-ALLOC-058 canonical fixture, benchmark, Task Brief and Workstream §167.
- No new fixture ID, no additional scratch charge and no source/API changes. This is a conservative bound correction only; the exact allocation/Layout oracle remains PROPOSED / NOT EXECUTED, and PV-45/PV-47/PV-50 remain OPEN with Planning Gate BLOCKED.

## 2026-12-28 preflight object-key allocation finding

- Source audit of current src/persistence/snapshot.rs found six preflight map visitors using map.next_key::<String>(). Each key is materialized as an owned String and is not included in decoded DTO string accounting or the fixed 65,536-byte reserve.
- Nested next_value_seed calls occur while the parent key binding remains live, so owned key capacities can overlap along an active nested map path. If Visitor preflight remains, account for the measured simultaneous ancestor-key capacities and per-allocation overhead; do not use only the largest single key.
- Escaped keys may share the existing Deserializer scratch Vec; keep that scratch charged once. Prefer the bounded Store scanner comparing escaped/decoded key spellings directly from input without owned key materialization.
- Extend existing SNP-ALLOC-058 with long/escaped/unknown/nested keys, pinned Serde 1.0.230 deny_unknown_fields diagnostics, exact-budget and one-byte-under allocation checks, and proof that Store converts residual errors to fixed private codes without formatting or retaining attacker-derived key text.
- This is a documentation/spec finding only. No Rust source/tests/Cargo/runtime changes; SNP-ALLOC-058 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 Store diagnostic retention mismatch

- Current src/persistence/store.rs inspect_slot maps decode failures through error.to_string() and retains the result as SlotState::Invalid(String). During load recovery, the reason is cloned into RecoveryReport.rejection_reason while the original invalid-slot String remains live.
- This is a concrete input-dependent diagnostic allocation/overlap path that conflicts with the proposed fixed-code Store contract. SNP-ALLOC-058 must instrument formatting, retention and clone lifetimes, including long unknown keys and all decoder error families.
- SNP-ALLOC-059 remains the separate public API compatibility gate for RecoveryReport/SnapshotError String surfaces. No source/tests changes; PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 decoder diagnostic provenance finding

- Current V1/V2/V3 serde_json::from_slice failures become SnapshotError::InvalidPayload(error.to_string()). preflight_payload also formats Serde errors, searches the String for M05_RESOURCE_LIMIT markers, and retains non-resource errors as InvalidPayload(message).
- This proves the input-derived diagnostic path starts inside SnapshotCodec, before Store's own error.to_string()/SlotState::Invalid retention and RecoveryReport clone. Fixing only Store formatting is insufficient.
- Track a compatible internal compact Store decode classifier: structured preflight/DTO failure categories and fixed private codes, no Serde message formatting/retention, exhaustive error-family mapping. Preserve public SnapshotCodec signatures, SnapshotError variants and Display under SNP-ALLOC-059; generate any public RecoveryReport text from a bounded code at the API boundary and account for it separately.
- SNP-ALLOC-058 must instrument all schema versions, preflight/typed DTO error families, long unknown keys/wrong-type strings and dual-slot recovery overlap. No source/tests changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-28 fixed-domain semantic error and public API audit

- Audited current-main restore error definitions: GraphSnapshotError, NeuronError, PlasticityCoordinatorError and nested STDP/Hebbian/Homeostasis/LearningEventLog/GraphError. Their typed payloads are fixed categories, static labels or fixed-width numeric identifiers/steps/counters/versions; no arbitrary snapshot String is embedded in those semantic error types.
- Current SnapshotCodec still formats typed semantic failures into String-bearing SnapshotError variants. The internal Store route must classify the typed origin before Display/formatting and map every variant exhaustively to a fixed private code; the bounded semantic origin does not make the current String allocation acceptable.
- RecoveryReport is a public struct with public `rejection_reason: Option<String>`; preserve this and the public SnapshotError variants/Display under SNP-ALLOC-059. At most one bounded (≤128 UTF-8-byte), non-input-derived report message may be materialized at the public API boundary after successful fallback, with its allocation accounted separately.
- Extended ADR-024 §44.4 and existing SNP-ALLOC-058/059/benchmark/task/workstream coverage. Documentation-only; no Rust source/tests/Cargo/runtime changes and no tests executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


- RecoveryReport compatibility nuance: retaining the public `Option<String>` field preserves source shape but a generic bounded reason changes current detailed SnapshotError diagnostic content. In-repository tests pin rejected-slot identity, not exact reason text. Require an explicit bounded diagnostic-content policy and release note if detail is generalized; SNP-ALLOC-059 must not equate successful external compilation with full behavioral compatibility.


## 2026-12-28 typed Store decoder and preflight classification audit

- Current SnapshotCodec decodes schema v1/v2/v3 with serde_json::from_slice and formats parser failures into `InvalidPayload(String)`; preflight creates dynamic resource-marker errors, formats them and searches the formatted text. Typed graph/LIF/plasticity restore errors are also converted into public String-bearing variants.
- Cargo.lock pins serde_json 1.0.157. The proposed Store-only path uses structured `Error::classify()` and private fixed codes, preserving public SnapshotCodec's descriptive error behavior separately.
- Proposed preflight replaces custom marker strings with stack-owned shared overflow state and a closed resource enum; malformed-input/resource precedence must be explicitly pinned by tests. No input-derived parser diagnostics are retained in Store mode.
- Store slot/selection state retains fixed codes; public RecoveryReport reason text is created only at the API boundary according to the still-open SNP-ALLOC-059 diagnostic-content policy.
- Store migration remains a separate unresolved route: it clones selected bytes and repeats public decode/migration calls, so compact error handling and PV-50 lifetime reconciliation must cover it too.
- Documentation-only; no Rust source/tests/Cargo/runtime changes and no tests executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



- Preflight precedence is now explicit: every Serde Syntax/Data/Eof/Io failure wins over any recorded count overflow; only a completely successful traversal plus `deserializer.end()` can return a resource-limit code. Schema-v1 LIF-model count and schema-v2/v3 neuron-model count are distinct enum values; full bounded traversal after overflow requires benchmark evidence.



- Pinned serde_json 1.0.157 source confirms custom `ErrorCode::Message(_)` classifies as `Category::Data`; a custom resource marker cannot be separated from an ordinary data/type error using `classify()` alone. The preflight redesign therefore uses shared overflow state and successful full traversal, not category-only marker detection.


## 2026-12-28 Store migration buffer/network lifetime audit

- Current-main source trace of `SnapshotStore::migrate_to_current()` found that `inspect_slots()` retains both valid slots' envelope byte buffers and decoded `RestoredNetwork` values. Store then clones the selected bytes while those owners remain live.
- `SnapshotCodec::migrate_to_current()` validates by decoding the source, clones the input, decodes each migration intermediate, and the v1→v2 path additionally decodes v1 inside `migrate_v1_to_v2()` and decodes the v2 output for validation; the outer loop validates that v2 output again. Store finally performs another full decode after generation patching.
- Updated ADR-024 §44.7, Canonical Fixtures (existing SNP-ALLOC-025/058), Benchmark Spec, Task Brief and Workstream §172. The required pipeline is sequential slot inspection/release, bounded metadata-only selection, one selected-source reread/borrow, one decoded network per migration edge, at most one migration RestoredNetwork live, collision-safe same-generation byte comparison, explicitly budgeted source/final hash overlap, source release before post-generation-patch final validation, and atomic publication only after validation.
- This extends existing fixture/charge ownership; no new fixture ID or duplicate charge. Documentation-only: no Rust source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 exhaustive Store failure-code provenance inventory

- Enumerated current SnapshotError source branches: envelope integrity, version/migration path and registry, configured/preflight resource limits, serde_json parser/DTO, CoreConfig, model descriptor/reference/duplicate checks, GraphSnapshotError, LIF NeuronError and PlasticityCoordinatorError.
- Confirmed that InvalidPayload(String) currently conflates Serde parser/preflight failures with typed plasticity restore failures. The private Store path must classify original typed provenance before the String conversion; serde_json::Error::classify() applies only to actual serde_json errors.
- Added ADR-024 §44.8 and extended existing SNP-ALLOC-058/benchmark/Task Brief/Workstream requirements for a closed exhaustive private code mapping, including every migration registry reason, resource family and nested typed error variant. Public SnapshotCodec diagnostics remain unchanged; RecoveryReport content remains governed by SNP-ALLOC-059.
- Documentation-only; no Rust source/tests/Cargo/runtime changes and no tests executed. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 slot-selection compatibility and reread-race audit

- Confirmed exact current selection precedence: unsupported version in either slot errors before selection; otherwise highest generation wins; equal generation compares complete bytes and deterministically selects A only on exact equality; differing bytes at equal generation conflict.
- One valid slot falls back with rejection metadata only when the opposite slot is Invalid; both Missing return None; other no-valid combinations return NoValidSnapshot. load and migrate share this selection path.
- Sequential slot inspection must preserve these semantics without retaining both full buffers/networks. Equal-generation comparison needs a separately budgeted exact-byte reread (hash equality alone is insufficient), and mutation between inspect/compare/source reread must be detected to avoid migrating unvalidated bytes.
- Added ADR-024 §44.9 and extended existing SNP-ALLOC-025/058, benchmark, Task Brief and Workstream. Source scan did not locate direct tests for equal-generation exact-equal/conflicting behavior. Documentation-only; no tests or code changes. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 Store lock and opened-handle race conformance audit

- Confirmed current-main locking: `load()` acquires a shared OS file lock; save and migration acquire exclusive locks; `SnapshotLock::drop` calls `unlock()`. Current lock open still follows a final-component symlink/reparse point and does not validate the opened handle. The lock coordinates cooperating Store operations only; it is not protection from arbitrary external writers.
- Confirmed current slot read TOCTOU: `inspect_slot()` checks `symlink_metadata(path)` then calls ordinary `File::open(path)`. The opened handle is not authenticated against the checked path entry; the bounded `max_envelope_bytes + 1` read does not bind the bytes to the earlier metadata/file identity.
- The existing growth failpoint runs before `File::open`, not after opened-handle metadata. No opened-handle append/truncate/replacement identity tests were located. The only direct StoreBusy test found holds an exclusive lock in the same process; no independent-process lock-mode, release/reacquire, stable identity, symlink/reparse-point or non-regular lock-file tests were located.
- Existing Linux post-rename directory-sync uncertainty and Windows replacement-failure tests are partial coverage only. Full acceptance remains governed by existing SNP-ALLOC-040/056/057 and the slot/migration lifetime fixtures SNP-ALLOC-025/047/058.
- Added ADR-024 §44.10, Workstream §175 and the Task Brief follow-up. Documentation-only; no Rust source/tests/Cargo changes and no tests/benchmarks executed. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.
## 2026-12-28 RecoveryReport and migration test-inventory confirmation

- Reconfirmed public `RecoveryReport` shape and Store behavior: fallback copies the full invalid-slot diagnostic String; missing opposite slot yields `None`. No current Store test pins exact reason text, stable category, maximum UTF-8 length or no-input-derived-text behavior.
- Recommended but not accepted for SNP-ALLOC-059: retain public `Option<String>` and SnapshotError API shapes, but materialize a stable bounded category-level report message (≤128 UTF-8 bytes), optionally with safe fixed-width numeric metadata. This deliberately generalizes exact diagnostic text and requires release/API notes; it is not exact behavioral compatibility.
- Current migration tests cover normal v1/v2 paths, source preservation, unequal-generation selection, overflow, unsupported future schema, pre-publish failpoints and platform publication failures. They do not prove decode-call counts, one-live-network lifetime, source-clone absence or equal-generation identical/conflicting byte semantics. Keep the existing SNP-ALLOC-025/058 acceptance oracles.
- Added ADR-024 §44.11, canonical-fixture confirmation, Workstream §176 and Task Brief follow-up. Documentation-only; no Rust source/tests/Cargo changes or tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.
- ADR-024 §44.12 now specifies a proposed closed-code public RecoveryReport diagnostic taxonomy and exact-message SNP-ALLOC-059 controls. It preserves public field shape and broad classification, but exact reason text changes; release notes required. Unsupported versions/fatal I/O remain fatal. Proposal only, not accepted or tested.

## 2026-12-28 cross-platform opened-handle identity audit

- Current Cargo.toml directly enables windows-sys 0.61.2 on Windows with Foundation and Storage_FileSystem; root neuralcore does not directly declare libc or rustix. Their lockfile presence is transitive and cannot be treated as a direct dependency.
- SnapshotStore::acquire_lock() uses ordinary OpenOptions::open and does not validate the opened lock handle or reject final-component symlink/reparse points. inspect_slot() performs symlink_metadata(path) and later File::open(path), so the no-follow path check is not bound to the handle supplying bytes. The bounded read caps retained bytes but does not prove file identity or stable handle metadata.
- The growth failpoint runs before File::open; no post-open append/truncate/replacement identity test is present. Windows publication uses MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH), so reader share flags must be compatible with replacement.
- ADR-024 §44.13, existing SNP-ALLOC-047/057/058 and benchmark/task/workstream notes now require platform-specific no-follow opens, opened-handle regular-file/reparse validation, handle-derived identity/size, post-read metadata, exact in-memory byte reuse, independent-process lock tests, and an explicit private-directory/cooperating-writer threat boundary. No new fixture ID or duplicate charge.
- Documentation-only. No Rust source/tests/Cargo changes and no tests/benchmarks executed. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 exact-head CI and PV-47 source recheck

- Exact PR #73 head `45bbfc546bd59b8d3d4a2047be7b335befb72c3b`: Documentation CI `52148240929` SUCCESS; Rust CI `52148240968` SUCCESS on Ubuntu and Windows, both jobs all 28 steps, no failed steps. These runs do not execute proposed M07 vectors/allocation fixtures.
- Current-main `SparseGraph::snapshot()` still uses stable `sort_by_key` at `src/graph/sparse.rs:167`; `from_snapshot()` still uses stable sort at line 325. Current `StdpEngine::restore()` still clones all synapses through `graph.all_synapses()` at `src/plasticity/stdp.rs:448-452` / `src/graph/sparse.rs:466-468`. Proposed in-place unstable sorting and borrowed-ID restore remain unimplemented; SNP-ALLOC-024/026 not executed.
- Current graph/allocator/STDP/Homeostasis/event-log allocation families are represented in ADR-024 §19, but future M07 v4 DTO/restore allocations cannot be independently reconciled to source Layouts until implementation exists. Mapping SP-001..SP-144 does not by itself prove every referenced fixture has a complete exact input/action/result/state oracle. The Planning Audit Guide remains unchecked; same-model recheck is not a verifier/Gate acceptance.
- Documentation-only. No source/tests/Cargo changes or M07 tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 SP-001..SP-144 fixture-structure audit

- Read the complete SP reference-vector index and canonical fixture document. Confirmed 144 distinct indexed rows with no missing SP identifier or orphaned row in this structural pass. Detailed fixture sections cover SP-001..SP-112; SP-113..SP-118 explicitly reuse canonical persistence/stress/transaction fixtures; SP-119..SP-142 have dedicated vector sections; SP-143..SP-144 are specified in §9.
- Checked shared baseline/config inheritance, ordered inputs/actions and expected typed outcomes/state/counter organization across candidate, budget, pruning, atomic batch, allocator, persistence/recovery, audit/digest, fixed-point, identity/revision, M06 and stress/classification groups. This is a same-model documentation-structure pass, not independent semantic acceptance. Literal implementation-generated digest goldens and independent verification remain open; future v4/M07 runtime types are not on main.
- Exact PR head at start of pass: `5b6872e79e50ea362b5da97c9a579fe386196cee`. Rust CI `52150287612` now SUCCESS on Ubuntu and Windows; Documentation CI `52150287585` SUCCESS. Neither workflow executes proposed SP vectors or SNP-ALLOC fixtures.
- Documentation-only. No fixture/source/tests/Cargo/runtime changes and no M07 tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 SP-143 G6 topology-reference correction

- Corrected canonical SP-143: G6 S1 is N1→N4 (not N1→N3); S1 and S2 have no matching step-9 pre-spike/step-10 post-spike and therefore produce no STDP event. S0 and S3 remain the only event-producing edges.
- Bounded rescan of explicit S0..S3 fixture references found no other identity/topology mismatch. This is not independent semantic verification.
- Documentation-only correction. No source/tests/Cargo/runtime changes. New exact-head CI required; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 SP-024 degree-oracle correction

- Corrected SP-024: N1 has no incoming edge in G6; adding N0→N1 makes N1 in-degree1 (not2), while N0 out-degree becomes2. Region incidence and ID oracles unchanged.
- Bounded degree-oracle scan found SP-021/022/025/026/079/101 consistent with G6 baseline. Not independent semantic acceptance.
- Documentation-only. No source/tests/Cargo/runtime changes; rerun exact-head CI. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 SP-080 topology-binding contract correction

- Aligned SP-080 with ADR-024/SP-111: external neuron/synapse topology mutation returns GraphTopologyRevisionMismatch; no in-place RegionMap repair on stale engine. Recovery requires fresh-engine construction with complete current map/fresh M07 state or matching snapshot restore. SP-120 remains valid-engine policy replacement.
- Documentation-only. No source/tests/Cargo/runtime changes; exact-head CI required. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 SP-015 / SP-021..SP-023 vector-index reconciliation

- Corrected the compact SP index to match canonical fixture §13–§14 and ADR-024 §17.1. SP-021..SP-023 are retryable BudgetDenied outcomes, not terminal candidate rejections: retain qualified candidate/evidence/immutable proposal, increment budget_denial_count only, and retry next boundary without resubmitting evidence.
- Clarified SP-015's separate inclusive evidence qualification window and candidate TTL: an out-of-window record remains stored until candidate age exceeds TTL; only then is CandidateExpired terminally emitted.
- Documentation-only; no vector IDs or canonical actions changed; no source/tests/Cargo/runtime changes and no tests executed. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 SP-080 compact-summary consistency

- Corrected stale reference-vector and Task Brief summaries that still described explicit remapping after external topology invalidation. The normative contract is GraphTopologyRevisionMismatch with no in-place repair on the stale engine; recover only by constructing a fresh engine with a complete current RegionMap/fresh M07 state or restoring a matching snapshot. SP-120 remains valid-engine policy replacement.
- Documentation-only; no source/tests/Cargo/runtime changes and no tests executed. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 SP-128 fixture ownership correction

- Corrected canonical-fixture §1B: SP-128 requires a HomeostasisOnly coordinator with active HomeostasisConfig [0.0,1.0], whereas the shared G6-M06 fixture is explicitly STDP-only. SP-128 now maps to a dedicated G6-M06-HOMEOSTASIS setup in §27; the other listed trace-lifecycle vectors remain on G6-M06.
- Documentation-only. No source/tests/Cargo/runtime changes and no tests executed. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.


## 2026-12-28 SP-095 audit revision phase correction

- Fixed a direct fixture/ADR contradiction: SP-095 had required one shared revision pair for all events, but ADR-024 §18 defines pre-batch revisions for evidence/retention/candidate decisions and post-batch revisions for SynapsePruned/SynapseCreated. Mixed prune/create from 20/10 yields decision records 20/10 and topology-action records 21/11.
- Documentation-only; no source/tests/Cargo/runtime changes or tests executed. Planning Gate remains BLOCKED.


## 2026-12-28 — SP-095 event-source fixture refinement

Refined SP-095 beyond the revision-phase correction: it is explicitly an isolated serialization/import matrix assembled from legal event examples in SP-011, SP-026, SP-010, SP-015, SP-018, SP-021..SP-023, SP-081, SP-082 and SP-017, not a claim that one process_boundary generates all twelve event kinds. Each event retains its source vector's step, policy version, IDs, provenance and digest family; only the isolated fixture's audit sequence is renumbered contiguously. Revision values remain phase-correct per ADR-024 §18 and source vector. This prevents synthetic test data from pretending to be a single live boundary. Documentation-only; no source/tests/Cargo changes or tests executed.

Planning Gate remains BLOCKED; PV-45/PV-47/PV-50 remain OPEN.

## 2026-12-28 SP-080..SP-084 reference-index alignment

- Corrected the compact vector inventory to match canonical-fixtures §21: SP-080 no longer suggests replacing the stale engine's RegionMap in place; SP-081 uses `allow_self_loops=false` and SelfLoopPolicy; SP-083/084 distinguish initialized, disabled and re-enabled-uninitialized STDP trace behavior and generation2 zero trace.
- Documentation-only; no source/tests/Cargo/runtime changes or tests executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 SP-128 STDP fixture-scope cross-reference correction

- Corrected the remaining §6A introduction that still listed SP-128 as part of the STDP-only G6-M06 fixture. SP-128 exclusively uses G6-M06-HOMEOSTASIS in §27; G6-M06 remains STDP-only for SP-083..085, SP-091..094, SP-117 and SP-119.
- Documentation-only; no source/tests/Cargo/runtime changes or tests executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 SP-080 fresh-engine recovery budget completeness

- Made SP-080's add-neuron recovery control executable as a specification: N6 belongs to Region B; fresh engine uses the complete seven-ID map, max_live_neurons=7 and Region B neuron ceiling=4.
- Clarified SP-080 external topology invalidation/reconstruction versus SP-120 explicit map/policy replacement on a still-valid engine. Documentation-only; no source/tests/Cargo/runtime changes or tests executed. Planning Gate remains BLOCKED.


## 2026-12-28 — SP-087..SP-094 source audit

- Verified SP-089's baseline/result revisions: 22/10 before the batch and 23/11 after one successful batch, exactly one increment per revision; event cancellation/retention IDs agree with G6-PENDING.
- Current M06 STDP source supports SP-091/092's zero-initialization, disabled-clear and re-enable-uninitialized lifecycle; restore checks initialized trace IDs against the live synapse set and validates trace-step alignment. Current graph restore creates a fresh Arc identity token, supporting SP-093's identity premise.
- Current main is still schema v3 and has no M07 DTO/v4 migration, GraphStructuralBatch, topology_revision, M07 array preflight or M07 topology/STDP reconciliation. SP-087..094 remain proposed/unexecuted; no M07 runtime behavior was tested.
- Bounded same-model source audit only. No Rust source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-28 — SP-103..SP-110 arithmetic and retention audit

- Recomputed signed confidence adjustment, Q16.16 decay, evidence/TTL windows, provider-scoped episode identity and weighted retention score; all specified numerical examples are consistent.
- SP-109 threshold/cadence sequence matches below-prune increment, middle-band preservation and at/above-keep reset.
- Resolved the SP-108 vs ADR-024 §18 wording ambiguity: partial RetentionEvidence batches are valid; at most one per live SynapseId may be supplied; omitted entries remain unchanged; duplicates reject the whole submitted batch. Exact coverage is still required for initial seeding and snapshot restore. Canonical fixture and reference index synchronized.
- SP-110's map-length plus per-key liveness proof is valid for unique BTreeMap keys; quota map keys require exact configured region coverage. M07 runtime implementation is absent from main, so no executable M07 tests were run.
- Documentation-only, bounded same-model audit. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-111..SP-112 topology invalidation and overflow source audit

- Canonical SP-111/SP-112 fixtures were checked against current `main` `src/graph/sparse.rs`. Main has a graph identity token and one `mutation_revision`, but no `topology_revision`, M07 engine or `GraphStructuralBatch`; external topology invalidation and mutation-only non-topology behavior therefore cannot yet be executed.
- Current `mark_mutated()` uses `wrapping_add(1)`. SP-112's typed structural-batch overflow preflight is not implemented. The proposed prepared transaction must reject before allocator/free-list, pending-event, graph or M07 state changes and must not consume generation-2 IDs.
- SP-125 implementation constraint: `remove_neuron()` currently removes incident synapses through `remove_synapse_inner()` (including pending-event cancellation and allocator release) before final neuron removal. Revision overflow must be preflighted before this first mutation, not checked after partial removal.
- `drain_due`, scheduling, parameter/weight updates are mutation-only operations in the current source; the separate topology counter required to prove this distinction does not yet exist. No M07 tests were run.
- Bounded same-model source audit; documentation checkpoint only. No source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-113..SP-118 persistence, stress and cooldown audit

- SP-113: current main remains SnapshotCodec v3; M07 v4 candidate/evidence/retention/cooldown/region/audit array preflight is absent.
- SP-114: current Store selection semantics preserve highest valid generation, exact-byte same-generation conflict detection, unsupported-version fatality and one-valid-slot fallback. Current tests cover bounded growth and publication failpoints, but no dedicated v4 corrupt-newest-slot structural fallback path/test exists; current main has no v4 restore.
- SP-115/116 correctly reuse the single G1000-STRESS and G4000-CLASSIFICATION workloads. They are not duplicate schedules and remain unexecuted.
- SP-117 staged M06 trace reconciliation has no current implementation because GraphStructuralBatch/M07 transaction integration is absent.
- SP-118 cooldown boundary arithmetic is consistent: expiry at step200 blocks through step199 and must be processed before fresh candidate evidence at step200. Runtime implementation absent.
- Bounded same-model audit only. No source/tests/Cargo/runtime changes or SP-113..118 tests/benchmarks executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-119..SP-126 coordinator, revision and identity audit

- SP-119: current M06 coordinator returns a `PlasticityStepReport` with step/mode/appended events after committing staged M06 state, event-log batch and graph weights. There is no M07 boundary API for the proposed paired coordinator/report checks or no-replay aggregation.
- SP-120 and SP-122 remain M07-only: atomic RegionMap/policy replacement and evidence/audit digest provenance are absent from main. SP-121's inclusive feedback protection arithmetic is consistent (age500 protected, age501 eligible after the second low window).
- SP-123: main has only `mutation_revision`, no separate `topology_revision`. SP-124/SP-126's base identity premise is present: graph restore creates a fresh Arc identity and resets mutation revision to zero; STDP uses the graph's existing identity getter/token.
- SP-125: `mark_mutated()` wraps. Add operations mutate allocator/index state before marking; synapse removal mutates indexes, allocator and pending deliveries before marking; neuron removal may invoke multiple inner synapse removals before its final mark. Ordinary topology revision overflow must be preflighted before the first mutation, including the entire public operation's revision delta.
- Bounded same-model source/manual audit only; no M07 tests/source/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-127..SP-134 retention, bounds, audit and classification audit

- SP-127/129/130/133 M07 retention provenance, feedback timestamp persistence, freshness/monotonic last-use and exact snapshot coverage are absent from current main.
- SP-128: current M06 Combined bounds validation uses numeric `f64 !=` and skips all checks for HomeostasisOnly; there is no bitwise M07 WeightBounds/coordinator interval API.
- SP-131 proposal selection is M07-only and absent.
- SP-132 requires a distinct M07 audit FIFO contract. M06 LearningEventLog `append_batch()` can evict earlier entries from the same batch when the batch exceeds capacity; SP-132 instead requires preflight rejection so no current-batch record is evicted. Do not reuse M06 behavior without a separate M07 admission layer.
- SP-134 reuses G4000-CLASSIFICATION; no duplicate workload should be added. No M07 tests/classification benchmarks were run.
- Bounded same-model audit only. No source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-135..SP-142 digest, capacity and boundary audit

- SP-136 arithmetic verified: adjusted score 16,384+16,384+32,768=65,536; three 32,768 raw records at 5,000bp total49,152. SP-138's score/tie ordering and per-candidate/global one-record-overflow controls are internally consistent.
- SP-139 cardinality verified: 1,000×(1,001−1)=1,000,000 unique cooldown pairs; attempted new pair exceeds cap by one; 999,999 control reaches exact cap; cooldown0 requires no entry.
- SP-135/137 digest encoders, SP-138 candidate/evidence capacity, and SP-139 cooldown map are absent from main. No golden digest values invented.
- SP-140/141 M07 boundary/structural-batch behavior is absent; existing M06 validation order does not prove graph-step-first M07 precedence. SP-142 has a graph RAII continuation lease and graph snapshot guard, but no M07 engine construction/restore/boundary checks.
- Bounded same-model audit only. No M07 tests, digest goldens, allocation tests or classification benchmarks executed; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-143..SP-144 M06 commit scope and prepared-ID transaction audit

- SP-143 matches the current M06 commit boundary: `process_step()` stages rule engines/event-log append, commits graph weights, installs M06 state/log and returns the report. Later M07 failure must not undo that committed M06 step; only uncommitted topology trace staging and M07 state may roll back. No M07 boundary/trace stage exists on main.
- SP-144 is not implemented. Current `add_synapse()` allocates and publishes immediately; `SlotAllocator` performs in-place allocate/release; no prepared structural batch exposes exact SynapseIds before graph commit. Required future sequence: prepare exact IDs under exclusive graph borrow without publication; stage M06/M07; drop plan with zero graph mutation on stage failure; infallible single commit on success.
- Bounded same-model source audit only; no M07 tests/source/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

## 2026-12-28 SP-125 mutation-revision overflow wording correction

Corrected “separate existing typed error” in SP-125. Current main has no mutation-revision overflow variant and uses wrapping_add; `GraphStructuralBatchError::MutationRevisionOverflow` is the proposed SP-112 structural-batch outcome, distinct from the proposed ordinary-operation `GraphError::TopologyRevisionOverflow`. No vector semantics or IDs changed; documentation-only.

## 2026-12-28 SP-001..SP-144 traceability range-expansion verification

- Reference-vector table: 144 rows / 144 unique IDs, SP-001..SP-144.
- Expanded singleton/range mappings: governing requirement matrix 144/144; clause-level ownership matrix 144/144; future test-family matrix 144/144. No orphan vector ID found.
- This is mapping-coverage evidence only; it does not close PV-45's per-vector semantic/oracle review, implementation-generated digest goldens or independent verifier requirement. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED. No source/tests/Cargo/runtime changes.

## 2026-12-28 SP-001..SP-018 configuration/evidence/lifecycle audit

- Rechecked config relationships in SP-001..006 and manually recomputed SP-007..018 score, qualification, dedup, TTL, overflow and deterministic eviction examples. No contradiction found in this bounded pass.
- Key controls: 5,000bp halves raw Q16.16 contribution; SP-011/012 sum65,536 and allocate slot4/gen1; SP-010/013 are value-free terminal rejection; SP-014 totals49,152; SP-015 age100 exits qualification but age501 alone expires TTL500; SP-016 overflows on second i64::MAX; SP-018 tie-break evicts N0→N5.
- Manual/documentary only; main has no M07 runtime and no SP-001..018 tests or digest goldens were run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime changes.

## 2026-12-28 SP-019..SP-036 budget and pruning audit

- Manually checked degree/region/global budget and revision oracles SP-019..026. Same-region edge charges one endpoint region once; cross-region charges both; SP-026's drains/batch produce mutation revision10→11→12→13 and topology10→11 with slot0/gen2.
- Manually checked SP-027..036 score/hysteresis, grace, age, explicit/feedback protection, cooldown expiry, deterministic prune ordering/cap and inactivity controls. No arithmetic/state contradiction found in this bounded pass.
- Manual/documentary only; M07 runtime is absent and no SP-019..036 tests or digest goldens were run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No source/tests/Cargo/runtime changes.

## 2026-12-28 SP-037..SP-052 atomic batch, cancellation and allocator audit

- Checked single-fault batch rejection controls, final-projection budgets, exact event cancellation and allocator ordering. SP-045 cancels [1,2,3,5] and preserves [4,6,7,8]; SP-047 revisions10→14 during schedule/drain then batch15/11, with cancellation sorted by event ID rather than delivery order.
- SP-043/049/050 reuse slot0 as generation2; SP-052 LIFO releases [0,1] then allocates slot1/gen2 followed by slot0/gen2. SP-051 matches current allocator retirement at generation u32::MAX. SP-048's injected post-prepare failure preserves step4 entry state (22/10, pending IDs1..8).
- Current main has no GraphStructuralBatch/topology_revision/M07 stage; all proposed batch vectors remain unexecuted. Bounded manual/source audit only; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 SP-053..SP-060 / SP-133 snapshot and migration audit

- Manually checked v1→v2→v3→v4 path/writer compatibility, explicit-null M07 state, SP-055 candidate score/revision/identity continuation, and independent preflight arrays/maps SP-056..059.
- SP-060's post-SP-026 state and inactive-slot before_replace failure preserve generation1; SP-133 requires exact live retention SynapseId coverage but does not apply that constraint to historical audit IDs.
- Current main remains SnapshotCodec v3 with no M07 DTO/v4 migration/restore/Store support. Manual/documentary only; no tests or digest goldens. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED; no source/tests/Cargo/runtime changes.

## 2026-12-28 SP-061 first-boundary revision correction

Added the omitted seq1 step-1 RetentionEvidenceAccepted revision pair11/10; step-2 decisions remain12/10 and topology actions13/11. Documentation-only oracle completeness correction; no source/tests/Cargo changes.

## 2026-12-28 SP-061..SP-070 audit and M06 report audit

- SP-061 phase revisions pinned: seq1=11/10, step2 decisions=12/10, prune/create=13/11. SP-062/069 numeric code and event Option/provenance matrix matches ADR-024.
- SP-063 FIFO/capacity arithmetic verified; SP-064/065 sequence/drop invariant and overflow ordering verified. Current M06 coordinator returns full appended_events while its bounded LearningEventLog retains only the suffix, grounding SP-066..068 current-step report behavior.
- M07 StructuralEvent serialization/audit export/import and 20-run replay SP-069/070 are absent from main; no M07 tests/goldens/replays executed. Bounded same-model review only; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 SP-071..SP-078 stress and classification audit

- Manually checked G1000-STRESS: 100,000 topology commits, 150,000 drains, 250,000 evidence records, 400,000 audit events, peak101/final100 edges, final revisions251,100/101,100 and slot100 generation50,001. SP-072 continuous caps align with workload.
- G4000 classification yields TP/FN/FP/TN=1,000/0/0/1,000 and9,000 events; negative-only control yields2,000 terminal rejections/8,000 events. SP-075 BFS budget4/5 boundary, SP-076 independent array limits, SP-077 allocator generation and SP-078 20 full replays are consistent.
- Manual/spec review only; no stress/classification/cycle/resource/cross-platform tests or digest goldens executed. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED; no source/tests/Cargo/runtime changes.

## 2026-12-28 SP-098 RegionMap duplicate-input correction

Clarified that live RegionMap is a BTreeMap and cannot represent duplicate keys at engine construction. Duplicate/descending-order rejection belongs to the v4 wire entry Vec restore/preflight path, while constructor controls cover incomplete/extra/stale IDs and quota keys. Documentation-only; no vector ID/policy change.

## 2026-12-28 SP-095..SP-102 audit and proposal/sparse controls

- SP-095 event source/revision phases align with ADR; SP-096 proposal selection/conflict; SP-097 config matrix; SP-098 constructor-vs-wire RegionMap duplicate distinction; SP-099 BFS visit limits; SP-100 retention numeric/time validation; SP-101 ring score/revision/audit counts; SP-102 weight/delay boundary arithmetic checked.
- Source constraint: current `validate_weight()` accepts finite -0.0 because `-0.0 >= 0.0`; M07 must explicitly reject the negative-zero bit pattern before graph staging to satisfy SP-102.
- Manual/source review only; no M07 tests/sparse/cycle benchmarks/digest goldens. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED; no source/tests/Cargo/runtime changes.

## 2026-12-28 SP-111..SP-126 topology/coordinator/restore audit

- SP-111 distinguishes topology revision from ordinary mutation revision; current main lacks topology_revision. SP-112 requires checked preflight of both revisions, while current mark_mutated wraps.
- SP-113..118 correctly reuse existing preflight, slot recovery, stress/classification, M06 reconciliation and cooldown controls. SP-119 aligns with existing M06 report fields and coordinator mode accessor; M07 pairing is not implemented.
- Corrected SP-120: duplicate NeuronId cannot be passed through live BTreeMap replacement API; duplicate/descending entries are tested in SP-098's v4 wire Vec restore path.
- SP-121/122 protection and evidence digest contracts are coherent. SP-123/125 revision deltas and topology-overflow preflight remain proposed. SP-124/126 reuse the existing graph Arc identity token; restore creates a fresh token.
- No M07 runtime/tests/v4 restore/overflow tests/digest goldens executed; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 SP-127..SP-134 provenance, M06 bounds and classification audit

- SP-127 requires latest accepted retention provenance/digest (provider3/episode42) on SynapsePruned; missing boundaries preserve it. SP-128 requires bitwise selected M06 weight-bound matching via scalar coordinator query. SP-129 neutral score equals keep_threshold32,768, so timestamp100 remains; inclusive protection through600, expires601. SP-130 last-use max clamp is distinct from freshness validation.
- SP-131 proposal selection follows canonical evidence order. SP-132 full FIFO capacity5 + five events retains seq6..10, dropped5, next11; capacity4 rejects without eviction. SP-133 requires exact generation-safe live SynapseId coverage.
- SP-134 cross-checks benchmark G4000: 4k neurons, 20 regions, 2k disjoint pairs, 6k records, TP/FN/FP/TN=1000/0/0/1000, 9k events, 1k retention entries, revisions4002/4001.
- Manual/spec review only; no M07 tests/v4 restore/audit/classification/digest goldens. No source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 SP-135..SP-142 digest, capacity and boundary audit

- SP-135 specifies exact family bytes before hashes, domain separation and permutation/field-change controls; literal goldens await accepted implementation. SP-136 value-free qualified candidate yields MissingValueEvidence; SP-137 distinguishes record, evidence-set and retention digests. SP-138 eviction ranking includes incoming candidate; evidence caps reject atomically.
- Corrected SP-139 to override evaluation_window_steps=1, grace_windows=2, min_age_steps=0; G6-RETENTION defaults 50/100 meant the former step2 cooldown test was not at a retention boundary and could not prune. 1,000,000 existing pairs plus one insertion exceeds the cap.
- SP-140 mismatch precedence, SP-141 empty graph delta skip, SP-142 active continuation guards align with ADR-024. No M07 digest/capacity/restore/boundary tests executed; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-28 SP-143..SP-144 M06 post-commit and prepared-batch audit

- Current STDP source supports SP-143: step9 N0 initializes S0 pre/S3 post; step10 N3 produces S0≈0.5951229424500715 and S3≈0.3847052673017212, exactly two events. M07 MissingSynapseProposal must not roll back this already-committed M06 state.
- SP-144 prepared remove-S0/add-N0→N5 predicts SynapseId(slot0,generation2); stage reconciliation removes old S0 trace and inserts zero new trace at step10, preserving S1..S3 and M06 history. Test-only stage failure drops prepared plan before commit.
- Current main has no M07 engine/GraphStructuralBatch/topology revision/staging. Source/formula audit only; no M07 tests/failpoint. No source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 G1000/G4000 and SNP-ALLOC arithmetic cross-check

- G1000 50,000 pair stream recomputed: unique directed non-self pairs, 50 in/out per neuron, no overlap with baseline; sequential growth/retention/prune schedule ends step150,000, peak101 synapses, max degree51, 400,000 audit events, slot100 free at generation50,001, final revisions mutation251,100/topology101,100.
- G4000 classification: 100 candidate pairs per region, 1,000 positive growth and 1,000 negative MissingValueEvidence rejections; 9,000 events and confusion matrix1,000/0/0/1,000.
- SNP-ALLOC-001..005 arithmetic: 67,456 B; 70,545 B; +256 B per extra evidence DTO; 1,267,200,000 B DTO floor exceeds1 GiB. Initial recount error on 002 was resolved; no document correction required.
- Manual arithmetic/source review only; no M07 stress/replay/preflight tests run; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.

## 2026-12-28 Snapshot v4 feedback timestamp oracle correction

Corrected G6-SNAPSHOT S3 `last_positive_feedback_step` from9 to10: its accepted step10 RetentionEvidence has predictive_utility=65,536, and ADR-024 sets the timestamp to observed_step whenever predictive_utility>0. No other fixture state changed. Documentation-only; no M07 restore tests or source changes. PV-45 OPEN; Planning Gate BLOCKED.

## 2026-12-28 Snapshot v4 cooldown exact-state correction

Pinned the formerly unspecified G6-SNAPSHOT cooldown to N1→N5, expires_at_step20 (graph step10); both endpoints live and pair absent from baseline topology. This closes an exact-input ambiguity only; restore/digest tests remain unexecuted. PV-45 OPEN; no source changes.



## 2026-12-29 PV-47/PV-50 current-main source conformance checkpoint

Recorded exact source revisions and read-only findings in `docs/verification/M07-001-planning-audit.md` §60. Current SnapshotLimits has no aggregate working-set field; encode_envelope uses payload plus final-envelope buffers; encode admission is not fully pre-clone; decode preflight has no M07 v4 families; migration and Store retain overlapping decoded states/bytes; graph restore, allocator restore, STDP and Homeostasis create temporary collection families; and Store path identity is checked separately from file open. These are concrete source-level gaps, not measured upper bounds.

No source/tests/Cargo/runtime changes; no tests or benchmarks executed. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-29 PV-47 DTO/runtime type inventory

Planning audit §61 now records the exact current-main DTO element families in `src/graph/snapshot.rs`, allocator and M06 snapshot element types, restore-side B-tree families and overlap phases. It explicitly separates raw field widths from target-specific `Layout` and lists the Linux/Windows allocator-recorder evidence still required. Static inventory only; no measurements/tests/benchmarks; no source changes. PV-47/PV-45/PV-50 OPEN; ADR-024 PROPOSED; Planning Gate BLOCKED.


## 2026-12-29 PV-47 measurement target pin

Repository toolchain is Rust 1.100.1; CI verifies Ubuntu 24.04 x86_64-unknown-linux-gnu and Windows 2025 x86_64-pc-windows-msvc. Audit §62 records exact pin and future recorder artifact requirements. No allocation measurement executed; ordinary CI pass does not close PV-47.


## 2026-12-29 PV-50 operation-phase admission/lifetime matrix

Planning audit §63 now maps ADR-024 §19's proposed aggregate charge to each concrete encode/decode/migration/recovery/Store-save/Store-migration phase. It records the earliest required pre-admission boundary, simultaneous live-set model, source conformance result and existing SNP-ALLOC fixture ownership. This makes clear that pre-admission must occur before DTO clone, typed DTO allocation or read-buffer allocation as applicable; a post-allocation recorder alone cannot prove admission.

Static source-to-contract review only. No allocator recorder, tests or benchmarks run; no Rust source/tests/Cargo/runtime changes. PV-50/PV-47/PV-45 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-29 PV-47 deterministic allocation-recorder architecture

Planning audit §64 specifies the proposed dedicated test-executable recorder around `std::alloc::System`: actual requested Layout capture for alloc/zeroed/realloc/dealloc, fixed non-allocating pointer/event storage, per-scope live requested-byte high-water, concrete BTreeMap/BTreeSet node-family histories, Vec/VecDeque/String/Arc allocation probes, exact production phase scopes and machine-readable per-target CI artifacts. It also explicitly bounds the proof: same-thread Rust global allocator requests only, not native C allocations, allocator metadata/rounding, RSS or OS/kernel memory. The 1 GiB limit remains a deterministic requested-allocation budget unless separately redefined and proven.

Architecture design only; no recorder implementation, Rust source/tests/Cargo/runtime changes, tests, benchmarks or allocation measurements. PV-47/PV-50/PV-45 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


Recorder accounting clarification: audit §64.7 now separates pre-existing source-runtime/Store owner baseline charges from new allocations captured inside the scope. Pre-scope pointer frees/reallocations are not subtracted from the captured ledger; baseline owners must remain alive through the scope unless an exact pointer-seeding adapter is reviewed. No arbitrary double-free-detection claim.


## 2026-12-30 PV-47 collection fixture matrix and B-tree proof boundary

Planning audit §65 now defines exact per-family collection fixtures for graph neuron/synapse maps, incoming/outgoing adjacency, edge index, pending buckets, allocator free-list validation, STDP and Homeostasis restore collections, plus future M07 v4 families. It explicitly distinguishes stable completed-operation node count (≤ entry count for non-empty trees) from transient insertion/split/deletion/rebalance peak, which requires continuous recorder evidence plus pinned Rust standard-library source review. It adds deterministic key-order histories, fail-closed event/teardown assertions, per-target artifact requirements and matching cross-platform policy-charge acceptance.

This is planning/test-design work only. No recorder, Rust tests, benchmarks or allocation measurements were implemented or run; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 pinned Rust 1.100.1 B-tree source review

Planning audit §66 pins upstream Rust 1.100.1 source commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf` and documents B-tree node allocation/split/root-growth/merge/removal source paths. It derives a conditional h+2 node-allocation upper bound for a single vacant-key insertion at pre-insert root height h, and a zero B-tree-node-allocation expectation for ordinary removal/repair. The bound is expressly not generalized to append, split_off, retain/extract_if, Extend/FromIterator, cursor or bulk construction until actual production paths are traced.

Source review only; no recorder, tests, benchmarks or allocation measurements. No Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 OPEN; ADR-024 PROPOSED; Planning Gate BLOCKED.


## 2026-12-30 PV-47 NeuralCore B-tree call-path inventory

Planning audit §67 traces current restore-side B-tree construction in SparseGraph, SlotAllocator, STDP and Homeostasis. It distinguishes explicit insert from BTreeMap/BTreeSet FromIterator. The latter first holds a sorted input Vec and then uses the pinned Rust 1.100.1 sorted bulk builder; Root::bulk_push has a conditional h+2 node-allocation ceiling per overflow at root height h. This input Vec is a separate overlapping buffer charge. For reviewed insert/bulk-build paths, node live counts are monotonic and peak at final tree nodes (≤ final entries); ordinary removal/repair is nonincreasing and has zero B-tree node allocations.

This is source/call-path review only. No recorder, tests, benchmarks or allocation measurements; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 OPEN; ADR-024 PROPOSED; Planning Gate BLOCKED.


## 2026-12-30 PV-47 runtime B-tree mutation-path inventory

Planning audit §68 now traces runtime B-tree mutation paths in the four reviewed production modules: SparseGraph add/remove operations, pending-map retain/removal, allocator validation, STDP per-step and restore collections, and Homeostasis constructor/restore/per-step collections. Pinned Rust 1.100.1 source classifies BTreeSet insert/remove as backing-map operations and BTreeMap retain as extract_if plus ordinary deletion repair. The future recorder matrix keeps all overlapping Vec payload/input/query/population families separate from B-tree node allocations.

This is a bounded four-module source audit, not repository-wide coverage or measured evidence. No recorder, tests, benchmarks, allocation measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 exact B-tree Layout and attribution boundary

Planning audit §69 pins the Rust 1.100.1 LeafNode/InternalNode storage structure and specifies per-target Layout capture for each exact production BTreeMap/BTreeSet type. It rejects guessed field-width formulas as exact byte charges and distinguishes BTreeSet's zero-sized backing-map value. It also formalizes the GlobalAlloc attribution limit: overlapping same-Layout collection families cannot be distinguished by the allocator callback alone and must be charged as an aggregate unless a reviewed ownership tag exists.

No Layout measurements or recorder/tests/benchmarks were run; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 full production-source B-tree inventory

Planning audit §70 scans all 36 production Rust source files under `src/` at HEAD `56ea9b6`; 14 test files, 3 examples and 10 benchmarks were enumerated but not exhaustively content-scanned and adds activation continuation/temporary collections, shared RegionAssignments, SynapseWeightOverlay, restored LIF model map and runtime migration registry to the production B-tree inventory. It distinguishes persistent continuation state from scratch collections and excludes test/benchmark/example owners from production charge. It also records unbounded caller-controlled activation limits/seeds/region maps, touched-synapse overlay and migration registry count/string lengths as admission gaps. Restored LIF restore has a 10,000,000 model cap and 512 MiB payload ceiling; these are decode-side bounds only.

No finite memory-bound proof, recorder, tests, benchmarks or allocation measurements were produced; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 cardinality-derived B-tree height ceilings

Planning audit §71 derives structural B-tree height ceilings from Rust 1.100.1 occupancy and source caps: 10M entries -> height 8; 100M -> height 9; theoretical u32 free-list domain -> height 11. The corresponding single-insert node allocation ceilings are 10/11/13 nodes. These are mathematical counts, not measured bytes. Activation/RegionAssignments, weight overlay and migration registry still lack useful finite admission caps. A theoretical terminal-u32-slot versus snapshot-length guard discrepancy is recorded for separate invariant review.

No recorder, tests, benchmarks, Layout measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 snapshot working-set scope reconciliation

Planning audit §72 distinguishes the §70 repository-wide B-tree inventory from the concrete SnapshotCodec/Store operation peak. Activation continuation/report state is excluded from snapshot source ownership because the active-continuation lease blocks snapshot capture; activation RegionAssignments is distinct from the proposed persisted M07 RegionMap; SynapseWeightOverlay is a stack-local M06 transaction owner; RuntimeStateMigrationRegistry is a separate module-state migration facility, not SnapshotCodec's borrowed bounded MigrationStep path. These collections still require their own finite admission/peak contracts under the owning runtime milestones and are not silently included in the 1 GiB snapshot formula.

The M07 persisted-state caps are cross-checked against ADR-024: 10M region entries, 100M retention entries, 1M candidates/total evidence/audit/cooldowns, 64 evidence per candidate, 1M evidence records per boundary, 4096 batch operations, and cycle visits bounded by max_live_neurons. A remaining ADR correction is to explicitly cap max_live_neurons at SnapshotLimits.max_neurons (10M) and region-budget map cardinality at max_region_entries (10M). This closes a specification ambiguity, not a measured memory bound.

Documentation-only. No recorder, tests, benchmarks, allocation measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 ADR-024 fixed-population cap correction

Audit §72 identified that max_live_neurons had no explicit absolute upper bound despite max_cycle_visits depending on it. ADR-024 §17 now requires max_live_neurons <= SnapshotLimits.max_neurons <= 10,000,000; max_synapses <= SnapshotLimits.max_synapses <= 100,000,000; regional neuron and incident-synapse values are bounded by those global ceilings; and RegionMap plus regional quota maps are capped at SnapshotLimits.max_region_entries <= 10,000,000 keys. Runtime config and SnapshotLimits must share the same hard-maximum constants.

This closes the proposal-level cardinality wording gap only. Runtime validation, target-specific Layout artifacts and aggregate working-set measurements remain pending. Documentation-only; PV-47/PV-50/PV-45 OPEN; Planning Gate BLOCKED.


## 2026-12-30 RuntimeStateMigrationRegistry audit precision correction

The source already caps each module/schema/migration identifier at 128 ASCII bytes through validate_identifier. The remaining unbounded dimension is total validator/edge/ID registration count; once hard count caps exist, aggregate retained identifier bytes are finite. Planning audit §70/§72 was corrected; no runtime source changes.


## 2026-12-30 PV-47 audit disposition checkpoint

The audit's final disposition now reflects ADR-024 §17's absolute max_live_neurons/max_synapses and region/quota-map ceilings. The RuntimeStateMigrationRegistry finding was narrowed to unbounded registration counts; its individual identifiers already have a 128-byte ASCII cap. Audit checkpoint 75a5cbb3636b8612167ba539bcc0700da5ba1054 requires fresh exact-head CI. No Rust source/tests/Cargo/runtime changes; PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 future M07 B-tree fixture matrix

Planning audit §73 now enumerates the six exact proposed M07 BTreeMap owner instances and their hard ceilings: RegionMap and each regional budget map 10M (height 8 / <=10 nodes per vacant insert), CandidateMap and CooldownMap 1M (height 7 / <=9), RetentionMap 100M (height 9 / <=11). The two RegionId-to-usize maps are separate simultaneous owners sharing one exact node Layout family and must be charged together. Candidate evidence Vecs, audit VecDeque and wire DTO arrays are separate allocation families. Combined maximum-owner, +1 pre-admission, canonical wire validation, exact per-target Layout and continuous-peak fixtures are documented; no measurements or implementation tests were run. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 aggregate B-tree admission correction

Planning audit §74 and SNP-ALLOC-060 correct the §73 combined-owner instruction: per-family M07 map ceilings are independent and do not imply that all six maxima fit under the 1 GiB aggregate snapshot working-set budget. The fixture now separates exact-limit/+1 preflight per family, a budget-feasible combined-owner case (including both same-Layout regional budget maps), and an aggregate-over-budget rejection before allocation. Encode/decode/migration owner lifetimes and DTO/runtime materialization are separately accounted. Documentation-only; no maximum-sized maps, recorder, tests, benchmarks or measurements were run; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 two-stage family/aggregate admission clarification

SNP-ALLOC-061 separates each M07 family's count-only ceiling result from aggregate 1 GiB admission. Exact ceiling passes the family count gate; ceiling+1 fails it; exact ceiling may still be rejected by phase-specific aggregate admission before allocation. In particular, RetentionMap's 100M ceiling does not promise a 100M-node allocation. No maximum-sized collection, tests, benchmarks or measurements were run; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


Allocator free-list validation ceiling correction (planning audit §76): snapshot restore rejects `slots.len() > u32::MAX`, so a free-list BTreeSet whose entries must all reference accepted slots has a decode-side maximum of `u32::MAX`, not 2^32. The theoretical runtime terminal slot index `u32::MAX` remains outside the current snapshot restore guard. B-tree height 11 and the 13-node single-insert bound are unchanged. Documentation-only; no Rust source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 M07 exact-head CI and B-tree ceiling recheck

Exact head `b1d81ae59cc86b7531b735ca4ad37abccef5d57a` passed Documentation CI #52618332198 on Ubuntu/Windows and Rust CI #52618332204 on Windows 2025/Ubuntu 24.04. Rust quality steps (format, workspace compilation, Clippy, all-features Clippy, unit/integration tests, docs, target builds and smoke operations) completed successfully. Full M06-003 MB-001..009 benchmark matrix was SKIPPED and is not claimed as executed.

Read-only recheck of planning audit §§66/71/73/76 found the B-tree structural ceilings internally consistent: 10M→height8/10-node insert bound; 1M→height7/9-node bound; 100M→height9/11-node bound; snapshot free-list validation u32::MAX→height11/13-node bound. These are conditional structural node counts, not byte or peak-memory evidence. No additional numeric discrepancy found; no source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 pending-bucket spare-capacity double-count correction

ADR-024 §19 had two terms for the same restored per-delivery-step event-bucket Vec spare backing: `decoded_pending_vec_spare_bytes` and `decoded_runtime_pending_bucket_vec_spare_bytes`. The former already specifies exact-capacity bucket construction and a zero spare-byte result; the latter was a duplicate growth-bound charge. Removed the duplicate term from all aggregate formulas and clarified SNP-ALLOC-049 as an exact-capacity/zero-spare oracle. This is a documentation-only correction; PV-47/PV-50/PV-45 remain OPEN and the Planning Gate remains BLOCKED.


## 2026-12-30 PV-47 pinned B-tree occupancy source verification

Rechecked pinned Rust 1.100.1 `alloc::collections::btree` source: B=6, capacity 11, minimum 5 keys in non-root nodes, 12 internal child slots, and recursive split/root-growth behavior. This independently confirms the §71 height formula `2×6^h−1` and conditional h+2 single-insert node bound. Numeric structural ceilings are unchanged. This does not provide per-type node Layout or peak allocation measurements; SNP-ALLOC-032 remains proposed/unexecuted and PV-47 remains open.


## 2026-12-30 PV-47 pinned Rust B-tree occupancy source verification

Independently checked the exact pinned Rust 1.100.1 B-tree implementation: B=6, node capacity 11, non-root minimum 5 keys, internal nodes have 12 child-pointer slots, and single-key insertion recursively splits full ancestors and creates a new root when needed. The minimum-key recurrence is now stated explicitly: non-root M(0)=5 and M(h)=5+6M(h−1)=6^(h+1)−1; root N_min(0)=1 and N_min(h)=1+2M(h−1)=2×6^h−1. This confirms the existing height and h+2 insertion-node ceilings, without supplying concrete per-type Layout or peak-allocation evidence. SNP-ALLOC-032 remains proposed/unexecuted; PV-47 remains open. No source/tests/Cargo/runtime changes.


## 2026-12-30 PV-47 pending-bucket fixture reconciled with single spare-capacity term

Cross-document verification found that canonical SNP-ALLOC-049 still described the superseded geometric-growth term `decoded_runtime_pending_bucket_vec_spare_bytes`, despite ADR-024 §19 and planning-audit §77 having removed it as a duplicate. Updated SNP-ALLOC-049 to require exact-size bucket construction, `capacity() == len()` across partition/order fixtures, zero `decoded_pending_vec_spare_bytes`, and distinct ownership/lifetime records for DTO Vecs, runtime buckets, B-tree nodes and the event-ID BTreeSet. Any alternative builder must pre-admit exact requested-Layout excess under the single authoritative term; no second growth term is allowed. Documentation-only; fixture remains proposed/unexecuted, and PV-47/PV-50/PV-45 remain open with the Planning Gate blocked.


## 2026-12-30 PV-47 nested candidate-evidence buffer ownership gate

Extended SNP-ALLOC-036 to prove that each decoded `CandidateSnapshot.evidence` Vec backing allocation is transferred into `CandidateState.evidence` without a second live evidence-record buffer. The 256 B evidence row charges live evidence elements once; `decoded_dto_vec_spare_bytes` charges only backing slack; CandidateMap node Layout charges the inline CandidateState/Vec descriptor. If restore copies or reallocates evidence records, a distinct phase-specific second-buffer charge is required before acceptance. The fixture also cross-checks the M07 audit Vec-to-VecDeque backing transfer with SNP-ALLOC-034. Audit §79 records this as a required proof, not a completed measurement. Documentation-only; no Rust source/tests/Cargo/runtime changes; SNP-ALLOC-036 remains proposed/unexecuted and the Planning Gate remains blocked.


## 2026-12-30 PV-47 pinned Vec-to-VecDeque ownership-transfer source proof

Verified current M06 `LearningEventLog::from_snapshot()` validates the borrowed DTO events and then transfers `snapshot.events.into()` into its runtime VecDeque. Pinned Rust 1.100.1 implements `From<Vec<T, A>> for VecDeque<T, A>` by reusing the Vec raw pointer/length/capacity/allocator and documents O(1), no-reallocation, no-additional-allocation conversion. Audit §80 records this source-backed M06 proof and explicitly keeps the future M07 audit FIFO and candidate-evidence transfers as unimplemented, unexecuted fixture obligations. This confirms the accounting rule without claiming recorder measurements or M07 implementation. Documentation-only; Planning Gate remains BLOCKED.


## 2026-12-30 PV-47 pending-event restore DTO/runtime overlap audit

Audit §81 records that the current `SparseGraph::from_snapshot()` consuming iterator retains the typed pending-event DTO Vec backing allocation throughout the restore loop while newly constructed runtime bucket Vecs, pending BTreeMap nodes and the event-ID validation BTreeSet are being allocated. These are distinct live owners: DTO spare bytes belong to `decoded_dto_vec_spare_bytes`, runtime bucket spare bytes to the single `decoded_pending_vec_spare_bytes`, and both tree families to `decoded_btree_node_charge`; consuming iteration is not a backing-buffer transfer. Current `or_default().push()` also does not satisfy the proposed exact-capacity bucket contract, so zero runtime spare capacity cannot be claimed before implementation/instrumentation. The exact-capacity builder must precompute group lengths with its own workspace admitted, preserve arbitrary valid input ordering/validation semantics, and prove complete owner lifetimes. Documentation-only; SNP-ALLOC-049 unexecuted and Planning Gate remains BLOCKED.


## 2026-12-30 PV-47 Store and codec migration lifetime discrepancy

Audit §82 identified that current Store and codec scopes do not follow the sequential ownership schedule assumed by ADR-024 §19. `save_internal()` retains both inspected slot states (valid-slot envelope Vecs and decoded RestoredNetworks, or invalid diagnostics) through encode, validation and publication. Store migration retains both inspected slot states and a clone of the selected source envelope through codec migration/final validation/publication, and does not release the source clone before final validation. In the codec's v1→v2 edge, the outer migration loop's decoded network, the inner `migrate_v1_to_v2()` decoded network, and the output-validation decoded network can overlap (three RestoredNetworks); v2→v3 can overlap two. These are source-derived lifetime findings, not allocation measurements. SNP-ALLOC-057/058/059 must cover exact owner identities/drop points and cross-platform cases; ADR-024 §19 formulas cannot be treated as current-source evidence until implementation order is reconciled. Documentation-only; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain open and Planning Gate remains blocked.


## 2026-12-30 PV-47 snapshot envelope double-buffer source audit

Audit §83 records that current v1, v2 and v3 snapshot writers serialize into a bounded payload Vec, then allocate a second final envelope Vec and copy the payload while the original payload buffer is still live. The current bounded writer limits payload length but is not the single-buffer envelope writer required by ADR-024 §19; payload and final-envelope backing allocations overlap. The correction must apply to every schema writer and preserve exact historical bytes, checksums and error behavior. SNP-ALLOC-050 remains required for allocation identity, no-copy/no-reallocation and lifetime proof on Linux/Windows. Documentation-only; no source/tests/Cargo/runtime changes, and PV-47/PV-50/PV-45 remain open with the Planning Gate blocked.


## 2026-12-30 PV-47 migration decode-call multiplicity audit

Audit §84 compared the current migration call graph with SNP-ALLOC-058. The v1→v2→v3 codec path performs seven full decodes: initial source validation, outer v1 decode, nested helper v1 decode, helper v2 output validation, duplicate outer v2 output validation, outer v2 decode for the next edge, and outer v3 output validation. The v2→v3 codec path performs three decodes: initial source validation, outer v2 edge decode, and v3 output validation. Store's generation-patched final decode is an additional Store phase where invoked, not a codec call. This exceeds the fixture's intended one source decode per edge plus one final validation schedule and confirms duplicate decode work beyond the simultaneous-owner overlap in §82. Source-derived only; no decode counter/tests/runtime changes. Planning Gate remains blocked.


## 2026-12-30 PV-47 normal Store-load owner lifetime audit

Audit §85 records that current `SnapshotStore::load()` calls `inspect_slots()` and retains both slot states (both envelope Vecs and both decoded RestoredNetworks) through winner selection and return construction, then moves only the selected network into `LoadedSnapshot`. The losing decoded network and both envelope buffers remain live until function return. A sequential one-live-network recovery design must preserve generation selection, exact equal-generation byte equality/conflict behavior, unsupported-version precedence, invalid-peer recovery diagnostics and selected-envelope digest. Extend SNP-ALLOC-012/057 with successful load and recovery/error cases plus exact owner/drop instrumentation on Linux/Windows. Source-derived only; no recorder, tests, measurements or Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 recovery fixture ownership and exact tie comparison

- Corrected the §85 follow-up mapping: SNP-ALLOC-057 is the lock-file/open-handle lifetime fixture, not a slot-recovery fixture. Recovery semantics belong in SNP-ALLOC-012 and SNP-ALLOC-058.
- Tightened SNP-ALLOC-012/058 to cover both generation orderings, equal-generation identical/conflicting complete envelopes, valid+invalid in both directions, valid+missing, both missing/invalid, and unsupported format/schema precedence (including A-before-B when both are unsupported).
- ADR-024 §19 now explicitly requires a bounded exact full-envelope comparison for equal-generation slots; matching digests are not accepted as proof of byte equality. The winner is reread/decoded once and its envelope buffer is dropped after digest calculation. Comparison handles/buffers and exact owner lifetimes must be included in the recovery phase charge.
- Source-derived planning correction only. No recorder, test, benchmark or runtime measurement was run; no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 exact comparison phase charge correction

- A second pass found that §86 had specified bounded exact equal-generation comparison in prose, but the §19 recovery phase maximum did not yet include its two opened File owner Layouts and two chunk buffers.
- Added store_equal_generation_compare_phase_charge to the selection maximum: two target-sized File Layouts plus two fixed buffers, each min(65,536 B, max_envelope_bytes). Common Store handle/path/fixed metadata terms remain counted once.
- SNP-ALLOC-012 now pins the exact chunk-size bound and both file-owner Layouts. Exact byte comparison remains required; matching digests are insufficient.
- Documentation-only; no recorder/tests/benchmark/runtime measurement and no Rust source/tests/Cargo/runtime changes. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 comparison read inherits no-follow and fixed-read requirements

- Equal-generation exact comparison must use the same SNP-ALLOC-038 atomic no-follow open and opened-handle metadata rules as ordinary slot reads; it must not use path-check plus ordinary File::open.
- Comparison reads also inherit SNP-ALLOC-047 exact-length pre-admission, read_exact and stack-sentinel growth detection. Short read/growth fails closed without an unbudgeted retry.
- The Store lock remains cooperative only. ADR-024 §20/23 private-directory/cooperating-writer preconditions remain; no hostile external namespace mutation guarantee is claimed.
- Fixture ownership: SNP-ALLOC-012 selection/comparison; SNP-ALLOC-038 no-follow/path replacement; SNP-ALLOC-047 fixed read/growth; SNP-ALLOC-057 persistent lock identity/cooperation. Existing source still does not satisfy 038/047. Documentation-only; no Rust changes or tests run. Planning Gate remains BLOCKED.


PV-47 / Store recovery read-phase correction (2026-12-30): ADR-024 §19 now explicitly charges the per-slot File owner Layout that overlaps each ordinary exact-length read and selected-winner reread, not only the two comparison File owners. The new slot_read_open_phase_charge is included in the per-slot selection maximum; the File must close before decode, while opened-handle metadata and the stack sentinel remain within the existing fixed reserve. SNP-ALLOC-012 pins ordinary-read, winner-reread and comparison owner lifetimes separately. Documentation-only; no tests/recorder/measurements or Rust source changes. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


PV-47 / persistent Store lock-owner correction (2026-12-30): source confirms SnapshotLock { file } is retained for the full load/save/migration operation. Added its inline Layout to common store_handle_live_charge; the embedded File is counted once, while native kernel lock state is reported separately. SNP-ALLOC-012/057 now pin this persistent owner and its budget admission. Documentation-only; no tests/recorder/measurements or Rust source changes. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


PV-47 / co-live slot-read scratch correction (2026-12-30): the ordinary read phase now charges the opened slot File + exact byte slice + 65,536 B bounded metadata/read/sentinel/error scratch simultaneously. A max of File+buffer and buffer+scratch was insufficient because it omitted their overlap. SNP-ALLOC-012 pins the combined owner set and File close-before-decode. Documentation-only; no runtime/test/recorder/benchmark execution. PV-47/PV-50/PV-45 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Store diagnostic and path-scratch owner audit

Planning audit §92 reconciles ADR-024 §19 with the current Store source. The parser-error→codec-message and codec-message→Store-message overlaps are sequential alternatives, while later slot selection has separate retained-owner peaks: both invalid diagnostic buffers, or valid slot state + original invalid diagnostic + cloned report diagnostic. ADR-024 now defines these owner sets instead of leaving `store_slot_final_diagnostic_selection_peak` as an unexplained term. The path-scratch contract now explicitly sums simultaneously live transient path/name buffers per phase, including cleanup OsString/lossy String/entry PathBuf, tempfile/destination paths, and both Windows UTF-16 replacement buffers; persistent Store directory backing remains charged once. SNP-ALLOC-012/058/059 are extended without new fixture IDs. This is source-derived documentation only: no recorder, tests, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. Current source remains non-conforming; PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 persistent Store directory path charge definition

ADR-024 §19 now defines `store_directory_path_buffer_bytes` as the requested Layout bytes of the persistent canonical Store directory PathBuf backing allocation at actual retained capacity. Its inline descriptor is already included in `size_of::<SnapshotStore>()`; the backing allocation is counted once and remains distinct from transient joined/temp path buffers. Planning audit §93 records the symbol-definition check. Documentation-only; no source/tests/Cargo/runtime changes or measurements. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Store path-term partition and diagnostic clone Layout

Planning audit §94 corrects two ownership definitions in ADR-024 §19. Generic residual Store path scratch no longer includes tempfile Builder/name/candidate/TempPath/create-open allocations, which remain solely in the tempfile-specific term; cleanup enumeration and Store-open path conversion retain their own exclusive terms. This prevents overlapping formula categories without dropping destination/replacement paths. The invalid diagnostic original is charged by actual retained capacity, while its report clone is charged by UTF-8 byte length according to pinned Rust 1.100.1 String/Vec clone source; recorder confirmation remains required. SNP-ALLOC-012/056/059 receive the matching owner-partition oracle. Documentation-only; no tests/recorder/measurements or Rust source changes. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 SnapshotLock owner single-charge correction

Planning audit §95 reconciles the common Store owner formula with later fixed-reserve prose. The SnapshotLock/File inline Layout belongs only to `store_handle_live_charge`; 65,536 B phase reserves exclude it and cover bounded metadata/error plus phase-specific tempfile wrapper/Builder owners. Kernel handle/lock state remains separately reported. SNP-ALLOC-012/056/057 pin the one-owner lifetime and charge. Documentation-only; no tests/recorder/measurements or Rust source changes. PV-45/PV-47/PV-50 remain OPEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Store phase maximum / fixed-reserve partition cross-check

Planning audit §96 and workstream §303 reconcile ADR-024 §19's cleanup, slot-selection, save and migration phase formulas against the current Store source. The proposed operation formulas take the maximum of sequential phases rather than summing them; common Store/lock owners are included once per phase; cleanup enumeration, residual Store paths and tempfile Builder/path allocations have exclusive charge categories. Fixed 65,536 B reserves are phase-specific and exclude SnapshotLock/File already counted by store_handle_live_charge. The two reserves in final validation cover distinct decoder fixed-owner and retained bounded selection/report bookkeeping.

No further duplicate or missing common charge was established, so no new formula term was added. Current source remains non-conforming to the proposed sequential schedule: save/migration retain inspect_slots() states, and migration clones the selected source bytes and retains them through final validation. SNP-ALLOC-012/055/056/057 retain separate selection, cleanup, tempfile and lock fixture responsibilities. Source-derived documentation only; no tests/recorder/benchmarks/measurements and no Rust source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Store-open sequential scratch maximum

Planning audit §97 found and corrected an overcount in ADR-024 §27: canonicalize-internal scratch and the later metadata path-conversion scratch are sequential alternatives, not simultaneous owners. \`store_open_working_set_charge\` now uses \`store_handle_live_charge + max(store_open_path_scratch_bytes, store_open_metadata_path_scratch_bytes) + 65,536 B\`. The canonical PathBuf backing remains live across both calls and is counted once through the Store handle owner; each transient scratch term excludes it. Synchronized ADR-024, SNP-ALLOC-051/053 and the benchmark specification. This corrects only the aggregate peak arithmetic; the individual canonicalize and metadata peaks remain fully covered. No recorder/tests/benchmarks/measurements or Rust source/tests/Cargo/runtime changes. SNP-ALLOC-051/052/053 remain PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Store-open resolved-path ceiling remains undefined

Planning audit §98 found that current SnapshotStore::open() has no pre-canonicalize path-length admission and the repository does not select a concrete target/runtime-specific canonical resolved-path ceiling or Windows long-path mode. ADR-024 §27 and SNP-ALLOC-051 now require a documented ceiling (Unix byte/component constraints; Windows UTF-16 units, accepted prefix and long-path configuration) that is also supported by later lock/tempfile/replacement APIs. Exact-limit acceptance and limit+1 rejection must occur before canonicalize/metadata/Store construction, including short caller paths resolving through symlink/junction beyond the ceiling. Generic PATH_MAX/MAX_PATH assumptions are insufficient without API/runtime proof. No numeric limit was invented. This remains a planning blocker; no Rust source/tests/Cargo/runtime changes or tests/measurements. SNP-ALLOC-051/052/053 PROPOSED / NOT EXECUTED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Windows long-path CI-mode evidence audit

Planning audit §99 inspected the actual Rust CI matrix: Ubuntu 24.04 and Windows 2025, Rust 1.100.1. The workflow does not configure or record Windows process manifest long-path awareness or effective long-path policy; the runner label does not establish a supported path mode or resolved-path ceiling. No `.cargo/config.toml` exists, and Git/Cargo path settings are not evidence for the Rust process/runtime contract. SNP-ALLOC-051 now requires exact Windows build, manifest/policy, canonical prefix/representation and later metadata/lock/tempfile/replacement compatibility evidence before selecting a numeric ceiling. The ordinary CI workflows do not execute the allocator recorder and cannot prove native `realpath` scratch or the requested-Layout budget; SNP-ALLOC-052 remains open. Documentary audit only; no CI workflow, Rust source/tests/Cargo/runtime changes, recorder, tests, benchmarks or measurements. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 Windows path representation across Store publication APIs

Planning audit §100 traced the canonical Store path through tempfile 3.27.0 and NeuralCore's Windows replacement helper. Tempfile forms candidate paths from the supplied base and uses Windows path APIs; NeuralCore encodes the temporary and destination paths unchanged and calls MoveFileExW without prefix normalization. The exact canonical UTF-16 representation must therefore be proven compatible across metadata, lock, tempfile creation/cleanup and replacement. SNP-ALLOC-051/056 now require end-to-end ceiling and one-unit-over controls through save/migration publication, including same-object/prefix and failure-cleanup checks. Source-level audit only; no Windows runtime probe, tests, recorder, benchmarks, measurements or Rust source/tests/Cargo/runtime changes. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-30 PV-47 canonicalization allocator/runtime source confirmation

Planning audit §101 confirmed the pinned Rust 1.100.1 canonicalization overlap: Unix `realpath(path, NULL)` native C output remains live while Rust copies it into the returned Vec; Windows `fill_utf16_buf` uses a 512-u16 stack buffer, heap spill/growth and overlapping OsString output, with a separate NT-path fallback. SNP-ALLOC-052 now explicitly requires libc/runtime identity capture because the current Ubuntu CI asserts only the GNU target and does not pin libc/kernel build. Before accepting a numeric path ceiling, narrow and assert the runtime support contract or use a bounded path resolver; no numeric limit inferred. No source/tests/Cargo/runtime or CI workflow changes, recorder, tests, benchmarks or measurements. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2026-12-31 PV-47 Linux GNU canonicalization resource model correction

Planning audit §130 corrected the glibc 2.39 source model. The previous ledger entry's three scratch_buffer owners (rname/extra/link), final strdup result and 417,792-byte candidate heap scratch peak were incorrect for glibc 2.39 and are withdrawn. The pinned source allocates rpath with malloc(path_max), may enlarge it with realloc, and returns that same allocation. It also allocates one __alloca(path_max) buffer for each symlink attempt before checking num_links, plus one reusable extra_buf __alloca(path_max). Rust 1.100.1's 384-byte run_path_with_cstr threshold and input CString lifetime remain valid; the returned native rpath overlaps Rust's to_vec copy, while the per-link/extra stack allocations have ended. Native heap/realloc, native stack and Rust allocation domains must be measured separately. No numeric ceiling is accepted; SNP-ALLOC-051/052 remain PROPOSED / NOT EXECUTED, PV-45/PV-47/PV-50 OPEN, ADR-024 PROPOSED / NOT ACCEPTED, SP-001..SP-144 PROVISIONAL / NOT FROZEN, Planning Gate BLOCKED.

## 2026-12-31 PV-47 conditional Linux GNU stack/heap model correction

The generic glibc 2.39 __eloop_threshold() remains relevant, but K bounds the per-symlink alloca count, not a set of growable heap scratch buffers. Since the per-link alloca occurs before the counter check, K+1 per-link buffers may be allocated, plus one extra_buf. If path_max=4096 and K=40, (K+2)*path_max = 172,032 bytes is a source-level stack candidate before frame/compiler overhead; it is not an accepted budget. The heap rpath allocation starts at malloc(path_max), may grow through realloc (with potential moving old/new overlap), and is the returned native result. Its maximum request still requires exact path/kernel contract proof and runtime evidence. The old 262,144/8,192/16,384 scratch capacities and 417,792-byte peak are invalid for this glibc version. No runtime probes, measurements, tests or source/Cargo/runtime/CI changes.

## 2026-12-31 PV-47 procfs/FUSE readlink source-bound refinement

Planning audit §104 checked Linux v6.8 special-filesystem implementations. Procfs textual readlink is bounded by a PATH_MAX d_path buffer (maximum PATH_MAX-1 payload bytes); magic-link following may use nd_jump_link(). FUSE readlink uses one base page and caps its response at PAGE_SIZE-1, which is 4095 bytes on x86_64 with 4 KiB base pages. These findings narrow the §103 uncertainty but do not prove a universal VFS cap for all filesystem implementations, mounts or kernel/page-size configurations. PV-47 remains blocked until the Store path enforces an allowlist covering every filesystem/mount crossing or uses a bounded resolver; exact glibc threshold/build and allocator peak validation also remain required. No runtime probes, tests, measurements or source/Cargo/runtime/CI changes.
## 2026-12-31 PV-47 Linux glibc threshold source-history cross-check

Planning audit §105 checked the upstream March 2025 glibc simplification: upstream states Linux __eloop_threshold() is always 40, checked on x86_64-linux-gnu. This supports K=40 as the Linux glibc 2.39 symlink-attempt threshold; in the corrected model K governs repeated native stack alloca, not the withdrawn heap scratch-buffer formula. The exact Ubuntu runner package/build remains to be captured as a reproducibility guard. This does not close filesystem allowlist, input/cwd limits, native allocation/realloc overlap or preflight admission. PV-47 remains OPEN. No runner probe, tests, measurements or source/Cargo/runtime/CI changes.
## 2026-12-31 PV-47 Linux directory-FD alternative

Planning audit §106 recommends evaluating openat2 RESOLVE_NO_SYMLINKS plus a retained Store directory FD as a Linux alternative to proving every filesystem readlink target. It blocks ordinary and magic-link traversal, removing the glibc realpath scratch-growth premise if all later operations become dirfd-relative. Current Store source still uses path joins, tempfile_in, path-based metadata/open/read_dir/remove/rename; these must all be converted, with fstat/fstatfs, final filesystem durability allowlist, fail-closed openat2 availability, and complete lock/temp/cleanup/atomic-publish tests. RESOLVE_NO_XDEV is not suitable for absolute paths rooted at '/' unless all mount crossings are intentionally forbidden; it fits a trusted base-dirfd relative-path API. SNP-ALLOC-062 records the proposed oracle. No source/tests/Cargo/runtime/CI changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 PV-47 dirfd lock and dependency follow-up

Planning audit §107 confirms current `SnapshotStore` clones a PathBuf, while each lock acquisition opens a fresh lock-file File and explicitly unlocks it on Drop. A retained shared directory FD must not become a shared lock FD: open the lock basename relative to dirfd for every operation. Preserve file-sync → same-directory atomic rename → directory-sync ordering and the post-publish durability-uncertain state. Cargo.lock already contains rustix 1.1.6 transitively via tempfile 3.27.0, but Cargo.toml does not declare it; rustix safe dirfd wrappers are a promising candidate only after direct dependency, exact API/features and lint review. Cleanup enumeration must use a separately opened directory handle (dup shares directory offset), and tempfile TempPath needs an equivalent bounded RAII owner. SNP-ALLOC-063 records tests and memory ownership. No source/tests/Cargo/runtime/CI changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 PV-47 fixed-buffer cleanup enumeration candidate

Audit §108 verifies rustix 1.1.6 RawDir uses a caller-owned fixed MaybeUninit buffer, returns borrowed CStr filenames, and does not grow its buffer; it needs `fs`, not `alloc`. This is a stronger bounded-memory candidate than std read_dir/alloc-backed Dir. Use a fresh openat(dirfd, ".") directory OFD (not dup), iterate without per-entry String/PathBuf, and unlinkat through the retained Store dirfd. Fixed buffer size must be grounded in the supported filesystem name-length contract; Errno::INVAL must fail closed, and d_type is not sufficient proof of regular-file type. SNP-ALLOC-064 records the proposed oracle. No source/tests/Cargo/runtime/CI changes. PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 PV-47 bounded dirfd temp-file owner

Audit §109 records that tempfile 3.27.0 uses six random name characters, up to 65,536 attempts, reseeds after three failed creates, and TempPath Drop performs path-based remove_file. The Linux dirfd design must replace Builder/tempfile_in and TempPath. Cargo.lock already resolves getrandom 0.4.4 transitively; a direct Linux dependency could fill a fixed 16-byte buffer and encode a bounded 32-hex-character basename. Candidate openat uses CREAT|EXCL|NOFOLLOW and 0600; bounded RAII owns dirfd/name/armed state, Drop uses unlinkat, rename success disarms before directory fsync. Current stale-temp cleanup runs only after exclusive lock acquisition in save/migration, not at Store open or shared load. This changes name randomness/retry policy and needs security review. SNP-ALLOC-065 records tests. No Cargo/source/tests/runtime/CI changes; PV-47 remains OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 PV-47 stale-temp cleanup trigger correction

Audit §110 corrects §109: `cleanup_stale_temps()` is called only from `save()` and `migrate_to_current()`, after exclusive lock acquisition. It is not called by Store open or shared load. Crash leftovers survive open/read and are cleaned by the next successful exclusive save/migration; lock-busy must leave them untouched. SNP-ALLOC-066 records the required trigger/ordering tests. No source/tests/Cargo/runtime/CI changes; PV-47 remains OPEN.


## 2026-12-31 PV-47 no-follow descriptor classification

Audit §111 verifies rustix 1.1.6 exposes O_PATH and O_NOFOLLOW. Linux O_PATH|O_NOFOLLOW yields a descriptor to a final symlink itself, and fstat is supported; candidate cleanup can classify entries without opening contents/device nodes, then unlinkat only regular files. The fstat-to-unlink name interval remains raceable by non-cooperating directory writers, so private/stable Store directory assumptions remain mandatory. Slot reads must use openat RDONLY|NOFOLLOW then fstat the same FD. SNP-ALLOC-067 records tests. No source/tests/Cargo/runtime/CI changes; PV-47 remains OPEN.


## 2026-12-31 SnapshotStore directory-FD lifecycle parity audit

Source recheck: `SnapshotStore` Clone duplicates the current `PathBuf`, while each lock acquisition opens a fresh lock `File` and `SnapshotLock::drop()` explicitly unlocks it. Stale-temp cleanup is invoked only by `save_internal()` and `migrate_to_current()` after exclusive lock acquisition; `open()` and `load()` do not clean. Save/migration use `tempfile_in`, then path-based rename and parent-directory path open + sync. Any directory-FD proposal must preserve this lifecycle, lock ownership, temp RAII cleanup, atomic publication, and pre-/post-publication failure distinction. Audit §112 and SNP-ALLOC-068 record the parity requirements. Documentation-only; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 Linux filesystem admission and durability gap

Audit §113: `fstatfs` filesystem magic alone cannot prove mount options or crash durability. OverlayFS has auto/strict/volatile fsync modes; volatile mounts are not crash durable. NFS and SMB flock semantics vary by kernel, client options and server behavior. Initial candidate policy rejects OverlayFS, NFS, SMB/CIFS, FUSE and unknown types; ext4/XFS/Btrfs remain candidates pending exact runtime and crash-durability evidence. SNP-ALLOC-069 records admission tests. This is proposed only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Linux mount identity and effective-option inspection boundary

Audit §114: statx can identify the mount containing an opened Store directory FD but does not return effective mount options. statmount option inspection requires CAP_SYS_ADMIN; STATMOUNT_MNT_OPTS is documented since Linux 6.11 and STATMOUNT_BY_FD since Linux 7.0. Therefore privileged mount inspection cannot be a general runtime prerequisite. A mountinfo parser, if used, needs strict fixed bounds and fail-closed handling for escaped fields, malformed/truncated records, duplicate/unmatched IDs, namespace changes, lazy unmount and mount-ID reuse. The retained dirfd remains the sole namespace anchor. Successful fsync calls do not prove physical power-loss survival. SNP-ALLOC-070 captures proposed tests. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Rust std lock backend and platform contract audit

Audit §115 checked pinned Rust 1.100.1 source: Unix File locking uses flock (nonblocking shared/exclusive and unlock); Windows uses LockFileEx over the full range from offset zero and UnlockFile. NeuralCore opens a fresh lock-file File per acquisition and holds it in SnapshotLock; Linux flock ownership is associated with the open file description, so duplicated descriptors are not independent lock owners. Unix and Windows lock semantics require separate tests. Lock-file identity/stability, non-regular objects, symlink/reparse substitution and replacement remain open concerns; NFS/SMB remain excluded pending exact server/client/kernel proof. SNP-ALLOC-071 records proposed tests. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Lock-file identity and process-level test gap

Audit §116: current acquire_lock opens the lock path with read/write/create and truncate(false), then locks it without no-follow open or opened-handle regular-file validation. The direct StoreBusy test only checks same-process exclusive-lock contention and migration non-mutation; it does not prove independent-process behavior, process-death release or Windows backend parity. The lock file must remain persistent and must never be unlinked/recreated during cleanup. SNP-ALLOC-072 captures the required tests. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Fork inheritance and explicit unlock boundary

Audit §117: Linux flock locks belong to an open file description and are inherited across fork. SnapshotLock::drop explicitly calls File::unlock(), which releases the shared lock even if a forked child retains an inherited descriptor. If both parent and child continue Store critical sections, mutual exclusion is lost. Direct fork while a guard is held is unsupported if both sides may continue Store work; child Store access requires fresh exec or closure of inherited lock descriptors. Rust 1.100.1 source check additionally confirms Unix OpenOptions uses O_CLOEXEC and Windows OpenOptions defaults inherit_handle=false; normal std::process::Command should therefore require the child to reopen the lock file. SNP-ALLOC-073 still requires an end-to-end child Store test for busy-while-held and success-after-release. Source-only; no subprocess test executed. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Windows lock-file share-delete identity gap

Audit §118 verified from pinned Rust 1.100.1 Windows source that OpenOptions defaults to FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, and current acquire_lock() does not override it. The default permits rename/delete while the lock handle remains open; because LockFileEx locks the opened file object's byte range rather than pinning the pathname, rename and pathname replacement could split cooperating Store processes across distinct lock objects. ADR-024 §39 proposes denying FILE_SHARE_DELETE while the lock is held; SNP-ALLOC-074 specifies Windows rename-while-locked, replacement-object and handle-identity tests. Source-derived potential race only; no Windows runtime reproduction or test execution. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Windows lock-file reparse-point admission gap

Audit §119 verified current acquire_lock() has no Windows FILE_FLAG_OPEN_REPARSE_POINT. Rust 1.100.1 Windows CreateFile therefore follows an existing symlink by default. The standard-library FileType::is_symlink() only recognizes NAME_SURROGATE reparse tags, so it cannot establish rejection of all reparse objects. Proposed policy: open the reparse point itself, inspect FILE_ATTRIBUTE_REPARSE_POINT from metadata on the same File handle, reject it and non-regular objects, then retain that handle for LockFileEx; test OPEN_ALWAYS with existing and missing lock files (Microsoft documents the flag incompatibility with CREATE_ALWAYS, not OPEN_ALWAYS). ADR-024 §40 and SNP-ALLOC-075 record tests. Source-derived; no Windows runtime reproduction or test execution. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Windows Store-root ancestor reparse boundary

Audit §120: the proposed FILE_FLAG_OPEN_REPARSE_POINT applies to the final lock-file component and does not prove that ancestor path components avoid reparse processing. Current SnapshotStore::open() canonicalizes the Store directory but retains only PathBuf; later lock and other Store operations resolve paths again. A hostile ancestor junction/reparse substitution after construction is therefore not ruled out by the leaf-level flag. ADR-024 §41 requires choosing an explicit threat boundary: private/stable Store-directory ancestors for the Store lifetime, or a supported and tested handle-anchored design for all operations. SNP-ALLOC-076 specifies the stable-root and ancestor-substitution controls; leaf no-follow must not be called whole-path containment. Source-derived limitation, not a reproduced Windows exploit; no Windows runtime test executed. Documentation-only; no source/tests/Cargo/runtime/CI changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.

## 2026-12-31 Windows CreateFile3 path-redirection candidate and OS floor

Audit §121: Microsoft documents CreateFile3 FILE_FLAG_DISALLOW_PATH_REDIRECTS to reject reparse-point/symlink path redirection, with ERROR_PATH_REDIRECTED. Its documented minimum client is Windows 11 24H2 and server is Windows Server 2025. The repository CI includes windows-2025, but no public Windows runtime minimum is declared. CreateFile3 is not a drop-in std::fs::OpenOptions extension; using it only for lock acquisition leaves slot/temp/cleanup/publication path operations uncovered. It also does not pin later path operations to the same directory object after ordinary rename/replacement. ADR-024 §42 and SNP-ALLOC-077 require explicit OS floor, full Store operation coverage, and separate redirection/identity tests. Research only; no Windows runtime experiment, no source/tests/Cargo/runtime/CI changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 Windows Store handle-relative API coverage gap

Audit §122 mapped current Windows Store operations to path-based APIs: lock OpenOptions, slot symlink_metadata plus File::open, tempfile_in, cleanup read_dir/symlink_metadata/remove_file, and MoveFileExW publication. Microsoft documents handle-based directory enumeration and handle-based rename/deletion, but these are separate primitives and do not automatically make the entire current pipeline relative to one retained directory handle. CreateFile3 remains pathname-based; a SetFileInformationByHandle relative rename must separately prove replacement and durability semantics equivalent to the current MoveFileExW MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH contract. ADR-024 §43 and SNP-ALLOC-078 record the operation matrix and tests. Source/documentation audit only; no Windows runtime reproduction/test, no source/tests/Cargo/runtime/CI changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 Windows publication durability scope

Audit §123 compared the current Windows MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) path with candidate handle-relative SetFileInformationByHandle / FILE_RENAME_INFO.RootDirectory. Microsoft documents relative rename/replacement but does not document a MOVEFILE_WRITE_THROUGH equivalent on FILE_RENAME_INFO. MoveFileExW's explicit flush guarantee is stated for copy-and-delete moves; its wording must not be generalized into universal physical power-loss durability for all same-volume rename/storage stacks. Current Windows replacement also lacks a separately represented post-publication directory-flush failure state like Linux. ADR-024 §44 and SNP-ALLOC-079 now require API-scoped confirmation labels, pre/post-publish failure classification, and separate process-crash/OS-crash/power-loss evidence. Documentation/API research only; no Windows runtime/crash/power-loss test, no source/tests/Cargo/runtime/CI changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2026-12-31 Windows same-volume publication contract correction

Audit §124 traced the current save path: tempfile_in(Store directory), complete write, temp-file sync_all(), then MoveFileExW to a slot in the same directory with MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH and no MOVEFILE_COPY_ALLOWED. Microsoft requires MOVEFILE_COPY_ALLOWED for a cross-drive move, so cross-volume copy/delete is not a supported Store publication path; it is a negative control only. The MoveFileExW docs say WRITE_THROUGH waits until the file is actually moved on disk and separately state an explicit flush guarantee for copy/delete; neither should be misquoted. Temp sync_all() flushes file contents before publication, not the directory entry. The reviewed FlushFileBuffers docs do not establish a general unprivileged directory-handle flush equivalent. ADR-024 §45 and SNP-ALLOC-079 clarification record the corrected test scope. Source/API review only; no Windows runtime/crash experiment, no source/tests/Cargo/runtime/CI changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 Cross-platform publication failure classification

Audit §125 found that Linux distinguishes pre-rename errors from post-rename directory-sync errors and returns CommitDurabilityUncertain for the latter; existing Linux tests confirm the new generation is visible while the old slot remains intact. Windows currently maps MoveFileExW false to BeforePublish, but its failpoints run before the API call and do not test a genuine OS API failure. The reviewed API contract documents BOOL failure/GetLastError but does not establish a general no-side-effect guarantee for every failure. CommitReport and MigrationCommitReport are success-only; Windows has no explicit unknown-publication result. ADR-024 §46 and SNP-ALLOC-080 now require genuine Windows failure tests, exact post-call inspection of both slots and file identities, and an unknown-outcome classification where no no-publication guarantee is proven. Source/API review only; no new tests or runtime changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 Windows ambiguous-publication recovery ordering

Audit §126 found that the two-slot selector already chooses the highest valid generation and fails closed for conflicting equal-generation bytes or unsupported versions, while save/migration target the inactive slot. But save_internal() and migrate_to_current() clean stale temp files before slot inspection, and TempPath Drop removes a remaining staged path on return. Thus ambiguous MoveFileExW failure must be inspected under the exclusive lock before temp Drop, stale cleanup or retry. ADR-024 §47 and SNP-ALLOC-081 define exact destination/staged-byte comparisons, a distinct unknown-outcome error, source-slot preservation, two-slot recovery selection and the first-save case. Planning only; no implementation or Windows test executed; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 Two-slot generation selector boundary matrix

Audit §127 confirmed highest-valid-generation selection and inactive-slot-only writes preserve the selected source in ordinary recovery. Equal-generation identical bytes select A; conflicting equal-generation bytes fail closed; unsupported format/schema in either slot blocks fallback even if the peer is valid; and checked generation increment rejects `u64::MAX` before target mutation. Existing coverage includes migration overflow, unsupported schema, newest-generation migration, corrupt-slot fallback and Linux post-replace uncertainty, but focused equal-generation, unsupported-format-with-valid-peer and save-overflow regression tests are missing from the reviewed store test inventory. ADR-024 §48 and SNP-ALLOC-082 record the required byte-preservation matrix. Planning only; no new tests or source changes; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 Windows failed-return classification correction

Audit §128 narrows the prior §126 concern: TempPath cleanup can remove staged evidence but does not itself remove either persistent snapshot slot. The previously active slot remains untouched, and later load selects from the two slots; later save/migration cleans temps before inspecting/selecting slots. The concrete defect is caller-facing classification: `MoveFileExW` FALSE is treated as proven pre-publication although the failure result does not establish that the destination was unchanged. Existing Windows failpoint fires before the API call and cannot prove the ambiguous-return case. ADR-024 §49 and SNP-ALLOC-083 specify destination-unchanged/destination-replaced failure injection, source preservation, subsequent load, retry, migration and initial-save assertions. Documentation-only correction; no source/tests/Cargo/runtime changes. Planning Gate BLOCKED.


## 2027-01-01 Windows replacement adapter test-seam audit

Audit §129 rechecked the actual Windows replacement path and test harness. Both existing failpoints execute before the direct MoveFileExW call; the current child-process test proves only pre-call failure preservation. No injectable adapter or post-call false-return-after-replacement seam was found in the reviewed src/persistence/store.rs. The native FALSE branch maps to BeforePublish, so the ambiguous-publication classification remains unresolved.

ADR-024 §50 and SNP-ALLOC-084 now separate pre-call failpoint coverage, deterministic adapter classification coverage, and genuine Windows API integration evidence. The proposed seam must model unchanged destination, exact complete replacement followed by error, unclassifiable destination, and inspection failure; production must still perform one native call and capture the OS error immediately. Tests must inspect under the exclusive lock before TempPath Drop/stale cleanup, cover both slot orientations plus save/migration/initial save, and assert exact bytes, load selection and retry behavior. No Rust source/tests/Cargo/runtime/CI changes; no Windows runtime experiment. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-01 PV-47 Store-open stack accounting correction

Planning audit §131 found that Store-open admission had no explicit term for additional path-resolution stack usage. glibc 2.39 per-link/extra alloca buffers and the Rust/Windows path-conversion stack workspaces are not heap allocator Layouts. ADR-024 §27 and SNP-ALLOC-051/052/053 now separate canonicalize heap scratch from canonicalize stack usage, and metadata heap scratch from metadata stack usage. The aggregate formula includes the maximum of the two sequential phase sums, plus the common retained Store handle/path owner and fixed bounded metadata/error reserve. The 172,032-byte glibc arithmetic is a source-level candidate only and excludes function-frame/compiler overhead; no accepted stack ceiling or runtime measurement exists. No source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


## 2027-01-01 PV-47 glibc rpath realloc and kernel path-limit candidate

Planning audit §132 cross-checked glibc 2.39's rpath growth branch with Linux v6.8 PATH_MAX/getname_flags/stat lookup. Under explicit P=4096, caller-input <=P-1 and actual readlink-target <=P-1 premises, a growth-triggering component produces a P-or-longer path and the immediate lstat fails; the only realloc request is 2P. A moving realloc plus the P-byte CString gives a conditional 4P=16,384-byte heap-scratch candidate. The separate stack-buffer candidate is (K+2)P+384=172,416 bytes at K=40. Both figures are source-level candidates only and require exact runtime, allocator, stack and no-truncation proof. SNP-ALLOC-085 captures the controls. No runtime probes/tests/measurements or source changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.




## 2027-01-01 PV-47 Windows UTF-16 path working-set audit

Planning audit §133 checked Rust 1.100.1 Windows canonicalization and metadata conversion. The primary fill helper has a 512-u16 (1,024-byte) stack buffer, then spills to a Vec using allocator-selected `reserve` capacity; its result-conversion closure runs while the scratch buffer remains live. The ERROR_INVALID_FUNCTION fallback uses an NT path plus a fixed MAX_PATH-u16 QueryDosDeviceW buffer with no retry/growth on zero return, and creates additional output storage. The later metadata conversion uses `to_u16s` with a capacity request of `OsStr::len()+1`, and may enter `maybe_verbatim`/fill-buffer work. These source facts establish no numeric maximum; UTF-16 resolved-path ceiling, long-path mode, actual Layout/capacity overlap and stack high-water remain to be measured. SNP-ALLOC-086 added. Documentation only; no Windows runtime tests, allocator/stack probes, source/tests/Cargo/runtime/CI changes. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-01 — glibc 2.39 exact release-tag canonicalization correction

The exact annotated glibc-2.39 release tag (target commit ef321e23c20eebc6d6fb4044425c00e6df27b05f) uses three scratch_buffer instances (rname, extra, link), each with 1,024-byte inline stack storage. rname and extra grow-preserve (doubling; later growth via realloc); link growth frees the previous heap allocation before allocating double capacity. readlink retries when n >= bufsize-1 rather than consuming the first full-buffer result. Successful realpath(path,NULL) makes a final strdup while rname scratch remains live, then releases all scratch buffers before returning. Rust's output Vec copy overlaps the returned native result. This source model invalidates the former per-link __alloca(PATH_MAX) model, K+2 PATH_MAX stack candidate and 16,384-byte heap candidate; all are withdrawn. No runtime allocator or stack measurement has run.

Audit §134 / ADR-024 §52 / SNP-ALLOC-087 carry the corrected source model and unexecuted measurement protocol. No runtime tests or measurements; PV-45/PV-47/PV-50 OPEN; Planning Gate BLOCKED.




## 2027-01-01 PV-47 glibc scratch allocation-failure cleanup

Planning audit §136 and SNP-ALLOC-089 now distinguish the exact glibc 2.39 failure transitions: initial grow-preserve malloc failure leaves inline state; later realloc failure frees the old block and resets inline; link growth frees old storage before malloc and resets inline on failure; final strdup failure reaches the shared scratch cleanup epilogue. The future recorder must inject every failure with mixed live-owner states and prove free order, errno and zero outstanding allocations. This is source-derived test design only; no allocator fault injection or runtime tests ran. Documentation-only; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.




## 2027-01-01 — glibc 2.39 historical budget text reconciled

Planning audit §137 explicitly withdraws the stale rpath/realloc/per-link-alloca model and its 16,384-byte heap and 172,032/172,416-byte stack candidates from older §§102–105/130–132 and SNP-ALLOC-052/085. The exact release-tag source model in §§134–136 and SNP-ALLOC-087/088/089 is authoritative: three scratch_buffer owners, distinct grow/grow-preserve behavior, final strdup overlap, then native-result/Rust-Vec overlap after scratch cleanup. ADR-024, canonical fixtures and benchmark spec now carry matching correction notices. This is documentation consistency work only; no runtime allocator/stack evidence or tests were run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 — Linux symlink input boundary / readlink provider scope

Planning audit §138 pins Linux v6.8 symlink()/symlinkat() target handling: getname() enforces PATH_MAX including NUL, so the syscall target-input ceiling is 4,095 bytes with PATH_MAX=4096. This is not a universal bound on readlink results from mounted/imported filesystem providers; do_readlinkat passes the requested buffer to VFS/inode readlink. SNP-ALLOC-090 now separates syscall-created local boundary tests from provider-specific readlink tests. For a 4,095-byte local target, source-derived glibc link scratch growth is 1,024→2,048→4,096→8,192; this is not a measured peak. No runtime tests, allocator recorder or stack probe ran. Documentation-only; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


## 2027-01-01 — Linux readlink exact-fit/truncation semantics

Planning audit §139 adds the Linux v6.8 default VFS behavior: readlink_copy returns min(actual target length, buflen), with no NUL terminator. A return equal to buflen is ambiguous between exact fit and truncation, explaining glibc 2.39's grow/retry on n >= capacity-1. Custom inode readlink implementations require separate provider tests. SNP-ALLOC-090 now includes exact-fit and one-byte-over boundaries, recording actual target length independently from syscall return. Source-only; no runtime tests. Planning Gate remains BLOCKED.

## 2027-01-02 — Linux VFS custom-readlink dispatch scope

Audit §140 confirms Linux v6.8 `vfs_readlink()` calls a custom inode `i_op->readlink` directly when the default-readlink flag is unset; otherwise it obtains the link body and uses `readlink_copy()`. The default exact-fit/truncation behavior therefore cannot be generalized to custom providers. SNP-ALLOC-090 now requires provider-by-provider dispatch classification, pinned kernel/provider/mount identity, callback source review and request-1/request/request+1 runtime tests with actual target length separate from syscall return. Supported-provider inventory and custom callback runtime evidence remain outstanding. Source-only; no runtime tests, allocator/stack probes or benchmark. Documentation-only; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### 2027-01-02 — Linux v6.8 symlink provider classification

Added audit §141 and SNP-ALLOC-090 provider-classification addenda. Pinned v6.8 source classifies ext4/XFS/Btrfs as `get_link` providers using default VFS readlink-copy semantics; procfs PID/map-files links use custom `readlink`; FUSE uses `get_link` with its separate page/daemon response bound. This does not accept an ext4/XFS/Btrfs filesystem allowlist and does not prove runtime behavior, mount-option safety, locking or crash durability. Complete path-component/mount admission remains unresolved. No Rust source/tests/Cargo/runtime/CI changes; PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### 2027-01-02 — Linux openat2 mount-crossing policy clarified

Planning audit §142 distinguishes RESOLVE_NO_SYMLINKS (reject all symlink/magic-link traversal) from RESOLVE_NO_XDEV (reject mount and bind-mount crossings). This corrects the scope of §141: intermediate mount providers matter to the legacy path-based canonicalizer/readlink model, but not as readlink providers under no-symlink dirfd admission. The final opened Store directory FD identifies the filesystem used by subsequent dirfd-relative operations; its lock/durability contract still requires independent evidence. Two unaccepted API choices are now specified: absolute path with mount crossings allowed, or trusted-base relative path with BENEATH+NO_XDEV+NO_SYMLINKS. Fixture/benchmark protocols updated; no implementation or runtime tests. PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


### 2027-01-03 — rustix 1.1.6 openat2 wrapper and unsupported-kernel handling

Audit §143 confirms rustix 1.1.6 exposes `fs::openat2` returning `OwnedFd`, but the current Cargo.lock contains it only transitively through tempfile 3.27.0; NeuralCore has no direct rustix dependency. rustix documents that it does not dynamically detect openat2 support and that callers must handle `NOSYS`. SNP-ALLOC-091 now requires Linux target/backend compilation, ENOSYS behavior on a kernel without openat2, exact errno and race/topology cases, retained-FD proof and no unrestricted fallback. This is source/API review only: no Cargo/source/runtime/test changes, compile test or benchmark. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — open_how ABI size and errno taxonomy

Audit §144 pins Linux v6.8 `open_how` to 24 bytes and separates structure-size compatibility from syscall availability. Added SNP-ALLOC-092 and benchmark controls: too-small size / invalid flags may yield EINVAL; nonzero unknown tail or over-PAGE_SIZE may yield E2BIG; absent syscall yields ENOSYS; seccomp denial may yield EPERM. These are distinct causes and all admission errors fail closed; no weakening flags or unrestricted fallback. rustix 1.1.6 constructs the structure internally, so arbitrary size negotiation requires a separate harness. Source-only; no compile, ABI, seccomp, kernel runtime tests or benchmarks. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED.


### 2027-01-03 — rustix backend/target matrix and exact-version evidence boundary

Audit §145 records the lockfile identities for rustix 1.1.6, linux-raw-sys 0.12.1 and libc 0.2.192. The 1.1.6 release README documents linux_raw's supported Linux architecture set, default backend selection on those targets, explicit use-libc selection and caller handling of NOSYS. SNP-ALLOC-093 now requires target/backend compile coverage, direct openat2 syscall-path verification, errno preservation and no weaker fallback. Exact source-level backend verification against the checksum-pinned 1.1.6 archive remains OPEN because currently browsable backend source snapshots are not proven to be that exact artifact. Documentation-only; no crate extraction, compile, syscall trace, runtime tests, source/Cargo changes or benchmarks. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — NeuralCore Linux target and openat2 CI coverage

Audit §146 narrows immediate Linux backend validation to the repository's actual CI target, x86_64-unknown-linux-gnu; Windows x86_64 is separate. rustix 1.1.6 remains only a transitive tempfile dependency, and the general workspace CI / --all-features does not establish a direct openat2 integration or use-libc backend test. SNP-ALLOC-093/094 now require explicit target/backend identity, a direct rustix fs-feature probe, syscall-path tracing, errno preservation and no weaker fallback. Documentation-only; no feature-tree command, probe, syscall trace, source/Cargo changes, runtime tests or benchmark. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



### 2027-01-03 — Exact rustix 1.1.6 openat2 errno and fallback audit

Audit §147 inspected the official rustix v1.1.6 release tag (source commit `4a563ad698b2c20ff848515821023d2265a788d0`). The `linux_raw` backend directly calls `__NR_openat2` and decodes Linux negative errno values; the Linux libc backend calls `syscall(SYS_OPENAT2)` and reads errno after the `-1` failure sentinel. Both keep `ENOSYS` and `EPERM` distinct. Neither openat2 path uses a weaker fallback; do not confuse this with unrelated rustix libc APIs that intentionally use `weak_or_syscall!` or `NOSYS` fallback branches. SNP-ALLOC-095 and benchmark controls now require separate unsupported-syscall/seccomp cases and syscall traces proving no fallback. This closes the exact release-tag source-review subcase, but the Git-tag source has not yet been byte-for-byte matched to the crates.io archive checksum. No compile, archive comparison, seccomp/kernel runtime test, syscall trace, source/Cargo/runtime change or benchmark. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.



### 2027-01-03 — rustix 1.1.6 archive-to-tag verification boundary

Audit §148 records that rustix v1.1.6 Git tag commit `4a563ad698b2c20ff848515821023d2265a788d0` and Cargo.lock archive SHA-256 `e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa` are separate evidence. The review environment could not retrieve the crates.io archive, so no archive hash or extracted-source comparison has been performed. SNP-ALLOC-096 now defines a clean-runner cargo-fetch/hash/extract/source-compare procedure. Do not claim archive provenance verified until the procedure passes. No dependency/source/runtime/CI changes, compile, checksum calculation or benchmark. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Retained directory FD and Store operation closure

Planning audit §149 compared rustix v1.1.6 `openat2`/ *at API contracts with current-main `src/persistence/store.rs`. `openat2` returns `OwnedFd`, but generic `AsFd` does not guarantee a retained directory root. Existing Store operations after canonicalization still use path-based lock/slot/temp/cleanup/rename/directory-sync calls, so replacing only admission with openat2 would leave the operation boundary incomplete. The audit requires the entire Store filesystem lifecycle to use the retained root FD and preserves same-directory temp write/file-sync/atomic-replace/root-directory-sync behavior. It also records that a retained FD pins the opened object but does not prevent a later rename from changing its namespace location. Added SNP-ALLOC-097 and benchmark controls. Source/API inventory only; no implementation, runtime/race/FD tests, syscall trace or benchmark. Archive-to-tag check remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Directory iterator and stale-temp cleanup race

Planning audit §150 verified rustix v1.1.6 `Dir::read_from(&root_fd)` and `unlinkat(root_fd, leaf, flags)`. This supports descriptor-rooted temp enumeration/removal without reconstructed absolute paths, but dirent type and a prior `statat` result do not bind a later unlink to the same inode. A concurrent same-directory writer can replace the entry between those operations. Added SNP-ALLOC-098 and benchmark controls for raw CStr matching, replacement-window tests, iterator FD lifetime and an explicit same-user writer threat-model decision. Source/API and threat-model review only; no implementation, race test, runtime test, syscall trace or benchmark. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — SnapshotStore lock-file identity and split-brain risk

Planning audit §151 inspected current-main lock acquisition and release. The Store opens `.neuralcore-snapshot.lock` by pathname with read/write/create, takes a nonblocking shared/exclusive `File` lock, and explicitly unlocks in `SnapshotLock::drop`. Rust documents Unix `flock` and Windows `LockFileEx` as current platform mappings. Linux `flock` is tied to the open file description; replacing the lock pathname while the first holder remains open allows a second process to lock a different object, splitting cooperative exclusion. The current open has no explicit no-follow policy or opened-object type validation. Added SNP-ALLOC-099 for multi-process, replacement, symlink/special-file, handle-lifetime and platform-specific checks, plus an enforceable same-user writer threat-model decision. Source/API review only; no implementation, runtime/multi-process/race test, syscall trace or benchmark. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Store root directory access policy remains an unenforced premise

Planning audit §152 found that current-main `SnapshotStore::open` canonicalizes the path, separately reads metadata and checks only `is_dir()`. It does not enforce owner/mode/ACL policy, validate ancestor write authority, retain the opened root object or bind the metadata check to that object. “Application-controlled” is an assumption rather than an admission guarantee. The threat model must separate different-UID, same-UID, privileged and remote actors; Unix mode bits cannot isolate hostile processes sharing the same UID, and Windows needs DACL/effective-access evidence. Added SNP-ALLOC-100 for exact-object admission and per-platform permission/path-race tests. Source review only; no implementation, ACL probe, runtime/race test, syscall trace or benchmark. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Snapshot slot opened-object identity gap

Planning audit §153 found that current-main slot inspection performs pathname-based `symlink_metadata` and length validation, then separately opens the path with `File::open`. Those operations can resolve different directory entries; the latter follows a final symlink by default. The max+1 read cap still bounds bytes read, but does not bind type/length checks to the opened object or avoid substituted special-file open hazards. Added SNP-ALLOC-101 for opened-handle metadata, no-follow policy, safe special-file handling, exact recovery behavior and per-platform race tests. Source review only; no code, race/special-file/runtime tests, syscall trace or benchmark. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Cross-platform publication durability contract

Planning audit §154 compared current-main publication code with Linux and Microsoft API documentation. Linux performs temp-file sync, rename and parent-directory sync, and classifies post-rename sync failure as durability uncertain; however, it reopens the parent by pathname instead of syncing through the retained root FD required by the future descriptor-rooted design. Windows uses `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)`; this documented behavior is not interchangeable with Linux file+directory fsync. Added SNP-ALLOC-102 for platform-specific durability promises, failure-state tests, volume identity and crash/recovery evidence. Source/docs review only; no crash test, runtime/fault-injection test, syscall trace or benchmark. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Temporary-file cleanup ownership and destructor race

Audit §155 compared current-main Store behavior with a browsable tempfile 3.27.0 source snapshot; NeuralCore Cargo.lock pins checksum `32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd`, corroborated by a published docs.rs Cargo.lock view, but archive bytes have not been locally hashed. Store converts the named temp to `TempPath` before replacement; `TempPath::drop` invokes pathname-based `remove_file` and ignores errors. A same-name replacement before cleanup can therefore redirect the unlink, while process exit bypasses destructors and leaves a temp for later stale cleanup. Added SNP-ALLOC-103 for identity-bound cleanup ownership, publication handoff, pre-publish failures, post-publish uncertainty, same-name substitution and crash-orphan recovery. Source/API review only; no runtime/race/destructor/crash tests or benchmark. SNP-ALLOC-096 remains NOT VERIFIED; PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### 2027-01-03 — Store-root trust boundary and writer threat model

Audit §156 found that current-main `SnapshotStore::open` only canonicalizes the supplied path and checks directory type; "application-controlled" remains a caller precondition, with no retained root FD or owner/permission/ACL validation. Descriptor-relative lookup will anchor the opened directory but cannot prevent a writer permitted to mutate its entries. Added SNP-ALLOC-104 for root trust assumptions, same-UID/different-UID writer boundaries, POSIX/Windows permission tests, path rename/replacement and descriptor-rooted operation closure. Source review only; no permission/ACL, multi-user or runtime tests. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### M07 SnapshotStore cleanup identity feasibility — 2027-01-03

- Cross-audit of SNP-ALLOC-098/103/104 found that the unconditional “cleanup never deletes a substituted entry” claim in SNP-ALLOC-103 is not established by Linux `unlinkat(root_fd, leaf)`: the operation removes the current directory entry resolved by name, not an object conditionally matched to a prior stat. A same-UID writer can replace the leaf in the inspection-to-unlink interval.
- Added audit §157 and SNP-ALLOC-105. The contract now requires an explicit, enforceable writer threat model or a proven stronger platform-specific primitive; same-UID replacement must be characterized separately, and Windows deletion semantics must be audited independently. No atomic identity-conditional unlink claim is permitted.
- Documentation-only. No source, runtime, race, syscall, Windows deletion or benchmark test was run. PV-45/PV-47/PV-50 remain OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### Current M07 checkpoint — cleanup identity feasibility (2027-01-03)

- Exact planning head: `1931423fd53a1ed9c413840aaa031d990546c035`.
- Added audit §157 / SNP-ALLOC-105 after finding that the original SNP-ALLOC-103 Pass claim exceeded Linux `unlinkat(root_fd, leaf)` semantics. The updated fixture makes the no-substituted-entry guarantee conditional on an enforced threat model or a proven stronger platform-specific primitive; hostile same-UID replacement is separately characterized, not falsely described as an atomic identity-conditional unlink.
- Updated audit, canonical fixtures, ADR-024, benchmark spec, task brief, workstream and ledger. All changes are Markdown-only; no source/tests/Cargo/runtime/CI workflow modifications.
- Exact-head pull_request/push workflow queries currently return no runs; CI is pending/unavailable for this exact SHA. Do not reuse prior-head CI as validation.
- PR #73 OPEN / DRAFT / unmerged; GitHub reports `mergeable=false` at this check. Branch 2,195 ahead / 0 behind; 19 Markdown files changed; main unchanged.
- PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### M07 Windows handle-bound cleanup feasibility — 2027-01-03

- Current-main inspection confirms stale temp cleanup remains `read_dir -> symlink_metadata(path) -> remove_file(path)`; Windows publication remains path-based `MoveFileExW`. No retained directory HANDLE or handle-bound cleanup exists.
- Added audit §158 / SNP-ALLOC-106. Microsoft documents candidate primitives: `FILE_FLAG_OPEN_REPARSE_POINT`, `FILE_ID_INFO`, `FileDispositionInfoEx`, directory-entry file IDs, and `FILE_RENAME_INFO.RootDirectory`. The Win32 enum lists FileDispositionInfoEx, but the SetFileInformationByHandle page's valid-class table omits it; exact support must be tested and pinned. Same-HANDLE disposition can narrow post-open replacement, while pre-open substitution requires file-ID comparison and a credible writer threat boundary.
- Documentation-only. No Windows runtime, NTFS/ReFS/SMB, race, API trace or benchmark test was run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### M07 integrated SnapshotStore acceptance matrix — 2027-01-03

- Added planning audit §159 and SNP-ALLOC-107 to consolidate root trust/identity, slot-open identity, lock replacement, temp ownership, cleanup, publication, durability and recovery into one end-to-end cross-platform acceptance protocol.
- Microsoft documentation confirms Windows `FILE_ID_EXTD_DIR_INFO` includes a 128-bit file ID and documents `GetFileInformationByHandleEx` enumeration support on ReFS and SMB 3.0 configurations. This does not establish rooted leaf-open or extended handle-disposition support; `FileDispositionInfoEx` remains subject to the enum/API-page discrepancy and exact SDK/build/filesystem proof.
- Linux `unlinkat(dirfd, leaf)` remains name-based, not inode-conditional. The integrated matrix explicitly requires the writer threat boundary, no silent weaker fallback, independent filesystem admission, and generation/hash recovery at injected failure boundaries.
- Documentation-only. No integrated race, multi-process, crash/power-loss, filesystem matrix, syscall/API trace, or benchmark was run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### M07 lock identity and Windows publication failure classification — 2027-01-03

- Added planning audit §160 / SNP-ALLOC-108. Current lock acquisition opens the lock pathname and then locks the opened file; replacing the name can potentially create an independent lock object for another Store instance. The exact backend behind Rust `File::try_lock` must be pinned and audited.
- Linux `flock` is associated with an open file description; NFS/SMB semantics vary. Windows `LockFileEx` is HANDLE/byte-range-based and does not prevent mapped-view access. These API docs inform the test matrix but do not prove the current Rust std backend.
- Windows publication uses `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)`. The documented FALSE return is not accepted as proof that no namespace mutation occurred; error outcomes must be verified against source/destination identities and recovered generation/hash, with ambiguous outcomes classified as uncertain.
- Documentation-only. No multi-process lock replacement, mapped-view, network filesystem, Windows API failure-injection, crash, syscall/API trace or benchmark was run. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### M07 two-slot recovery selector and generation monotonicity — 2027-01-03

- Added planning audit §161 / SNP-ALLOC-109 after reviewing current-main `SnapshotStore::select_active` and its test inventory.
- Pinned source-derived behavior for valid generation ordering, identical/conflicting equal-generation envelopes, missing/invalid peers, unsupported-version fail-closed precedence, and save-after-fallback generation advance.
- Existing process failpoints cover selected publication boundaries but do not directly cover the complete two-slot selector matrix. The Linux post-rename observation is not power-loss evidence; the Windows MoveFileEx failpoint is pre-call only.
- Added exact A/B matrix, RecoveryReport/hash/directory assertions, and distinct process-exit versus power-loss evidence requirements. Documentation-only; no tests, runtime code, power-loss simulation, or benchmark ran.
- PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.

### M07 PV-45 oracle bootstrap and gate-order resolution — 2027-01-03

- Added planning audit §162 / SNP-ALLOC-110 after reviewing the current-main repository tree: no M07 runtime module or independent canonical-digest reference encoder exists.
- Identified a circular dependency in requiring first-implementation-generated goldens to close a pre-implementation gate that prohibits starting implementation.
- Proposed Phase A independent review-only reference encoder, exact payload/hash-input/final-envelope bytes, independent hash recomputation, reviewer sign-off and immutable fixtures before gate closure.
- Retained Phase B Rust byte-for-byte conformance and Ubuntu/Windows equality as mandatory post-gate runtime release acceptance. No encoder, hash reproduction, Rust test or cross-platform run occurred.
- Documentation-only. PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; SP-001..SP-144 PROVISIONAL / NOT FROZEN; Planning Gate BLOCKED.


### M07 PV-45 partial independent hash-utility check — 2027-01-03

- Recomputed the §38 documented 439-byte final-digest input with GNU coreutils `sha256sum 9.7`; result matches `b6dee20b94983f8611673ced77083652a98a8b883ae9b9db19f933a8ae7468b7`.
- Recomputed the documented 248-byte retention-cooldown family hash input; result matches `a33b1c9cc2fed010fdc529a96b9e2a884911c3ee02f7bfc5345b4c7bb5739fdd`.
- This is an independent hash-utility check of byte strings already present in the provisional fixture, not an independent encoder or semantic validation of the family payloads. No golden was promoted; PV-45 Phase A remains OPEN.
- No Rust source/tests/Cargo/runtime/CI changes, implementation test, benchmark or cross-platform run.
undefined

### M07 PV-45 M06-present JSON vector extension — 2027-01-03

- Extended tools/review/m07_g6_reference_encoder.py with the §39 STDP-only M06-present DTO.
- Independent compact Python JSON reconstruction: 372 JSON bytes; 373-byte present-tag family payload; M06 family and nine-family final SHA-256 match provisional §39 values.
- This does not verify pinned Rust serde_json 1.0.157 output or restore behavior. Clean invocation of the checked-in script and second-reviewer sign-off remain outstanding.
- PV-45/PV-47/PV-50 OPEN; ADR-024 PROPOSED / NOT ACCEPTED; Planning Gate BLOCKED. No runtime implementation or runtime tests.
