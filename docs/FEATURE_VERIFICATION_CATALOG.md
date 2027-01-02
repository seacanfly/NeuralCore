# NeuralCore 功能驗收總表（唯一進度來源）

> 更新日期：2026-12-25  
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
| 選擇性稀疏激活／競爭抑制（M04-001） | ✅ | M03 的事件傳遞之上，決定哪些事件觸及的神經元真正激活，並控制競爭、抑制與資源預算。 | 已實作 deterministic active frontier、Top-K／threshold、immutable RegionAssignments、InputGate、全局／區域／深度／事件預算、可稽核 trace、continuation/resume、Recall@K／False Activation Rate、Demo 和 benchmark。 | 21 項 integration tests；包含 100 次確定性重複、圖拓撲／SynapseId 不變、續跑等價、圖修改拒絕、突觸更新／刪除拒絕、未來區域分配變更拒絕及失敗操作安全。 | [M04 選擇性激活操作手冊](verification/M04-selective-activation.md) | M04 Gate ACCEPTED：`docs/gates/M04_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md`；Verifier PASS：`docs/gates/M04_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-21.md`。PR #44 exact-head Rust CI #50642924727、Docs CI #50642924793 在 Windows／Ubuntu PASS；21/21 tests、Demo、Benchmark 均 PASS。Benchmark 10× isolated-noise 下 visited=100、edges/events=99；activation median Ubuntu 214→211 μs、Windows 286→301 μs。CP-001／002／003 完成，v1.0 vectors 不變，v1.1 frozen。合併追蹤：PR #45。 |
| 狀態持久化、快照、恢復與遷移（M05） | ✅ | 重啟後保存並恢復神經網絡狀態，支援損壞檢測、原子提交和明確版本遷移。 | M05-001 SnapshotCodec v1、M05-002 atomic two-slot durable store、M05-003 snapshot schema v1→v2 migration、M05-004 in-memory module-state migration foundation 全部已合併 main 並通過各自 Implementation Gate。 | M05-001 golden/round-trip；M05-002 crash/failpoint、雙槽恢復與 100-fixture continuation；M05-003 MIG-001..023、100 fixed-seed restore/continue；M05-004 RSM-001..025（26 tests）與 1KiB/64KiB/1MiB × 0/1/4/8-step benchmark。 | [M05-001 Snapshot 操作手冊](verification/M05-001-versioned-snapshot.md); [M05-002 Two-Slot Store 操作手冊](verification/M05-002-atomic-two-slot-store.md); [M05-003 Migration 驗證手冊](operations/M05-003-schema-migration-verification.md); [M05-004 Module-State Migration 驗證手冊](verification/M05-004-runtime-state-migration.md) | M05 Aggregate Verifier PASS WITH EXECUTION-INDEPENDENCE LIMITATION；M05 Aggregate Gate ACCEPTED：docs/gates/M05_AGGREGATE_GATE_REVIEW_2026-12-23.md。M05-004 PR #61 merged at b02eee08a83837b05a284e48dd337e01cd3fe708；post-merge Rust #51132366042、Docs #51132366337、Backup #51132366210 all PASS. Backup artifact 17577114148 verified and clean-restored; restored docs validation PASS. M05 accepted scope excludes live hot-swap; FR-017 runtime activation remains M13/M14. |
| STDP 時序依賴突觸可塑性（M06-001） | ✅ | 讓突觸權重能依突觸前後神經元的發放時序調整，而不是只永久保留初始化權重。 | Deterministic pair-based StdpConfig／StdpEngine、指數 pre/post trace、原子批次 weight update、graph-instance binding、schema-v2 trace snapshot/restore、enable/disable 已合併 main（PR #63，327d6e2）。 | tests/stdp.rs 28 個 STDP 測試，STDP-001..022 全部具名 mapping；PR exact-head Rust #51167370179、Docs #51167370359 均 Ubuntu／Windows PASS；post-merge Docs #51326148578 PASS，Backup #51326148507 PASS；post-merge Rust #51326148705 Ubuntu／Windows PASS。 | [M06-001 STDP 驗證手冊](verification/M06-001-stdp.md) | tasks/M06-001-stdp-trace-engine.md；workstreams/M06-001.md；PR #63 merged at 327d6e275e76b714b71babdeb57d242da101ca01。M06-001..003 均 COMPLETE / ACCEPTED / MERGED；FR-005 fixed-topology scope 已 ACCEPTED。Structural growth/pruning 屬 FR-006／M07。 |
| Hebbian 關聯式權重學習（M06-002） | ✅ | 讓經常共同活動的神經單元能建立可測的關聯，提供與 STDP 不同的學習機制。 | Planning Gate／Implementation Gate ACCEPTED；PR #64 planning 與 PR #65 implementation 已合併，main merge 7bc80723。HebbianConfig／HebbianEngine、binary Oja update、atomic graph batch、graph binding／step guards、typed reports 已實作。 | HB-001..015：15/15 pass on Ubuntu 24.04 and Windows 2025；workspace/Clippy/fmt pass；九組 fixture hash、byte length、event counts、topology/final-state digest pass，cross-platform final-state SHA-256 identical；post-merge Rust #51342672717、Docs #51342672589、Backup #51342672549 all PASS. | [M06-002 Hebbian 驗證手冊](verification/M06-002-hebbian.md)；[Benchmark results](benchmarks/M06-002-hebbian-results-2026-12-23.md) | tasks/M06-002-hebbian-association.md；workstreams/M06-002.md；PR #65 merged at 7bc80723。Implementation Verifier PASS WITH DISCLOSED SAME-MODEL LIMITATION；Implementation Gate ACCEPTED；M06-002 COMPLETE. FR-005 fixed-topology plasticity is ACCEPTED after M06-003; structural growth/pruning remains separately tracked as FR-006 / M07. |
| Activity homeostasis、rule composition 與 bounded learning event log（M06-003） | ✅ | 在固定拓撲中限制長期過度／不足激活，明確組合 STDP 與 Hebbian，並可追溯每次權重變化。 | Homeostasis engine、bounded FIFO event log、四種 PlasticityCoordinator mode、STDP→Hebbian→Homeostasis sparse weight overlay、engine/coordinator snapshots、SnapshotCodec v3 與 v1→v2→v3 migration 已合併 main（PR #71，merge `a4dbae31ddf7d276bb9df95647b8b63a36be9e03`）。 | HC-001..039 PASS；MB-001..009 full matrix PASS on Ubuntu/Windows，五組 deterministic SHA-256（topology／fixture／weights／event log／final state）逐 fixture 一致；post-merge Rust CI #51596954605、Documentation CI #51596954513、Repository Backup #51596954584 均 PASS。Verifier／Implementation Gate ACCEPTED，明確披露 same-model／no-second-agent limitation。 | [M06-003 操作／驗證手冊](verification/M06-003-homeostasis-composition-audit.md)；[HC vectors](planning/M06-003-reference-vectors.md)；[benchmark spec](planning/M06-003-benchmark-spec.md)；[Full cross-platform benchmark results](benchmarks/M06-003-full-results-2026-12-24.md)；[Implementation verifier review](gates/M06-003_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-24.md)；[Implementation Gate review](gates/M06-003_IMPLEMENTATION_GATE_REVIEW_2026-12-24.md)。 | tasks/M06-003-homeostasis-composition-audit.md；workstreams/M06-003.md；[PR #71 merged](https://github.com/seacanfly/NeuralCore/pull/71)。Post-merge backup artifact 17773270655 independently SHA-256 checked, bundle-verified, clean-restored to exact merge commit, and restored docs validation PASS (79 required files; M00–M17 sequence and local Markdown links). Known scope limits: fixed topology only; no semantic/causal/biological-equivalence claims; no separate long-duration soak test. |
| 新突觸形成與連接生長（M07） | ⏳ | 讓網絡能在證據和資源預算允許時建立新連接，而不只調整既有突觸。 | 尚未開始 source implementation；M07-001 planning 已啟動。候選證據、去重、global/per-neuron/regional budget、原子結構批次與 SnapshotCodec v4 尚待 Planning Gate 凍結。 | 尚無 frozen tests；暫定 SP-001..SP-144 覆蓋單次共激活拒絕、重複證據、負控制、預算、原子性、持久化與 100k stress。 | [M07-001 Planning audit](verification/M07-001-planning-audit.md)；[First Planning Verifier review](gates/M07-001_PLANNING_VERIFIER_REVIEW_2026-12-24.md)；[Second Planning Verifier review — BLOCKED](gates/M07-001_SECOND_PLANNING_VERIFIER_REVIEW_2026-12-25.md)；[Third Planning Verifier review — BLOCKED](gates/M07-001_THIRD_PLANNING_VERIFIER_REVIEW_2026-12-25.md)；[Requirement traceability](planning/M07-001-requirement-traceability.md)；[Canonical fixtures](planning/M07-001-canonical-fixtures.md)；[Draft vectors](planning/M07-001-reference-vectors.md)；[Draft stress protocol and requirement traceability matrix](planning/M07-001-benchmark-spec.md) | Task Brief tasks/M07-001-structural-plasticity-planning.md；Proposed ADR-024（NOT ACCEPTED）；workstreams/M07-001.md；planning PR #73 DRAFT。No implementation authorization. |
| 突觸修剪與穩態容量調節（M07） | ⏳ | 避免突觸無限制成長，保持網絡可運行、可控且不被噪聲連接淹沒。 | 尚未開始 source implementation；M07-001 planning 正在定義多訊號保留評分、grace period、hysteresis、protected edges 與 deterministic tie-break。 | 尚無 frozen tests；暫定向量涵蓋 rare-but-useful retention、低價值連接修剪、pending-event cancellation 與 100k budget invariants。 | [M07-001 Planning audit](verification/M07-001-planning-audit.md)；[Planning Verifier review — BLOCKED](gates/M07-001_PLANNING_VERIFIER_REVIEW_2026-12-24.md)；[Draft vectors](planning/M07-001-reference-vectors.md) | Task Brief tasks/M07-001-structural-plasticity-planning.md；Proposed ADR-024（NOT ACCEPTED）；workstreams/M07-001.md；planning PR #73 DRAFT。No implementation authorization. |
| 知識輸入與來源追蹤（M08） | ⏳ | 讓外部資料、觀察和模型輸出能保留來源、時間、轉換方法及不確定性。 | 尚未實作；claim／evidence／provenance schema 和資料生命週期尚未凍結。 | 尚未凍結測試；未來需驗證來源關聯、版本、重複輸入、矛盾資料和來源缺失時的安全行為。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／reference vectors／Gate。 |
| 概念表示與神經元群組（M09） | ⏳ | 讓系統能重用概念表示、建立群組並表達新穎性或歧義，不把每個 token 永久綁定一個神經元。 | 尚未實作；概念 identity、群組映射、歧義和拆分／合併策略尚未凍結。 | 尚未凍結測試；未來需使用 holdout 概念、同義／多義輸入和概念重用控制組。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／reference vectors／Gate。 |
| 聯想與選擇性回憶（M10） | ⏳ | 讓部分線索可以找回相關記憶，並提供候選排序和可解釋的激活路徑。 | 尚未實作；候選生成、召回、排序、拒答和來源追蹤尚未凍結。 | 尚未凍結測試；未來需驗證 Recall@K、False Recall Rate、噪聲線索、歧義、holdout 和記憶干擾。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／reference vectors／Gate。 |
| 預測與回饋學習（M11） | ⏳ | 讓系統能產生可驗證預測，並用實際結果與預測差異調整狀態或權重。 | 尚未實作；預測目標、誤差、feedback、eligibility 和更新時序尚未凍結。 | 尚未凍結測試；未來需驗證基線比較、預測誤差、延遲回饋、資料洩漏、泛化和副作用。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／reference vectors／Gate。 |
| 持續學習與記憶重放／鞏固（M12） | ⏳ | 讓系統能在新資料到來時保留舊能力，並用重放處理遺忘和長期狀態漂移。 | 尚未實作；replay 選取、記憶預算、鞏固週期和抗遺忘目標尚未凍結。 | 尚未凍結測試；未來需驗證新舊任務 holdout、catastrophic forgetting、重複資料、記憶預算和重啟後一致性。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／reference vectors／Gate。 |
| 第一個端到端知識學習核心（M13） | ⏳ | 將輸入、知識來源、概念、學習、回憶、預測和持久化整合成可驗收閉環。 | 尚未實作；整體資料流、最小垂直場景和 release gate 尚未凍結。 | 尚未凍結端到端驗收；未來必須用完整任務、holdout、baseline、錯誤恢復和長期運行案例驗證。 | 尚無可執行手冊。 | 尚無正式 M13 Brief／ADR／vectors／Gate。 |
| 多模型與感知 Adapter 契約（M14） | ⏳ | 允許替換外部或本地模型，不把某一供應商 SDK、embedding 維度或私有 schema 綁死在核心。 | 尚未實作；版本化 adapter、表示遷移和相容性契約尚未凍結。 | 尚未凍結測試；未來需驗證模型替換、版本不相容、schema／維度變更、錯誤和 rollback。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／reference vectors／Gate。 |
| 多模態資料接入與表示（M14） | ⏳ | 讓文字、圖片、聲音、影片等資料能透過可替換編碼器接入核心並保留來源。 | 尚未實作；模態邊界、資料切分、對齊和來源保留尚未凍結。 | 尚未凍結測試；未來需分模態驗證資料完整性、alignment、缺失輸入、跨模態 holdout 和資料洩漏。 | 尚無可執行手冊。 | 尚無正式 Task Brief／ADR／vectors／Gate。 |
| 自監督表示與自主概念形成研究（M15） | ⏳ | 研究如何減少人工語義標籤依賴，同時確保表示品質可被客觀評估。 | 尚未實作；研究假設、資料基準和評價方式尚未凍結。 | 尚無接受測試；研究任務需預先定義 control、holdout、泛化指標和失敗判準。 | 尚無可執行手冊。 | 長期研究規劃。 |
| 大規模稀疏計算與效能擴展（M16） | ⏳ | 驗證在大型圖下的記憶體、吞吐量、分區和恢復成本，而不是只靠理論推斷規模。 | 尚未實作規模化方案；硬體、資料規模和性能門檻尚未凍結。 | 尚無接受 benchmark；需記錄 CPU／RAM／OS／Rust、fixture、峰值記憶體、吞吐量、品質和故障恢復。 | 尚無可執行手冊。 | 長期研究規劃。 |
| 主動資訊選擇與探索（M17） | ⏳ | 讓系統能依自身不確定性或資訊缺口選擇下一個可驗證輸入，而不是無限制自主行動。 | 尚未實作；探索效用、資源預算和外部動作邊界尚未凍結。 | 尚無接受測試；需驗證資訊收益、成本、重複探索、資源限制和停止條件。 | 尚無可執行手冊。 | 長期研究規劃。 |
| 受控自主決策與安全回滾（M17） | ⏳ | 讓自主行動能被限制、監測、解釋並在錯誤時安全停止或回滾。 | 尚未實作；權限模型、風險限制、人工保留事項和回滾契約尚未凍結。 | 尚無接受測試；需驗證權限拒絕、資源上限、狀態回滾、不可逆副作用防護和稽核紀錄。 | 尚無可執行手冊。 | 長期研究規劃。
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
