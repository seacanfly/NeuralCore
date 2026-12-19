# NeuralCore 專案即時狀態帳本

> 跨 AI 交接的單一狀態摘要。文件基線 0.6.1；軟體能力狀態與文件版本是不同概念。
> 每次 Git 操作都必須先 fetch live main ref；本文中的 commit 均為可追溯的歷史證據，不作永久 live pointer。

## 1. 當前狀態

| 欄位 | 值 |
|---|---|
| 專案當前階段 | M03 / V0.3 — 稀疏神經圖與脈衝事件傳播（ACCEPTED and MERGED；post-merge CI and Repository Backup PASS） |
| M00 Gate | **ACCEPTED**；Gate Review merged in PR #6 |
| Current main HEAD | `f5537ed2581bad56cc1555b5d57c4946ad346d1c`；M03 implementation PR #11 merged; M03 Gate ACCEPTED |
| 核心實作 | M02 single-neuron LIF and M03 sparse graph/event propagation are ACCEPTED and merged; M04 sparse activation and M05 persistence are next unlocked capabilities. Modular hot-swap remains a formal architecture specification, not an implemented runtime. |
| Active capability task | M03-001 sparse graph and deterministic event propagation；ACCEPTED and merged in PR #11; next unlocked work is M04 sparse activation / M05 persistence planning |
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| 預設分支 | `main` |
| M00-003 / PR #5 | **VERIFIED / MERGED**；[PR #5](https://github.com/seacanfly/NeuralCore/pull/5)；merge commit `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff` |
| PR #5 exact head | `e0bc4b21da50bf5c4c936bec43eafca89556dba8` |
| PR #5 AI Verifier | PASS；review record ID `6425753675` |
| PR #5 exact-head CI | [Run 50526926199](https://github.com/seacanfly/NeuralCore/actions/runs/50526926199)；Ubuntu／Windows 均 success |
| PR #5 merge commit push CI | [Run 50527229776](https://github.com/seacanfly/NeuralCore/actions/runs/50527229776)；Ubuntu／Windows 均 success |
| Latest main backup | [Run 50539177249](https://github.com/seacanfly/NeuralCore/actions/runs/50539177249)；artifact `17330263047`；restored to `f5537ed2581bad56cc1555b5d57c4946ad346d1c` |
| Latest main Documentation CI | [Run 50539177281](https://github.com/seacanfly/NeuralCore/actions/runs/50539177281)；Ubuntu／Windows success on `f5537ed2581bad56cc1555b5d57c4946ad346d1c` |
| Latest main Rust CI | [Run 50539177331](https://github.com/seacanfly/NeuralCore/actions/runs/50539177331)；Ubuntu／Windows success on `f5537ed2581bad56cc1555b5d57c4946ad346d1c` |
| M02 exact-head Rust CI | [Run 50534950415](https://github.com/seacanfly/NeuralCore/actions/runs/50534950415)；Ubuntu + Windows success on `84652b6b6fd9338a7ccc16ac1373f8345d5ad206` |
| M02 exact-head Documentation CI | [Run 50534950527](https://github.com/seacanfly/NeuralCore/actions/runs/50534950527)；Ubuntu + Windows success on the same PR head |
| M01 PR-head Rust CI | [Run 50532012808](https://github.com/seacanfly/NeuralCore/actions/runs/50532012808)；Ubuntu 24.04 + Windows 2025；both success；PR head `fdc0f53eafc514e3f155a044d57ed75f7766a872` |
| M01 PR-head Documentation CI | [Run 50532012945](https://github.com/seacanfly/NeuralCore/actions/runs/50532012945)；Ubuntu + Windows；both success；PR head `fdc0f53eafc514e3f155a044d57ed75f7766a872` |
| M02 implementation exact-head Documentation CI | [Run 50534950527](https://github.com/seacanfly/NeuralCore/actions/runs/50534950527)；Ubuntu／Windows PASS on tested code head `84652b6b6fd9338a7ccc16ac1373f8345d5ad206` |
| M02 implementation exact-head Rust CI | [Run 50534950415](https://github.com/seacanfly/NeuralCore/actions/runs/50534950415)；Ubuntu／Windows PASS; 41 tests passed, 0 failed per OS; demo and benchmark PASS |
| M02 PR #9 integration | Merged at `47652a6435f17e32b47500f465ce902c9fbcc3eb`; final PR-head CI and post-merge Documentation/Rust CI/Backup all PASS |
| M03 planning PR #10 | Merged at `37ce7c3543d1622de52cf96dc05350e1895c728b`; exact-head Documentation CI `50536471365` and Rust CI `50536471372` passed on Windows/Linux |
| M03 implementation PR #11 | Merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; exact-head, fresh-checkout repeat, AI Verifier and Gate all PASS |
| M03 implementation exact-head Documentation CI | [Run 50538133183](https://github.com/seacanfly/NeuralCore/actions/runs/50538133183); Ubuntu/Windows PASS on code head `33694931c38721119b4d3c644a785a591dc62933` |
| M03 implementation exact-head Rust CI | [Run 50538133141](https://github.com/seacanfly/NeuralCore/actions/runs/50538133141); Ubuntu/Windows PASS on code head `33694931c38721119b4d3c644a785a591dc62933`; 58 tests per OS, 0 failures; demo and benchmark PASS |
| 本地 clone 的 branch／origin／working tree | UNKNOWN；未連線 Owner 電腦，AI 使用遠端 GitHub 狀態和隔離任務分支維護 |
| main branch protection | 未啟用；GitHub API 回報 `protected: false`；GOV-EXC-001 豁免，AI 必須走 PR／CI／Verifier／Integrator 補償流程 |
| Release / tags | 尚無正式產品 release |
| License | 未選擇；不得自行新增或宣稱開源 |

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

## 8. Active work and next evidence

M02-001 — LIF neuron dynamics is ACCEPTED and merged by PR #9 at `47652a6435f17e32b47500f465ce902c9fbcc3eb`. Its tested implementation head `84652b6b6fd9338a7ccc16ac1373f8345d5ad206` passed exact-head Rust CI `50534950415` and Documentation CI `50534950527` on Windows/Linux. The final documentation-only PR head `394d0eb487c447e4500e4edb7b1e75286c9dcbf2` passed Documentation CI `50535585853` and Rust CI `50535585872` on Windows/Linux. Post-merge main commit `47652a6435f17e32b47500f465ce902c9fbcc3eb` passed Documentation CI `50535697778`, Rust CI `50535697905`, and Repository Backup `50535697839`; backup artifact `17327794960` restored to the exact main HEAD and the restored documentation validator passed.

M03-001 — sparse graph and deterministic spike-event propagation is ACCEPTED by M03 Gate Review on implementation branch `feat/M03-001-sparse-graph`; planning PR #10 merged at `37ce7c3543d1622de52cf96dc05350e1895c728b`. Implementation PR #11 is ready for integration after final documentation CI. The frozen contract consists of:
- Task brief: `tasks/M03-001-sparse-graph-and-event-propagation.md`.
- ADR-015: `docs/decisions/ADR-015-sparse-graph-and-event-semantics.md`.
- Reference vectors and benchmark v1.0.0: `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md`.
- Requirement coverage: FR-001, FR-003, FR-015 and NFR-001/002/003/005/006/008.

The M03 contract freezes generation-safe slot/generation IDs, sparse directed adjacency, one edge per ordered pair, allowed self-edges, non-negative nA weight with separate polarity, positive integer step delays, deterministic event ordering, transactional fan-out scheduling, sequential drains, and deletion cancellation. The graph returns ordered delivery records; it does not own or step concrete neuron models. M03 does not include plasticity, structural growth/pruning, sparse activation policy, persistence, knowledge, memory, distributed scheduling or hot swap.

Implementation updated code head `8804c06915b742a89405b77ad5661efacdadd305` passed exact-head Documentation CI `50538477269` and Rust CI `50538477293` on Windows/Linux; clean-checkout repeat on docs-only head `e2d410b9d8de551718d330075d76f2d0cb991714` passed Documentation CI `50538626314` and Rust CI `50538626426`. All 58 tests passed per OS (0 failures); formatting, check, Clippy, docs, build, CLI smoke, LIF demo/benchmark, graph demo and graph benchmark passed. Graph demo ended with 4 neurons, 4 synapses, 0 pending events at step 4. The 5-run informational benchmark passed with exact frozen event counts (5,750/57,500 scheduled and delivered); no performance threshold is claimed. M03 Gate Review ACCEPTED and PR #11 merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`. Post-merge Documentation CI `50539177281`, Rust CI `50539177331` and Repository Backup `50539177249` all passed on the exact main HEAD; artifact `17330263047` restored to the exact commit and restored docs validation passed. M04 sparse activation and M05 persistence work are unlocked by the M03 Gate.

The AI Technical Lead owns implementation and technical choices. The Owner does not review source code or perform routine Git operations/merge approvals.
