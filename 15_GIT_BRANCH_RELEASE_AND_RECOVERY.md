# Git 分支、整合、發布與恢復策略

> 目標：即使切換不同 AI、AI 產生錯誤 patch 或一次任務失敗，也能回到已知安全狀態。

## 1. 主分支保護

建議分支配置：

- `main`：只保存已由 AI 驗證及接受的整合狀態；禁止 AI 直接寫入。Owner 不負責日常 diff 審查或 PR 合併。GitHub 平台保護依 GOV-EXC-001 豁免；PR/CI/AI Verifier/Integrator 流程由 GOV-AUTONOMY-001 強制管理。
- `feat/<task-id>-<short-name>`：新功能。
- `fix/<task-id>-<short-name>`：局部修正。
- `docs/<task-id>-<short-name>`：文件變更。
- `exp/<task-id>-<short-name>`：可丟棄研究實驗；不可作正式基線。

分支名稱要可追溯到 Task ID。AI 負責分支、commit、task branch push、PR 生命週期、exact-head CI、獨立驗證、合併、post-merge 驗證、備份／恢復和常規分支維護；不需要 Owner 執行 Git 命令或批准例行整合。

## 2. GitHub 或其他 Git 託管平台的保護設定

若平台支援，對 `main` 啟用：

- 必須透過 Pull Request／Merge Request 合併；
- 必須通過 CI；
- 要求 AI Verifier 獨立審查變更與測試證據；
- 禁止 force push；
- 禁止刪除主分支；
- 禁止未審查的直接 push；
- 對高風險變更要求額外審查。

若目前方案或平台不支援分支保護，或 Owner 明確選擇不啟用，採 AI 管理的補償流程。NeuralCore 已由 Owner 批准不啟用 `main` 的平台分支保護（GOV-EXC-001），並已將 PR 整合與合併權委派 AI（GOV-AUTONOMY-001）。平台仍允許 direct push／force push／刪除，文件不能技術性阻止這些操作。強制流程：AI 任務分支 → PR → 精確 HEAD 的 CI 成功 → AI Verifier PASS → AI Integrator 合併 PR。AI 不得直接修改、提交或推送 `main`；不可繞過 PR。若條件未通過不得合併。

## 3. 每個任務的標準 Git 流程

AI 負責執行以下完整 Git 流程；先檢查工作目錄、分支及未提交工作，確認不會覆蓋其他代理／使用者資料後才操作：

```bash
# 檢查
git status --short --branch
git branch --show-current

# 從最新的安全基線建立分支（只在使用者／流程允許時）
git switch -c feat/NC-001-lif-step

# 修改後先檢查
git diff --check
git diff --stat
git diff

# 只加入本任務明確允許的路徑
git add src/neuron tests

git diff --cached --check
git diff --cached

# 提交訊息包含任務 ID
git commit -m "feat(neuron): implement deterministic LIF step [NC-001]"
```

以上 `src/neuron`、`tests` 和 Task ID 只是示例。必須依 repository 實際路徑修改；不可盲目複製。AI 不得直接推送或提交至 `main`；PR 通過 GOV-AUTONOMY-001 的 exact-head CI 與 AI Verifier 條件後，可由 AI Integrator 合併。

## 4. Commit 規則

- 一個 commit 盡量只包含一個可理解的邏輯變更。
- commit message 說明類型、範圍和 Task ID。
- 不把格式化全庫、依賴更新、功能改動混成一個難以審查的 commit。
- 未執行測試要在 commit／PR 描述中明確說明。
- 不將 secrets、cache、build output、個人資料或資料集私密內容提交。
- 不重寫共享歷史或 force-push 覆蓋他人工作；這類高影響操作仍須 Owner 針對具體操作授權。

## 5. Pull Request／Merge Request 應包含

- Task ID、需求 ID、milestone；
- 問題和解決方式；
- 修改檔案及不在範圍內的檔案；
- API／schema／依賴／效能／安全影響；
- 測試命令和實際結果；
- 失敗測試和未測項目；
- migration 與回滾方案；
- 文件及狀態更新；
- reviewer checklist。

可使用 `.github/PULL_REQUEST_TEMPLATE.md`。

## 6. 備份策略

Git commit 是版本管理，不等於完整備份。至少採用：

