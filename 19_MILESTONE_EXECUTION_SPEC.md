# NeuralCore 階段執行規格（M00–M17）

> 文件版本：0.4.0  
> 本文件是 `06_ROADMAP_AND_ACCEPTANCE.md` 的詳細規格。所有 Gate 門檻必須在該階段開始前凍結。

## 如何閱讀每個階段

每個階段均有：**目的、前置條件、必須實現、明確不做、交付物、驗收測試、退出條件**。表格中的標準是最低門檻；該階段任務 Brief 可增加更嚴格門檻，不可未經批准降低門檻。

通用驗收：安全 Rust；所有可替換能力遵守 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` 的 contract/version/lifecycle 要求；變更符合凍結任務範圍；相關測試全通過；`cargo fmt`、`cargo check`、`cargo clippy -D warnings`、`cargo test` 適用時通過；文件和 API 同步；沒有未解決的高嚴重度問題；完成 Gate Review；AI Verifier PASS，AI Gate Manager ACCEPTED（依 GOV-AUTONOMY-001，無需 Owner 逐次簽核）。

---

## M00 / V0.0 — 規格凍結與工程治理準備

**目的：**所有 AI 對終點、開發順序、狀態與安全規則只有一種解讀。

**前置條件：**無，這是專案起點。

**必須完成：**
1. 凍結 `02_VISION_REQUIREMENTS.md`、`03_SYSTEM_ARCHITECTURE.md`、`09_ARCHITECTURE_DECISIONS.md` 的基線版本。
2. 把 M01–M17 目標和 Gate 寫成明確規格。
3. 建立 `AGENTS.md`、`PROJECT_LEDGER.md`、任務 Brief、Gate Review 和 AI handoff 流程。
4. 在實際 Git Repository 核實 main 的真實保護狀態、PR／CI 行為和備份位置；若 Owner 明確選擇不啟用平台保護，保存 Owner 決策例外與 AI 管理的 PR／CI／Verifier／Integrator 補償流程。
5. 建立需求 ID → 模組 → 測試 → Gate 的追蹤表。
6. 凍結全系統模組化與運行時熱切換標準，明確契約版本、狀態遷移、原子啟用、排空、回滾與 Rust 插件安全邊界。

**明確不做：**不寫神經模擬程式、不接模型 API、不做算法原型。

**交付物：**可讀取的文檔包、風險規則、空白任務／Gate 模板、實際 repository 安全狀態證據（若未啟用保護則附 Owner 決策例外及補償流程）、首個 M01 Brief。

**驗收標準：**
- [x] M00–M17 每個里程碑均具有目標、前置條件、非目標、交付物、測試和退出條件；AI Verifier 已逐段檢查 `19_MILESTONE_EXECUTION_SPEC.md`。
- [x] `AGENTS.md`、`06`、`19`、`20` 對階段鎖、AI Verifier 和 AI Gate Manager 的授權一致；AI Verifier 已完成跨文件一致性檢查。
- [x] PROJECT_LEDGER 已記錄目前階段、active task、分支／PR、main HEAD、main branch protection 真實狀態、CI 和 backup 證據；Owner 本地 clone 狀態明確標記 UNKNOWN。
- [x] 若 main 未啟用平台保護，必須有 Owner 明確批准的決策紀錄，並定義 branch → PR → exact-head CI → AI Verifier → AI Integrator merge 的補償流程；不可宣稱平台保護已啟用。證據：`docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md` 與 `GOV-AUTONOMY-001`。
- [x] AI 建立包含 Gate 決策基線 main HEAD `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff` 的 Git Bundle，並完成 SHA-256、bundle integrity、clean restore、HEAD 核對和恢復副本文件驗證。GitHub Actions Repository Backup Run [50527229691](https://github.com/seacanfly/NeuralCore/actions/runs/50527229691) 成功；artifact ID `17324609397`，artifact ZIP digest `sha256:0bd22ed6a075abb262999c727e24b3bf11c8dc9f90865d15c73695226750a21c`，Bundle SHA-256 `ec5887335a9f428df6dbac1d64e83c6ef9b7a7dc4351d0d4a899c5df69d7a4e3`。AI 下載 artifact 並再次執行 `sha256sum -c`、`git bundle verify`、`git clone --branch main`、恢復 HEAD 比對及 `python scripts/validate_docs.py`，全部 PASS。Bundle 恢復到相同 commit `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff`。
- [x] 已建立具體有限範圍的 M01 任務 Brief `tasks/M01-001-rust-workspace-quality-baseline.md`；僅授權 Rust workspace／工程品質基線，不包含 LIF 或神經網絡功能。
- [x] 已凍結全系統模組化與運行時熱切換標準 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`，並與 `02`、`03`、`05`、`06`、`09`、`12`、`AGENTS` 和 M01 Brief 建立追蹤關係；實作仍依各 milestone 鎖定，不提前交付 runtime hot-swap 程式碼。
- [x] AI Verifier 已完成 M00 全部 mandatory criteria 的唯讀證據核對並 PASS；AI Gate Manager 已記錄 M00 ACCEPTED，無需 Owner 手動簽核。證據詳見 `docs/gates/M00_GATE_REVIEW_2026-12-20.md` 和 AI Gate acceptance PR。

**退出：**M00 `ACCEPTED` 後才可進 M01。

---

## M01 / V0.1 — Rust Workspace 與品質基線

**目的：**先有一致、可重現、可跨平台驗證的工程地基。

**前置條件：**M00 `ACCEPTED`；M01 Brief 與 CI 平台矩陣已凍結。

