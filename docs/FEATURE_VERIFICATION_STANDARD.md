# 功能進度唯一來源與自足測試操作手冊標準

> 版本：2.0.0  
> 適用範圍：所有 AI 模型、程式代理、IDE 助手、自動化流程及人工貢獻者。  
> 強制程度：MUST／MUST NOT 規則；由 AGENTS.md 和 Documentation CI 強制執行。

## 1. 唯一來源原則（最高優先）

**全 Repository 只有一份逐功能進度表：docs/FEATURE_VERIFICATION_CATALOG.md。**

這份 Catalog 是功能狀態、功能是否已交付、功能價值摘要和驗收證據索引的唯一來源。任何其他文件都不得建立、保留或維護第二份逐功能狀態矩陣。

- README：只能說明專案是什麼並提供 Catalog 連結。禁止複製功能狀態、完成度、逐功能測試或手動命令。
- PROJECT_LEDGER.md：維護工程交接、任務依賴、commit／PR／CI／Gate 和操作證據；不得複製逐功能狀態表。
- 01_PROJECT_STATUS.md：維護工程基線、CI／Repository 狀況和治理摘要；不得維護另一份逐功能狀態表。
- 06_ROADMAP_AND_ACCEPTANCE.md：維護階段依賴、解鎖條件和規劃；里程碑規劃表不是功能進度表，不得重複 Catalog 的每項功能狀態。
- MODEL_PORTABLE_CONTEXT.md、Task Brief、PR 描述、Implementation Report 和聊天回報：可以摘要任務範圍或當次變更，但必須引用 Catalog；不得長期複製完整功能狀態。
- Feature test guide：只負責完整解釋該功能怎樣測，不另建一份跨功能進度表。

遇到文件需要顯示功能目前狀態時，只寫一句話並連結 Catalog。不得因為「方便閱讀」而複製表格；複製便會形成多個來源，必須拒絕這種做法。

## 2. Catalog 的每一列必須回答什麼

每項可獨立驗收的能力一列，至少要讓 Owner 看懂：

1. 功能做什麼，以及為什麼需要；沒有它會有什麼問題。
2. 實際已交付的行為；明確區分已實作、已驗證、已接受和尚未完成。
3. 測試在防止哪一類錯誤；不能只堆測試名稱或報告「有 15 個測試」。
4. 連到哪一份完整的自足測試操作手冊。
5. 當前證據、精確 tested commit／PR／CI／Verifier／Gate，以及仍然存在的缺口。

一個 milestone 含多項獨立功能時必須拆列。例如 M03 的 generation-safe ID、稀疏圖／突觸生命週期、延遲事件排程不得合併成一項籠統的「M03 完成」。

## 3. 測試操作手冊必須自足（不能要求 Owner 到處找前置）

**每項已實作或正在實作的功能，Catalog 對應列必須連到一份完整操作手冊。** 手冊使用 templates/FEATURE_VERIFICATION_CARD.md 建立，放在 docs/verification/。

手冊必須能在完全不閱讀其他文件的前提下，讓 Owner 照著做完該功能的測試。至少包含：

1. **這項測試在做什麼：**用簡單中文說明功能用途、為什麼需要測。
2. **完整前置條件：**支援的 OS、工具與精確版本、需要的帳號／資料／設備、必要環境變數；不需要的項目也要明確寫出。
3. **Repository 和分支：**從私有 repo clone 到本機的完整命令，或明確寫出既有 clone 的起點；指定要測的 branch 和 commit。不能只說「切到正確分支」。
4. **工作目錄：**明確指出命令從 Repository 根目錄還是某個子目錄執行。
5. **完整命令：**所有必要參數都要列出。不能要求 Owner 自行補參數、猜檔案路徑或從另一份文件找命令。
6. **逐項測試目的：**每個測試案例要說它要抓哪一種錯誤／保護哪項行為。只列測試名稱不合格。
7. **預期結果：**每個操作要說明正常輸出、關鍵欄位、exit code；硬體相關數值要說明哪些會隨環境變動。
8. **失敗時怎麼回報：**明確指出需提供的錯誤輸出、測試名稱、commit、OS 和工具版本；不得讓 Owner 猜下一步。
9. **測試類型：**區分 automated test、manual smoke、Demo 和 Benchmark，不得混稱。
10. **限制：**功能只在 PR branch 時，醒目標示未合併狀態；沒有手動入口時直說，絕不可虛構命令。

若手順很長，允許把複雜功能拆成獨立手冊或章節；但每份被連結的手冊都要包含自己需要的所有前置條件。不能將「環境準備」集中放在另一文件，然後要求 Owner 自行拼接。

## 4. 什麼可以重複、什麼不可以

| 內容 | 是否允許出現在多處 | 規則 |
|---|---|---|
| 逐功能狀態／完成度矩陣 | ❌ 不允許 | 只存在 FEATURE_VERIFICATION_CATALOG.md。 |
| 功能用途與已交付內容 | ⚠️ 限制重複 | Catalog 只放易讀摘要；詳細原理可在設計文件中說明，但其他文件不得維護第二份狀態。 |
| 完整測試手順與前置條件 | ❌ 不允許分散 | 每項功能指定一份自足操作手冊；README、Catalog、Build Guide 不複製命令清單。 |
| 測試源碼／CI 原始結果 | ✅ 可以 | 程式碼和 CI 本身是證據來源；Catalog 及操作手冊引用精確路徑／run。 |
| 專案階段依賴／Gate | ✅ 可以 | Roadmap 和 Ledger 可管理工程流程，但不得複製功能進度矩陣。 |
| 當次 PR 摘要 | ✅ 可以 | PR 只說本次改動，需連到 Catalog／操作手冊，不當成永久進度表。 |

