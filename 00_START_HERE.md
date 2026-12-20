# NeuralCore：跨模型協作開發入口

> 文件版本：0.4.0  
> 文件日期：2026-12-20  
> 狀態提醒：本文件不是即時狀態來源。每次接手都要重新核對 GitHub live refs／PR／CI；功能狀態只看 `docs/FEATURE_VERIFICATION_CATALOG.md`，active task 的續接位置看 `workstreams/<TASK-ID>.md`。  
> 暫定專案名稱：NeuralCore（可在不改變架構的前提下更名）

## 1. 專案一句話定義

NeuralCore 是一個以 Rust 建立、可持續學習的動態神經計算核心。它以稀疏脈衝神經網絡為計算基礎，允許神經元群組與突觸連接在學習中形成、強化、削弱、重組和修剪；同時透過可替換的感知編碼器、知識表示、記憶、預測與評估模組，逐步朝向能從原始多模態資料中自主形成概念、累積知識、聯想、預測和修正的人工認知系統發展。

## 2. 給任何 AI 開發助手的第一段指示

請先閱讀本檔案，再讀 `docs/FEATURE_VERIFICATION_CATALOG.md`（唯一功能進度表；每個功能做什麼、為什麼做、測什麼，以及完整測試操作手冊連結）和 `docs/FEATURE_VERIFICATION_STANDARD.md`（後續所有 AI 任務的強制規則）。README 只提供入口連結，不是進度來源；之後再依序閱讀：

1. `AGENTS.md` — 所有 AI／貢獻者必須遵守的規則。
2. `PROJECT_LEDGER.md` — 即時狀態、active task、commit 與測試紀錄。
3. `01_PROJECT_STATUS.md` — 專案實作成熟度。
4. `02_VISION_REQUIREMENTS.md` — 長期需求。
5. `03_SYSTEM_ARCHITECTURE.md` — 系統架構。
6. `04_LEARNING_AND_TRAINING.md` — 學習與訓練機制。
7. `05_DATA_MODEL_AND_INTERFACES.md` — 資料模型與接口。
8. `06_ROADMAP_AND_ACCEPTANCE.md` — 開發里程碑與驗收。
9. `07_TESTING_AND_METRICS.md` — 測試與指標。
10. `08_AI_DEVELOPMENT_GUIDE.md` — AI 協作指南。
11. `09_ARCHITECTURE_DECISIONS.md` — 已接受架構決策。
12. `13_DEVELOPMENT_WORKFLOW.md` — 任務開發流程。
13. `14_CHANGE_CONTROL_AND_AGENT_SAFETY.md` — 變更風險與安全規則。
14. `15_GIT_BRANCH_RELEASE_AND_RECOVERY.md` — Git、發布、備份與恢復。
15. `16_AI_HANDOFF_AND_TASK_TEMPLATES.md` — 跨 AI 交接與模板。
16. `17_REPOSITORY_GOVERNANCE.md` — Repository 與 CI 治理。
17. `12_FINAL_TARGET_STATE.md` — 最終目標與驗收條件。
18. `19_MILESTONE_EXECUTION_SPEC.md` — M00–M17 階段詳細規格。
19. `20_EVALUATION_AND_GATE_POLICY.md` — 評估、Benchmark 與強制 Gate 證據政策。
20. `docs/PROTOTYPE_AND_CI_POLICY.md` — 測試原型、CI 和 CD 的建立時機與規則。
21. `docs/research/TECHNOLOGY_RADAR.md` — 非約束性的技術選項和研究引子。
22. `docs/REPOSITORY_BOOTSTRAP.md` — 本地 Git、遠端 GitHub、main 保護、備份和 CI 設定步驟。
23. `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` — 全系統模組化、插件邊界、運行時熱替換、狀態遷移與回滾的強制架構標準。
24. `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md` — AI 全權開發、Git 維護、規劃自主權及使用者回報規範。
25. `23_REQUIREMENTS_TRACEABILITY_MATRIX.md` — 最終需求至模組、測試、Gate 和證據的追蹤矩陣。
26. `docs/FEATURE_VERIFICATION_STANDARD.md` — 唯一進度來源、自足測試操作手冊、測試先行／TDD 強制標準。
27. `docs/FEATURE_VERIFICATION_CATALOG.md` — 全 Repository 唯一功能進度表；從每列直接進入該功能的完整手冊。
28. `templates/FEATURE_VERIFICATION_CARD.md` — 建立自足測試操作手冊的模板。
29. `docs/AI_INTERRUPTION_RECOVERY.md` — AI 無回應、超時、工具失敗和跨模型安全續接的強制流程。
30. `templates/WORKSTREAM_CHECKPOINT.md` — 每個 active task 的唯一持久化執行檢查點。