1. **本地工作副本**：主要開發目錄；
2. **遠端私有 repository**：已提交的異地副本；
3. **獨立備份**：定期 mirror／bundle 或 repository + 必要資料快照，放在不同磁碟或不同備份位置。

對神經記憶、資料集、checkpoint 和索引，另外設計資料備份，不可只依賴 Git。備份應加密（若包含敏感資料）、保留版本並定期試還原。

建議在重大整合前建立可辨識的標籤或備份點，例如 `safe/v0.1-pre-merge-<date>`；標籤名稱和建立時點由維護者決定。不要把尚未驗收的狀態標成正式 release。

## 7. 恢復流程

遇到錯誤時先辨識狀態，不可立即 reset：

1. 保存完整 `git status`、目前 branch、HEAD commit 和 diff；
2. 區分已提交與未提交內容；
3. 將未提交變更備份到 patch 或獨立副本；
4. 找到最後已知安全 commit／tag；
5. 在新 branch 或新 worktree 驗證恢復方案；
6. 若操作可逆、限定在隔離任務分支且已有已驗證備份，AI 自主執行恢復並重新測試；只有觸及 Owner 保留的高影響操作才請求具體授權；
7. 恢復後重跑測試並記錄 incident。

**不要把 `git reset --hard` 當成一般回滾方法。**通常以 `git revert` 產生反向 commit，或在新分支重新建立安全版本，較容易保留審計線索。

## 7.1 AI 任務中斷、逾時與跨模型恢復

Git 層級的資料回滾見本節；AI 工作階段續接不得只依賴聊天摘要。每個 active Task ID 必須有且只有一份已 push 的 workstreams/<TASK-ID>.md checkpoint。完整強制流程在 docs/AI_INTERRUPTION_RECOVERY.md。

最重要的規則：

- 任務開始前建立 checkpoint；每個完整邏輯切片後、長時間／高風險操作前、測試／CI／PR 狀態變化後及模型切換前更新。
- 將安全且完整的切片 commit／push 到 task branch；WIP commit 只為持久化，不代表功能完成或可合併。
- 工具呼叫超時後先查 GitHub live branch、commit、PR、mergeability 和 Actions runs；遠端操作可能已成功，不能只因看不到工具回覆就重複操作。
- 接手 AI 必須核對 checkpoint commit 是否仍在遠端 task branch，並檢查 ahead/behind、PR base/head、未提交工作和 exact-head CI。
- Branch diverged 或 PR mergeable=false 時先停止功能實作，建立隔離恢復 worktree，檢查 merge-base 和完整衝突；保留原 branch，不 reset/rebase/force-push。以普通 merge 安全同步，解衝突後對新 exact head 重跑測試和 CI。
- 未 commit／未 push 的本地工作不能保證在舊 AI 執行環境消失後恢復；checkpoint 必須如實標記 local-only／UNKNOWN。

此流程不得被一般錯誤回滾取代；恢復是先保存現場、確認遠端狀態，再選擇可逆操作。

## 8. Release 規則

- `VERIFIED` 只代表該任務驗收證據完整，不自動等於正式發布。
- V0.x 允許 API 演進，但任何不相容變更要記錄。
- V1.0 之後採 SemVer 原則：MAJOR 不相容、MINOR 向後相容功能、PATCH 向後相容修正；對尚未穩定的 crate 需明確標記不穩定契約。
- 每次 release 附變更摘要、相容性、測試結果、已知限制、資料格式版本和升級／回退方法。
- 儲存格式變更必須有 migration test、備份策略和舊版本讀取政策。

## 9. 資料與模型狀態的恢復

神經圖、突觸權重、記憶、encoder-space registry、事件日誌和 checkpoint 都應保存版本資訊。checkpoint 至少記錄：核心版本、schema 版本、算法配置、隨機種子／隨機數生成器狀態（若需重現）、adapter／encoder ID 與版本、建立時間及資料來源範圍。

載入未知或不相容版本時應明確拒絕或進入只讀遷移流程，不能猜測欄位或靜默丟棄資料。

## 10. 最低恢復演練

在正式長期訓練前，至少驗證：

- 從遠端 clone 能重建程式；
- 從備份能恢復文件和必要資料；
- 從 checkpoint 能載入相同版本狀態；
- 不相容 checkpoint 會安全失敗；
- 發布版本能找到對應 source commit 和建置資訊。
