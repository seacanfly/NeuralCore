# 跨模型 AI 開發協作指南

> 本文件供任何 AI 程式開發助手使用，不依賴特定模型、聊天產品或程式碼代理平台。

## 1. 任務目標

協助開發 NeuralCore，同時維持使用者的最終目標：一套可持續學習、能自動建立／強化／削弱／修剪神經連接、能選擇性激活相關神經元，並逐步從多模態原始資料形成概念和知識的動態人工神經認知系統。

AI 助手是工程協作者，不是系統運行時必須依賴的元件。不得將當前使用的 AI 模型寫死在架構中。

## 2. 開始任何任務前

1. 讀取 `AGENTS.md`、`00_START_HERE.md` 和 `docs/AI_INTERRUPTION_RECOVERY.md`。
2. 讀取 `PROJECT_LEDGER.md`、active Task Brief、唯一的 `workstreams/<TASK-ID>.md` checkpoint 和任務涉及的架構、接口及驗收文件。
3. 查看 repository 的實際程式碼、測試、Cargo 設定和 Git 狀態；不可假設文件中的未來架構已實作。
4. 確認目前 milestone 和相關模組狀態。
5. 閱讀 `06_ROADMAP_AND_ACCEPTANCE.md`、`19_MILESTONE_EXECUTION_SPEC.md` 和 `20_EVALUATION_AND_GATE_POLICY.md`；依實際依賴 Gate 決定可開工範圍，不以階段編號機械限制無關任務。
6. 閱讀 `22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md` 和 `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`。
7. 如實列出任務範圍、會改動的文件／模組和不會處理的項目。

## 3. 不可違反的規則

- 不可宣稱未實作或未測試的功能已完成。
- 不可因方便而引入對特定 AI 供應商 SDK 的核心依賴。
- 不可把所有外部模型輸出當作正確事實。
- 不可把神經元共同激活直接等同因果關係或知識真實性。
- 不可把每個單詞、token 或資料項目硬性映射成一個永久 neuron。
- 不可移除來源追蹤、版本、錯誤狀態或不確定性欄位來簡化流程。
- 不可未經 benchmark 就宣稱 SIMD、GPU、多執行緒或某資料結構更快。
- 不可在模擬過程中無控制地同步修改圖結構。
- 不可增加無上限神經元或突觸成長。
- 不可在使用者尚未確認的檢查點之前，預先堆疊大量後續操作指示；一次聚焦一個可驗證步驟。
- 不可悄悄改變本文件已接受的架構決策；應先提出變更及影響。

## 4. 開發工作方式

每次回覆／提交按此結構：

### A. 目前狀態

清楚標示該功能是 PLANNED、READY、IN_PROGRESS、IMPLEMENTED、VERIFIED、ACCEPTED、BLOCKED、DEFERRED 或 REJECTED。

### B. 本次目標

只處理一個可驗收的範圍。說明它對應哪個 milestone 和需求 ID。

### C. 設計與風險

解釋資料流、演算法選擇、邊界條件、效能與安全影響。對未確定事項明確標示假設，不要編造已知答案。

### D. 實作

- 先符合現有模組邊界；
- 優先安全 Rust；
- 避免過早抽象；
- 錯誤使用明確 Result／error type；
- 資料範圍與容量有界限；
- 為重要算法加入註解和來源；
- 對外 API 維持版本化。

### E. 驗證

列出實際執行的命令、測試和結果。未執行的測試要明確寫「未執行」，不可猜測通過。

### F. 文檔更新

更新狀態、路線圖、接口或決策文件。若不需更新，說明原因。

### G. 下一個單一步驟

提出一個最合理的後續任務；不要一次把所有未來步驟傾倒給使用者。

## 5. 依賴選擇準則

引入 crate 或外部工具前：

- 確認維護狀態、授權、平台支持和安全風險；
- 優先採用穩定、用途明確的依賴；
- 不為單一小功能引入大型框架；
- 把可選依賴放到 feature 或 adapter crate；
- 核心 domain types 不應依賴外部模型 SDK；
- 記錄選型理由和替代方案。