不要只讀本檔便直接大幅改動架構。若任務只涉及一個模組，可再讀該模組所屬文件。

## 3. 已確定的總體方向

| 項目 | 基線決定 |
|---|---|
| 核心語言 | Rust，使用 stable toolchain |
| 神經元模型 | 先以 LIF（Leaky Integrate-and-Fire）脈衝神經元作為可驗證基線；保留替換其他模型的能力 |
| 網絡結構 | 動態、有向、稀疏神經圖；支援興奮／抑制訊號 |
| 學習方式 | 無監督／自監督關聯學習 + STDP + 穩態調節 + 獎勵調節 + 重放；監督式回饋可選 |
| 記憶 | 工作記憶、情節記憶、語義記憶分層；神經連接與可追溯知識資料並存 |
| 感知目標 | 最終支援文字、圖片、聲音、影片及其他原始資料；編碼器可由外部模型或自研模型提供 |
| 自主性 | 逐步增加：先可測試、可回饋，再逐步提高自主探索與自我修正程度 |
| 主要開發環境 | Windows；架構不得限制 Windows / Linux 跨平台 |
| 長期規模 | 以數千萬神經元級別作為研究與擴展目標，不視為初期性能承諾 |
| 外部模型 | 不綁定任何 AI 廠商、模型名稱、雲端 API 或單一 embedding 格式 |

## 4. 最重要的設計原則

