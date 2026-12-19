# 學習、訓練與持續知識整合規格

## 1. 學習的定義

在本專案中，「學會」不等於把輸入文字保存起來，也不等於突觸權重增加。一次有效學習至少應產生以下其中一種可測改善：

- 對輸入表示形成更穩定、可區分的活動模式；
- 能從不完整線索召回相關記憶；
- 能建立經驗支持的關聯；
- 能更準確地預測後續事件或目標；
- 能在新資料加入後保留舊知識；
- 能辨識不確定性、衝突或錯誤關係。

## 2. 一次學習流程

```text
Raw Observation
      |
      v
Input Validation + Provenance
      |
      v
Modality Encoder (pluggable)
      |
      v
Representation-space Check
      |
      v
Candidate Concepts / Relations
      |
      v
Existing Memory Retrieval
      |
      v
Novelty + Ambiguity + Conflict Detection
      |
      +---- known / similar ----> Update context and association evidence
      |
      +---- novel -------------> Allocate candidate concept assembly
      |
      v
Sparse Neural Activation and Propagation
      |
      v
Local Plasticity (STDP / Hebbian / inhibition / homeostasis)
      |
      v
Prediction / Outcome / External Feedback
      |
      v
Reward-modulated update + Knowledge validation
      |
      v
Replay scheduling + Consolidation
      |
      v
Snapshot / Event log / Evaluation
```

## 3. 知識輸入與表示

### 3.1 不直接把任意文字映射成隨機神經元

原始資料必須先由 encoder 轉成具有明確版本的特徵或事件。初期可由外部模型提供語義向量、token 特徵或結構化抽取結果；之後再加入自監督 encoder。若 encoder 改版或更換，須標記新的 representation space，並透過對齊或遷移流程處理，不能直接混用向量。

### 3.2 輸入事件要帶來源

每筆觀察至少包括：

- `observation_id`；
- 模態與內容位置（原始資料 URI／hash 或資料集索引）；
- 時間戳與上下文；
- encoder ID、版本和表示空間；
- 特徵或編碼 payload；
- 來源／授權／資料集標識；
- 可選標籤與回饋；
- 隱私或保留策略標記。

不應在神經網絡內部複製保存不必要的原始大型媒體。可保存安全引用、hash、必要片段和派生特徵。

## 4. 概念識別與新知識判斷

對新輸入，系統應比較：

1. 是否有完全相同的 observation 或已知概念？
2. 是否與既有表示相似，但上下文或屬性不同？
3. 是否包含新的關係或新的角色？
4. 是否與已有主張衝突？
5. 是否只是 encoder 的噪聲、解析錯誤或未知資料？

概念識別應輸出候選集合、相似度／置信資訊、上下文和歧義，而非只輸出單一硬判斷。

### 新概念分配規則

只有在現有群組不能以可接受的區分度表示新輸入時，才申請新的神經元或群組。分配流程：

- 建立暫定 assembly；
- 限定初期神經元及連接預算；
- 透過重複、對比、預測或回饋確認其穩定性；
- 若長期無效，合併、回收或修剪；
- 保留概念 ID 和神經 assembly ID 的版本化映射。

不要將每個 token、單字、圖片或資料列都固定對應一個 neuron。

## 5. 神經可塑性機制

### 5.1 STDP

按 pre/post spike 的時間差更新突觸。可先實作雙指數 trace 的簡化 pair-based STDP，並以配置參數控制時間常數和增減強度。公式、時間單位、正負號慣例和權重上下限必須在程式和測試一致。

STDP 的作用範圍是脈衝時間關係，不是語義真偽判斷。對於不同神經元模型，STDP 需透過規則接口適配。

### 5.2 Hebbian 類學習

用於統計共同活動與關聯證據。必須配合：

- 權重上限／下限；
- 權重正規化或競爭；
- 活動率穩態調節；
- 防止高頻背景活動無限增強；
- 區分共同出現與方向性預測。

可將 Oja 類正規化或其他受控規則列為實驗分支，不在未比較前宣稱某一規則是最佳方案。

### 5.3 短期與長期可塑性

