# NeuralCore 功能驗收總表（唯一進度來源）

> 更新日期：2026-12-20  
> **本文件是全 Repository 唯一可以維護「每項功能目前狀態」的進度表。**  
> README、PROJECT_LEDGER、01_PROJECT_STATUS、Roadmap、Task Brief、PR 描述和交付報告只能連結或引用本表，不得複製另一份功能狀態表。

## 1. 如何使用這份表

只需要在下方找到想了解的功能，閱讀該列，再點擊「完整測試操作手冊」。操作手冊本身包含完整前置條件、工具版本、Repository／分支、起始目錄、逐步命令、每個測試的目的、預期輸出、exit code 和失敗時應提供的資訊；**不要求你先到其他文件尋找前置條件或補充命令**。

狀態只描述功能，不等於某次測試的結果：

| 狀態 | 意思 |
|---|---|
| ✅ 已接受 | 程式已合併 main，必要測試通過，獨立 Verifier 與 Gate 均接受。 |
| 🧪 技術驗證通過 | 必要技術驗證已通過，但獨立 Gate 尚未完成。 |
| 🔄 進行中 | 正在實作或補齊驗收；部分測試可以 PASS，但功能未接受。 |
| ❌ 失敗／阻塞 | 目前有尚未解決的必要失敗或阻塞，必須指出證據。 |
| 🟡 已準備 | 規格、測試案例和門檻已凍結，尚未開始正式實作。 |
| ⏳ 尚未開始 | 只有路線圖規劃，尚未達到可實作準備狀態。 |

測試結果另外記錄為 PASS、FAIL、NOT RUN、BLOCKED 或 N/A。**不得把測試通過直接寫成整項功能已接受。**

## 2. 功能進度與驗收總表

| 功能 | 狀態 | 為什麼需要 | 已交付／目前狀況 | 自動測試在防什麼錯 | 完整測試操作手冊 | 證據與尚未完成事項 |
|---|---|---|---|---|---|---|
| 專案規格與 AI 開發治理（M00） | ✅ | 讓不同 AI 按同一套流程開發、驗證和交接，避免覆蓋工作或把未驗證功能說成完成。 | 已建立需求、架構、權限、分支／PR／Gate、備份與恢復規則；這是治理能力，不是神經演算法。 | 文件驗證會檢查必需文件、需求 ID、里程碑順序、內部連結，以及「唯一進度表／獨立操作手冊」規則，避免文件再次分裂或失效。 | [M00 文件規則驗證操作手冊](verification/M00-documentation-governance.md) | M00 Gate Review：docs/gates/M00_GATE_REVIEW_2026-12-20.md。 |
| Rust 工程底座與 CLI（M01） | ✅ | 先建立可靠工程底座，後續程式才能使用固定工具鏈編譯、測試並在 Windows／Linux 執行。 | Rust 1.100.1、Edition 2024、workspace、public library、設定驗證、錯誤型別、health CLI 和雙平台 CI。 | 9 項測試涵蓋 CLI、公開 library API 和設定驗證，確認正常 health、未知命令、非法名稱與設定都按契約處理；workspace 檢查防止格式、編譯、lint 和整合回歸問題。 | [M01 工程底座與 CLI 操作手冊](verification/M01-engineering-cli.md) | PR #7；M01 Gate Review；main Rust CI。 |
| LIF 單一神經元模型（M02） | ✅ | 驗證最基本的神經元行為：累積輸入、膜電位變化、達到閾值後發放，並正確處理 reset 和不應期。 | f64 精確指數積分、明確物理單位、threshold、reset、refractory 和部分時間步處理。 | 參考值、邊界和錯誤交易性測試會抓出公式、時間步、不應期、非有限數值及 overflow 錯誤。 | [M02 LIF 神經元操作手冊](verification/M02-lif-neuron.md) | PR #9；M02 Gate Review；LIF reference vectors。 |
| 可替換神經元介面與批次執行（M02） | ✅ | 讓未來能替換 LIF 模型，不必重寫整個引擎；批次失敗時也要知道失敗位置和已完成進度。 | NeuronModel trait、generic runner、trait object、結果排序、錯誤索引及部分進度保留。 | 6 項 integration tests 驗證非 LIF 實作、trait object、單步／批次一致、失敗進度、重複確定性和 reset。 | [M02 模型介面與 Batch Runner 操作手冊](verification/M02-model-batch.md) | tests/neuron.rs；主線 Rust CI；M02 Gate Review。 |
| Generation-safe 神經元／突觸 ID（M03） | ✅ | 刪除節點後可能重用相同 slot；舊 ID 必須失效，不能誤指向新節點或新突觸。 | Slot + generation handle、slot reuse、stale handle rejection 和 generation overflow 保護。 | 測試刪除後重用 slot，確認新舊 ID 不相等且舊 ID 被拒絕。 | [M03 ID 生命週期操作手冊](verification/M03-generation-safe-ids.md) | tests/sparse_graph.rs；M03 Gate Review。 |
| 稀疏有向圖與突觸生命週期（M03） | ✅ | 只保存真正存在的神經連接；還要能控制方向、權重、興奮／抑制和刪除行為。 | Sparse adjacency、唯一有向邊、反向／自連接、突觸查詢／更新／刪除和參數驗證。 | 測試防止重複邊、非法權重／延遲、錯誤方向、突觸更新改變 ID 或圖狀態被非法輸入污染。 | [M03 稀疏圖與事件排程操作手冊](verification/M03-sparse-graph-scheduler.md) | PR #11；M03 reference vectors；M03 Gate Review。 |
| 確定性延遲事件排程（M03） | ✅ | 神經元發出訊號後，接收端必須在指定延遲到達；同時到達的事件必須有固定順序，刪除連接後不能再收到舊事件。 | Due-step scheduler、transactional fan-out、穩定排序、queued-event snapshot，以及刪除神經元／突觸時取消相關事件。 | 測試防止事件提早或遺失、fan-in 次序漂移、重複 spike、倒序 drain 和已刪除實體仍留下 pending events。 | [M03 稀疏圖與事件排程操作手冊](verification/M03-sparse-graph-scheduler.md) | PR #11；12 項 sparse graph integration tests；M03 Gate Review。 |
| 選擇性稀疏激活／競爭抑制（M04-001） | 🔄 | M03 能傳遞訊號，但還需要決定哪些候選神經元真正激活，避免每輪無差別遍歷整張網絡。 | PR #14 有 active frontier、Top-K／threshold、InputGate、資源預算、trace、continuation、品質指標、Demo 和 benchmark；尚未合併／接受。 | 15 項 integration tests 覆蓋活動路徑、排序、抑制、Gate、預算、前置條件、續跑、確定性和品質指標；每個案例的目的列於操作手冊。 | [M04 選擇性激活操作手冊（PR #14 分支）](verification/M04-selective-activation.md) | PR #14 head bc35bc520d6d557d8766e40c57966a854817024e；Rust CI #50616938288、Docs CI #50616938272 在該 head 的 Windows／Ubuntu 通過。PR／Verifier／最終 Gate 尚未接受；trace 完整性及 benchmark 環境資訊仍有驗收缺口。 |
| 狀態持久化、快照、恢復與遷移（M05） | ⏳ | 程式重啟後仍要保存狀態，並能可靠恢復或遷移舊格式。 | 尚未開始正式規格與實作。 | 尚無可接受的正式測試案例；未來至少需要 round-trip、損壞檔案、中斷寫入、版本遷移和 rollback。 | 尚無可執行手冊；功能準備前不得虛構測試命令。 | 未有 accepted task brief／ADR／reference vectors／Gate。 |
| STDP／Hebbian 可塑性與結構成長／修剪（M06／M07） | ⏳ | 讓突觸能依活動時序調整，同時限制網絡無界成長。 | 尚未實作。 | 尚無接受測試；正式任務需先凍結權重更新方向、trace、上下界、增邊／修剪和資源預算案例。 | 尚無可執行手冊。 | 未開始。 |
| 知識／來源、概念、回憶、預測與重放（M08–M12） | ⏳ | 讓訊號網絡逐步具備可追溯知識、聯想、記憶和預測能力。 | 尚未實作；各項能力未來必須拆成獨立功能列，不能把一整組目標合併宣稱完成。 | 尚無接受測試；每項能力都要獨立凍結資料、holdout、baseline、指標和副作用門檻。 | 尚無可執行手冊。 | 長期規劃。 |
| 多模態、自監督表示與受控自主（M14–M17） | ⏳ | 逐步支援文字、影像、聲音等輸入，並以可測試方式提升自主探索能力。 | 尚未實作。 | 尚無接受測試；未來需分模態、資料切分和控制組驗證，不得只用示範輸出宣稱有效。 | 尚無可執行手冊。 | 長期規劃。 |
| Runtime registry 與 live hot-swap | ⏳ | 允許模組在系統執行期間安全替換，不讓版本不相容破壞現有狀態。 | 目前只有架構規格；registry、migration、drain、atomic activation 和 rollback runtime 尚未實作。 | 尚無 runtime 驗收測試；架構文件或 trait 本身不等於 live hot-swap。 | 尚無可執行手冊。 | 只有架構要求，沒有已接受實作。 |