- **核心與模型供應商分離：**任何外部模型都只能透過 adapter 接口接入；不得把某家模型的 SDK、提示格式或專有資料結構滲入核心。
- **全系統可替換與熱重配：**功能模組透過版本化契約連接；配置、算法、網絡實例、資料版本和後端應盡可能在不中止 host 的情況下切換，並具備準備、驗證、原子啟用、排空和回滾流程。具體規則以 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` 為準。
- **原始資料可追溯：**每個抽取出的主張、概念及關係都應可追溯來源、時間、處理方法與不確定性。
- **神經關聯不等於事實：**共同激活、STDP 或權重增加只能表示計算關聯，不能單獨證明語義、真實性或因果性。
- **稀疏運算優先：**只處理當前活動前沿及其相關連接，不在每個時間步掃描整個網絡。
- **結構可塑但受控：**神經元與突觸可以生長，但必須受記憶體預算、連接上限、穩態與修剪規則控制。
- **可重現、可測試、可恢復：**固定種子、版本化格式、快照、事件日誌、基準測試與回歸測試不可缺少。
- **先正確再優化：**先建立可理解的 CPU 參考實作，再做 SIMD、多執行緒、GPU 或分區擴展。
- **不是人腦複製品：**本專案採用受生物神經科學啟發的工程模型，不宣稱完整複製人腦或已實現人類級智能。

## 5. 目標結果（不可在實作中遺失）

最終系統應能：

1. 從持續輸入的原始資料或經編碼資料中學習，而不是每次都重新訓練整個系統。
2. 將新資訊與已有概念、事件、規則及關係建立可更新的關聯。
3. 在有需求時分配新的神經元／神經元群組；可重用舊表示，不為每個詞或資料項目盲目新增神經元。
4. 自動建立、強化、削弱、重組和修剪突觸連接。
5. 在刺激到來時稀疏地激活相關神經元群組，而不是全網無差別激活。
6. 透過預測誤差、外部回饋、重複經驗與記憶重放改善連接和表示。
7. 保留舊知識，能處理新舊知識衝突，並能追溯來源與不確定性。
8. 對未直接見過的問題進行有限的組合泛化、聯想與預測，並顯示依據和信心，而不是把猜測偽裝成事實。
9. 可接入不同供應商、不同本地模型、不同模態編碼器，甚至未來完全自研的感知模型。
10. 可長期運行、儲存、載入、檢查和擴展。

## 6. 重要現實限制

一個尚未訓練的脈衝神經網絡，不會因為把文字或圖像轉成隨機脈衝，就自動理解人類語義。初期必須使用可替換的編碼器或明確的輸入特徵，讓核心先學習可測的關聯、記憶和預測；之後再逐步研究自監督原始感知編碼。這不是放棄自主學習，而是把「資料表示」與「神經結構學習」分成可獨立驗證、又能互相演進的模組。

## 7. 文件衝突優先順序

若文件或模型建議互相矛盾，按以下順序處理：

1. 使用者明確提出的最終目標、保留事項及最新授權。
2. GOV-AUTONOMY-001、GOV-EXC-001 和 22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md 所定義的 AI 自主執行權限與邊界。
3. 02_VISION_REQUIREMENTS.md、12_FINAL_TARGET_STATE.md 及 23_REQUIREMENTS_TRACEABILITY_MATRIX.md 的最終成果要求。
4. 已接受 ADR 和經證據更新的模組／里程碑規格。
5. AI Technical Lead 在不改變最終目標前提下提出的最佳技術方案。
6. 尚未接受的臨時建議。

重大變更必須先更新決策記錄和相關文件，不可只在程式碼中悄悄改變設計。

## 8. 最終目標查閱

若需要判斷某個功能是否符合專案終點，閱讀 `12_FINAL_TARGET_STATE.md`。該文件定義最終行為、模組狀態、模型可替換要求和最終驗收清單。

## 9. 里程碑不可跳階規則（強制）

M00–M17 是目前的規劃索引，不是不可調整的線性合同。AI Technical Lead 依最終目標和真實依賴決定開發順序；互不依賴的工作可以隔離並行。每項能力先凍結 brief、測試和門檻；通過技術測試只代表 `VERIFIED`，還必須由 AI Verifier 獨立核驗，並由 AI Gate Manager 記錄 `ACCEPTED` 才可解鎖依賴它的工作。依 GOV-AUTONOMY-001，無需 Owner 逐次手動簽核。不得降低門檻、刪除最終需求或把未完成能力宣稱為完成。詳細規格以 `19_MILESTONE_EXECUTION_SPEC.md`、`20_EVALUATION_AND_GATE_POLICY.md`、`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md` 為準。

## 10. 單檔跨模型上下文

若使用的 AI 工具不方便載入整個文件包，先提供 `MODEL_PORTABLE_CONTEXT.md`。該文件包含專案目標、目前狀態、已接受決策、關鍵原則、學習循環和通用開發流程；完整規格仍以本資料夾其他文件為準。


## 11. 跨 AI 開發保護流程（強制）

任何 AI 開始改程式前，必須讀 `PROJECT_LEDGER.md` 和 `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`，檢查真實 Git／workstream 狀態，按照 `13_DEVELOPMENT_WORKFLOW.md` 建立任務，並遵守 TDD、Catalog 唯一進度來源和自足測試操作手冊規則。AI 只能在任務允許範圍內的隔離分支/worktree 修改；不得直接修改主分支或覆蓋未提交內容。互不依賴的任務可由多個 AI 在獨立分支並行。

`14_CHANGE_CONTROL_AND_AGENT_SAFETY.md` 定義 R0–R3 風險級別和禁止操作。R2 架構／API／schema／算法變更必須先提出 Change Proposal／ADR，並依 GOV-AUTONOMY-001 由 AI 自主決策、留下證據及獨立驗證；只有 GOV-AUTONOMY-001 保留的 R3／高影響操作才需 Owner 對具體操作授權。`15_GIT_BRANCH_RELEASE_AND_RECOVERY.md` 定義審查、備份與回滾流程。跨模型交接使用 `16_AI_HANDOFF_AND_TASK_TEMPLATES.md`；實際 repository 設定與 Git 日常維護由 AI 檢查和管理；只有設定變更觸及 Owner 保留事項時才請求逐項授權。`18_OWNER_SETUP_CHECKLIST.md` 定義 Owner 保留事項及報告責任。

這些流程是為了降低 AI 誤改風險，不能保證任何工具絕對不會出錯。AI 負責日常 Git 操作、完整 diff 稽核、PR 合併、備份和 Gate；使用者不負責常規 code review 或 merge approval。平台分支保護是否啟用以 GitHub 實際狀態為準，並遵守 Owner 已批准的 GOV-EXC-001。


## 12. 技術探索與原型政策

`docs/research/TECHNOLOGY_RADAR.md` 只提供候選技術、算法和研究方向，不是採用清單或依賴要求。任何候選方案要進入正式架構，必須有當前 milestone 允許的任務、證據、必要 ADR、授權／安全檢查和獨立驗證；R2 常規架構選擇依 GOV-AUTONOMY-001 由 AI 自主決策，保留的高影響事項才需 Owner 授權。`docs/PROTOTYPE_AND_CI_POLICY.md` 是測試、原型、CI/CD 的正式政策：M00 運行文件 CI 和自動化 main Bundle 備份／恢復；M01 加入 Rust CI；功能測試隨其能力任務建立；部署 CD 延後到正式 release 候選階段。
