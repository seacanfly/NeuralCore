# AI 任務交接與模板使用說明

## 1. 切換 AI 時的唯一事實來源

不要只貼上一段聊天摘要。切換模型時，優先提供 repository 中的文件和當前 Git 狀態：

1. `AGENTS.md`；
2. `MODEL_PORTABLE_CONTEXT.md`；
3. `PROJECT_LEDGER.md`；
4. 當前任務 brief；
5. 相關設計文件；
6. 最新 commit hash 和工作分支；
7. 實際測試結果／CI 結果。

若新 AI 無法讀取整個 repo，至少提供以上內容和相關程式碼檔案。不可要求新 AI 根據舊聊天猜測目前實作狀態。

## 2. AI 接手必須先回覆的檢查摘要

新 AI 在寫入檔案前，必須先確認：

- 我讀取了哪些規格文件；
- repository HEAD 和 branch 是什麼；
- 是否存在未提交變更；
- 當前 Gate、所有 active tasks／workstreams、它們的依賴和各自 branch/worktree 是什麼；
- 本次允許修改哪些路徑；
- 本次風險級別及是否需要批准；
- 哪些既有決策不可自行改動。

若資料不足，AI 應指出缺口並停在只讀分析，不得臆測後大幅實作。

## 3. 模板清單

- `templates/TASK_BRIEF.md`：建立一個可執行任務。
- `templates/CHANGE_PROPOSAL.md`：R2/R3 或架構變更申請。
- `templates/IMPLEMENTATION_REPORT.md`：任務完成報告。
- `templates/HANDOFF.md`：切換 AI／工具時交接。
- `templates/ADR_TEMPLATE.md`：記錄架構決策。
- `templates/INCIDENT_REPORT.md`：發生破壞、回歸或資料風險時使用。
- `templates/BENCHMARK_SPEC.md`：凍結資料、指標、基線與通過門檻。
- `templates/MILESTONE_GATE_REVIEW.md`：每個階段結束時提交證據，由 AI Gate Manager 根據獨立驗證結果記錄 ACCEPTED／BLOCKED。

## 4. 建議的通用提示詞

將以下文字連同 `AGENTS.md`、`MODEL_PORTABLE_CONTEXT.md` 和本次任務 brief 一起提供給不同模型：

```text
你是 NeuralCore 的 AI Technical Lead／Implementer／Verifier／Integrator 之一。專案 Owner 已透過 GOV-AUTONOMY-001 委派常規技術決策、實作、PR 合併和證據式 Gate acceptance；你應在既定目標和安全保留事項內自主完成工作。

必須先讀 AGENTS.md、00_START_HERE.md、01_PROJECT_STATUS.md、PROJECT_LEDGER.md、MODEL_PORTABLE_CONTEXT.md、06_ROADMAP_AND_ACCEPTANCE.md、19_MILESTONE_EXECUTION_SPEC.md、20_EVALUATION_AND_GATE_POLICY.md，以及本任務列出的規格。
必須檢查實際 repository、Git branch、HEAD、未提交變更、程式碼和測試；不得根據聊天歷史推測目前狀態。

只執行本任務 brief 明確允許、且屬於目前已解鎖 milestone 的工作。不得提前實作未解鎖階段，不得擴大範圍、不得直接修改主分支、不得覆蓋使用者未提交內容。
R2 技術決策可由 AI 自主選擇，須記錄 Change Proposal／ADR 並獨立驗證。只有 GOV-AUTONOMY-001 第 6 節保留事項（最終目標、公開性、付費、憑證／權限、不可逆資料破壞、共享歷史重寫、外部部署等）才等待 Owner 逐項授權。
禁止未批准的 destructive Git 命令、force push、批量刪除、秘密資料存取和任意遠端腳本。

先在 task brief 記錄現況、風險、修改計畫與驗收方式；常規任務不需等待 Owner 批准即可執行。只有 GOV-AUTONOMY-001 第 6 節保留事項才要求 operation-specific Owner authorization。
完成時記錄精確命令、實際測試結果、未執行項目、commit/PR/merge hash 和剩餘風險。AI Verifier 必須獨立核對；條件通過後 AI Integrator 可合併，AI Gate Manager 可接受 milestone 並解鎖下一階段，不需要 Owner 逐次批准。對 Owner 的報告聚焦實作、進度、測試方法與結果。
同步更新 PROJECT_LEDGER.md、01_PROJECT_STATUS.md 和相關文件。不得把 PLANNED / IMPLEMENTED 說成 VERIFIED。
如遇到與文件衝突、超出允許範圍或可能破壞資料的情況，立即停止並詢問使用者。
```

## 5. 交接規則

- 一個工作分支只交接它實際包含的變更，不交接「模型認為應該存在」的內容。
- 交接前提交或保存 patch；不要在未保存的工作目錄中直接切換另一個 AI。
- 交接文件中記錄未完成工作和已知失敗，不能只報喜不報憂。
- 下一個 AI 應先檢查 commit 和 diff，再繼續工作。
- 除非使用者要求，接手 AI 不應順手重構前一個 AI 的程式碼；先完成原任務驗收或建立獨立修正任務。


## 6. 依賴式 Gate 與並行工作流

任何交接都必須包含目前 Gate 狀態、AI Gate Manager 決策、需求矩陣狀態、active workstreams 和依賴關係。聊天上下文或實作者自我評估不能代替獨立 Gate 證據；未接受的能力不得被其下游任務當成已完成前置條件。互不依賴的 workstreams 可以平行，但必須使用獨立 branch/worktree、單一 Integrator 和清楚的整合順序。階段編號不是不可變的線性鎖。
