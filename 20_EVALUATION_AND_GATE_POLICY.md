# 評估、Benchmark 與里程碑 Gate 證據政策

> 文件版本：0.4.0  
> 目的：讓不同 AI 使用同一套測試資料、指標、門檻和證據判斷成果，避免「各自認為完成」。

## 1. 不可違反的評估原則

1. **先定義，後實作：**每個主要目標開始前先建立 Benchmark Specification，凍結資料 checksum、切分、seed、baseline、metric、threshold 和執行命令。
2. **不可用展示案例替代測試：**demo 只說明如何使用，不是驗收證據。
3. **不可用訓練資料驗收：**重要學習能力必須使用未參與訓練或 replay 的 holdout。
4. **不能只測成功面：**每個功能需測正常、邊界、錯誤、噪聲、資源上限和故障路徑。
5. **不可事後移門檻：**看到結果後不得修改門檻讓它通過；門檻錯誤需版本化提案，使用新 holdout 重測。
6. **同時測收益和副作用：**例如稀疏激活同時測 Recall 和 False Activation；成長同時測有效增邊和錯誤增邊；遺忘同時測舊任務保持與新任務學習。
7. **實測才可宣稱：**未跑測試標記 `NOT RUN`；環境不支援標記 `BLOCKED`，不可推測結果。
8. **獨立驗證後由 AI 驗收：**實作者不得只憑自己的敘述批准交付。AI Verifier 必須對照凍結規格和原始證據獨立給出 PASS；AI Gate Manager 才可記錄 ACCEPTED 並解鎖下一階段。依 GOV-AUTONOMY-001，不需要 Owner 手動簽核。

## 2. Benchmark Specification 必填欄位

每個 benchmark 必須使用 `templates/BENCHMARK_SPEC.md`，至少包含：

- Benchmark ID、版本、對應 milestone 和 requirement IDs；
- 要驗證的假設和失敗條件；
- 資料來源、授權、checksum、生成程式版本；
- train／validation／test／holdout 切分規則；
- 固定 random seed 列表；
- baseline／ablation；
- metric 定義、計算方式、單位和 threshold；
- 硬體、OS、Rust toolchain、編譯模式和參數；
- 一鍵或明確可重現命令；
- 預期報告格式、允許誤差和 N/A 規則。

## 3. 指標定義要求

任何指標名稱都必須附可執行定義，不能只寫「準確率良好」：

- **Recall@K：**每個 query 的相關答案是否出現在前 K 名，並明確 micro/macro average。
- **Precision@K：**前 K 名中相關項的比例。
- **False Activation Rate：**不相關節點中被激活的比例；分母範圍需固定。
- **Activation Sparsity：**每次活動節點數／允許候選節點數，另報全圖比例。
- **Forgetting：**任務在後續階段的分數相對於其學完當下的下降量；須列出每個任務。
- **Retention：**舊任務目前分數／其學完當下分數；若原始分數為零或接近零，需另定義。
- **Prediction Accuracy：**明確預測單位和評估方式；不平衡資料同時提供 balanced accuracy 或合適指標。
- **Calibration：**說明 confidence 來源和 binning／ECE 計算。
- **False Connection Rate：**建立但不符合合成 ground truth 或預先定義任務關係的邊比例。
- **Provenance Coverage：**有有效來源或明確標為 hypothesis 的持久化知識比例。
- **Throughput／Latency：**同時提供處理量、p50/p95、輸入規模和資源成本。

## 4. 測試層級

| 層級 | 驗證內容 | 執行時機 |
|---|---|---|
| Unit | 方程、資料結構、邊界、錯誤處理 | 每次相關修改 |
| Property / invariant | ID 不混淆、權重有界、budget 不超限、無 dangling edge | 每次核心修改與 CI |
| Integration | 模組之間的資料與事件契約 | 每次跨模組修改 |
| Determinism | 固定輸入／seed 的可重現性 | 每次核心修改 |
| Learning benchmark | Recall、prediction、novelty、retention 等 | 每個學習 Gate |
| Regression | 已接受階段的既有能力 | 每個 Gate、每次發布 |
| Performance | throughput、latency、memory、scale | 指標／資料結構變更和擴展 Gate |
| Soak / fault injection | 長時間、磁碟錯誤、adapter 失敗、快照中斷 | persistence、release、scale Gate |

## 5. 數值門檻管理

- `19_MILESTONE_EXECUTION_SPEC.md` 中列出的數值是目前最低 Gate 基線。
- 若資料集、平台或模型特性令某門檻不合理，必須在該階段 READY 前提交 `CHANGE_PROPOSAL`，說明原門檻為何無效、替代門檻如何更好、對最終目標有何影響。
- 不可以在 benchmark 跑完、看見失敗分數後才降低門檻。
- 研究階段可設定「假設是否獲支持」而非強制性能必須達標；但研究過程和結論仍要可重現。
- 涉及多個 seed 的指標要報平均、標準差和各 seed 結果，不得只挑最佳 seed。

