# 架構決策記錄（ADR）

本文件記錄已接受或暫定的架構選擇。未來可以更改，但必須附理由、影響、遷移方式和驗證結果。

## ADR-001：Rust 作為核心語言

**狀態：Accepted**  
**決策：**核心以 Rust stable 開發。  
**理由：**適合建立高效能、長時間運行的計算核心；ownership／借用檢查有助減少記憶體錯誤；不需要 GC。  
**限制：**不代表所有程式都必須 Rust。研究腳本、資料分析和 adapter 可使用其他語言。  
**參考：**Rust Book 的 ownership 說明指出，記憶體管理規則由編譯器檢查，且不會帶來執行時 GC 成本（參見 `11_REFERENCES.md`）。

## ADR-002：以脈衝神經元為起點

**狀態：Accepted with revision path**  
**決策：**第一個模型使用 LIF。將神經元模型封裝成可替換策略。  
**理由：**可清楚測試膜電位、漏電、閾值、spike 和不應期；方便研究時間依賴可塑性。  
**限制：**LIF 是簡化模型，不能代表完整生物神經元；不預先承諾它在所有任務上最佳。

## ADR-003：動態稀疏圖，而非固定全連接網絡

**狀態：Accepted**  
**決策：**使用有向稀疏圖，活動前沿驅動計算；結構變更批次提交。  
**理由：**符合只激活相關神經元、控制資源和動態連接的目標。  
**限制：**要額外處理圖索引、刪除、ID generation、同步與碎片化。

## ADR-004：知識層與神經層分離並互相映射

**狀態：Accepted**  
**決策：**顯式保存概念、主張、來源和上下文；神經圖保存可塑性活動關聯。  
**理由：**神經共同激活不能單獨判斷真實性、因果或語義。分層可追溯、可修正，也可讓不同 encoder 共用知識層。  
**限制：**映射本身需版本化；不可讓知識層變成固定不可學習的唯一表示。

## ADR-005：外部模型採插件接口

**狀態：Accepted**  
**決策：**任何外部 AI 模型只能透過 encoder／proposal／verifier／alignment 等 adapter 接入。  
**理由：**支援本地模型、不同供應商和未來自研模型，避免 API lock-in。  
**限制：**不同模型的表示空間不一定相容；替換模型需要 alignment 或遷移測試。

## ADR-006：先可重現 CPU，再優化並行與硬體

**狀態：Accepted**  
**決策：**先完成單執行緒 CPU 參考版，再加入多執行緒、SIMD、GPU 或分區。  
**理由：**先分離算法正確性與並行數值差異；以 benchmark 驅動優化。  
**限制：**早期性能可能不高，但可作為正確性基準。

## ADR-007：自主性採漸進式提升

**狀態：Accepted**  
**決策：**先有監督和可測回饋，再增加自監督、受限探索和自主評估。  
**理由：**避免系統以自身錯誤輸出自我強化，形成錯誤回饋循環。  
**限制：**高自主性是研究目標，必須有不確定性、權限與回滾機制。

## ADR-008：原始多模態學習為最終方向，不是 V0.1 範圍

**狀態：Accepted**  
**決策：**架構從一開始支援 raw multimodal payload 和 encoder adapter；先使用可替換的特徵編碼器驗證神經學習，再研究自監督原始感知。  
**理由：**未訓練 SNN 不會自動理解任意原始文字／圖像／聲音；必須分別驗證感知表示和神經結構學習。  
**限制：**原始多模態 encoder 的能力、訓練成本和泛化效果需要獨立研究。

## ADR-009：數千萬神經元是擴展目標，不是目前承諾

**狀態：Accepted**  
**決策：**資料結構、ID、稀疏運算和模組邊界不阻止大型規模；但規模目標以實際 benchmark 分階段驗證。  
**理由：**未有硬體和網絡稀疏度數據前，無法可靠估算記憶體與吞吐量。  
**限制：**達到指定神經元數不代表達到智能或學習效果。

## ADR-010：不把大型語言模型等同神經核心

**狀態：Accepted**  
**決策：**LLM 可以是可選 encoder、抽取器、教師或評估器，但 NeuralCore 的神經圖、學習狀態和記憶必須獨立保存與運行。  
**理由：**使用者最終目標是自主改變內部神經連接的系統，而不是只包裝一個現成模型。  
**限制：**外部模型在初期可大幅提高語義輸入品質；完全自主感知是長期研究事項。


## ADR-011：全系統模組化、可替換與運行時熱重配

**狀態：Accepted**