**必須實現：**
1. Rust stable workspace、模組 crate 邊界與最小 library API；邊界遵循 ADR-011 和 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`，保留 contracts/domain/runtime/adapters 的邏輯分離。
2. 明確的錯誤型別、設定載入、log／tracing 基線。
3. CI 執行 format、check、clippy、test、doc。
4. 固定 toolchain 和依賴鎖定策略；可重現 build。
5. 一個最小 CLI 或 example，確認外部程式可呼叫核心 library。
6. 只建立 M01 範圍需要的最小 crate/module 基線；runtime registry、plugin loader、network hot swap 和 state migration engine 不屬 M01 實作範圍。

**明確不做：**不實作 LIF、神經圖、學習算法、外部模型接口或認知功能。

**交付物：**可編譯 workspace、CI 設定、README 建置說明、最小 API example、依賴清單。

**驗收標準：**
- [ ] 乾淨 clone 可依文件從零 build。
- [ ] `cargo fmt --all -- --check`、`cargo check --workspace --all-targets`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo doc --workspace --no-deps` 全部通過。
- [ ] CI 至少在 Windows 與 Linux 的指定 stable toolchain 上通過；若受 runner 限制，AI Technical Lead 須提出替代矩陣與風險，AI Verifier 確認其仍能證明跨平台要求；若實際上無法驗證跨平台，該 criterion 保持 BLOCKED。
- [ ] 無不必要 vendor SDK；每個 runtime dependency 均有用途與授權紀錄。
- [ ] CLI/example 能建立 library context、執行 smoke test 並以非零 exit code 正確回報失敗。
- [ ] 乾淨 clone 的建置結果與已提交 lock/toolchain 規格一致。

**退出：**可重現工程基線通過，M01 `ACCEPTED`。

---

## M02 / V0.2 — 單神經元動力學（LIF）

**目的：**證明最小神經元的膜電位、spike、reset 和不應期行為正確。

**前置條件：**M01 `ACCEPTED`；LIF 方程、單位、離散化方法、浮點容差在測試前凍結。

**必須實現：**
1. `NeuronModel` 可替換 trait/interface；LIF 為第一個實作。
2. 明確參數：時間步長、膜時間常數、靜息／重置電位、閾值、不應期、輸入形式。
3. 單步更新與批量模擬 API。
4. NaN、Infinity、非法參數、過大輸入與時間溢位的安全處理。
5. 可選記錄膜電位軌跡及 spike timestamps。

**明確不做：**不建立突觸、不做群體網絡、不加 STDP 或自動成長。

**交付物：**LIF 模組、方程說明、參考測試向量、可重現 demo、benchmark baseline。

**驗收標準：**
- [ ] 對凍結的解析／數值參考向量，膜電位誤差在預先登記的 tolerance 內（預設 absolute error ≤ 1e-5；若數值尺度不適用，須在開始前經 ADR 調整）。
- [ ] 測試覆蓋靜息漏電、次閾值輸入、輸入累積、恰好達閾值、超閾值、spike timestamp、reset、不應期、邊界時間步和非法數值。
- [ ] 固定配置、輸入序列和 seed 在同一 backend／target 下重複 100 次，spike 序列與狀態輸出完全相同（或明確定義允許容差）。
- [ ] 不應期內行為符合規格，重置後電位不會立即重複發放，除非模型規格明確允許。
- [ ] 每個可公開配置都有單位、範圍和錯誤行為文件。
- [ ] 模型 trait 能用第二個測試用 fake neuron 實作，不修改 simulation caller。

**退出：**參考測試和所有邊界測試通過，M02 `ACCEPTED`。

---

## M03 / V0.3 — 稀疏神經圖與脈衝事件傳播

**目的：**讓已驗證的神經元透過有向稀疏突觸傳遞脈衝。

**前置條件：**M02 `ACCEPTED`；神經元 ID、突觸 ID、延遲單位和事件同時間排序規則凍結。M03-001 的凍結細節見 `tasks/M03-001-sparse-graph-and-event-propagation.md`、ADR-015 和 reference vectors v1.0.0。

**必須實現：**
1. 穩定 `NeuronId`／`SynapseId`；如支援 slot reuse，ID 必須帶 generation 防止 stale handle。
2. 有向稀疏鄰接結構；興奮／抑制性突觸類型。
3. 突觸權重、延遲、來源、目標和有效狀態。
4. 延遲事件佇列；同 timestamp 事件具有確定性 tie-break 規則。
5. 新增、查詢、刪除突觸及節點生命週期。
6. 訊號 trace 可解釋事件從 source 到 target 的傳播。

**明確不做：**不做學習、不自動建立或修剪邊、不提供知識語義。

**交付物：**graph 與 event scheduler 模組、傳播測試、圖統計和 trace example。

**驗收標準：**
- [ ] 單邊、多跳、分叉、匯聚、延遲、興奮和抑制測試全部符合手算 reference。
- [ ] 未到事件時間前 target 狀態不得提前改變；到期後只應影響指定 target。
- [ ] 反覆插入同一條邊不會產生重複邊；錯誤 ID、self-edge（若規格禁止）和非法 delay 被拒絕。
- [ ] NeuronId／SynapseId 使用 slot + generation；slot reuse 後 stale ID 不得指向新實體，generation overflow 時 slot 永久退役。
- [ ] Self-edge 明確允許；每個有序 (source,target) pair 僅一條邊，反向邊獨立。
- [ ] delay 使用正整數 simulation steps；同一步事件依 ADR-015 固定 tie-break。
- [ ] 刪除節點後沒有任何可觸達的 dangling synapse 或待處理事件；stale ID 不得指向新節點。
- [ ] 相同事件輸入 100 次，事件順序與最終狀態在同 backend 下完全可重現。
- [ ] 大小兩種圖上測量記憶體與傳播成本，建立 baseline；不宣稱未測規模。