## 6. Gate Review 所需證據

每個 Gate Review 至少附：

1. 對應的 milestone 和需求 ID。
2. 凍結的 task brief 和 benchmark spec 版本／checksum。
3. 實際變更 commit、branch、完整 diff 摘要。
4. 所有測試命令原文及 exit code。
5. 測試和 benchmark 原始輸出／機器可讀結果。
6. 未通過項目、未執行測試和限制。
7. 資源／性能報告（如適用）。
8. ADR／schema migration／API 文件更新。
9. 風險和回滾方法。
10. AI Verifier 的獨立結論（PASS／FAIL／BLOCKED），AI Gate Manager 的 ACCEPTED／REJECTED 決定及其依據（無需 Owner 簽核）。

## 7. 允許的 Gate 決議

- `ACCEPT`：所有必過條件通過，AI Verifier 獨立核實後由 AI Gate Manager 記錄，允許解鎖下一階段。
- `REJECT`：一項或多項必過條件未通過，留在目前階段修復。
- `BLOCKED`：缺少硬體、資料、權限或決策，不能作結論。
- `ACCEPT_WITH_DEFERRED_ITEMS`：只有非核心、事前明確標成可延後的項目可用；必須列出責任人與期限。不得用於任何必要 Gate criterion。
- `RESEARCH_HYPOTHESIS_NOT_SUPPORTED`：研究流程完整但假設失敗；只接受研究報告，不接受該能力，也不解鎖下一階段。必須留在目前研究 milestone，提出新假設繼續測試，除非使用者正式修改最終目標。

## 8. 防止測試「為了通過而被修改」

- 評估集、期望輸出和生成腳本放在受版本控制的位置，checksum 記錄在 benchmark spec。
- 改測試預期值、測試資料或 threshold 屬於至少 R2 變更：AI Technical Lead 必須在重跑前提出版本化 Change Proposal／ADR，說明原因、影響和新 checksum；AI Verifier 獨立確認變更合理。禁止在觀察到結果後降低 threshold 以取得 PASS。
- 若修正測試本身的 bug，保留舊版、說明錯誤及影響，再產生新版本資料和 checksum。
- 不可刪除 flaky test 以讓 CI 通過；先找出非確定來源並修復，或由 AI Technical Lead 提交 quarantined 提案、AI Verifier 核對風險後由 AI Gate Manager 記錄接受期限和回補條件。
- 重要學習 benchmark 的 test split 不可用於 replay、超參數調整或提示設計。

## 9. 發布前最終檢查

發布前須確認：所有依賴 Gate 都是 ACCEPTED；所有 benchmark 版本可重跑；無未解決 Critical／High 問題；快照可恢復；API/schema 版本和 migration 已文件化；跨平台矩陣通過；所有限制和 Known Issues 已列明；AI Verifier 確認證據，AI Gate Manager 記錄 release acceptance。對外公開發布仍依 GOV-AUTONOMY-001 保留邊界處理。


## 10. 正式功能採用 TDD（Test-Driven Development）

正式功能預設採「先定義驗收案例，再測試先行，最後實作」：

1. 在實作前凍結功能行為、test cases、fixture／seed、expected output、metric 和 threshold。
2. 對下一個小行為先新增測試並執行 RED；必須確認失敗原因是功能尚未存在，而非測試編譯或 fixture 錯誤。
3. 寫最小實作讓測試 GREEN。
4. 重構後重跑單項測試，再執行模組回歸和 workspace regression。
5. 每個測試須在該功能的自足操作手冊列出「測什麼、為什麼要測、完整輸入／前置、預期結果、精確命令和實際證據」；操作手冊必須由唯一功能進度表直接連結，不得把前置分散在其他文件。

TDD 是小步循環，不要求一次寫完所有測試才寫所有程式。完整 acceptance matrix 必須先凍結，實作時逐項 RED → GREEN → REFACTOR。

研究假設未知時允許隔離 exploratory spike，但不可把 spike 當正式功能；研究結論形成後，必須先凍結正式測試，再開始 production implementation。接手無測試的舊程式時，先寫 characterization tests。Benchmark 必須先凍結 fixture／metric 並量 baseline，再做優化。

AI Verifier 必須檢查測試是否對應需求，而不是只看測試數量或 CI 是否綠燈。若有 mandatory requirement 沒有測試，須有明確 N/A 理由或標記 BLOCKED；不得默認通過。
