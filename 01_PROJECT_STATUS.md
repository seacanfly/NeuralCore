# 專案狀態與工程基線

> 狀態基準日：2026-12-20
> 文件基線：0.6.0（AI-operated Git / adaptive planning）
> 當前 Gate：M00 / V0.0 — 尚未 ACCEPTED
> 核心實作：尚無已驗收 Rust neural-core 程式碼

## 1. 專案現況摘要

NeuralCore 的最終目標、主要系統架構、模組化／熱替換標準、初始 M00–M17 計畫和治理基線已建立。此次 M00-003 正在統一 AI 全權負責日常 Git／開發／整合、依目標調整計畫、向 Owner 報告測試結果的規則。

**實際狀態必須區分：**
- 已定義：文件中有要求，但不代表程式存在。
- IMPLEMENTED：程式／功能已存在。
- VERIFIED：凍結的測試和驗收證據實際通過。
- ACCEPTED：AI Verifier PASS 後，由 AI Gate Manager 記錄接受。

目前神經核心、Rust workspace、熱替換 runtime 均未實作。

## 2. Repository 與 CI 真實狀態

| 項目 | 已核實狀態 |
|---|---|
| GitHub repository | seacanfly/NeuralCore |
| Visibility | Private |
| Default branch | main |
| 當前 main HEAD | 每次操作都必須 fetch live ref；本次任務基線為 cc15ad6efc217cd38119e38f9b876234e450b0ab |
| main branch protection | GitHub API 回報 protected:false；依 GOV-EXC-001 豁免 |
| Documentation CI | Active；本次基線 main push Run 50522524810，Ubuntu／Windows 均 success |
| Rust CI / Cargo workspace | 尚未建立，屬於 M01 工程基線任務 |
| Open PR / Issue（任務開始時） | 無；本次 M00-003 透過隔離分支建立 PR |
| Release / tags | 尚無正式產品 release |
| License | 未選擇；不得自行新增或宣稱開源 |

CI 目前只驗證文件要求檔案、M00–M17 標題順序和 Markdown 本地連結，不驗證神經算法或 Rust 程式。成功 CI 不是 GitHub 平台強制 required check。

## 3. 已建立的正式設計

- 最終目標和功能需求：02_VISION_REQUIREMENTS.md，包含 G1–G7、FR-001 至 FR-017。
- 主要分層架構：03_SYSTEM_ARCHITECTURE.md。
- 學習與訓練設計：04_LEARNING_AND_TRAINING.md。
- 資料模型與接口：05_DATA_MODEL_AND_INTERFACES.md。
- 測試策略：07_TESTING_AND_METRICS.md、20_EVALUATION_AND_GATE_POLICY.md。
- 最終目標：12_FINAL_TARGET_STATE.md，FTS-001 至 FTS-008。
- 模組化與熱替換規範：21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md、ADR-011。
- AI 全權 Git／開發／整合和成果回報：GOV-AUTONOMY-001、ADR-012、22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md。
- 需求追蹤：23_REQUIREMENTS_TRACEABILITY_MATRIX.md。
- 當前工作 brief：tasks/M00-003-ai-owned-git-and-adaptive-roadmap.md。

以上是設計和治理成果，不是神經計算功能已實現的證據。

## 4. 核心功能實作狀態

| 領域 | 目前狀態 | 預期驗證方向 |
|---|---|---|
| Rust workspace / toolchain / CI | NOT IMPLEMENTED | clean-clone build、fmt/check/clippy/test/doc、Windows/Linux |
| LIF neuron | NOT IMPLEMENTED | 解析／數值 reference、spike/reset/refractory、determinism |
| Sparse graph / event propagation | NOT IMPLEMENTED | 手算圖 fixture、事件順序、delay、ID lifecycle |
| Sparse activation | NOT IMPLEMENTED | active-frontier counters、precision/recall、false activation |
| Persistence / migration | NOT IMPLEMENTED | snapshot round-trip、corruption、interrupted write、restore |
| Plasticity / structural growth | NOT IMPLEMENTED | STDP/Hebbian vectors、bounded growth、prune、budget |
| Knowledge / provenance | NOT IMPLEMENTED | schema、idempotency、source-chain、conflicting claims |
| Concept / assembly | NOT IMPLEMENTED | novelty、ambiguity、false merge/split、holdout |
| Recall / prediction / replay | NOT IMPLEMENTED | Recall@K、prediction baseline、continual-learning retention |
| Runtime registry / hot swap | NOT IMPLEMENTED | conformance、H0–H2 live switch、migration、drain、rollback |
| Multimodal / self-supervised / autonomy | NOT IMPLEMENTED | modality holdout、self-supervised controls、controlled autonomy |
| Scale / long-run reliability | NOT IMPLEMENTED | hardware benchmark、resource curve、soak/recovery |

