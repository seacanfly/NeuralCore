# Owner 決策邊界與成果回報規範

> 本文件說明 Owner 需要做什麼，以及哪些工作已全部委派給 AI。日常 Git、開發、測試、整合和 Gate 不需要 Owner 操作。

## 1. 已由 Owner 確認的基線決策

- [x] Repository 為 Private，預設分支為 main。
- [x] 不啟用 GitHub 平台 branch protection／rulesets；真實狀態維持 protected: false，記錄見 GOV-EXC-001。
- [x] 日常 Git、開發、技術決策、PR、合併、備份／恢復和 evidence-based Gate acceptance 全部委派 AI，記錄見 GOV-AUTONOMY-001 及 ADR-012。
- [x] Owner 不需要閱讀 source diff、不需要手動執行 Git 命令、不需要批准常規 PR merge 或 Gate。
- [x] 最終目標由 Owner 定義；在不改變最終目標的前提下，技術選型、算法、模組設計和里程碑規劃由 AI 自主決定。

## 2. AI 全權負責的工作

AI 負責所有例行工作，包括：
- 檢查遠端和可訪問本地 clone 的真實狀態；
- 建立／維護分支和 worktree、commit、push task branch；
- 建立、更新、檢查及合併 PR；
- 驗證 PR exact-head CI、獨立檢查完整 diff、處理衝突；
- 建立和執行測試、benchmark、fuzz／安全檢查（依適用階段）；
- 管理 mainline、changelog、tag、版本、必要分支清理；
- 建立備份、核對 checksum、執行 clean restore 和更新 ledger；
- 管理任務、路線圖、ADR、Gate Review、需求矩陣和跨 AI 交接；
- 根據測試結果優化技術路線和執行順序。

任何例行操作都不得要求 Owner 手動建立 branch、提交、push、merge 或批准程式碼。

## 3. Owner 保留事項

Owner 只需處理明確保留的決策：
- 改變 NeuralCore 的最終目標或刪除／降低核心最終需求；
- 改變 repository visibility、ownership、帳戶權限或憑證／secrets；
- 付費採購、升級方案或產生帳單支出；
- 授權、法律協議或公開發布私有內容；
- 永久刪除不可替代資料／唯一備份、重寫共享 Git 歷史；
- 未授權的外部部署或其他不可逆真實世界副作用。

遇到這些事項，AI 需先保留狀態、說明具體操作及風險，再取得操作專屬授權。這不影響 AI 管理所有一般 Git 和工程維護。

## 4. Owner 只需要收到的報告

每次實質進展，AI 應回報：
1. 目前進度及完成的功能；
2. 哪些功能已實作、哪些已通過驗證、哪些已正式接受；
3. 測試內容、測試目的、資料／fixture／seed、精確命令和環境；
4. 每項測試的 PASS／FAIL／BLOCKED／NOT RUN、exit code、測量結果和 CI／證據連結；
5. 使用者如何手動驗證功能：前置條件、具體步驟、預期結果和失敗時需提供的資訊；
6. 未完成內容、已知限制、風險和下一項工作。

不要只報告「完成了」或「測試通過」。必須告訴 Owner 測了什麼、怎麼測、實際得到什麼結果。

## 5. 手動測試的責任邊界

AI 應先完成可在 CI、測試環境、CLI 或自動化工具執行的全部測試。只有需要 Owner 真實設備、視覺／聽覺體驗、GUI 操作或 AI 無法取得的外部環境時，才提供手動測試步驟。

手動測試不是 code review，也不是 Git 操作批准。測試指南必須包含：
- 使用版本和前置條件；
- 簡單明確的操作步驟；
- 預期畫面、輸出或數值；
- 失敗時最少需要回報的資訊；
- 安全的測試資料和清理／還原方法。

## 6. 當前階段與證據

M00 / V0.0 **ACCEPTED**。M01 / V0.1 **ACCEPTED and merged**：PR #7 merged at `e12782434aad2f23e4991b818457162fd6c47c1b`; exact-head CI and post-merge Windows/Linux clean-checkout repeat passed. M02 implementation PR #9 merged at `47652a6435f17e32b47500f465ce902c9fbcc3eb`; M03 planning PR #10 merged at `37ce7c3543d1622de52cf96dc05350e1895c728b`; M03 implementation PR #11 merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; M04 planning PR #13 merged at current main HEAD `d6046cf5dce47a503d79c029f7bcbc266eceb28a`. Latest main backup: Run 50607779068; artifact 17358528023; restored to that exact HEAD; bundle SHA-256 f38c4f4b5ae88cae4d5d673099f3d1d4e84baa705e28edbdbf499fc240c1df71. Latest main Documentation CI: Run 50541246356, Ubuntu／Windows success. Latest main Rust CI: Run 50541246312, Ubuntu／Windows success; 58 tests per OS. M02-001 LIF implementation is **ACCEPTED and merged** by `docs/gates/M02_GATE_REVIEW_2026-12-20.md`; exact-head Rust CI run 50534950415 and Documentation CI run 50534950527 both passed on Windows/Linux; 41 tests passed per OS, deterministic demo and informational benchmark passed. Final PR-head CI and post-merge CI/backup all passed. M03-001 task brief, ADR-015 and reference vectors v1.0.0 are frozen; M03 implementation is ACCEPTED and merged by PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; post-merge Documentation CI 50539177281, Rust CI 50539177331 and Repository Backup 50539177249 passed. M04-001 planning Gate READY, PR #13 merged to main at `d6046cf5dce47a503d79c029f7bcbc266eceb28a`; final planning CI 50541120645/50541120650 passed on Windows/Ubuntu. M04 implementation is IN_PROGRESS on PR #14 and is not accepted yet; README.md contains feature status, accepted main coverage, M04 branch tests and manual reproduction steps. Owner 不需執行 Git 或審查程式碼.