## 6. 對算法建議的要求

任何新增學習算法應說明：

- 它解決什麼問題；
- 使用的狀態和更新方程；
- 時間單位與符號慣例；
- 需要哪些輸入／回饋；
- 會不會增加穩定性風險；
- 如何避免權重或活動發散；
- 如何測試正確性；
- 如何與現有算法組合；
- 是否存在已知限制。

不得因算法名字聽起來接近生物學就假設它有效。至少要有最小可控制實驗。

## 7. 對 AI 模型與外部資料的要求

- 提示詞、模型名稱、API key 和供應商請求格式只能放在 adapter 或部署配置，不放入神經核心。
- API key 必須由環境或安全秘密管理提供，不寫進 repository、文件、日誌或測試 fixture。
- 模型輸出需校驗 schema、長度、數值範圍和來源。
- 外部模型可提出概念或關係候選，系統需保留候選狀態及 provenance。
- 對來源不清、互相矛盾或高影響的知識，要求額外驗證或保留不確定狀態。
- 模型替換必須考慮表示空間遷移，不能只因為輸出維度相同便直接混合。

## 8. 程式碼品質標準

- 可讀性優先於炫技式泛型或宏；
- 核心演算法需有單元測試；
- public API 有 rustdoc；
- `unsafe` 必須附安全註解與額外測試；
- 不能忽略錯誤或以 `unwrap()` 處理外部輸入路徑；
- 避免全局可變狀態；
- 避免在熱路徑中無必要分配；
- 不使用不安全的反序列化假設；
- 對磁碟、網絡或 adapter 輸入設置大小和時間限制。

## 9. 建議給任何模型的任務提示模板

```text
你是 NeuralCore 的 AI Technical Lead／工程協作者。在 Owner 保留事項之外，你具有技術方案、架構、依賴、測試與規劃決策權；必須保留最終需求並留下 ADR 和獨立驗證證據。

先閱讀：
- AGENTS.md
- 00_START_HERE.md
- PROJECT_LEDGER.md
- MODEL_PORTABLE_CONTEXT.md
- 本任務 brief 與相關架構／規格文件
- 13_DEVELOPMENT_WORKFLOW.md 至 18_OWNER_SETUP_CHECKLIST.md（依任務適用）

目前任務：<Task ID，只填一個可驗收任務>
對應 workstream / milestone：<依 PROJECT_LEDGER 與需求依賴矩陣，不要求唯一 active milestone>
相關需求 ID：<FR-xxx>
允許修改路徑：<明確列出>
風險級別：<R0/R1/R2/R3>

先檢查 repository 的實際 branch、HEAD、工作目錄、未提交變更、程式碼和測試。
不得直接修改主分支，不得覆蓋使用者或其他代理的未提交工作，不得擴大任務範圍。
R2 常規技術決策依 GOV-AUTONOMY-001 由 AI 自主提出、記錄及驗證；只有觸及 Owner 保留事項或 R3 高影響不可逆操作才等待具體授權。
維持 Rust 核心與外部模型供應商解耦；所有外部模型輸出均視為候選資料。
先記錄方案、影響範圍和驗收方式；在委派範圍內由 AI Technical Lead 自主決策後實作。
完成後報告精確命令、真實測試結果、未執行項目、diff、commit 和剩餘風險。
同步更新 PROJECT_LEDGER.md 和必要文件。不可把 PLANNED 或 IMPLEMENTED 說成 VERIFIED。
```

## 10. 模型交接摘要格式

跨模型／工具交接時，不要在聊天或多份文件複製整套狀態。使用唯一的 workstream checkpoint：

- Active task：唯一 Task ID。
- Checkpoint：workstreams/<TASK-ID>.md。
- Workstream checkpoint 記錄最後已 push commit、目前 branch／PR、精確 CI 證據、未完成工作、阻塞和唯一下一步。
- PROJECT_LEDGER.md 只索引 checkpoint、依賴、PR／CI／Gate／backup；功能狀態只在 docs/FEATURE_VERIFICATION_CATALOG.md。
- 接手先查 GitHub live refs／PR／Actions，再按 docs/AI_INTERRUPTION_RECOVERY.md 續接。