**退出：**事件傳播與生命週期不變量全部通過，M03 `ACCEPTED`。

---

## M04 / V0.4 — 選擇性稀疏激活與競爭抑制

**目的：**驗證輸入只激活相關區域，而非全圖無差別運行。

**前置條件：**M03 `ACCEPTED`；激活 budget、局部傳播深度、抑制規則和停止條件已凍結。

**必須實現：**
1. 活動前沿／active queue；只排程被事件觸及的神經元。
2. 可設定最大傳播深度、每步事件預算、每區域激活預算。
3. 競爭抑制或 Top-K 選擇策略，且策略可配置和可替換。
4. 上下文／輸入門控接口（先採簡單明確的 gate，不做語義認知）。
5. 計算計數器：訪問節點數、處理邊數、激活數、被抑制數、budget 截斷數。
6. 激活路徑追蹤。

**明確不做：**不把 Top-K 當成通用智能算法；不做概念理解或自動神經元生長。

**交付物：**sparse activation engine、稀疏測試圖、激活 trace 和性能 baseline。

**驗收標準：**
- [ ] 人工構造 100,000 個節點、只有 100 個可達活動節點的圖；本輪處理量只隨可達子圖成長，完整掃描節點計數必須為 0，實際訪問節點數不超出規格定義的活動前沿上限。
- [ ] 將無關孤立節點數增加 10 倍，不得使本輪 node-visit 數增加超過 1%（固定輸入和可達子圖）。
- [ ] 在競爭測試中，激活數不超過配置的 Top-K／budget；抑制對象不會越過明確的門檻條件激活。
- [ ] 需同時報告相關目標 Recall 和無關節點 False Activation Rate；不得只以更低激活率宣稱改進。
- [ ] 同一輸入與配置重跑 100 次，活動集合和排序完全一致。
- [ ] trace 能解釋每個激活候選的觸發來源、路徑和被抑制原因。

**退出：**稀疏性和相關性均有測試證據，M04 `ACCEPTED`。

---

## M05 / V0.5 — 狀態持久化、快照和安全恢復

**目的：**在加入可塑性之前先確保網絡狀態能安全保存、載入和恢復。

**前置條件：**M03 `ACCEPTED`；快照 schema、版本欄位、checksum、保存原子性和相容策略已凍結。M05 可與不依賴持久化的 M04 工作並行。

**必須實現：**
1. 版本化 snapshot schema，保存 neuron、synapse、event queue 和必要的 scheduler state。
2. 原子寫入（temporary file + flush/sync + atomic rename 或等價安全策略）。
3. checksum／完整性檢查；不完整或損壞快照安全拒絕。
4. 明確的 schema migration 入口；未知未支援版本拒絕載入。
5. round-trip 和恢復後繼續執行的測試。
6. snapshot 之前與之後的 state hash／核心統計。

**明確不做：**不建立雲端同步、不引入資料庫集群、不自動刪除舊備份。

**交付物：**persistence 模組、schema 文件、有效／無效快照 fixture、恢復工具。

**驗收標準：**
- [ ] 保存再載入後，所有 neuron／synapse ID、參數、權重、延遲、事件佇列和版本相同；允許欄位必須逐項列出。
- [ ] 載入後繼續相同輸入序列，結果與不中斷執行的 reference 完全一致（在指定 backend 容差內）。
- [ ] 對截斷、亂碼、checksum 錯誤、未知 schema 版本和非法引用的快照都安全拒絕，不覆蓋來源檔案。
- [ ] 模擬保存中斷／磁碟錯誤，舊的有效快照仍可載入；未完成檔案不被誤認為有效快照。
- [ ] 完整 snapshot round-trip 在至少 100 組隨機但固定 seed 的合法小型網絡 fixture 通過。

**退出：**可恢復性和資料安全測試全通過，M05 `ACCEPTED`。

---

## M06 / V0.6 — 固定拓撲突觸可塑性

**目的：**在不改變圖結構的前提下，驗證權重會按預期增強、削弱並保持穩定。

**前置條件：**M03、M05 均 `ACCEPTED`；STDP 時間差正負慣例、時間常數、權重上下限、Hebbian 規則和 homeostasis 更新次序凍結。M03 提供突觸／spike event，M05 提供可恢復的持久狀態基礎。

**任務拆分：**M06-001 deterministic pair-based STDP trace engine；M06-002 independent Hebbian association rule；M06-003 activity homeostasis、rule composition order、bounded learning event log and ablation. 每個子任務需獨立 Task Brief／ADR／vectors／benchmark／Verifier／Gate。

**必須實現：**
1. STDP pre/post traces 及衰減。
2. Hebbian 關聯學習作為獨立 rule，不與 STDP 混成無法拆解的單一公式。
3. 權重上下限、可塑性開關和局部參數。
4. activity homeostasis／rate control，限制持續過度或不足激活。
5. learning event log，記錄更新前後權重、規則、原因和時間。
6. 規則組合次序明確、可重現。

**明確不做：**不建立新突觸、不刪除突觸、不把共激活稱為語義真理。

**交付物：**plasticity engine、解析測試向量、參數文件、規則消融實驗。

