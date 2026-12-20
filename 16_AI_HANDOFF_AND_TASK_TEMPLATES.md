# AI 任務交接與模板使用說明

## 1. 交接的唯一事實來源

跨模型或工具接手時，不可只貼聊天摘要。每個 active task 的詳細執行狀態只保存於一份已 push 的 workstreams/<TASK-ID>.md。

接手 AI 必須先讀 AGENTS.md、00_START_HERE.md、docs/AI_INTERRUPTION_RECOVERY.md、PROJECT_LEDGER.md、active Task Brief、workstreams/<TASK-ID>.md、相關 ADR／reference vectors 和 Catalog 對應功能列／測試手冊。

功能目前狀態只看 docs/FEATURE_VERIFICATION_CATALOG.md；live branch／PR／CI 只看 GitHub 實際狀態；workstream checkpoint 記錄任務做到哪裡。不要把同一份執行進度複製到多份 handoff。

## 2. 接手 AI 必須先完成唯讀核對

在寫入任何檔案前，必須 fetch live main 和 active task branch；核對 checkpoint 最後 commit 是否存在；核對 PR state、base/head SHA、ahead/behind、mergeable；核對 exact-head Actions runs 的 queued／in_progress／success／failure 狀態；若原本 clone/worktree 仍可存取，檢查 git status --short --branch 和 diff；區分已 push commit、未 push commit、未提交檔案和未知 local-only work；若 tool/API 曾 timeout，先查遠端操作是否實際成功再重試。

若資料不一致，先保全並解決，不得猜測、reset、clean、rebase、force-push 或覆蓋未知工作。

## 3. 中斷恢復的強制流程

完整步驟見 docs/AI_INTERRUPTION_RECOVERY.md。要點：

- 每個 task 只有一份 workstream checkpoint。
- 每個完整邏輯切片後更新、commit、push checkpoint。
- 長時間操作、branch sync、merge 或上下文快滿前先保存 checkpoint。
- 未提交／未 push 的工作不保證能在原 AI 執行環境消失後恢復。
- 分支 diverged／PR mergeable=false 時先建立隔離恢復 worktree，檢查衝突，解決後對新 exact head 重跑 CI；不可直接繼續堆疊 feature code。
- templates/HANDOFF.md 只是 checkpoint pointer，不另建第二份進度紀錄。

## 4. 模板清單

- templates/TASK_BRIEF.md：建立一個可執行任務。
- templates/WORKSTREAM_CHECKPOINT.md：每個 active task 的唯一持久化執行檢查點。
- templates/HANDOFF.md：切換 AI／工具時指向 workstream checkpoint。
- templates/CHANGE_PROPOSAL.md：R2/R3 或架構變更提案。
- templates/IMPLEMENTATION_REPORT.md：本次任務交付報告，連結 Catalog 和 runbook，不建立第二份功能表。
- templates/ADR_TEMPLATE.md：記錄架構決策。
- templates/INCIDENT_REPORT.md：破壞、回歸、資料風險或恢復事件。
- templates/BENCHMARK_SPEC.md：凍結資料、指標、基線與通過門檻。
- templates/MILESTONE_GATE_REVIEW.md：提交 Gate 證據和獨立決策。

## 5. 通用接手提示詞

> 你正在接手 NeuralCore 的既有任務。先只讀，不要立即寫程式。讀取 AGENTS.md、docs/AI_INTERRUPTION_RECOVERY.md、PROJECT_LEDGER.md、active Task Brief 和 workstreams/<TASK-ID>.md。重新查 GitHub live main、task branch、所有相關 PR、exact-head CI 和 backup；核對 checkpoint commit 是否仍存在、是否為 branch 的祖先、是否有未提交或未 push 工作、branch 是否落後／分岔，以及最後一個真正完成的測試。若前一個工具呼叫可能已完成但回覆超時，先檢查遠端狀態再重試。先輸出核對摘要和唯一下一個安全動作，再按 checkpoint 續接。不得依賴聊天歷史猜測，不得 reset、clean、force push、重寫共享歷史或覆蓋未知工作。

## 6. 依賴式 Gate 與並行工作流

任何交接必須包含實際依賴 Gate 和 active workstreams。互不依賴的工作可在獨立 branch/worktree 並行，但必須有單一 Integrator、明確整合順序和各自 checkpoint。未接受的能力不可被下游當成已完成前置。