## 5. AI 的操作責任與 Owner 回報方式

Owner 已委派 AI 負責所有日常 Git/GitHub 和工程操作：檢查、branch/worktree、commit、task-branch push、PR、exact-head CI、AI Verifier、AI merge、備份／恢復、ledger 和常規維護。AI 不得直接寫入 main；main 的平台保護豁免狀態不變。

Owner 不需要：
- 閱讀或審查 source diff；
- 手動建立 branch、commit、push、PR 或執行 Git 命令；
- 按 Merge、批准一般技術方案或簽 Gate；
- 自行跑本可由 AI／CI 自動化的測試。

Owner 需要收到：
1. 目前進度及完成的功能；
2. 每項功能實際狀態；
3. 測試內容、目的、資料／fixture／seed、精確命令和環境；
4. PASS／FAIL／BLOCKED／NOT RUN、exit code、測量結果和證據連結；
5. 需要真實設備／GUI／外部環境時的手動驗證步驟、預期結果及失敗資訊；
6. 剩餘風險、限制和 AI 的下一步。

高影響保留事項仍按 GOV-AUTONOMY-001 取得操作專屬授權，例如改變最終目標、公開 repository、權限／secrets、付費服務、授權法律事項、不可逆資料或共享 Git 歷史破壞、外部部署副作用。

## 6. 路線圖與依賴 Gate

M00–M17 是當前規劃索引，不是不可修改的線性合同。AI Technical Lead 可以基於最終目標和技術證據調整順序、拆分／合併階段和並行互不依賴的工作。只有真實依賴能力尚未 ACCEPTED 時，才阻止依賴它的工作。每次重排必須同步 ADR、roadmap、23_REQUIREMENTS_TRACEABILITY_MATRIX.md、task brief 和 ledger，不能降低最終需求。

目前的下一個工程成果仍為 M01 Rust workspace / quality baseline；M02 LIF 和神經圖功能不得混入 M01。M01 只在 M00 Gate Manager 記錄 ACCEPTED 後開始。

## 7. M00 未完成事項與阻塞

- M00-003 AI-owned Git／adaptive roadmap／reporting policy：本 PR 正在同步文件和模板；尚待 exact-head CI、獨立 Verifier 及 merge。
- 需求追蹤矩陣：本任務新增 23_REQUIREMENTS_TRACEABILITY_MATRIX.md；需透過 validator 和 AI Verifier 驗證。
- Current-main backup/restore：歷史 Bundle 只恢復到 950b7b86bcab8355a5a98889af144c6af3604695，早於 PR #1/#2；它是歷史恢復點，不能滿足 current-main 備份 Gate。最新 main Bundle 尚未建立／驗證，仍 PENDING。
- M00 Gate：IN_PROGRESS；必須有 current-main 備份／恢復證據、全套一致性驗證、AI Verifier PASS 和 AI Gate Manager ACCEPTED。
- M01：LOCKED。

## 8. 歷史備份（不得當成 current-main）

| 項目 | 值 |
|---|---|
| 歷史 Bundle 路徑 | /mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle（來自舊執行環境，當前環境不可讀取） |
| 歷史 SHA-256 | caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11 |
| 歷史恢復 commit | 950b7b86bcab8355a5a98889af144c6af3604695 |
| 當前 main | 每次重新 fetch live GitHub ref；不可用歷史 ledger SHA 代替 |
| Current-main Bundle | NOT CREATED / NOT VERIFIED |
| M00 Gate 影響 | BLOCKED / PENDING；不得勾選為通過 |

AI 負責建立最新備份、驗證 checksum、clean restore 和恢復後文件驗證。若工具無法存取本地 clone 或寫入 owner 控制的異地儲存，需明確說明是哪一層不可觀測／不可寫入，不能虛報備份成功，也不應要求 Owner 執行一般 Git 命令。

## 9. 權威狀態來源

- 實作進度及 Git/CI/backup 證據：PROJECT_LEDGER.md。
- FR／FTS／模組／測試／Gate 關係：23_REQUIREMENTS_TRACEABILITY_MATRIX.md。
- 最終目標：02_VISION_REQUIREMENTS.md、12_FINAL_TARGET_STATE.md。
- 系統模組化／熱替換：21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md。
- AI 自主管理和 Owner 回報：22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md、GOV-AUTONOMY-001。
- 里程碑和依賴：06_ROADMAP_AND_ACCEPTANCE.md、19_MILESTONE_EXECUTION_SPEC.md。
