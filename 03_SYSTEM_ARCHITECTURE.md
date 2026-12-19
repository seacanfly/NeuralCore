# 系統架構與模組邊界

## 1. 架構總覽

NeuralCore 採用分層、插件式架構。Rust 核心負責神經模擬、動態圖、可塑性、記憶協調與執行；外部模型只作為可替換的資料編碼、候選抽取或驗證服務。

```text
                 外部資料來源
       文字 / 圖片 / 音訊 / 影片 / 感測器
                       |
                       v
          [Input & Modality Adapters]
          解析、切段、格式檢查、來源記錄
                       |
                       v
             [Encoder Interface]
       特徵 / embedding / token / 事件序列
       本地模型 | 外部 API | 規則 | 自研模型
                       |
                       v
        [Concept & Knowledge Integration]
      概念解析、關係候選、來源、衝突、不確定性
                       |
             +---------+---------+
             |                   |
             v                   v
     [Memory Systems]      [Neural Substrate]
   工作/情節/語義記憶       神經元 + 稀疏突觸圖
             |              脈衝傳播 + 激活競爭
             |                   |
             +---------+---------+
                       v
               [Learning Controller]
     STDP / Hebbian / Reward / Homeostasis
       Growth / Pruning / Replay / Prediction
                       |
                       v
                [Evaluation Layer]
   回憶、預測、泛化、矛盾、遺忘、成本和穩定性
                       |
                       v
       API / CLI / Visualization / Bindings
```

## 2. 分層責任

### 2.1 Input & Modality Adapters

- 接受檔案、資料流、文字、圖片、音訊、影片、感測資料等。
- 驗證檔案大小、格式、編碼和資料來源。
- 將資料切成有界限的觀察單元，保留上下文和時間戳。
- 不在此層進行神經可塑性或修改內部圖。

### 2.2 Encoder Interface

把輸入轉成核心可處理的表示。可提供一種或多種輸出：

- 固定長度或變長特徵向量；
- token／patch／frame／audio segment 級特徵；
- 時間序列特徵；
- 結構化候選概念與關係；
- 可選的語義描述和模型信心值。

每個輸出必須標示 `encoder_id`、`encoder_version`、表示空間 ID、維度、正規化方式及資料來源。不同表示空間不得直接混算，除非明確提供轉換或對齊器。

**早期策略：**先用可替換 encoder 產生可測特徵；同時保留 raw payload 的引用和可重播性。  
**長期策略：**研究自監督的視覺、音訊、文字和跨模態 encoder，逐步降低外部模型依賴。原始資料自主學習是最終研究方向，不是 V0.1 的承諾。

### 2.3 Concept & Knowledge Integration

這一層維護顯式、可追溯的知識結構：

- 概念與實體的識別；
- 關係候選；
- 命題／主張；
- 上下文及時間有效性；
- 來源與抽取方法；
- 可信程度和衝突狀態。

這層不是用來取代神經網絡，而是保證資料來源、語義區分和矛盾可以被檢查。神經圖負責學習活動關聯與動態路徑；知識層負責保存可追溯的語義主張。兩者透過穩定 ID 和事件連接。

### 2.4 Neural Substrate

- LIF 神經元基線；
- 神經元族群／組合表示；
- 有向稀疏突觸；
- 興奮與抑制訊號；
- spike event queue；
- 稀疏活動前沿；
- 局部競爭與激活預算。

**不採用「一個詞 = 一個神經元」的硬性設計。**一個概念可由多個神經元共同表示；一個神經元也可參與多個上下文表示。神經元群組是可形成、可重組的活動模式，不必固定成永久的人工類別。

### 2.5 Learning Controller

負責在神經模擬步驟之間協調各種學習規則：

- 局部可塑性：STDP、Hebbian、短期可塑性等；
- 穩態調節：活動率、權重、興奮／抑制平衡；
- 獎勵調節：eligibility trace + 延遲回饋；
- 結構可塑性：連接生成、成長預算、修剪；
- 記憶重放和鞏固；
- 預測誤差及評估結果。

規則必須可配置、可記錄，並允許實驗版本並行比較，不可把所有學習效果混成一個不可解釋的總分。

### 2.6 Memory Systems

**工作記憶：**保留當前輸入、任務上下文、短期激活和暫存推論。  
**情節記憶：**保留曾發生的輸入、學習事件、來源、時間、預測和結果。  
**語義記憶：**保留抽象概念、穩定關係、規則和概念間關聯。  
**程序／技能記憶（後期）：**保留可重用的操作序列或策略，不列入初始版本必要條件。

記憶存儲不應與神經突觸權重混為一談。突觸是可塑的計算狀態；情節和語義記錄是可查詢、可驗證、可修復的外部持久化資料。

## 3. 神經元模型策略

### 3.1 基線 LIF

首個可驗證模型使用 Leaky Integrate-and-Fire：

- 接收輸入電流或突觸事件；
- 膜電位隨時間向靜息電位漏電；
- 達閾值時產生 spike；
- spike 後重置膜電位並進入不應期。

應將模型參數單位和數值範圍明確化；若採用無量綱化模型，也必須在文件中說明。

### 3.2 可替換神經元模型

不要把 LIF 方程散落在整個引擎。以 `NeuronModel` 或等效策略接口封裝更新、閾值判斷、重置和狀態序列化。未來可研究 Adaptive LIF、Izhikevich 或其他模型，但新增模型必須有獨立基準測試。

## 4. 動態稀疏圖

### 4.1 ID 與儲存