**驗收標準：**
- [ ] Pre-before-post 與 post-before-pre 的 STDP 測試分別得到規格定義的 potentiation／depression 方向；時間差為零時行為明確。
- [ ] trace 衰減在多個時間點符合解析 reference，數值容差事前凍結。
- [ ] 任何更新後權重均維持在 `[w_min, w_max]`；NaN／Infinity 不得進入圖狀態。
- [ ] Hebbian-only、STDP-only、homeostasis-only 與組合模式有獨立測試，能識別各規則的貢獻。
- [ ] 固定輸入下 10,000 次更新不發生數值發散；穩態測試的 firing rate 在預先凍結的目標區間或有文件說明收斂失敗條件。
- [ ] learning log 能對每個權重變化追溯觸發規則與時間資訊。

**退出：**所有規則在控制實驗中符合預期且穩定，M06 `ACCEPTED`。

---

## M07 / V0.7 — 結構可塑性與自動連接成長／修剪

**目的：**讓網絡可根據學習證據自行形成、強化、削弱、重組和修剪連接，但不無界膨脹。

**前置條件：**M06 `ACCEPTED`；候選連接條件、成長頻率、預算、度數上限、修剪寬限期和更新批次規則凍結。

**必須實現：**
1. 候選突觸生成策略，可依 eligibility、重複活動關係、預測改善或任務回饋產生候選。
2. 新連接需經篩選；禁止單純以一次共同激活即永久建邊。
3. 每 neuron／每區域／全局的 neuron 和 synapse budgets。
4. 去重、度數上限、可選禁止 self-loop 和 cycle policy。
5. 批次結構變更：計算期間不直接改寫正在遍歷的鄰接表。
6. 低效連接的衰減、修剪、generation-safe ID 回收。
7. growth/prune event audit。

**明確不做：**不根據自然語言語義直接生成事實關係；不以神經元數變多作為學習成功。

**交付物：**growth/pruning engine、budget policy、結構演變 fixture、壓力測試和結構報告。

**驗收標準：**
- [ ] 可用受控刺激讓指定候選連接在達到門檻後建立；未達門檻的候選不建立。
- [ ] 長期無效的測試連接按規則衰減並在寬限期後修剪；有用連接不因單次空窗立即刪除。
- [ ] 執行至少 100,000 次結構更新，任何層級 budget 和 degree limit 均從未超限。
- [ ] 任一時刻不存在重複邊、dangling reference 或 stale ID alias。
- [ ] 固定 seed 和輸入流 20 次可得到相同的拓撲 hash／統計。
- [ ] 對高共現但無預測價值的干擾節點，網絡不會無限制增邊；需報告 false connection rate。
- [ ] growth、potentiation、depression、pruning 分別統計，且有原因碼。

**退出：**動態結構在受控條件下正確成長並維持預算，M07 `ACCEPTED`。

---

## M08 / V0.8 — 知識輸入、標準資料模型與來源追蹤

**目的：**建立可審核的知識輸入管線；清楚區分原始觀察、抽取主張、證據和神經關聯。

**前置條件：**M01 的工程契約及 M05 的版本化資料／持久化基礎已 ACCEPTED；知識 schema、時間／來源格式、置信值語義、版本和去重策略凍結。M08 不依賴結構可塑性，可與 M06/M07 工作流並行。

**必須實現：**
1. Observation、ConceptRef、Claim、Relation、Evidence、Episode 等標準記錄。
2. source ID、來源位置、時間、上下文、模態、抽取方法、encoder/version、uncertainty。
3. known／novel／ambiguous／disputed 等狀態；狀態不等於事實真偽。
4. 重複輸入 idempotency；來源不同的重複主張保留各自證據。
5. schema validation、大小上限、錯誤資料隔離和可追蹤處理事件。
6. 第一個可替換的 structured input adapter；不要求使用外部 LLM。

**明確不做：**不宣稱能從原始文字自行理解；不把 embedding 距離直接當真實性或因果。

**交付物：**knowledge data model、schema、ingestion API、provenance tests、範例資料集。

**驗收標準：**
- [ ] 每個持久化 Claim 都可追溯至少一個來源或明確標為 system-generated hypothesis。
- [ ] 同一輸入重送 100 次不會造成重複記錄或重複學習事件（依 idempotency key 規格）。
- [ ] 互相衝突的兩個 Claim 可並存，保留來源、時間和支持／反駁證據，不會以頻率自動覆蓋。
- [ ] 無效 schema、超大 payload、錯誤 ID 和未知 representation space 被拒絕且不改變已提交核心狀態。
- [ ] 能用兩個不同的 test adapter 實現相同 interface，不修改 knowledge core。
- [ ] 所有測試資料中的來源鏈完整率為 100%；缺失來源測試必須被明確標記而非偽造來源。

**退出：**知識記錄可追溯、可驗證、可安全拒絕，M08 `ACCEPTED`。

---

## M09 / V0.9 — 概念表示、新穎性判斷與神經元群組

**目的：**把標準化知識／特徵映射到可重用的概念和 neural assemblies，允許重用、分化和提出新群組。

**前置條件：**M03、M08 均 `ACCEPTED`；第一版 representation contract、相似度／距離度量、novelty threshold、歧義拒答規則凍結。M03 提供 assembly／neuron identity 基礎，M08 提供可追溯輸入和概念候選。

**必須實現：**
1. Concept ID 與 neural assembly ID 的版本化映射。
2. known／similar／novel／ambiguous 判斷。
3. 已有 assembly 的重用；表示不充分時建立 provisional assembly。
4. 多概念可共享部分神經元；不可強制一概念一神經元。
5. 概念分化／合併先提出候選與證據；初期自動永久合併必須關閉或受限。
6. representation space registry，禁止不同空間未對齊直接混算。

