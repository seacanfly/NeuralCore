# NeuralCore 專案即時狀態帳本

> 此文件是跨 AI 交接的單一狀態摘要。每次接受任務、開始實作、完成驗收或發生事故時更新。
> 文件基線：0.4.0。軟體 milestone 與文件版本是兩個不同概念。

## 1. 當前狀態

| 欄位 | 值 |
|---|---|
| 專案階段 | M00 / V0.0 — 規格凍結與工程治理準備 |
| 核心實作 | 尚無已驗收 Rust 核心實作 |
| 目前 active task | M00 遠端 Repository 狀態稽核與文件校正；PR 分支：`chore/m00-remote-state-audit` |
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| 預設分支 | `main` |
| 稽核基準 commit | `950b7b86bcab8355a5a98889af144c6af3604695`（2026-12-20 稽核時的 main HEAD） |
| 本地 clone 的 branch／origin／工作目錄 | UNKNOWN；尚未檢查使用者電腦上的本地 Git 狀態 |
| main branch protection | 未啟用；GitHub API 回報 `protected: false`；GOV-EXC-001 記錄 Owner 豁免，GOV-AUTONOMY-001 授權 AI 執行 PR 驗證與合併 |
| 最近成功 CI | main push Run `50513484944`；PR exact-head 驗證在 [PR #1 Checks](https://github.com/seacanfly/NeuralCore/pull/1) 即時核對；不得沿用舊 head 的 CI 結果 |
| 最近更新 | 2026-12-20：Owner 委派常規技術決策、PR 合併及 evidence-based Gate acceptance 給 AI |

## 2. 目前已確認

- Rust 是核心語言基線；第一個神經元模型採 LIF 作為可驗證起點。
- 目標是稀疏、動態、可塑的神經圖與持續學習系統。
- 外部模型只透過可替換 adapter 接入；不把供應商 SDK 寫入核心。
- 知識主張需保留來源、上下文、不確定性和矛盾狀態。
- 神經共同激活不等於事實或因果。
- AI Technical Lead 可在既定目標內自主作技術／架構決策並記錄 ADR；AI 不可直接寫入 `main`，PR 合併需符合 GOV-AUTONOMY-001。

## 3. 目前未完成

- 建立 Rust workspace／工程品質基線（M01；M00 Gate 尚未接受）。
- LIF、稀疏神經圖、STDP、結構可塑性、知識輸入、記憶、adapter 和持久化均未實作。
- 完成本次 AI autonomy policy PR 的 exact-head CI 與獨立 Verifier 檢查。
- 完成 M00 AI Gate Review；所有硬性條件通過後由 AI Gate Manager 記錄 ACCEPTED。
- 大規模神經元效能和學習 benchmark 屬於未來階段。

## 4. Active Task 登記

| 欄位 | 值 |
|---|---|
| Task ID | M00-REPO-AUDIT |
| Owner | Project owner |
| AI／工具 | GitHub connector + documentation validation |
| Milestone | M00 |
| Branch／PR | `chore/m00-remote-state-audit` / [PR #1](https://github.com/seacanfly/NeuralCore/pull/1) |
| PR HEAD | Tracked live in [PR #1](https://github.com/seacanfly/NeuralCore/pull/1); AI Integrator must re-read the current head SHA before merge |
| 風險級別 | R0 文件校正 + Owner-approved repository policy exception |
| 狀態 | 文件更新已提交；最新 PR CI Run `50516966636` 已通過（Ubuntu／Windows）；等待 Owner 檢查及整合 |

新任務建立時複製 `templates/TASK_BRIEF.md`，並填入：

- Task ID：
- Owner：
- AI／工具：
- Milestone：
- Branch／worktree：
- 允許修改路徑：
- 風險級別：
- 使用者批准狀態：
- 基準 commit：
- 驗收條件：
- 預計／實際測試：

## 5. 已驗收功能登記

目前沒有已驗收的 Rust 功能。之後只登記狀態為 `VERIFIED` 的成果，並附測試證據和 commit hash。

## 6. 未解決問題／風險

- main 目前沒有平台層保護，GitHub branch API 明確回報 `protected: false`；GOV-EXC-001 與 GOV-AUTONOMY-001 定義 AI 管理的 task branch → PR → exact-head CI → AI verification → AI merge 補償流程。這不是平台技術防護。
- GitHub Rulesets API 的方案限制僅作背景記錄；不升級方案、不改變 Private visibility。
- PR CI 曾在 Ubuntu／Windows 成功；checks 不設為平台 required status checks，AI Integrator 必須對最新 exact PR head 核驗所有 workflow jobs success 後才能合併。
- Bundle 已在 GitHub 工作倉庫之外保存為可下載恢復 artifact，SHA-256／bundle verify／restore clone／文件驗證器均通過；第二份異地副本為建議冗餘。
- 本地 clone 的 `origin`、未提交變更與目前 branch 尚未從 Owner 電腦確認。
- 初期知識表示和 encoder 的選擇仍應透過獨立實驗比較，不應視為永久固定。
- 大規模神經元效能仍屬待測研究目標。

## 7. 更新規則

- 不要用推測填寫 commit、測試結果或完成狀態。
- 任務完成但測試未跑，只能標記 `IMPLEMENTED` 或 `IN_PROGRESS`，不能標記 `VERIFIED`。
- 換 AI 前更新 active task、branch、HEAD、未完成項目和失敗測試。
- 若文件狀態與實際 Git／測試不同，以實際檢查結果為準，並立刻修正帳本。


## 8. 強制里程碑鎖狀態

| 欄位 | 值 |
|---|---|
| Current milestone | M00 / V0.0 |
| Current milestone status | IN_PROGRESS — GOV-EXC-001 和 GOV-AUTONOMY-001 已記錄；Bundle 已驗證；待 autonomy policy PR CI、獨立驗證、M01 Brief 和 AI Gate Review 完成 |
| Previous milestone | N/A |
| Next milestone | M01 / V0.1，LOCKED |
| Next milestone unlock condition | M00 全部 Gate criteria 通過，AI Verifier PASS，AI Gate Manager 記錄 ACCEPTED |
| Frozen benchmark spec | M00 文件一致性、AI 委派政策、CI／PR 流程、分支保護例外及 backup recovery evidence；待 AI Gate Review |
| AI Gate Manager acceptance record | 待 M00 Gate Review 完成後記錄；不需 Owner 逐次簽核 |

## 9. 里程碑規則

- 一次只允許一個 active milestone。
- 任何 AI 不可提前實作 LOCKED milestone。
- `VERIFIED` 不等於 `ACCEPTED`；AI Verifier 確認證據後，只有 AI Gate Manager 可記錄 Gate `ACCEPTED`。
- 每個 Gate Review 和 Benchmark Spec 保存於 repository，並關聯 commit/hash。
- 如果 Gate 失敗，保持在同一 milestone，記錄根因並修復；不跳階。


## 10. GitHub 遠端、CI 與備份稽核（2026-12-20）

| 項目 | 實際狀態／證據 |
|---|---|
| GitHub repository | [https://github.com/seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| Default branch | `main` |
| 稽核基準 main HEAD | `950b7b86bcab8355a5a98889af144c6af3604695` |
| Repository object format | SHA-1；本地 backup bundle 亦明確記錄 SHA-1 |
| Owner 電腦上的 local `origin` | UNKNOWN；需要在 Owner 本地 clone 執行 `git remote -v` 核實 |
| Branch protection | **未啟用**；`GET /repos/seacanfly/NeuralCore/branches/main` 回傳 `protected: false` |
| Rulesets | API 讀取回傳 403，訊息為需升級 GitHub Pro 或將 repository 公開；官方方案說明：Free 僅對 Public repository 提供 protected branches / rulesets，Private repository 需 Pro、Team 或 Enterprise |
| Documentation workflow | `.github/workflows/docs-ci.yml`，狀態 `active`；權限 `contents: read`，checkout action 固定至完整 commit SHA |
| 最近成功 CI | [Run 50513484944](https://github.com/seacanfly/NeuralCore/actions/runs/50513484944)，push 事件，commit `950b7b86bcab8355a5a98889af144c6af3604695` |
| CI jobs | main push Run `50513484944` 的 Ubuntu／Windows jobs success；每次 PR merge 必須核對目前 head 的 Ubuntu／Windows jobs |
| Required status checks | 平台未設定；依 GOV-AUTONOMY-001，由 AI Integrator 手動核驗 exact-head jobs |
| Git bundle | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` |
| Bundle SHA-256 | `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` |
| Bundle ref／恢復 commit | `refs/heads/main` → `950b7b86bcab8355a5a98889af144c6af3604695`；恢復後檔案檢查通過 |
| Bundle restore procedure | `git clone --branch main <bundle-path> <restore-dir>`；已實測成功 |
| 獨立／異地備份 | GitHub 工作倉庫之外的 Bundle artifact 可下載，已驗證 restore；額外 owner-controlled off-device copy 建議保存作冗餘 |
| Cargo workspace / Rust CI | 未建立，留給 M01（M00 ACCEPTED 後） |
| Feature prototype | 不提前建立；按 M02 及後續階段規格建立小型、可驗收原型 |
| CD / release publish | 未建立；待 M13 release gate 與獨立批准 |

### M00 Gate 狀態

M00 仍為 `IN_PROGRESS`。GitHub main push／PR 雙平台 CI 已有成功證據；GOV-EXC-001 分支保護例外與 GOV-AUTONOMY-001 AI 整合／Gate 授權已記錄；Bundle 完整性、可下載副本與恢復測試已通過。尚待本次最新 HEAD CI、AI Verifier 的文件一致性檢查、M01 Brief 和 AI Gate Review。M01 維持 LOCKED。

## 11. 目前 Gate 狀態

M00 目前仍為 `IN_PROGRESS`。已完成分支保護豁免記錄、AI 自主管理政策、main push／PR CI、Bundle SHA-256 和還原 clone 測試。待本次文件更新 CI 通過、AI Verifier 證據核對及 M00 Gate Review；通過後 AI Gate Manager 可記錄 ACCEPTED 並自動開始 M01，不需要 Owner 審查程式碼或批准合併。
