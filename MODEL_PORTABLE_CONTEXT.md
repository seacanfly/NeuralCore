# NeuralCore — Portable AI Context

> 這是一份供跨模型快速理解專案的上下文摘要，不是 live repository 狀態、功能進度表或驗收證據。接手任務時必須重新 fetch GitHub refs、PR、CI 和 active workstream checkpoint。

## 專案目標

NeuralCore 是 Rust-first、稀疏動態神經計算核心。最終目標包括可持續學習、可控結構可塑性、概念／知識形成、回憶、預測、多模態適配、可解釋性和模組 runtime hot-swap。需求真相見 12_FINAL_TARGET_STATE.md 和 23_REQUIREMENTS_TRACEABILITY_MATRIX.md。

## 穩定技術基線

- Repository：seacanfly/NeuralCore（Private），default branch main。
- Rust toolchain：rust-toolchain.toml 固定 Rust 1.100.1 stable。
- CI target：Windows 2025、Ubuntu 24.04。
- 平台 main protection 依 Owner 批准的 GOV-EXC-001 豁免；AI 必須執行 task branch → PR → exact-head CI → independent Verifier → merge 的補償流程。
- 模組化／熱替換是架構要求；未在功能總表接受的 runtime 能力不能稱為已實作。

## 唯一資訊來源

- 每項功能狀態、交付內容、測試目的和驗收證據索引：docs/FEATURE_VERIFICATION_CATALOG.md。
- 完整功能測試步驟：Catalog 對應列連結的 docs/verification/*.md。
- 任務的最後安全 commit、目前工作切片、下一個允許動作：workstreams/<TASK-ID>.md。
- 全部 active task、依賴、PR／CI／Gate／backup 事件索引：PROJECT_LEDGER.md。
- AI 中斷、逾時和跨模型安全續接：docs/AI_INTERRUPTION_RECOVERY.md。
- 任務流程、TDD、變更與安全邊界：AGENTS.md、13_DEVELOPMENT_WORKFLOW.md、14_CHANGE_CONTROL_AND_AGENT_SAFETY.md、15_GIT_BRANCH_RELEASE_AND_RECOVERY.md。

## 已接受的歷史工程能力

M00–M03 的治理、Rust 工程底座、LIF／模型契約／Batch Runner、generation-safe IDs、稀疏圖和確定性事件排程已通過對應 Gate 並合併。具體功能與限制請查看 Catalog，不要從這份摘要推斷額外行為。

## 已知接手注意事項（本摘要建立時）

- M04-001 的實作分支在 PR #14，存在已提交的 activation engine、15 integration tests、demo 和 benchmark；它不等於已合併或已接受。
- PR #14 目前與 main 分岔，且 frozen reference vector 的 global budget 案例與 seed-inclusive budget 規則不一致。接手前重新查 PR／branch／CI；以 workstreams/M04-001.md 和 docs/AI_INTERRUPTION_RECOVERY.md 的 live reconciliation 為準。
- M05 Persistence 仍需獨立 planning brief、ADR、reference vectors 和 Planning Gate；不可因 M04 進度而自行開始。

## 首要操作

開始任何寫入前，必須完整遵守 AGENTS.md，讀取 live main 和 active workstream checkpoint。聊天歷史、此 portable context 和歷史 commit hash 都不能替代 GitHub 實際狀態。