**明確不做：**不聲稱從任意原始影像／文字自然發現人類語義；初版以受控合成和結構化資料驗證表示機制。

**交付物：**concept layer、assembly manager、novelty tests、cluster benchmark、映射檢查工具。

**驗收標準：**
- [ ] 合成資料集、訓練／validation／holdout 切分和標籤在實作前凍結並提供 checksum。
- [ ] 在預先定義的 well-separated synthetic benchmark，概念分類 macro-F1 ≥ 0.95；近似重疊案例同時報告 abstention rate 和錯誤合併率。
- [ ] 重複及同義樣本能重用同一概念或同一候選簇，不會按每個 token 新增 neuron。
- [ ] 當輸入超出已知分布時，能回報 novel／uncertain，而不是強迫錯誤分類。
- [ ] 不同 representation space 未經 alignment 時會被拒絕比較。
- [ ] assembly 的建立、映射、分化候選和回收都有事件紀錄，可從結果追溯輸入和 encoder 版本。

**退出：**概念映射在凍結測試集達標且具不確定性處理，M09 `ACCEPTED`。

---

## M10 / V0.10 — 聯想、線索回憶和選擇性激活

**目的：**輸入部分線索時，透過已形成表示和連接召回相關記憶，而不是逐字搜尋或全圖激活。

**前置條件：**M04、M08、M09 均 `ACCEPTED`；query contract、relevance label、Top-K、budget 和回憶評估集凍結。M04 提供稀疏激活，M08 提供知識／來源記錄，M09 提供概念與 assembly 映射。

**必須實現：**
1. cue-based recall API。
2. 從 cue 到 concept／assembly／episode／claim 的稀疏候選路徑。
3. 候選排序、上下文門控、Top-K 和未知結果。
4. 每個候選回憶需提供 supporting IDs、來源和激活路徑。
5. 評估 recall precision、recall@K、false activation 和成本。

**明確不做：**不把最近鄰檢索或圖遍歷包裝成一般推理；不生成無依據事實。

**交付物：**recall engine、固定 query set、路徑 trace、錯誤分析。

**驗收標準：**
- [ ] 使用未逐字出現在訓練集的部分線索和 paraphrase query 測試；測試 query 與訓練資料隔離。
- [ ] 在凍結的合成關聯 benchmark 上 Recall@5 ≥ 0.95、Precision@5 ≥ 0.90；若任務資料集或指標定義需調整，AI Technical Lead 必須在測試開始前提出版本化提案，AI Verifier 核對公平性與可重現性；不得看過結果後降低門檻。若涉及改變最終目標則由 Owner 決定。
- [ ] 不相關孤立概念不會大量激活；False Activation Rate ≤ 0.05，並同時報告相關項漏失率。
- [ ] Top-K 和計算 budget 嚴格生效；無答案時可回報 unknown。
- [ ] 每個回憶候選 100% 有 provenance 或明確標為推測；路徑 trace 可重播。
- [ ] 隨機打亂連接或移除關鍵邊的 ablation 會使相關回憶品質下降，證明結果確實使用學到的網絡結構，而不只是旁路查表。

**退出：**能從部分線索穩定召回並解釋依據，M10 `ACCEPTED`。

---

## M11 / V0.11 — 預測誤差、eligibility 與獎勵調節

**目的：**讓網絡根據結果修正之前形成的連接和預測，而不只是記錄共同出現。

**前置條件：**M06、M10 均 `ACCEPTED`；prediction task、baseline、誤差函數、feedback timing 和 reward scale 凍結。M06 提供可塑性規則，M10 提供可追溯回憶路徑。

**必須實現：**
1. 明確的預測任務接口（例如下一事件／下一狀態）。
2. prediction record：輸入上下文、候選、分數、結果、誤差和使用的記憶路徑。
3. eligibility trace，可讓延遲回饋影響相關突觸。
4. reward-modulated plasticity 作為獨立可切換規則。
5. 信心校準與 unknown／abstain 路徑。
6. baseline 和 ablation：無 reward、隨機 reward、正確 reward。

**明確不做：**不把所有錯誤都視為需要反向削弱；不允許模型任意給自己正向獎勵。

**交付物：**prediction/evaluation API、reward rule、凍結資料集和比較報告。

**驗收標準：**
- [ ] 預測資料的 train／validation／test 按序列或來源切分，避免相鄰樣本洩漏。
- [ ] 在預先凍結的平衡 synthetic sequence benchmark 上，完整方法較 majority/frequency baseline 至少提升 10 個百分點；若資料定義使此比較不適用，AI Technical Lead 必須在 benchmark 執行前提出替代 baseline 規格，AI Verifier 確認公平性與可重現性；不得在看到結果後更換 baseline。若會改變最終目標則交由 Owner 決定。
- [ ] 正確 reward 對應的學習效果顯著優於隨機 reward 和 reward 關閉的消融組；至少 5 個固定 seeds，報告平均、標準差和每個 seed 結果。
- [ ] eligibility trace 按時間衰減；超出有效時間窗的 reward 不得改動無關連接。
- [ ] calibration 指標（如 ECE）≤ 0.15，或在開始前選擇並凍結另一個適合該任務的校準門檻。
- [ ] 每個權重改動可追溯到 prediction、reward、eligibility 和規則版本。

**退出：**預測結果能以可重現方式影響局部學習，M11 `ACCEPTED`。

---