## 5. 自動測試的設計與說明

測試不是為了增加數量或取得綠色勾勾。每個測試案例都應說明能抓到哪一種錯誤：

| 類型 | 目的 | 典型內容 |
|---|---|---|
| Unit test | 單一零件計算是否正確 | 方程、邊界、閾值、欄位和錯誤處理 |
| Integration test | 零件接起來是否仍正確 | 神經元、突觸、事件和模組互動 |
| Property／Invariant | 不變規則是否一直成立 | ID 不混淆、預算不超限、無懸空邊 |
| Error／Negative test | 錯誤是否安全處理 | 非法輸入、重複 ID、資源不足 |
| Determinism test | 相同輸入是否得到相同結果 | 固定 seed、排序、重複運行 |
| Regression test | 新功能是否弄壞舊功能 | 已接受能力的行為 |
| Demo／Smoke test | 人能否觀察到功能行為 | 可讀輸出；不能取代 correctness test |
| Benchmark | 規模增加時成本如何變化 | 時間、存取量、記憶體、吞吐量 |

每個測試需凍結或記錄輸入、fixture／資料版本、seed、預期結果和單位。涉及學習效果時，要同時看收益與副作用，例如 Recall@K 不可單獨使用，還要看 False Activation Rate。

## 6. 正式功能使用 TDD

正式功能預設先凍結完整 acceptance matrix，再按小行為循環：

1. Freeze：凍結行為、輸入、預期、錯誤和邊界。
2. RED：先新增一個測試並執行，確認它因預期行為未實作而失敗。
3. GREEN：實作最少程式令該案例通過。
4. REFACTOR：整理程式，保持測試通過。
5. REGRESSION：執行相關模組和 workspace 回歸。
6. DOCUMENT：更新唯一 Catalog 的對應列和自足操作手冊。

不是一次寫完全部測試後才寫全部程式，也不是程式寫完後才補測試。研究原型可先探索，但必須留在隔離 experimental scope；正式實作開始前先凍結測試。接手無測試舊程式時先寫 characterization tests。

## 7. 狀態和測試結果必須分開

功能狀態：PLANNED、READY、IN_PROGRESS、IMPLEMENTED、VERIFIED、ACCEPTED、BLOCKED。測試結果：PASS、FAIL、NOT RUN、BLOCKED、N/A。

測試全 PASS 不代表功能已合併或 Gate 已接受。CI 必須對應精確 commit SHA；新 commit 產生後，舊 head 的 CI 不可替新 head 背書。取消、排隊、未執行或被 filter 的測試不能標 PASS。

## 8. 每次 AI 任務結束前的強制檢查

- 若功能內容或狀態改變：更新 Catalog 中唯一對應的列，不要在 README／Ledger／Status／Roadmap 再新增一列。
- 若測試命令、輸出、前置條件或功能行為改變：更新該功能的自足操作手冊。
- 新功能：新增一份操作手冊，完成後再把唯一一列加入 Catalog；不能只寫在 Task Brief、PR 或聊天裡。
- 未改變功能狀態：不要為了同步而複製表格，也不要製造無意義文件差異。
- 檢查所有連結有效，所有手冊無需外部文件補前置。
- Documentation CI 必須驗證 README 不含第二份功能表或散落手動流程、Catalog 包含所有操作手冊連結、所有本地連結可解析。
- Implementation Report 只提供本次變更摘要和 Catalog／操作手冊連結，不再建立第二份 Owner progress table。

Owner-facing 文字先用簡單中文，必要時再附 API／算法術語。不得要求 Owner 閱讀原始碼才能理解功能價值或測試方法。


## 9. AI 任務中斷與續接

功能進度唯一來源不變；工作執行狀態另由每個 Task ID 唯一的 pushed checkpoint 保存，兩者不可混用。

- 每個 active task 必須有一份 workstreams/<TASK-ID>.md，從 templates/WORKSTREAM_CHECKPOINT.md 建立。
- 任務開始、每個完整邏輯切片、長時間／高風險操作前、測試／CI／PR 狀態更新後及模型切換／context limit 前，都要更新 checkpoint。
- Checkpoint 應記錄 live main SHA、task branch/head、PR base/head、ahead／behind、mergeability、最後已 push commit、未提交／local-only 狀態、exact-head CI、阻塞和唯一下一步。
- AI timeout 或訊息送達失敗後，接手 AI 必須先查 GitHub live refs、commit、PR 和 Actions runs；工具回覆失敗不代表遠端操作失敗。
- 未 commit／未 push 的工作不保證能在原執行環境消失後恢復；不得宣稱本地 stash 是遠端持久化備份。
- 若 branch diverged／PR mergeable=false，先保存現場並安全同步，不可直接疊加 feature code 或用 reset／rebase／force push 修補。
- 完整恢復步驟唯一見 docs/AI_INTERRUPTION_RECOVERY.md；PROJECT_LEDGER.md 只索引 checkpoint，不複製完整執行進度。
