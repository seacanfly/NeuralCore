# Owner 決策邊界與成果回報規範

> 日常 Git、開發、測試、整合、備份和 Gate 已委派 AI。Owner 不需要執行例行 Git 命令、審查程式碼 diff 或批准常規 PR merge。

## 1. Owner 已確認的基線決策

- Repository seacanfly/NeuralCore 目前為 Public（以 GitHub live 設定為準；任何 visibility 變更仍屬 Owner 保留事項），default branch 為 main。
- 不啟用 GitHub 平台 branch protection／rulesets；實際狀態依 GitHub live API 核對，決策見 GOV-EXC-001。
- 常規技術決策、開發、Git／GitHub、PR、merge、備份／恢復和 evidence-based Gate acceptance 委派 AI，見 GOV-AUTONOMY-001。
- 最終目標和保留事項由 Owner 決定；在目標不變且不觸及保留事項時，技術方案、算法和規劃由 AI 自主選擇。

## 2. AI 全權負責

AI 負責讀取 live GitHub refs、PR、CI 和 repo settings；建立隔離 branch/worktree、commit、push task branch；建立、更新、檢查和合併 PR；驗證 exact-head CI、獨立 Verifier、Gate 和 post-merge CI；管理文件、任務、ADR、需求追蹤和 workstream checkpoint；建立備份、核對 checksum、clean restore 和恢復演練；在 AI 中斷、逾時或換模型後，依持久化 checkpoint 恢復工作。

## 3. Owner 保留事項

Owner 只需對明確保留的高影響事項作決策，例如改變最終目標、repository visibility／ownership／存取權限、憑證／secrets、付費、法律授權、公開發布私有內容、永久刪除不可替代資料／唯一備份、共享歷史重寫或未授權外部副作用。AI 必須說明具體操作、影響和恢復方式，取得該操作的明確授權。

## 4. Owner 需要收到的報告

每次實質進展應用簡單中文說明：完成了什麼可觀察功能、目前狀態及尚未完成部分、測試目的和精確命令、PASS／FAIL／BLOCKED／NOT RUN 及 CI／Gate 證據、必要時的手動驗證步驟、風險和下一項工作。不要只回報「完成」或「測試通過」，也不要把常規 code review／merge 操作轉交 Owner。

## 5. 手動測試邊界

AI 先完成 CI、CLI、unit/integration、Demo 和可自動化檢查。只有需要 Owner 設備、視聽體驗、GUI 或 AI 無法取得的外部環境時，才要求手動驗證；手冊必須提供全部前置、步驟、預期結果、exit code 和失敗回報方式。手動測試不是 Git 操作批准。

## 6. 即時狀態入口

本文件不保存任何即時 main HEAD、PR head、CI run 或功能狀態快照，避免內容過期。請查看：

- docs/FEATURE_VERIFICATION_CATALOG.md：唯一功能進度。
- PROJECT_LEDGER.md：active task、依賴和工程事件索引。
- docs/AI_INTERRUPTION_RECOVERY.md：AI 中斷和安全續接。
- GitHub live main、PR 和 Actions：當前遠端事實。