## M12 / V0.12 — 持續學習、重放與記憶鞏固

**目的：**連續接觸新知識時仍能保留重要舊知識，並證明重放實際有幫助。

**前置條件：**M05、M08、M11 均 `ACCEPTED`；任務 A/B/C、資料切分、memory budget、replay policy 和基線方法凍結。M05 提供快照／恢復，M08 提供 provenance，M11 提供 prediction/reward 信號。

**必須實現：**
1. replay buffer／可重建的情節記憶索引。
2. 舊／新樣本的重放排程，依重要性、難度、錯誤和使用頻率控制。
3. consolidation window 和可配置重放成本。
4. 重複資料 idempotency、資料去重及來源保留。
5. 災難性遺忘測量和回復測試。
6. 與 no-replay、random-replay 等對照組比較。

**明確不做：**不以無限儲存舊樣本迴避容量問題；不將 replay buffer 當成全部語義記憶。

**交付物：**replay/consolidation 模組、A/B/C benchmark、forgetting report、記憶體成本報告。

**驗收標準：**
- [ ] 按 A→B→C 學習，每一階段後都重新測所有已學任務；測試集不參與 replay。
- [ ] 至少 5 個固定 seeds，報告每個任務的前後表現、平均和標準差。
- [ ] replay 方法在舊任務上的平均遺忘量較 no-replay baseline 降低至少 25%（當 no-replay 遺忘量 ≥ 5 個百分點時）。
- [ ] 若 no-replay 遺忘量低於 5 個百分點，replay 不得讓舊任務平均下降超過 2 個百分點，並需證明沒有單純靠增加測試資料洩漏。
- [ ] 新任務表現至少達到相同任務單獨訓練 baseline 的 90%。
- [ ] 在固定記憶體 budget 下，replay 排程不無界成長；丟棄策略和原因可審計。
- [ ] snapshot 後恢復 replay buffer 和 scheduler，繼續學習結果符合 reference。

**退出：**新任務學習和舊知識保留有實驗證據，M12 `ACCEPTED`。

---

## M13 / V1.0 — 第一個完整可持續知識學習核心

**目的：**把前面已驗收的模組整合成一條可運行、可持久化、可測試的 end-to-end workflow。

**前置條件：**M00–M12 全部 `ACCEPTED`；API、schema、baseline benchmark、發布候選和相容策略凍結。

**必須實現：**
1. Observation → validation → encode → concept resolve → sparse activation → plasticity/growth → prediction/feedback → replay → persistence 的完整循環。
2. 提供 CLI／Rust API 演示：輸入資料、學習、保存、重啟、提問、回憶、顯示來源與路徑。
3. 至少一個不依賴特定外部供應商的 deterministic encoder path。
4. 端到端觀測：圖統計、活動稀疏度、記憶體、回憶、預測和來源完整性。
5. 使用者可明確設定學習開關、budget、保存路徑和 adapter。

**明確不做：**不宣稱人類級智能；不宣稱完全從原始多模態輸入自主理解；不把 research prototype 的結果宣稱為通用能力。

**交付物：**V1.0 release candidate、使用說明、端到端 benchmark、schema compatibility report、known limitations。

**驗收標準：**
- [ ] 乾淨環境可從頭完成 ingest、learning、save、shutdown、load、recall、prediction 的完整流程。
- [ ] 以固定資料和 seed 重複 10 次，關鍵輸出、知識來源鏈和網絡統計符合確定性規格。
- [ ] M08–M12 各 Gate 的核心 benchmark 在整合後仍通過，無模組整合導致的回歸。
- [ ] 故意拔除／替換 encoder adapter，不修改 neural core；adapter 失敗不會破壞已提交狀態。
- [ ] 連續輸入至少 100,000 筆合成 Observation 的壓力測試，不出現無界增長、資料損壞或 ID alias；資源峰值完整記錄。
- [ ] provenance coverage 100%（除明確標記為 hypothesis／system-generated 的記錄外）。
- [ ] 完成安裝、使用、設定、備份、恢復、限制和 benchmark 文件。
- [ ] 無未解決 Critical／High severity bug；所有 Known Issues 登記。
- [ ] AI Verifier 獨立確認 V1.0 release gate 的所有證據，AI Gate Manager 記錄 M13 release acceptance；對外公開發布仍遵守 GOV-AUTONOMY-001 的保留事項。

**退出：**只有 M13 `ACCEPTED` 才可發布 V1.0 tag。

---

## M14 / V1.x — 多模型與多模態 Adapter

**目的：**在不改變神經核心的前提下接入不同模型與模態。

**前置條件：**M13 `ACCEPTED`；adapter ABI、representation registry、模態測試集和資源限制凍結。

**必須實現：**
1. 至少兩個不同實作的 encoder adapter（可包括本地模型、外部模型或 deterministic baseline）。
2. 文字以外至少一種模態（影像或音訊）的輸入 adapter；之後逐模態增加。
3. adapter timeout、取消、重試、錯誤隔離和版本管理。
4. representation-space ID、版本、維度、正規化和 alignment metadata。
5. 跨模態對齊實驗只能在通過獨立 alignment 測試後啟用。

**明確不做：**不假定相同維度就代表 embedding 相容；不把供應商 SDK 放入核心 crate。

**交付物：**adapter SDK／契約、reference adapters、模態 benchmark、故障注入報告。

