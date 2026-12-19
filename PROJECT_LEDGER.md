# NeuralCore 專案即時狀態帳本

> 此文件是跨 AI 交接的單一狀態摘要。每次接受任務、開始實作、完成驗收或發生事故時更新。
> 文件基線：0.4.0。軟體 milestone 與文件版本是兩個不同概念。

## 1. 當前狀態

| 欄位 | 值 |
|---|---|
| 專案階段 | M00 / V0.0 — 規格凍結與工程治理準備 |
| 核心實作 | 尚無已驗收 Rust 核心實作 |
| 目前 active task | 無 |
| 當前主分支 | `main`（本地；以 `git branch --show-current` 驗證） |
| 安全基線 commit | 初始文件基線 commit：`46fd8039eb709a0c078031f48f474a502f6f8ee1`；遠端 origin 未設定 |
| 最近驗證 commit | N/A |
| 最近測試結果 | 尚無 Rust workspace，因此無核心測試結果 |
| 活躍 AI 分支 | 無已知活躍分支；以實際 Git 狀態為準 |
| 最近更新 | 2026-12-20：v0.4.0 本地 Git 初始化、初始 commit、文件 CI、技術雷達和 prototype/CI/CD 政策 |

## 2. 目前已確認

- Rust 是核心語言基線；第一個神經元模型採 LIF 作為可驗證起點。
- 目標是稀疏、動態、可塑的神經圖與持續學習系統。
- 外部模型只透過可替換 adapter 接入；不把供應商 SDK 寫入核心。
- 知識主張需保留來源、上下文、不確定性和矛盾狀態。
- 神經共同激活不等於事實或因果。
- AI 協作者不得未經批准改變架構、API、schema、依賴、資料或主分支。

## 3. 目前未完成

- 建立實際 Rust workspace；（M01）
- M01 Rust workspace／CI 基線；M02 LIF 神經元核心；
- 稀疏突觸圖、STDP、結構可塑性；
- 知識輸入、記憶、adapter、持久化；
- GitHub remote、branch protection、遠端 CI run 和異地備份策略；
- 所有性能及學習能力 benchmark。

## 4. Active Task 登記

沒有 active task。建立任務時複製 `templates/TASK_BRIEF.md`，並填入：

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

- GitHub remote 尚未建立，因此遠端 branch protection 和遠端 CI 尚無法驗證。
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
| Current milestone status | IN_PROGRESS — 文件規格已建立，實際 Repository 保護設定和備份演練待驗證 |
| Previous milestone | N/A |
| Next milestone | M01 / V0.1，LOCKED |
| Next milestone unlock condition | M00 全部 Gate criteria 通過，Gate Review 完成，Owner 明確 ACCEPTED |
| Frozen benchmark spec | M00 文件一致性與 repository protection / recovery evidence，待建立 Gate Review |
| Owner acceptance record | 尚無 |

## 9. 里程碑規則

- 一次只允許一個 active milestone。
- 任何 AI 不可提前實作 LOCKED milestone。
- `VERIFIED` 不等於 `ACCEPTED`；只有 Owner 可以接受 Gate。
- 每個 Gate Review 和 Benchmark Spec 保存於 repository，並關聯 commit/hash。
- 如果 Gate 失敗，保持在同一 milestone，記錄根因並修復；不跳階。


## 10. v0.4.0 Repository bootstrap 狀態

| 項目 | 實際狀態 |
|---|---|
| 本地 repository | 已初始化，分支 `main`，object format `sha1` |
| 初始 commit | `46fd8039eb709a0c078031f48f474a502f6f8ee1` (`chore: establish NeuralCore documentation baseline`) |
| 遠端 origin | 未設定；建立前須確認 GitHub 帳戶、repository 名稱及 visibility |
| Git bundle | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`；已通過 `git bundle verify`、獨立 clone 和 restore clone 文件驗證；不是異地備份 |
| 文件 CI workflow | `.github/workflows/docs-ci.yml` 已建立於工作目錄 |
| 文件驗證 | `python scripts/validate_docs.py` 在原始 repo 與 bundle 還原 clone 均通過（20 required files、M00–M17 順序、Markdown 本地連結） |
| 遠端 workflow run | 未執行，因尚未推送遠端 |
| Branch protection | 未設定；需在 GitHub repository 建立後設定 ruleset |
| Rust workspace / Cargo CI | 未建立，留給 M01（M00 ACCEPTED 後） |
| Feature prototype | 不提前建立；按 M02 及後續階段規格建立小型、可驗收原型 |
| CD / release publish | 未建立；待 M13 release gate 與獨立批准 |

Git bundle 僅是可驗證的本地備份；完成後必須另存至 repository 以外的位置。它不是異地備份或雲端備份。
## 11. 目前 Gate 狀態

M00 仍為 `IN_PROGRESS`，不是 `ACCEPTED`。本地 Git 初始 commit、文件 CI workflow、文件驗證及 Git bundle 還原測試已完成；GitHub remote、main ruleset、遠端 CI 綠燈、真正的異地備份及 owner Gate Review 尚未完成。
