# NeuralCore 專案即時狀態帳本

> 跨 AI 交接的單一狀態摘要。文件基線 0.6.1；軟體能力狀態與文件版本是不同概念。
> 每次 Git 操作都必須先 fetch live main ref；本文中的 commit 均為可追溯的歷史證據，不作永久 live pointer。

## 1. 當前狀態

| 欄位 | 值 |
|---|---|
| 專案當前階段 | M04 / V0.4 — 選擇性稀疏激活（IN_PROGRESS；Planning Gate READY；implementation PR #14 active） |
| M00 Gate | **ACCEPTED**；Gate Review merged in PR #6 |
| Current main HEAD | `e85639c3f45242d2fd35bfc5ff2985377bd366fc`；PR #16 feature-verification／TDD standard merged; M00–M03 accepted |
| 核心實作 | M00–M03 are ACCEPTED and merged; M04 first implementation slice is in PR #14, 15 integration tests passed on Windows/Linux exact head, but PR/Gate are not accepted yet; M05 remains PLANNED. Modular hot-swap remains architecture specification only. |
| Active capability task | M04-001 selective sparse activation；IN_PROGRESS on [PR #14](https://github.com/seacanfly/NeuralCore/pull/14), head `bc35bc520d6d557d8766e40c57966a854817024e`; 15 tests PASS, final Gate pending. |
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| 預設分支 | `main` |
| M00-003 / PR #5 | **VERIFIED / MERGED**；[PR #5](https://github.com/seacanfly/NeuralCore/pull/5)；merge commit `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff` |
| PR #5 exact head | `e0bc4b21da50bf5c4c936bec43eafca89556dba8` |
| PR #5 AI Verifier | PASS；review record ID `6425753675` |
| PR #5 exact-head CI | [Run 50526926199](https://github.com/seacanfly/NeuralCore/actions/runs/50526926199)；Ubuntu／Windows 均 success |
| PR #5 merge commit push CI | [Run 50527229776](https://github.com/seacanfly/NeuralCore/actions/runs/50527229776)；Ubuntu／Windows 均 success |
| Latest main backup | [Run 50619529428](https://github.com/seacanfly/NeuralCore/actions/runs/50619529428)；artifact `17362824461`；restored to `e85639c3f45242d2fd35bfc5ff2985377bd366fc`；bundle verify／clean restore PASS |
| Latest main Documentation CI | [Run 50619529479](https://github.com/seacanfly/NeuralCore/actions/runs/50619529479)；Ubuntu／Windows success on `e85639c3f45242d2fd35bfc5ff2985377bd366fc` |
| Latest main Rust CI | [Run 50619529457](https://github.com/seacanfly/NeuralCore/actions/runs/50619529457)；Ubuntu／Windows success on `e85639c3f45242d2fd35bfc5ff2985377bd366fc`；58 tests per OS |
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

### M04-001 — Selective sparse activation and competitive inhibition

- Planning Status: READY (Planning Gate only). Implementation Status: IN_PROGRESS on PR #14; exact-head CI for 15 tests／OS PASS; final Verifier／Gate pending.
- Planning PR #13 and docs PR #15 merged before standards PR #16; current main is `e85639c3f45242d2fd35bfc5ff2985377bd366fc`.
- Frozen task: `tasks/M04-001-sparse-activation.md`.
- Frozen decision: `docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`.
- Frozen reference vectors: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0.
- Planning Gate Review: `docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md` — READY.
- Final planning PR head: `063b58534fcd9e656c62f46f70c0469ca2a2b8a1`.
- Exact-head Documentation CI: run `50541120645`, Ubuntu/Windows PASS.
- Exact-head Rust CI: run `50541120650`, Ubuntu/Windows PASS.
- AI Verifier planning review: PASS; PR comments `7874875287` and `7874899883`.
- Implementation PR #14: `feat/M04-001-sparse-activation`, head `bc35bc520d6d557d8766e40c57966a854817024e`; exact-head Rust CI `50616938288` and Docs CI `50616938272` pass on Ubuntu／Windows. PR #14 still targets base `8c21632`; main `e85639c` is one commit ahead, so the PR is not currently mergeable until safely synchronized.
- PR #14 contains active-frontier-only event processing, M03 scheduler reuse, Top-K／threshold policies, input gates, budgets, trace, continuation, Recall@K／False Activation Rate, 15 integration tests, Demo and benchmark. Current CI is green; PR is still open and Gate is not ACCEPTED. Additional trace/topology assertions and benchmark environment metadata remain evidence gaps for Verifier review.

### Accepted capability history

- M00–M03 are ACCEPTED and merged. M03 PR #11 merge: `f5537ed2581bad56cc1555b5d57c4946ad346d1c`.
- M03 exact-head and fresh-checkout Windows/Linux CI, 58 tests per OS, AI Verifier, Gate and post-merge CI/backup all passed; details are in `docs/gates/M03_GATE_REVIEW_2026-12-20.md`.
- Latest main Documentation CI after standards PR #16: `50619529479`; Rust CI: `50619529457`; both Windows/Ubuntu PASS on `e85639c3f45242d2fd35bfc5ff2985377bd366fc`.
- Latest main Repository Backup after standards PR #16: `50619529428`; artifact `17362824461`; restored HEAD is `e85639c`; bundle verification and clean restore PASS.

### M05 — Persistence

M05 remains PLANNED. There is no accepted M05 task brief, ADR, reference-vector set or planning Gate on main. The older `planning/M05-001-state-persistence` branch is stale (behind main by one commit) and is not treated as an active workstream. Re-audit and freeze M05 planning separately before any implementation.

The AI Technical Lead owns implementation and technical choices. The Owner does not review source code or perform routine Git operations/merge approvals.


## 9. GOV-STD-001 — owner-readable feature verification and TDD standard

- Purpose: make every function understandable and manually reproducible without requiring the Owner to read source code.
- Normative standard: `docs/FEATURE_VERIFICATION_STANDARD.md`.
- Sole per-feature progress table and owner-facing index: `docs/FEATURE_VERIFICATION_CATALOG.md` (no other file may duplicate its status matrix).
- Self-contained operation guides: `docs/verification/`; each guide includes all prerequisites and steps.
- Reusable complete operation-guide template: `templates/FEATURE_VERIFICATION_CARD.md`.
- Enforced in: `AGENTS.md`, `13_DEVELOPMENT_WORKFLOW.md`, `14_CHANGE_CONTROL_AND_AGENT_SAFETY.md`, `20_EVALUATION_AND_GATE_POLICY.md`, `07_TESTING_AND_METRICS.md`, Task Brief and Implementation Report templates.
- Decision: production feature development uses test-first TDD by default (frozen acceptance matrix → RED → GREEN → REFACTOR → regression). Exploratory spikes remain isolated and must freeze production tests before implementation.
- Scope of this documentation task: documentation, templates and owner-facing reporting only. No neural feature source code changed.
- PR #16 feature-verification／TDD standard: merged to main at `e85639c3f45242d2fd35bfc5ff2985377bd366fc`; PR-head Documentation CI `50619319136` and Rust CI `50619319124` passed on Windows／Ubuntu; post-merge main Documentation CI `50619529479`, Rust CI `50619529457`, and Repository Backup `50619529428` all passed.


## 10. Post-standards-merge live-state checkpoint

- Main HEAD: `e85639c3f45242d2fd35bfc5ff2985377bd366fc`.
- Owner-readable feature verification and TDD rules are mandatory via `AGENTS.md`, `13_DEVELOPMENT_WORKFLOW.md`, `14_CHANGE_CONTROL_AND_AGENT_SAFETY.md`, `20_EVALUATION_AND_GATE_POLICY.md`, `07_TESTING_AND_METRICS.md`, Task Brief and Implementation Report templates.
- Sole feature progress source: `docs/FEATURE_VERIFICATION_CATALOG.md`; mandatory rules: `docs/FEATURE_VERIFICATION_STANDARD.md`; full standalone test guides: `docs/verification/`; guide template: `templates/FEATURE_VERIFICATION_CARD.md`. README links only to the catalog and must not contain a second feature table or manual test steps.
- PR #14 remains IN_PROGRESS, head `bc35bc5`, base `8c21632`; comparison shows it is 1 commit behind current main `e85639c`. No force-push or implementation change was performed in this documentation task. Before resuming M04, synchronize safely with current main, resolve overlapping README／Ledger docs, then rerun exact-head CI.
- This task changed documentation/templates/governance only; no neural source code, feature behavior or tests were modified.
