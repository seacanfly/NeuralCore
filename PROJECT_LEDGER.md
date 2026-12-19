# NeuralCore 專案即時狀態帳本

> 跨 AI 交接的單一狀態摘要。文件基線 0.6.0；軟體 milestone 與文件版本是不同概念。

## 1. 當前狀態

| 欄位 | 值 |
|---|---|
| 專案階段 | M00 / V0.0 — 規格凍結與工程治理準備 |
| 核心實作 | 尚無已驗收 Rust 核心程式碼；模組化／熱替換目前是正式架構規範，不是已完成的 runtime 功能 |
| 目前 active milestone task | M00-003 AI-operated Git／adaptive roadmap／owner reporting docs task；另需 current-main backup/restore 證據完成 M00 Gate |
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| 預設分支 | `main` |
| PR #1 | 已合併；commit `76fb19098a071df06a1460103fb6003513a53218` |
| M00-002 / PR #2 | **VERIFIED / MERGED**；[PR #2](https://github.com/seacanfly/NeuralCore/pull/2)，merge commit `f46124649eca5610001f692078c1a081fcd367de` |
| PR #2 exact-head | `42b46496ca190d19c5d88e7df5c60b543f3fb0f2` |
| PR #2 exact-head CI | [Run 50521886175](https://github.com/seacanfly/NeuralCore/actions/runs/50521886175)；Ubuntu／Windows 均 completed/success |
| PR #2 merge commit push CI | [Run 50521947610](https://github.com/seacanfly/NeuralCore/actions/runs/50521947610)；Ubuntu／Windows jobs completed/success |
| PR #3 ledger-sync merge push CI | [Run 50522385758](https://github.com/seacanfly/NeuralCore/actions/runs/50522385758)；狀態以 live run 為準 |
| 本地 clone 的 branch／origin／工作目錄 | UNKNOWN；未檢查 Owner 電腦上的本地 clone |
| main branch protection | 未啟用；GitHub API 回報 `protected: false`；GOV-EXC-001 記錄 Owner 豁免，GOV-AUTONOMY-001 授權 AI 依 exact-head CI／Verifier／Integrator 流程整合 |
| M00 狀態 | IN_PROGRESS；M00-003 文件整頓待 exact-head CI／Verifier／merge；current-main Bundle／restore 仍 PENDING，Gate Manager 尚未 ACCEPTED |
| 下一階段 | M01 / V0.1，**LOCKED** |

## 2. 已確認的架構基線