短期突觸動態用於模擬短時間內的易化／抑制；長期權重用於持續記憶。兩者應採獨立狀態，避免把短暫活動直接寫成永久記憶。

### 5.4 Eligibility Trace 與獎勵調節

先保存突觸近期活動的 eligibility trace；當延遲的外部評分或預測結果到達時，再用獎勵／誤差訊號調節這些 trace。回饋來源、時間和信心需記錄。沒有可靠回饋時，不應把系統自己的猜測當成正確獎勵。

### 5.5 Homeostasis

控制神經元活動率、膜電位基線、閾值和局部興奮／抑制平衡，避免：

- 大量神經元持續過度激活；
- 大量神經元永遠不激活；
- 突觸權重爆炸或全部衰減至零；
- 單一 assembly 壟斷所有輸入。

### 5.6 結構可塑性

新連接候選可根據以下證據產生：

- 重複的時間關聯；
- 穩定的共同活動；
- 預測改善；
- 外部回饋；
- 概念／關係整合層提出的候選連接。

生長時須遵守區域配額、每節點連接上限、去重、冷卻時間和全局記憶體預算。修剪不能只看「最近沒有活動」，還要考慮長期重要性、重放價值、來源可信度和是否有替代路徑。

## 6. 預測與誤差學習

系統可為活動 assembly 建立可測預測任務，例如下一個事件、缺失概念、關係對象或下一段感知特徵。預測目標要由任務明確定義，避免「預測任何東西」變得不可驗收。

預測誤差可調節：

- 對應 assembly 的突觸權重；
- 概念表示的可分性；
- 候選關係的置信度；
- encoder／alignment 層的訓練訊號（若該模組支援）；
- 之後的重放優先級。

預測正確不必然證明事實正確，特別是訓練資料有偏差或來源互相抄錄時。需使用保留測試資料、來源多樣性及外部驗證。

## 7. 記憶重放與持續學習

建立 replay buffer，存放具代表性、具來源、重要或容易遺忘的觀察／任務。抽樣時兼顧：

- 新近資料；
- 長期未重放的舊知識；
- 高不確定性或有矛盾的案例；
- 罕見但重要的概念；
- 能區分相似概念的反例；
- 評估集要求的關鍵樣本。

重放不是無條件反覆加強權重。每次重放需保持原始標註和來源；重放策略要監控過度擬合及偏置放大。

## 8. 知識可信度與矛盾

對每項語義主張，至少區分：

- `candidate`：尚未驗證的抽取結果；
- `supported`：有來源或測試支持；
- `disputed`：存在相反主張或證據；
- `rejected`：已被評估流程否定；
- `superseded`：在時間或上下文上已被更新。

信心不是事實機率的自動保證。須記錄評分方法、校準狀態與來源類型。時間敏感資料要支援有效期間，避免把舊事實當作永恆事實。

## 9. 自主性逐步增加

- **受監督階段：**人類或可靠測試集提供目標答案與評分。
- **自監督階段：**利用遮蔽恢復、下一事件預測、跨模態對齊、對比學習等自身可產生的訓練訊號。
- **受限制探索階段：**系統提出問題、選擇重放內容或要求更多資料；所有動作有成本與權限限制。
- **自主評估階段：**系統能估計不確定性、選擇測試、發現矛盾並提出修正候選，但重要知識變更仍需可稽核。

不可將「自主」解釋成允許系統無限制修改核心程式、讀取任意檔案或執行外部命令。

## 10. 建議學習事件序列

每次學習至少產生可記錄事件：

1. `ObservationReceived`
2. `RepresentationProduced`
3. `ConceptCandidatesResolved`
4. `MemoryRetrieved`
5. `NoveltyAssessed`
6. `ActivationStarted`
7. `SpikePropagationCompleted`
8. `PlasticityUpdateProposed`
9. `StructuralUpdateProposed`
10. `PredictionIssued`（若適用）
11. `FeedbackReceived`（若適用）
12. `KnowledgeStatusChanged`（若適用）
13. `ReplayScheduled`（若適用）
14. `LearningEpisodeCommitted`

若中途失敗，事件日誌應能識別未提交操作，並避免只更新了一半的持久化狀態。