**驗收標準：**
- [ ] 替換 adapter 不需修改 neural core 的程式碼或重新編譯核心以外的業務邏輯（ABI／trait 邊界依規格）。
- [ ] 至少兩個 encoder adapter 通過同一契約測試。
- [ ] 不匹配的 representation-space ID 被拒絕；只有完成 alignment 並通過對照測試才可合併。
- [ ] timeout、斷線、格式錯誤和惡意超大輸入不會改變已提交神經狀態。
- [ ] 原始資料、轉換版本和 adapter output 均可追溯。
- [ ] 至少一個非文字模態在其獨立 holdout benchmark 上較隨機／無訊息 baseline 有可重現改善。

**退出：**模型和模態可替換且故障隔離，M14 `ACCEPTED`。

---

## M15 / V2.x — 自監督表示與自主概念形成研究

**目的：**逐步減少人工語義標籤依賴，研究從原始觀察中自行形成有效表示與概念。這是使用者長期目標的必要階段，不可因研究困難而把外部 encoder 永久當成自主感知的替代品。

**前置條件：**M14 `ACCEPTED`；研究假設、資料集、對照組、預註冊指標、資源上限和失敗判準凍結。M15 是自監督研究工作流，不應阻塞與其無依賴關係的 M16 效能／規模工作。

**必須實現：**
1. 每次只選一種模態或一個明確任務做研究，不同研究不得混為單一成功宣稱。
2. 自監督目標（例如時間預測、遮蔽重建、對比或跨模態一致性）獨立模組化。
3. 和 random、frozen encoder、supervised／label-assisted 等對照組比較。
4. 測試概念形成、分化、跨上下文穩定和分布外輸入。
5. 記錄錯誤概念、表示崩塌、捷徑學習和資料洩漏風險。

**明確不做：**不預設某一個自監督方法一定成功；不把訓練 loss 下降當成理解；不把研究功能直接變成 V1 core 預設路徑。

**交付物：**研究計畫、實驗程式、資料 checksum、預註冊 benchmark、結果和失敗分析、是否升格產品功能的提案。

**驗收標準：**
- [ ] 在查看 holdout 結果前，完成研究假設、資料切分、主要指標、基線和最小有意義改善幅度的預註冊。
- [ ] 至少 5 個固定 seeds，報告 mean、standard deviation 和所有 seeds；不得只展示最佳 run。
- [ ] 在未見 holdout 的下游任務上，預註冊主要指標超過最強非自監督 baseline 的預定 margin。
- [ ] 同時測 concept stability、novelty detection、false merge、false split 和分布外行為。
- [ ] 至少一個自監督方法在預先指定的目標模態和任務上通過全部主要能力門檻；只讓 training loss 下降不算通過。
- [ ] 有失敗案例、成本、資料需求和限制報告。
- [ ] 若實驗未達主要門檻，M15 必須保持 `BLOCKED`／`IN_PROGRESS`，提出新的研究假設並在同一階段繼續；不得以「已完成研究報告」作為前進到 M16 的理由。

**退出：**至少一個自主表示／概念形成能力通過預註冊 holdout Gate，經 AI Verifier PASS 並由 AI Gate Manager ACCEPTED，才可解鎖依賴該能力的自主認知整合工作。此 Gate 不阻塞 M16。若多次假設失敗，AI 必須在同一最終目標下提出並測試替代研究路線；不得降低門檻或把失敗宣稱為成功。只有改變最終目標才需要 Owner 決定。

---

## M16 / V3.x — 大規模、高效能與分區研究

**目的：**在不犧牲學習品質、可重現性和資料安全的情況下擴展神經元／突觸規模。

**前置條件：**M13 `ACCEPTED`（已整合神經核心、持久化及學習工作流）；所需 M03–M07 基礎 Gate 已接受；參考硬體、RAM／VRAM budget、目標 neuron/synapse 規模、活動稀疏度和吞吐目標在實作前凍結。M16 不依賴 M15 自監督研究結果。

**必須實現：**
1. profiler 和記憶體模型；先建立 CPU reference benchmark。
2. 針對 data layout、索引、批次事件、SIMD、多執行緒或 GPU 的逐項實驗。
3. 若採 parallel backend，定義 deterministic mode 和允許數值差異。
4. 分區／區域路由、跨區事件和負載均衡（按需要）。
5. 長時間運行、快照、恢復和圖更新壓力測試。

**明確不做：**不以理論估算聲稱達到數千萬規模；不為速度無聲使用 unsafe 或犧牲資料正確性。

**交付物：**硬體規格、可重現 benchmark harness、CPU baseline、優化後比較、資源曲線和回歸報告。

**驗收標準：**
- [ ] 參考硬體和完整資源上限在開工前登記，最少包含 CPU、RAM、OS、neuron count、synapse count、平均／最大 degree、active ratio 和測量時間。
- [ ] 最低規模 Gate：在指定參考硬體上實際建立並持有至少 **20,000,000 個有效神經元與 100,000,000 條有效突觸**；不得只配置未使用的空 slot。
- [ ] 在該規模上實際執行 sparse propagation、至少一輪 plasticity、受控 growth/pruning、snapshot、load 和恢復後再次傳播；所有過程均需完成且資料一致。
- [ ] 另報告 30,000,000 神經元及更高規模的 stretch 結果（若硬體允許）；stretch 不取代最低 Gate。
- [ ] 所有優化 backend 通過相同功能測試；數值差異不超出預先凍結容差。
- [ ] 回憶／預測／遺忘等主要品質指標相對 CPU reference 的退化不超過預先凍結的容差；如需變更容差，必須在看到本輪結果前由 AI Technical Lead 提案、AI Verifier 確認，禁止事後放寬。
- [ ] 報告吞吐、p50/p95 latency、peak RAM/VRAM、checkpoint/load time、active ratio 和錯誤率。
- [ ] 至少 24 小時 soak test（或在階段 Brief 凍結更長時數）無資料損壞、無界增長或無法恢復。
- [ ] 所有 backend 可被選擇和停用；CPU fallback 可用。

