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
| main branch protection | 未啟用；GitHub branch API 回報 `protected: false` |
| 最近成功 CI | Documentation CI，Run `50513484944`；Ubuntu 與 Windows jobs 均成功 |
| 最近更新 | 2026-12-20：確認 GitHub 遠端、main 保護狀態、雙平台文件 CI 與 Git bundle 恢復 |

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
- **啟用 main 分支的 GitHub 平台保護與 required status checks**：目前為 Private repository；GitHub 官方方案說明指出，Private repository 的 protected branches / rulesets 需要 Pro、Team 或 Enterprise。Owner 尚未決定升級方案；不得擅自將 repository 改為 Public；
- **Owner 自行保存一份獨立備份**：目前可用 bundle 已在本執行環境驗證，但 Owner 的電腦／外部磁碟／獨立雲端位置是否已有副本 UNKNOWN；
- 完成 M00 Gate Review 與 Owner 明確 ACCEPTED；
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

- main 目前沒有平台層保護，GitHub branch API 明確回報 `protected: false`；在保護啟用前，文件中的 PR-only 規則只是協作政策，不能技術性阻止直接 push。
- GitHub Rulesets API 對此 Private repository 回傳 403，訊息要求升級 GitHub Pro 或將 repository 公開；官方文件亦列明 Private repository 的 branch protection / rulesets 需 Pro、Team 或 Enterprise。**不得為了啟用保護而自行更改 Private visibility**；由 Owner 決定是否升級。
- Documentation CI 已有 main push 成功紀錄，但該 status check 尚未被設定為 required check；亦尚未看到 PR 事件的 CI 執行證據。
- 備份 bundle 在目前工作環境可恢復，Owner 是否已保存至獨立裝置／帳戶仍 UNKNOWN。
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
| CI jobs | `Validate project specifications (ubuntu-latest)`：success；`Validate project specifications (windows-latest)`：success |
| Required status checks | 尚未設定／無法由未受保護的 main 證明為強制條件 |
| Git bundle | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` |
| Bundle SHA-256 | `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` |
| Bundle ref／恢復 commit | `refs/heads/main` → `950b7b86bcab8355a5a98889af144c6af3604695`；恢復後檔案檢查通過 |
| Bundle restore procedure | `git clone --branch main <bundle-path> <restore-dir>`；已實測成功 |
| 獨立／異地備份 | **Owner 副本尚未核實**。目前 bundle 位於本執行環境，不可將此視為 Owner 的異地備份 |
| Cargo workspace / Rust CI | 未建立，留給 M01（M00 ACCEPTED 後） |
| Feature prototype | 不提前建立；按 M02 及後續階段規格建立小型、可驗收原型 |
| CD / release publish | 未建立；待 M13 release gate 與獨立批准 |

### M00 Gate 狀態

M00 仍為 `IN_PROGRESS`，不是 `VERIFIED` 或 `ACCEPTED`。文件基線、GitHub 遠端、雙平台 Documentation CI 與 bundle 恢復已取得證據；但 main branch protection / required checks 未啟用、Owner 的獨立備份副本未核實、Owner Gate Review 尚未簽核。M01 維持 LOCKED。

## 11. 目前 Gate 狀態

M00 為 `IN_PROGRESS`，不是 `ACCEPTED`。目前已確認：GitHub Private repository 與 main HEAD；Documentation CI 在 Ubuntu／Windows 的 push run 成功；可從 bundle 恢復出相同 main commit。尚待處理：Private repository 的 GitHub branch protection entitlement（需要 Owner 決定是否升級方案）、將 bundle 保存到 Owner 控制的獨立位置並做恢復演練，以及 Owner 完成 M00 Gate Review。M01 保持 LOCKED。
