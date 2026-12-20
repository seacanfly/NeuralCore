# 測試策略、評估指標與效能基準

## 1. 基本原則

- 每個學習算法都必須有最小可控制實驗。
- 每個 benchmark 必須有固定資料切分、隨機種子、參數和版本。
- 評估集不能被當作訓練資料重放。
- 同時評估新知識能力和舊知識保留能力。
- 不用 neuron count、synapse count 或訓練時長單獨代表學習成果。
- 數值結果需記錄平台、CPU/GPU、RAM、編譯模式、執行參數及資料規模。

## 2. 單元測試

### 神經元

- 靜息狀態在沒有輸入時的行為；
- 輸入低於閾值不發放；
- 輸入達閾值時發放；
- spike 後 reset 正確；
- 不應期期間行為正確；
- 膜電位和參數 NaN／Infinity／極端值處理；
- 不同時間步長的數值穩定性。

### 突觸與傳播

- source、target 和方向正確；
- 權重及 delay 對輸入影響正確；
- 抑制性邊符合符號慣例；
- 不重複建立相同邊；
- 刪除或回收節點後不存在懸空邊；
- 事件佇列在相同時間戳下有明確順序規則。

### 可塑性

- pre/post 時序兩側的 STDP 更新方向；
- trace 衰減；
- 權重上下限；
- 獎勵調節的延遲影響；
- homeostasis 對過度／不足活動的反應；
- 固定輸入序列下結果可重現。

### 記憶與知識

- 同一來源重複輸入的 idempotency；
- 新來源不覆蓋舊來源；
- 衝突主張保持並存；
- 查詢可回溯 evidence；
- snapshot-load 後 ID、權重和版本一致；
- encoder space 不相容時拒絕錯誤操作。

## 3. 整合測試

至少建立以下小型測試場景：

1. 兩個神經元透過突觸傳播 spike。
2. 重複時間關聯使指定突觸增強。
3. 反向時間關係按規則削弱突觸。
4. 無用連接在受控條件下被修剪。
5. 相同刺激能重現相近的活動 assembly。
6. 不同刺激不會全部激活同一群組。
7. 新概念可以形成候選 assembly 並連接舊概念。
8. 新任務學習後，重放能改善舊任務保持率。
9. 矛盾資料不會被簡單覆蓋。
10. 外部 encoder 斷線或逾時，不影響已提交的核心狀態。

## 4. 學習能力指標

| 指標 | 目的 | 解讀注意 |
|---|---|---|
| Recall Precision / Recall@K | 回憶正確性 | 需定義正確相關項目 |
| Association Accuracy | 關聯是否正確 | 防止只記住共現頻率 |
| Top-K Activation Precision | 激活集合是否相關 | 也要測漏掉的相關神經元 |
| Activation Sparsity | 每次激活比例 | 太稀疏也可能丟失資訊 |
| Generalization Score | 新組合泛化 | 測試組合需與訓練隔離 |
| Prediction Accuracy / Calibration | 預測品質及信心校準 | 檢查錯誤高信心預測 |
| Continual Learning Retention | 舊任務保留 | 與新任務學習效果一起報告 |
| Contradiction Detection | 矛盾識別 | 不把真實分歧一概視為錯誤 |
| Provenance Coverage | 來源可追溯程度 | 沒有來源的知識需標記 |

## 5. 持續學習測試設計

建立至少三批有先後順序的任務：A、B、C。

1. 先訓練 A，記錄 A 的基線表現。
2. 訓練 B，重新測 A 和 B。
3. 訓練 C，重新測 A、B、C。
4. 啟用 replay／consolidation，再重做相同序列。
5. 比較各任務前後表現、模型大小、重放成本和推理成本。

報告需包含：平均表現、最差任務、遺忘量、學習新任務的速度、記憶體和活動稀疏度。不可只報告最後一個任務的分數。

## 6. 性能指標

- 每秒處理的輸入事件數；
- 每秒 spike 數；
- 每個 active neuron 的平均傳播成本；
- 平均／尾端事件延遲；
- 記憶體：每 neuron、每 synapse、索引和快照；
- 活動神經元比例；
- 平均出度／入度及其分布；
- 新建／修剪邊的成本；
- checkpoint 時間和載入時間。

所有效能報告先測單執行緒參考實作，再比較優化版本。優化版本必須保持功能正確性或明確記錄允許的數值誤差。

## 7. 穩定性與長時間測試

- 長時間連續輸入；
- 突然大量資料輸入；
- 外部 adapter 反覆失敗；
- 快照期間中止；
- 磁碟空間不足；
- 大量相似或重複資料；
- 極端高活動率；
- 長期不使用的神經元與突觸；
- 儲存格式升級和舊快照遷移。

需確認不會無界記憶體增長、資料半提交、ID 錯誤重用、數值發散或無法恢復。

## 8. 最低發布門檻

任何版本標記為 `VERIFIED` 前：

- 所有相關單元與整合測試通過；
- 新增公開 API 有文件；
- 資料格式有版本；
- 沒有未解決的高嚴重度錯誤；
- benchmark 和測試環境可重現；
- AI／模型 adapter 故障不會破壞神經核心狀態；
- 相關狀態文件已更新。


## 9. 強制 Gate 與 Benchmark 凍結

所有新階段必須先依 `templates/BENCHMARK_SPEC.md` 凍結資料、checksum、train/validation/test 切分、seed、baseline、metric 和 threshold。詳細規則以 `20_EVALUATION_AND_GATE_POLICY.md` 為準；逐階段測試以 `19_MILESTONE_EXECUTION_SPEC.md` 為準。任何 mandatory criterion 未通過，該階段維持 BLOCKED，不可開始下一階段。AI Technical Lead 可在查看結果前提出版本化門檻修訂，並由 AI Verifier 獨立核驗；不得事後降低門檻。AI Gate Manager 可在全部 mandatory criteria 通過且 Verifier PASS 後記錄 ACCEPTED，不需要 Owner 逐次簽核。


## 10. 測試先行（TDD）與 Owner 功能表

正式功能預設先定義 acceptance cases，再採 RED → GREEN → REFACTOR：
- RED：先新增測試，確認因預期功能不存在而失敗；
- GREEN：實作最小行為令測試通過；
- REFACTOR：整理程式，保持測試通過；
- REGRESSION：執行受影響模組和整個 workspace 的回歸。

不是一次寫完全部測試才開工；完整驗收矩陣先凍結，再逐個小行為循環。未知算法可先做隔離研究原型，但正式版本在 production implementation 前必須凍結測試。舊程式先做 characterization tests。

每項功能只允許在 `docs/FEATURE_VERIFICATION_CATALOG.md` 有一列，這是全 Repository 唯一功能進度表。該列必須說明功能目的、實際交付、測試目的和證據，並直接連到使用 `templates/FEATURE_VERIFICATION_CARD.md` 建立的自足操作手冊。README、Ledger、Status、Roadmap 和報告不得複製功能表；操作手冊必須完整包含前置、版本、branch、目錄、命令、每項測試目的、預期結果和 exit code。詳見 `docs/FEATURE_VERIFICATION_STANDARD.md`。

測試 PASS 不代表 feature ACCEPTED；功能狀態、測試狀態、PR merge、AI Verifier 和 Gate 必須分別記錄。Demo／Benchmark 不得冒充 correctness test。
