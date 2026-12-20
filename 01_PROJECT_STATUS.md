# NeuralCore 工程基線與治理入口

> 本文件記錄穩定的工程基線、Owner 授權邊界和文件責任；不是即時功能進度表，也不保存 live main SHA／最新 CI 快照。

## 1. 專案定位

NeuralCore 是以 Rust 為核心、以稀疏動態神經圖為基礎的長期研究／工程專案。最終目標、需求與驗收要求見：

- [最終目標](12_FINAL_TARGET_STATE.md)
- [需求追蹤矩陣](23_REQUIREMENTS_TRACEABILITY_MATRIX.md)
- [系統架構](03_SYSTEM_ARCHITECTURE.md)
- [模組化與 Runtime Hot-Swap 規範](21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md)

文件中有設計不代表程式已經實作。功能狀態唯一以 [功能驗收總表](docs/FEATURE_VERIFICATION_CATALOG.md) 為準。

## 2. 穩定工程基線

| 項目 | 基線 |
|---|---|
| Repository | seacanfly/NeuralCore |
| Visibility | Private |
| Default branch | main |
| 平台 branch protection | protected: false；依 Owner 批准的 GOV-EXC-001 豁免 |
| Rust toolchain | rust-toolchain.toml 固定 Rust 1.100.1 stable |
| Target matrix | Windows 2025／Ubuntu 24.04 |
| License | 尚未選擇；不得自行新增或宣稱 Open Source |

AI 每次任務開始都必須重新檢查 GitHub live main、PR、branch 和 CI；本文件不保存可能過期的 commit 或 Actions run 作為 live pointer。

## 3. 已接受的工程能力摘要

M00 治理與工程準備、M01 Rust 工程底座、M02 LIF／模型契約／Batch Runner、M03 generation-safe IDs／稀疏圖／確定性事件排程已通過各自 Gate。逐項功能狀態、交付範圍、測試目的、操作手冊和未解決缺口不在此複製，請查看唯一功能驗收總表。

## 4. 文件責任與唯一來源

| 資訊 | 權威來源 |
|---|---|
| 每項功能目前狀態、交付內容、測試目的和驗收證據索引 | docs/FEATURE_VERIFICATION_CATALOG.md |
| 完整可操作的功能測試手順 | Catalog 對應列連結的 docs/verification/*.md |
| Active task 的執行位置、checkpoint、最後安全 commit、下一步 | workstreams/<TASK-ID>.md |
| Active tasks 索引、依賴、PR／CI／Gate／備份事件 | PROJECT_LEDGER.md |
| 正式 TDD、文件唯一來源和 runbook 要求 | docs/FEATURE_VERIFICATION_STANDARD.md |
| AI 中斷／超時後的續接流程 | docs/AI_INTERRUPTION_RECOVERY.md |
| Owner 權限、AI 委派與 Git 例外 | GOV-AUTONOMY-001、GOV-EXC-001 |

README 只提供入口；Roadmap 只記錄規劃與依賴；本文件不維護另一份功能進度。

## 5. Owner 與 AI 的責任

Owner 已委派 AI 負責常規技術決策、開發、測試、Git／GitHub、分支、PR、CI、整合、備份／恢復和 evidence-based Gate。Owner 不需閱讀程式 diff、執行 Git 命令或批准日常 PR／Gate。

Owner 保留改變最終目標、repository visibility／權限／secrets、付費、授權法律、不可逆資料破壞、共享歷史重寫及外部副作用等事項；詳見 GOV-AUTONOMY-001。

## 6. AI 任務不可跳過的安全要求

1. 先讀 AGENTS.md、00_START_HERE.md、active Task Brief、相關規格及當前 workstream checkpoint。
2. 讀取 GitHub live refs、PR、exact-head CI 和未提交工作；不依賴聊天摘要推測狀態。
3. 在隔離 task branch／worktree 工作；不得直接寫入 main。
4. 新增正式行為預設採 TDD；完整規格、測試案例和門檻先凍結，再逐個垂直切片 RED → GREEN → REFACTOR。
5. 每個 active task 使用一份已 push 的 workstreams/<TASK-ID>.md 檢查點；AI 中斷時按 docs/AI_INTERRUPTION_RECOVERY.md 續接。
6. 不得覆蓋未知／未提交工作，不得用 reset／clean／force push 或重寫共享歷史處理一般錯誤。
7. 只有 exact-head CI、獨立 Verifier 和 Gate 條件都通過，才可合併或接受能力。

本文件的工程基線若需更新，只更新穩定制度或工具鏈；不要把 Catalog、Ledger 或 workstream checkpoint 的內容複製到此處。
