# AI 工作中斷、逾時與跨模型安全續接規範

> 規範等級：強制。適用於所有 AI 模型、程式代理、IDE、自動化工作流和接手的人工貢獻者。
> 本文件處理的是「如何安全接著做」，不是功能進度表。功能狀態唯一來源仍是 \`docs/FEATURE_VERIFICATION_CATALOG.md\`。

## 1. 核心原則

**工作能否續接，必須看遠端 Git 提交、目前 PR／CI 和工作流檢查點；不能只憑聊天紀錄或前一個 AI 的最後一句話。**

一次 AI 回覆超時、訊息送達失敗、工具呼叫中斷、模型切換或上下文耗盡，不代表上一個操作一定沒有完成。GitHub 的 commit、branch、PR 和 Actions 狀態才是已持久保存的證據。

不同資訊各自有唯一責任：

| 資訊 | 權威來源 | 不可用來替代 |
|---|---|---|
| 功能目前是否已實作／接受 | \`docs/FEATURE_VERIFICATION_CATALOG.md\` | 聊天摘要、舊 PR 描述、里程碑名稱 |
| 當前 branch、commit、PR、mergeability | GitHub live refs／PR API | 文件中的歷史 HEAD、聊天紀錄 |
| CI 是否完成、測了哪個 commit | GitHub Actions 該 commit 的 workflow run | 其他 commit 的綠色 CI、口頭說「測過」 |
| 一項任務做到哪裡、最後安全提交在哪裡、下一步是什麼 | \`workstreams/<TASK-ID>.md\` | 多份重複的 handoff、PROJECT_LEDGER 的摘要文字 |
| 所有任務的索引與依賴 | \`PROJECT_LEDGER.md\` | 功能進度表 |
| 設計決策和凍結規格 | 已接受 ADR／Task Brief／Reference Vectors | 未接受的聊天建議 |

工作檢查點記錄的是「任務執行狀態」，不是第二份功能進度表。它不能把 Catalog 中的 PLANNED、IN_PROGRESS、VERIFIED 或 ACCEPTED 改成別的狀態。

## 2. 每個 active task 必須有一份持久化檢查點

每個正式任務在第一次修改前，必須從 \`templates/WORKSTREAM_CHECKPOINT.md\` 建立唯一檢查點：

\`workstreams/<TASK-ID>.md\`

例如：\`workstreams/M04-001.md\`。

- 一個 Task ID 只能有一份目前有效的 checkpoint 文件。不要同時建立 HANDOFF.md、NOTES.md、PROGRESS.md 等多份相互矛盾的當前狀態文件。
- \`PROJECT_LEDGER.md\` 只索引 active task、branch、PR、Gate、checkpoint 路徑和工程證據，不再複製 checkpoint 的完整內容。
- \`templates/HANDOFF.md\` 是交接時的短索引，只指向該 checkpoint；不是另一份進度紀錄。
- checkpoint 必須存在於遠端 GitHub 可讀取的 commit。一般情況提交到該 task branch 並 push；若需要建立／修補跨分支的中央接手記錄，可透過治理 PR 將唯一 checkpoint 檔案合併到 main，再由 Ledger 指向它。不能只有本地磁碟、聊天、臨時容器或 Git stash；這些不算跨 AI 可恢復的持久化檢查點。
- 新的 AI 接手時，必須先核對 checkpoint 中的 commit／branch 和 GitHub live 狀態。checkpoint 是最近一次已知狀態說明，不可凌駕於實際 repository。

## 3. 什麼時候必須更新 checkpoint

AI 必須在以下時點更新並持久化：

1. **任務開始、第一次修改前：**記錄 live main SHA、task branch、允許修改路徑、Task Brief、依賴 Gate 和驗收方式。
2. **每個完整工作切片結束後：**例如一項測試、一個 API、一個文件階段、一項 bug 修正或一次 merge conflict 解決。
3. **任何長時間／高風險操作之前：**例如依賴更新、branch sync、merge、migration、大範圍重構、長時間 benchmark、批量檔案變更。
4. **測試或 CI 結果產生後：**記錄精確 commit SHA、完整命令、run URL／ID、平台、結果和未完成項目。
5. **每次 push、PR 更新、merge 或 Gate 決策後：**記錄新的遠端 head 和狀態。
6. **模型切換、上下文快滿、可能超時或準備結束任務之前：**寫入下一個 AI 能執行的單一安全步驟。

不需要每打一行程式就 commit；但不可以長時間只在本地堆積大量未提交工作。工作切片應保持小而完整，讓另一個 AI 能由最後一個遠端 checkpoint 接著走。

## 4. 如何讓檢查點真正可恢復

- 優先把一個完整、範圍明確的工作切片提交到 task branch，更新 checkpoint，然後 push 到遠端。
- 若功能尚未完整，可以使用清楚標示的 checkpoint／WIP commit；它只用於保存工作，不表示功能完成、測試通過或可合併。
- WIP commit 不得推到 main。PR 在驗收條件未滿足時保持未完成／Draft，禁止以 checkpoint commit 繞過 Gate。
- 不要把 Git stash 當成跨工作階段備份；stash、未 push commit、patch 暫存檔通常只存在原執行環境。
- 不可提交 secrets、憑證、個人資料、私有資料集、cache、build output 或大型不可追溯產物。這些內容應依專案資料治理規則另行安全保存。
- 如果某個工作切片無法安全提交，checkpoint 必須明確標記「本地未提交內容存在／遠端不可見」，列出可觀察到的檔案與 diff；不得宣稱下一個 AI 一定能取回該內容。

**重要限制：**如果前一個 AI 的執行環境消失，而它最後的修改尚未 commit／push，遠端 GitHub 不可能憑空恢復那些本地變更。此時只能從最後一個遠端持久化 checkpoint 繼續，並如實記錄未保存工作的損失或不確定性。

## 5. 收到「AI 無回應／Message delivery timed out」後的恢復順序

接手 AI 必須先做唯讀核對，不可一開始就重跑上一條指令或直接修改程式。

### 步驟 A：確認 repository 和所有 live refs

1. 讀取 \`AGENTS.md\`、本文件、\`PROJECT_LEDGER.md\`、active Task Brief、\`workstreams/<TASK-ID>.md\` 和相關規格。
2. fetch GitHub live \`main\` 和 active task branch。
3. 查詢所有 open PR，尤其是該 Task ID 的 PR；核對 PR base、head SHA、state、mergeable。
4. 查詢該 head SHA 的最新 Actions runs，區分 queued、in_progress、success、failure、cancelled。
5. 若目前仍可存取原本本機 clone／worktree，額外讀取 \`git status --short --branch\`、\`git log -5 --oneline --decorate\` 和 diff；不可假設本機狀態乾淨。

### 步驟 B：比對 checkpoint 與實際狀態

- 遠端 task branch HEAD 等於 checkpoint 的最後持久化 commit：核對檔案與測試，依「下一個單一安全步驟」續接。
- 遠端 task branch HEAD 比 checkpoint 更新：逐一檢查多出的 commits、完整 diff、PR 和 CI。不能因 checkpoint 舊就回退到舊 commit。
- checkpoint 比遠端 branch 新，或記錄的 commit 在該 branch 找不到：停止修改，先查明是否未 push、branch 被改名／刪除、PR 已合併或記錄錯誤。
- 原本本機環境仍在且有未提交變更：先檢查 diff，保存並納入新的遠端 checkpoint；不得 reset、clean、checkout 覆蓋或格式化不屬於本任務的檔案。
- 原本本機環境已消失：只從最後已 push 的 branch 恢復。不得假設 stash 或本機 patch 存在。
- CI 還在執行：記錄 run ID 和狀態，不可將其標成 PASS，也不要無理由重複啟動會互相競爭的相同工作。

### 步驟 C：處理 branch 落後或分岔

如果 task branch 落後於 main、與 main 分岔、PR mergeable=false，或有衝突：

1. 暫停功能實作和 merge。
2. 保留原 branch／PR，不刪除、不 force-push、不 reset、不重寫共享歷史。
3. 建立隔離 worktree／恢復分支，先檢查 merge-base、ahead／behind、逐檔 diff 和衝突範圍。
4. 以普通 merge 將 main 同步進 task branch；只有在明確安全且有可驗證理由時才選擇其他方式，禁止用 rebase／force push 覆蓋共享歷史。
5. 解決衝突時保留 main 上已接受的治理規則和單一文件來源，同時保留 task branch 真正需要的功能程式碼；不可把舊 README／舊 Ledger 覆蓋回 main。
6. 對受影響功能重新跑測試，對新的 exact head 重新跑 CI，更新 checkpoint 和 PR。
7. 若衝突涉及凍結的算法、reference vector、公開 API 或資料語義，先記錄 Change Proposal／ADR，由 AI Technical Lead 決定並由 Verifier 核對；不得把解衝突等同自行修改驗收規格。

### 步驟 D：恢復後才繼續

確認遠端 head、checkpoint、branch、PR 和 CI 一致後：
- 更新該 checkpoint 的「目前狀態」和「最後持久化 commit」；
- 保留已完成的測試結果及精確 SHA；
- 從 checkpoint 的「下一個單一允許動作」繼續；
- 不重做已完成工作，不順手重構其他任務；
- 若已合併，先驗證 main post-merge CI／備份，再把 checkpoint 標為 COMPLETE。

## 6. API／工具回覆逾時時的特殊規則

**工具回覆失敗，不等於遠端操作失敗。遠端操作可能已成功；在確認 GitHub live 狀態前，禁止盲目重試。**

例如 commit、push、建立 PR、merge、建立 branch 或更新檔案時，若回覆超時或訊息沒有送達，下一步必須先重新查 GitHub：
- 查 branch ref 是否已移動；
- 查 commit 是否已存在；
- 查 PR 是否已建立／更新／合併；
- 查 workflow 是否已啟動；
- 查 backup artifact 是否已建立。

只有確認操作沒有發生，才可用相同的預期 SHA／參數重試。不得因為看不到上一個工具回覆，就重複建立 commit、PR 或 merge。

## 7. 狀態和結束條件

Workstream checkpoint 使用以下執行狀態：

- \`ACTIVE\`：正在執行。
- \`BLOCKED\`：等待明確修復、依賴或規格決策；不可跳過阻塞繼續相關功能。
- \`PAUSED\`：有意暫停，但所有已知工作均已持久化。
- \`COMPLETE\`：任務已按驗收完成，PR／merge／post-merge CI 和文件證據齊備。

這些是任務執行狀態，不替代 Catalog 的功能狀態和測試結果狀態。

任務結束時必須留下：
- 最後 task branch commit、PR／merge commit；
- exact-head 和 post-merge CI 結果；
- 實際修改路徑、測試命令、PASS／FAIL／NOT RUN；
- 尚未完成項目和風險；
- 若已合併，備份／恢復證據；
- \`workstreams/<TASK-ID>.md\` 標記 COMPLETE。

## 8. AI 接手的簡短提示詞

把以下文字與 repository 一起提供即可；AI 仍必須自行讀取並核對遠端證據：

> 你正在接手 NeuralCore 的既有任務。先只讀，不要立即寫程式。讀取 AGENTS.md、docs/AI_INTERRUPTION_RECOVERY.md、PROJECT_LEDGER.md、active Task Brief 和 workstreams/<TASK-ID>.md。重新查 GitHub live main、task branch、所有相關 PR、exact-head CI 和 backup；核對 checkpoint commit 是否仍存在、是否為 branch 的祖先、是否有未提交或未 push 工作、branch 是否落後／分岔，以及最後一個真正完成的測試。若前一個工具呼叫可能已完成但回覆超時，先檢查遠端狀態再重試。先輸出核對摘要和唯一下一個安全動作，再按 checkpoint 續接。不得依賴聊天歷史猜測，不得 reset、clean、force push、重寫共享歷史或覆蓋未知工作。若 branch mergeable=false 或規格有衝突，先保全並解決該阻塞，不可繼續堆疊功能程式碼。


## 9. 自動續跑（GitHub-hosted Codex runner）

本倉庫啟用 \`.github/workflows/ai-auto-resume.yml\` 後，AI 接手不再只依賴人工貼上第 8 節提示詞。工作流以 repository-wide concurrency lock 序列化排程、CI 完成和人工觸發，並使用 GitHub Actions `queue: max` 保留最多 100 個待執行事件，避免一般排程擠掉待處理的 CI 完成事件；另有定時 reconcile 工作會重新檢查已建立但尚未整合的恢復 PR，避免單次 workflow_run 事件或 API 回覆遺失後永久卡住。Codex agent 和 read-only verifier 都是各自 job 的最後一步；輸出透過受限 job output 傳遞到乾淨驗證／發布工作，Codex 結束後不會在同一 runner 繼續執行敏感 shell 或 artifact 操作。該工作流會：

- 每 15 分鐘檢查一次遠端任務；只有 ACTIVE／BLOCKED checkpoint、最新提交至少 90 分鐘未更新、Rust CI 和 Documentation CI 均已在同一 SHA 完成、且沒有既有恢復 PR／重複嘗試標記時，才自動啟動。
- 當 Rust CI 或 Documentation CI 完成時，若該 exact-head CI 已全部結束且至少一項失敗，對相符的 ACTIVE／BLOCKED 任務啟動恢復。
- 由全新的 Codex 執行環境讀取遠端 checkpoint，產生 patch；獨立工作執行完整測試；另一個唯讀 Codex verifier 審查；全部通過後才建立針對原 task branch 的恢復 PR。
- 恢復 PR 的 Rust／Documentation exact-head CI 全部成功，且原 task branch 仍在記錄的 source SHA，才允許自動合併。其後重新派發原 task branch CI。
- 每個 task-head SHA 只自動嘗試一次，避免失敗後無限循環。失敗的恢復 PR 保留作診斷，不自動合併。

詳細權限分層、API Secret 設定、偵測條件與失敗處理見 \`docs/AI_AUTO_RESUME.md\`。

**能力邊界：**GitHub Actions 無法直接收到 ChatGPT 介面的 \`Message delivery timed out\` 事件，也不能喚醒同一個 ChatGPT 對話或復原未 push 的本地修改。此機制是在 GitHub 偵測到 CI 失敗／工作停滯後，啟動新的 Codex 執行，從最後一個已 push 的 commit 和唯一 workstream checkpoint 續接。它不是同一個模型記憶體或對話的恢復。

若 \`OPENAI_API_KEY\` 尚未設定，偵測工作仍可執行，但 Codex agent/verifier 不會運作，也不會消耗 task-head 嘗試標記；新增 Secret 後，下一輪 15 分鐘排程即可再次評估。不得把這種狀態描述為完整自動續跑已啟用。