**退出：**只能宣稱實測通過的規模和硬體條件，M16 `ACCEPTED`。

---

## M17 / V4.x — 主動學習、長期目標與受控自主認知研究

**目的：**研究系統能否自主發現知識缺口、選擇有價值的觀察、規劃學習步驟並修正錯誤，同時保持可稽核和可停止。

**前置條件：**M13 `ACCEPTED`、M15 `ACCEPTED`，以及 M08–M12 所需知識／回憶／預測／持續學習能力均已驗收；自主行為權限矩陣、sandbox、停止條件和基準任務凍結。M16 規模研究不是此能力的前置條件。

**必須實現：**
1. uncertainty／knowledge-gap detector。
2. active query／information gain 估算與有 budget 的資料請求建議。
3. 多步學習計畫和完成狀態管理。
4. 假設、預測、證據、結果和修正記錄。
5. 自主變更限制：可提出知識和學習參數更新；不得自行改寫程式碼、執行任意 shell、取得新權限或刪除記憶。
6. 人工審批、sandbox、最大步數／資源、停止按鈕、回滾和事故紀錄。

**明確不做：**不以無限制自我修改或自主執行系統操作作為目標；不把流暢對話當作認知證據。

**交付物：**active-learning controller、任務 benchmark、權限矩陣、可稽核 trace、失敗／安全評估報告。

**驗收標準：**
- [ ] 在凍結的知識缺口任務集上，主動選樣策略較隨機選樣在固定資料／計算 budget 下達到預定義的提升幅度。
- [ ] 每個主動查詢均記錄理由、預期資訊價值、成本、結果及是否改變知識狀態。
- [ ] 遇到互相矛盾、證據不足或超出能力範圍時能停止、詢問或標記 unknown。
- [ ] 超出 budget、步數或權限時 100% 阻止；停止請求可在規定時限內生效。
- [ ] 自主學習不允許直接改寫 code、configuration policy、權限、備份或 Git 歷史。
- [ ] 故障注入和惡意輸入測試不會導致未授權永久修改或不可逆資料破壞。
- [ ] 報告成功率、錯誤率、資源成本、人工介入次數和可回滾率。

**退出：**只接受通過具體基準和安全測試的自主能力；不能因為版本號到 V4.x 就宣稱通用智能或人類級認知。M16 可以獨立於 M15/M17 形成規模成果；最終 release 需整合所有必要能力。

---

## 里程碑依賴總表（以技術依賴為準，可並行獨立工作流）

| 階段 | 最低技術前置依賴 | 通過後可解鎖 |
|---|---|---|
| M00 | 無 | M01 工程基線及必要準備 |
| M01 | M00 ACCEPTED | M02–M08 的工程和核心能力任務，依各自實際依賴開工 |
| M02 | M01 ACCEPTED | M03 神經圖；可與不依賴神經圖的規格／研究工作並行 |
| M03 | M02 ACCEPTED | M04 稀疏激活、M05 持久化基礎 |
| M04 | M03 ACCEPTED | M10 回憶整合所需的稀疏計算能力 |
| M05 | M01、M03 ACCEPTED | M06/M07 的持久狀態學習工作及後續資料遷移 |
| M06 | M03、M05 ACCEPTED | M07 結構可塑性及 M11 預測回饋依賴的學習規則 |
| M07 | M06 ACCEPTED | M13 整合所需的動態結構能力 |
| M08 | M01、M05 的資料／事件基礎 ACCEPTED | M09 概念形成、M10 回憶和 M11 預測的知識輸入 |
| M09 | M03、M08 ACCEPTED | M10 回憶、M15 自監督概念形成整合 |
| M10 | M04、M08、M09 ACCEPTED | M11 預測與 M12 replay 的回憶能力 |
| M11 | M06、M10 ACCEPTED | M12 持續學習和 M13 整合 |
| M12 | M05、M08、M11 ACCEPTED | M13 第一個完整整合核心 |
| M13 | M02–M12 所需能力全部 ACCEPTED | M14 多模態、M16 規模研究；滿足依賴後可各自並行 |
| M14 | M13 ACCEPTED | M15 自監督多模態表示研究 |
| M15 | M14 ACCEPTED | M17 依賴自主表示能力的研究；不阻塞 M16 |
| M16 | M13 ACCEPTED + 參考硬體／資源基線 | 規模／高效能證據；不需要等待 M15 或 M17 |
| M17 | M13、M15 ACCEPTED + M08–M12 所需能力 | 最終受控自主認知 Gate |

此表是目前的依賴基線，不是不可修改的順序限制。AI Technical Lead 可依 benchmark、架構實際依賴和失敗證據調整，必須同步更新 23_REQUIREMENTS_TRACEABILITY_MATRIX.md、ADR、task brief 和 ledger，且不得削弱最終目標。

**規則：**每個工作流只可消費已 ACCEPTED 的實際前置能力；互不依賴的任務可在獨立 branch/worktree 並行，並由單一 AI Integrator 管理整合。Gate 只阻塞依賴該能力的工作，不得以里程碑編號機械阻塞無關工作。M15 研究假設未獲支持時，該能力維持 BLOCKED 並繼續研究／替代路線，但不阻塞 M16 等獨立能力；最終目標 Gate 仍要求所有必要成果有證據。
