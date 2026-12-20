# NeuralCore

Rust-first neural computation core. 本專案以可測試、可替換、可追溯的方式，逐步建立稀疏神經計算引擎。

## 唯一功能進度入口

**所有功能目前的狀態、已交付內容、測試目的與驗收證據，只在這一份表維護：**

[**NeuralCore 功能驗收總表（唯一進度來源）**](docs/FEATURE_VERIFICATION_CATALOG.md)

README 不複製功能狀態表、不維護第二份里程碑進度表，也不放逐項測試流程。請直接從總表中選擇功能，再開啟該功能列所連結的完整測試操作手冊。

## 測試與建置文件

- [功能驗收總表（唯一進度來源）](docs/FEATURE_VERIFICATION_CATALOG.md) — 功能為什麼存在、目前完成到哪裡、測試為什麼需要、對應操作手冊。
- [測試文件唯一來源規範](docs/FEATURE_VERIFICATION_STANDARD.md) — 所有 AI 和開發者必須遵守的規則。
- [Build、Toolchain 與 CI 說明](docs/BUILDING_AND_TESTING.md) — 工具鏈和 CI 環境說明；不另列功能測試手順。
- [M00–M17 路線圖與 Gate](06_ROADMAP_AND_ACCEPTANCE.md) — 里程碑依賴和階段放行規則。
- [需求追蹤矩陣](23_REQUIREMENTS_TRACEABILITY_MATRIX.md) — 長期需求、模組與驗收關係。

## 專案邊界

- Repository：**seacanfly/NeuralCore**（Private），預設分支 **main**。
- AI 負責日常開發、Git/GitHub、PR、CI、獨立驗證、整合和備份；依既定權限規則執行。
- 未選擇 License；不得自行新增或宣稱本專案是 Open Source。
- 模組化／熱替換是架構要求；沒有在唯一功能總表標為已接受的能力，不得描述成已實作。
- 學習／可塑性、持久化、知識、概念、回憶、預測、多模態與自主能力，必須以功能總表的實際狀態為準，不能因規格存在就視為已完成。

## 給 AI 的入口

開始任何修改前，先讀取 [AGENTS.md](AGENTS.md)、[00_START_HERE.md](00_START_HERE.md)，並依 AGENTS.md 的順序檢查任務、Git 狀態、規格和驗收要求。

**不要從聊天紀錄、README 舊內容或其他文件推斷功能進度。功能狀態以 FEATURE_VERIFICATION_CATALOG.md 為唯一準據；程式是否存在以實際程式碼、測試和精確 commit 證據核實。**