## 3. 唯一來源的維護規則

1. **功能名稱、功能狀態、已交付內容和證據只在本表維護。** 新增或改變功能狀態時，只能有一份正式列項。
2. README 只能放本表連結；不得再建立 README 功能表、第二份功能狀態表或完整手動測試清單。
3. PROJECT_LEDGER、01_PROJECT_STATUS、Roadmap、Portable Context、Task Brief、PR 和 Implementation Report 可以記錄工程決策、依賴、commit、CI、Gate 和交接資訊，但不得複製本表的逐功能狀態矩陣。
4. 每個已實作或正在實作的功能列都必須連到一份自足的測試操作手冊；同一份手冊可被多個高度相關功能列共用，但不得把完整手順散落到 README、總表、Build Guide 或聊天紀錄。
5. 手冊必須包含所有前置條件、工具版本、Repository／branch／commit、起始目錄、完整命令、每個測試的目的、預期輸出、exit code、失敗回報方式。不得要求 Owner 到其他文件尋找「先做什麼」。
6. 沒有實作的功能寫清楚「沒有可執行測試／手冊」，不得提供猜測的命令。
7. 一項功能若太複雜，增加獨立手冊並把連結放在本表；不要把文字硬塞到表格，也不要為了表格短而刪除必要解釋。
8. 每次任務完成後，AI 必須檢查本表與受影響手冊；若功能狀態沒變，不要無意義改表。任何其他文件如需提到進度，只能連結本表。

## 4. 規範與模板

- 強制規範：[FEATURE_VERIFICATION_STANDARD.md](FEATURE_VERIFICATION_STANDARD.md)
- 新功能測試操作手冊模板：[FEATURE_VERIFICATION_CARD.md](../templates/FEATURE_VERIFICATION_CARD.md)

本表狀態的最新性需以 live main 為準；每次 AI 任務開始都必須重新檢查 GitHub branch、PR、commit 和 CI，不得相信本文件中的歷史快照會自動更新。