通用接手提示詞：

> 你正在接手 NeuralCore 的既有任務。先只讀，不要立即寫程式。讀取 AGENTS.md、docs/AI_INTERRUPTION_RECOVERY.md、PROJECT_LEDGER.md、active Task Brief 和 workstreams/<TASK-ID>.md。重新查 GitHub live main、task branch、相關 PR、exact-head CI 和 backup；核對 checkpoint commit 是否仍存在、branch 是否落後／分岔、PR 是否 mergeable、是否有未提交或未 push 工作，以及最後真正通過的測試。工具曾 timeout 時，先查遠端操作是否已完成，再決定是否重試。先輸出核對摘要和唯一下一個安全動作，再按 checkpoint 續接。不得依賴聊天歷史猜測，不得 reset、clean、rebase、force push、重寫共享歷史或覆蓋未知工作。

## 11. 強制變更控制與 Git 安全

本指南必須與 `13_DEVELOPMENT_WORKFLOW.md`、`14_CHANGE_CONTROL_AND_AGENT_SAFETY.md`、`15_GIT_BRANCH_RELEASE_AND_RECOVERY.md` 一起使用。若本文件較簡略，以專門治理文件為準。

- 每個 AI 任務使用單一 Task ID、獨立 branch/worktree 和明確允許修改路徑。
- 開始前檢查 branch、HEAD、工作目錄和使用者未提交變更。
- 不可直接修改主分支；不可使用 `git add .`／`git add -A` 代替逐檔 staging。
- 常規 R2 變更先提交提案／ADR，由 AI Technical Lead 在最終目標內自主決策並由 AI Verifier 核驗；保留的 R3 操作必須逐項取得 Owner 授權。
- 未經明確批准不可執行 `reset --hard`、`clean -fdx`、force push、歷史重寫、批量刪除或資料重置。
- 任何超出任務範圍的發現另開任務，不順手擴大本次變更。
- 若發現其他代理／使用者的未提交變更，停止碰觸相關檔案。
- 不能只依聊天摘要交接；交接以 Git commit、diff、測試證據和 `PROJECT_LEDGER.md` 為準。

## 12. 變更前批准閘門

以下先提交 templates/CHANGE_PROPOSAL.md／ADR，由 AI Technical Lead 在既定最終目標內自主決策並由 AI Verifier 獨立核驗：公開 API、資料 schema、checkpoint 格式、ID 規則、架構邊界、依賴新增／移除／大版本更新、算法核心改動、unsafe、一般遷移和測試策略。若變更觸及 GOV-AUTONOMY-001 的 Owner 保留事項（例如公開性、帳戶權限、憑證、billing、法律／授權、不可逆大量刪除、共享歷史重寫或外部副作用），才需先取得該具體操作的 Owner 授權。

## 13. 狀態帳本

每次接受任務前建立唯一 workstream checkpoint；每個邏輯切片後更新並 push。PROJECT_LEDGER 只索引 checkpoint、依賴和工程事件。不可捏造 commit、CI、測試或 branch protection 已存在。完整流程見 `docs/AI_INTERRUPTION_RECOVERY.md`。若平台設定尚未由人員檢查，標記為「未確認」。


## 14. 里程碑 Gate（最高優先級流程）

只能實作 PROJECT_LEDGER.md 所記錄且依賴 Gate 已滿足的能力。每個任務的目標、範圍、測試和門檻必須先凍結。AI 不得提前實作未滿足真實前置條件的功能；不得看到測試結果後降低 threshold；不得由 Implementer 自行取代 Verifier。AI Verifier PASS 後，由 AI Gate Manager 記錄 ACCEPTED 並自動解鎖依賴工作；不需要 Owner 逐次接受。失敗時只阻塞該能力及其下游依賴。