- 使用穩定的神經元 ID；若採用 slot reuse，使用 generation counter，避免 stale handle。
- 核心資料盡可能採 SoA（Structure of Arrays）或經 benchmark 證明適合的連續布局。
- 初期可使用可變稀疏鄰接表；批次執行時可轉成 CSR／壓縮快照提高讀取效率。
- 突觸記錄 source、target、weight、sign／type、delay、plasticity traces、age、last_update 和 flags。
- 必須避免同一 source-target 的重複邊，除非明確支援多種不同突觸類型。

### 4.2 更新週期

為了避免迭代期間修改鄰接結構：

1. 收集本輪 spike 和傳播事件。
2. 依照固定規則計算目標神經元輸入。
3. 更新神經元狀態並產生下一批 spike。
4. 記錄可塑性更新請求。
5. 在安全的 barrier 套用權重更新。
6. 在獨立結構更新 barrier 批次新增／刪除連接。

### 4.3 選擇性激活

建議組合使用：

- encoder 提供的候選激活；
- 已知概念／記憶索引縮小候選範圍；
- 局部突觸傳播；
- 神經元閾值；
- 抑制性競爭；
- Top-K、活動率或計算預算限制；
- 上下文門控。

不能只依賴全局 Top-K，否則不同功能區或不同模態可能互相壓制。應允許依區域、群組或任務設定激活預算。

## 5. 模型無關性

核心不直接呼叫任何模型供應商 API。建議提供以下抽象：

- `EncoderAdapter`：把 raw input 轉成表示；
- `ConceptProposalAdapter`：可選，提出概念／關係候選；
- `VerifierAdapter`：可選，提供外部核查或評分；
- `AlignmentAdapter`：可選，將不同表示空間對齊；
- `DatasetAdapter`：輸入資料集與標籤。

適配器可在同一程序、獨立本地服務或遠端服務執行。遠端服務失效時，核心必須能安全返回錯誤，不可破壞既有網絡狀態。

## 6. 儲存與恢復

建議分開儲存：

1. **事件日誌：**輸入、抽取、激活、學習更新、預測、回饋和修剪事件。
2. **記憶資料：**情節、語義主張、來源及引用關係。
3. **神經快照：**神經元、突觸、模型參數、隨機狀態及版本。
4. **索引：**概念到神經群組、神經元到邊、來源到主張等查詢索引。

初期可以用嵌入式資料庫或自訂二進制快照，但持久化接口必須抽象化。快照需包含 schema version、engine version、encoder space IDs、checksum 和建立時間。

## 7. 效能演進

- 第一階段：單執行緒 CPU 參考實作，確保結果易於重現。
- 第二階段：多執行緒對獨立神經元區域或事件批次處理；寫入以 thread-local buffers 收集，再 deterministic reduce。
- 第三階段：SIMD、快取友善布局、批次操作。
- 第四階段：GPU 或專用硬體 backend，僅在 benchmark 顯示有效時導入。
- 第五階段：網絡分區、分層索引、跨區域訊息和可能的多機分片。

不得在尚無基準數據時承諾特定神經元數量、每秒 spike 數或硬體需求。


## 8. Runtime host, module registry and lifecycle

The module diagram above describes domain responsibilities. It must be hosted by a runtime control plane that owns module discovery, capability negotiation, version compatibility, lifecycle, generation IDs, routing, health checks, audit records and rollback. The control plane is separated from the high-throughput neural data plane so that runtime indirection does not impose unmeasured per-neuron/per-synapse overhead.

Every independently replaceable module must expose a versioned contract and manifest. A module may depend only on documented ports/events, never another module's private implementation types. Built-in strategies can be selected as runtime instances behind stable internal interfaces. External models, datasets, storage engines and optional processing components remain adapters.

A candidate replacement is prepared and checked while the current implementation stays active. The host imports or migrates state, runs conformance/health checks and (where safe) shadow validation, atomically activates a new generation, drains work pinned to the old generation, and retains a rollback path. No implementation, network or dataset is overwritten in place as the first step.

## 9. Replaceability of neural and learning components

The following boundaries are mandatory:

- **Neuron model:** model-specific state and update behavior are encapsulated; LIF is the first implementation, not a permanent global assumption.
- **Graph backend:** stable neuron/synapse IDs and logical graph semantics are independent of adjacency/index storage layout.
- **Activation strategy:** candidate selection, inhibition, Top-K and budget policy are independent strategies with declared deterministic tie-breaking and budget semantics.
- **Plasticity/learning rules:** STDP, Hebbian, homeostasis, reward modulation and later rules remain independently composable, configurable and versioned; rule ordering is explicit.
- **Network instance:** topology and learned state have independent revisions; a replacement network is built/restored and validated before routing switches to it.
- **Encoder/data/memory/persistence:** each is an adapter or backend behind its contract; representation spaces and state schemas are versioned and migrated, never assumed compatible.

The control plane may select and combine these capabilities. The data plane retains optimized internal layouts and batches work at safe dispatch boundaries.

## 10. Normative hot-swap details

The lifecycle, Rust plugin safety rules, immutable dataset revisions, state migration classes, H0–H3 availability levels, rollback conditions and system acceptance tests are defined in `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`. That document is mandatory and authoritative for replaceability/hot-swap questions. This architecture overview must not be interpreted as evidence that any runtime plugin or hot-swap code has already been implemented.


M03 / V0.3 implements graph identity and event scheduling behind the graph/simulation boundary. The graph owns generation-safe NeuronId/SynapseId handles and sparse directed adjacency; it does not own concrete NeuronModel instances. Spike emissions are scheduled by integer simulation-step delay and returned as deterministic DeliveredSynapticEvent records for the host to route into the target model's next input interval. Exact ordering, polarity/weight and deletion-cancellation rules are frozen in ADR-015. Learning traces, plasticity and sparse activation remain later milestones.