- 核心語言為 Rust stable；初始神經元模型採 LIF，但模型必須可替換。
- 系統目標是稀疏、動態、可塑神經圖與持續學習。
- 外部 AI／模型供應商只可透過版本化 adapter 接入，不能把供應商 SDK 或專有資料型別滲入核心。
- 知識主張保留來源、上下文、不確定性和矛盾狀態；共同激活不等於事實或因果。
- ADR-011 與 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` 已成為正式架構標準：依賴版本化 capability contracts；runtime host/registry 管理版本、生命週期和 routing；狀態／資料使用獨立 revisions；替換採 prepare → validate/migrate → shadow → atomic activate → drain → rollback。
- 規範涵蓋 network instances、neuron models、graph/compute backends、activation/plasticity/learning algorithms、encoders、datasets、knowledge/memory/retrieval、persistence、schedulers、I/O 和 observability。
- H0–H2 相容替換以不中斷 host process 為目標；H3 host/runtime/ABI 不相容更新可採受控重啟或 rolling replacement。
- Rust 原生 ABI 不被視為獨立編譯插件的穩定 ABI；外部插件優先評估 sandboxed WASM/WASI 或隔離 worker。
- 「可替換」至少需兩個獨立實作通過同一 conformance suite；「熱替換」還需證明原子切換、generation drain、state migration、故障回滾與 host 不重啟。
- M00-002 只凍結規範，未實作 registry、plugin loader 或 hot-swap engine。
- ADR-012、`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md` 和 M00-003 任務正式委派例行 Git/GitHub、開發、PR、合併、備份／恢復和 Gate 給 AI；Owner 只接收進度、功能、測試、證據及必要的手動驗證說明。
- `23_REQUIREMENTS_TRACEABILITY_MATRIX.md` 追蹤 FR-001..017、FTS-001..008、NFR-001..010。M00-003 分支加入自動化 current-main Bundle workflow，尚未合併／執行；不宣稱已有 current-main artifact。
- M00-003 branch adds AI-owned Git/reporting rules, dependency-based planning, FR/FTS/NFR traceability, and a least-privilege Repository Backup workflow. The workflow is not on main or executed yet; no artifact is claimed until its post-merge run succeeds.
- ADR-012 和 22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md 委派日常 Git/GitHub、開發、PR、合併、備份／恢復和 Gate 給 AI；Owner 只接收功能、進度、測試和手動驗證報告。
- M00-003 正在將嚴格線性 milestone 改為依賴式 Gate，允許互不依賴工作流並行；23_REQUIREMENTS_TRACEABILITY_MATRIX.md 建立 FR／FTS／模組／測試／Gate 追蹤。

## 3. M00-002 完成證據

| 項目 | 證據／結果 |
|---|---|
| Task | `tasks/M00-002-modular-hot-swap-architecture.md` — VERIFIED / MERGED |
| PR | [PR #2](https://github.com/seacanfly/NeuralCore/pull/2) — merged |
| Merge commit | `f46124649eca5610001f692078c1a081fcd367de` |
| Changed files | 18 paths；規格、ADR、需求、架構、介面、最終目標、AI 指引、狀態文件、任務文件和 docs validator |
| Independent AI Verifier | PASS for M00-002 architecture content; findings recorded in `docs/gates/M00_GATE_REVIEW_2026-12-20.md` |
| Verified content head | `6f88d40590faaeeb8367445650bb7f03c04ef48f` |
| Content-head CI | [Run 50521695028](https://github.com/seacanfly/NeuralCore/actions/runs/50521695028) — Ubuntu／Windows success |
| Final PR exact-head | `42b46496ca190d19c5d88e7df5c60b543f3fb0f2` |
| Final PR CI | [Run 50521886175](https://github.com/seacanfly/NeuralCore/actions/runs/50521886175) — Ubuntu／Windows success |
| Test content | Docs validator: required files, exact M00–M17 milestone order, local Markdown links |
| Scope | Documentation and docs validator only; no Rust code, dependencies, CI workflow permissions, secrets, deployments or repository settings changed |

## 4. 尚未完成／不可宣稱已完成

- Refresh a Git bundle that contains the live current main revision and perform bundle verification + clean restore + docs validation; the historical Bundle below does **not** contain PR #1/#2 merges.
- M00-003 governance/docs and backup automation PR must pass exact-head CI and independent Verifier before integration. The first post-merge main backup run and artifact restore must be verified before marking the M00 backup criterion PASS.
- Complete the overall M00 Gate Review and have AI Gate Manager record ACCEPTED after all mandatory criteria pass.
- Create the Rust workspace and engineering quality baseline (M01; locked until M00 acceptance).
- LIF, neural graph, spike propagation, plasticity, structural growth/pruning, encoding, memory, persistence, module registry, plugin loader, runtime hot swap and cognition remain unimplemented.
- No performance or availability claim is made for runtime hot replacement; thresholds must be frozen and measured in the appropriate milestones.

## 5. Active task / next action

| 欄位 | 值 |
|---|---|
| Current milestone | M00 |
| Completed task | M00-002 modular hot-swap architecture; PR #2 merged and independently verified |
| Outstanding gate item | M00-003 docs integration plus current-main backup/restore evidence |
| Next-stage lock | M01 LOCKED |
| Unlock condition | All M00 mandatory criteria pass; AI Verifier PASS; AI Gate Manager records ACCEPTED under GOV-AUTONOMY-001 |
| Owner code review | Not required for routine delegated work |

M00 Gate is not accepted merely because architecture documents are merged. Do not start M01 until the gate record explicitly says ACCEPTED.

## 6. Backup / recovery state

| 項目 | 狀態 |
|---|---|
| Historical Bundle path | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` (from a prior environment; not present in the current execution filesystem) |
| Historical Bundle SHA-256 | `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` |
| Historical restored commit | `950b7b86bcab8355a5a98889af144c6af3604695` |
| Historical restore verification | Previously passed `git bundle verify`, `git clone --branch main`, and `python scripts/validate_docs.py`; validator was then at 20 required files |
| PR #3 ledger-sync merge commit | `0e3a81defdf463ec852ce2e3efbe8df298be21d4` (historical audit anchor, not a live main pointer) |
| Current main HEAD | Always fetch the live GitHub `main` ref before operations; never treat a ledger SHA as a timeless live pointer |
| Current-main Bundle | NOT CREATED / NOT VERIFIED in this execution |
| Gate consequence | Historical Bundle remains a valid old recovery point, but cannot satisfy current-main backup/restore evidence |

The previous Bundle is older than the current main. It must not be described as an up-to-date backup. This execution does not have an accessible local clone or bundle file to refresh it; do not fabricate a checksum or restore result.

## 7. Repository governance

- GitHub repository remains Private.
- GitHub `main` branch protection is intentionally waived and remains `protected: false`.
- AI must use task branch → PR → exact-head CI → independent AI Verifier → AI Integrator merge. Never write directly to `main`.
- Before merge, inspect current PR head SHA and verify every applicable CI job on that exact SHA.
- No owner per-PR source review or routine merge approval is required under GOV-AUTONOMY-001.
- Reserved high-impact actions remain owner-approval-only, as defined in GOV-AUTONOMY-001.

## 8. Updating this ledger

- Record exact branch/head/commit/run IDs and actual outcomes; do not infer or invent them.
- Clearly distinguish architecture specification from implemented/verified runtime functionality.
- Record AI-operated Git operations, current dependency graph, active tasks/workstreams and requirement-matrix links; no owner code review or routine merge approval is required.
- Mark unrun tests as NOT RUN and unavailable evidence as BLOCKED.
- A merged PR does not by itself accept the milestone.