**決策：**採用 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` 作為全專案強制架構標準。各主要能力以版本化 contracts/ports 隔離；呼叫方依賴能力而非具體實作。Runtime host 負責 module registry、manifest/capability negotiation、configuration generation、instance lifecycle、atomic activation、drain、audit 和 rollback。網絡、算法、encoder、資料集、記憶／檢索、持久化及其他後端均按契約獨立替換。H0–H2 替換以不重啟 host 為目標；不相容 host/runtime/ABI 升級屬 H3，可採受控重啟或 rolling replacement。

**技術約束：**
- 穩定的 domain ID、contract、schema、event、representation-space 和 runtime-generation 版本彼此獨立。
- 狀態與算法實作分離；資料和網絡使用不可變 revision，先準備、遷移、驗證，再原子切換。
- 不把 Rust 原生 ABI 視為跨獨立編譯動態模組的穩定插件 ABI；優先研究 WASM/隔離 worker；只有性能證據足夠時才考慮受限穩定 C ABI。
- 熱路徑的抽象／dispatch 成本必須實測；允許把動態選擇放在 module/batch 邊界，避免每個 neuron/synapse 操作都付出不必要的成本。
- 每種宣稱可替換或熱替換的能力，都必須有獨立實作、共通 conformance tests、狀態遷移、原子切換、故障注入及回滾證據。

**理由：**專案需要能在不重寫呼叫端的前提下替換模型、算法、網絡和資料來源；長期運行的認知核心亦必須可升級、可回退、避免供應商鎖定。僅有 trait/adapter 定義不能保證狀態一致、運行中替換或安全卸載，因此必須規範完整 lifecycle。

**限制與分階段方式：**此決策先凍結介面和驗收標準，不表示 M00 已實現熱替換。M01 只建立 Rust workspace／品質基線與基本邊界；registry、插件載入、state migration 和真正熱切換按 M02–M17 對應任務逐步交付。任何具體 WASM runtime、IPC、資料庫或 crate 選型都需在適用 milestone 以基準測試和安全分析決定。

## ADR-012：AI 全權負責日常 Git／整合，規劃以最終成果和依賴為準

**狀態：Accepted under GOV-AUTONOMY-001**

**決策：**AI 負責所有例行 Git/GitHub 操作、開發、測試、備份／恢復、PR、exact-head CI、獨立驗證、合併和 Gate。Owner 不需審查 source diff、不需執行 Git 命令、不需批准常規 merge 或 Gate。AI Technical Lead 可在保留全部最終需求的條件下重排、拆分、合併或並行規劃；真實依賴和 Gate 而非階段編號決定解鎖。

**使用者回報：**進度、已實現功能、測試內容／方法／環境／實際結果、證據、必要的手動驗證步驟和風險。

**限制：**不允許 AI 直接寫 main；整合需 task branch → PR → exact-head CI → independent AI Verifier → AI Integrator merge。改變最終目標、公開／權限／憑證／billing、法律授權、不可逆資料或共享歷史破壞及外部副作用仍為 Owner 保留事項。詳細規範見 `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`。


## ADR-013：M01 最小 Rust workspace 與凍結工具鏈

**狀態：Accepted for M01**

**決策：**使用 Rust 1.100.1 stable、Edition 2024、單 root package/workspace、library + CLI；Windows 2025 MSVC 與 Ubuntu 24.04 Linux 雙平台 CI；M01 不引入第三方 Rust dependency，並以 `#![forbid(unsafe_code)]` 禁止 unsafe。

**理由：**先建立可重現、可測試、跨平台的最小工程基線，避免在神經計算行為尚未存在時建立空 crate 或過早引入 plugin/runtime abstraction。

**完整記錄：**`docs/decisions/ADR-013-minimal-rust-workspace-layout.md`。

## ADR-014：LIF 精確指數積分與離散 spike/refractory 語義

**狀態：Accepted for M02-001**

**決策：**使用 f64 與明確單位（ms、mV、nA、MΩ），對每個 piecewise-constant current interval 使用 exact exponential solution；threshold 在 step endpoint 評估，spike timestamp 量化至 step endpoint；refractory 使用 absolute deadline，跨越 deadline 的 step 只積分 active remainder；錯誤 step 必須 transactional。

**理由：**為 M02 提供解析可驗證的膜電位參考向量、確定性的事件時間和清楚的錯誤／狀態邊界。

**完整記錄：**`docs/decisions/ADR-014-lif-discrete-time-semantics.md`；測試向量見 `docs/benchmarks/M02-001-lif-reference-vectors.md`。


## ADR-015：M03 稀疏圖、generation-safe ID 與確定性事件語義

**狀態：Accepted for M03-001；實作尚未開始**

**決策：**使用帶 slot/generation 的 NeuronId／SynapseId、有向 sparse adjacency、每個 ordered pair 唯一突觸、允許 self-edge、非負 nA weight 加獨立 excitatory/inhibitory polarity、正整數 step delay、單步遞增事件佇列，以及固定 target/source/synapse/event ID tie-break。刪除節點／突觸時取消相關 pending events；fan-out 排程具 transactionality。

**理由：**在不依賴具體 NeuronModel 的前提下，提供可重現的圖生命週期和 spike event delivery，並避免浮點時間排序歧義。

**完整記錄：**docs/decisions/ADR-015-sparse-graph-and-event-semantics.md；測試向量見 docs/benchmarks/M03-001-sparse-graph-reference-vectors.md。
