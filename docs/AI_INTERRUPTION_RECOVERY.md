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


## 9. 跨 AI 自動續跑與供應商中立交接

自動續跑不得把任何任務綁定到特定 AI 廠商、模型名稱、聊天產品或模型記憶。唯一連續性邊界是 GitHub 遠端 checkpoint、Task Brief、Ledger、精確 commit／PR／CI 證據和本文件定義的 provider-neutral handoff。

- 所有 AI、IDE agent、CLI agent 和自動化都必須使用同一個 Task ID、同一份 `workstreams/<TASK-ID>.md` checkpoint，不得建立供自己專用的第二份進度文件。
- 編輯前必須取得 task-scoped 原子 lease：`scripts/ai_task_lease.py acquire`；長任務每 15 分鐘 heartbeat；完成後 release。Lease 儲存在獨立的 `locks/<TASK-ID>` Git ref，採 fast-forward-only compare-and-swap；同一時刻只允許一個 holder。TTL 預設 90 分鐘，舊 AI 中斷後過期即可由新 AI 接手。
- 新 AI 接手不需要舊 AI 的聊天記錄或隱藏推理；必須重新查 GitHub live refs，檢查 checkpoint commit 及其後所有 commits，再依唯一下一步續接。
- 自動代理透過 `docs/AI_AGENT_PROVIDER_PROTOCOL.md` 的版本化 HTTPS request/response contract 接入。可由任何廠商模型、私有部署模型或自建 agent gateway 實作；更換 provider 不改變 checkpoint 或任務格式。
- 實作者和唯讀 Verifier 必須是分開配置的角色，provider ID 不同；實作者只回傳 bounded patch，Verifier 只回傳 PASS／FAIL，不持有 GitHub write token。
- GitHub Actions 的 provider endpoint 只有在 Owner 明確配置 Repository Variables 和 Actions Secrets 後才啟用。這會把 tracked repository source archive 傳送給所配置的 endpoint；未信任的 endpoint 不得配置。
- 沒有已配置的 endpoint 時，任何有 repository access 的 AI 仍可依本文件手動接手，但不能宣稱自動模型執行已啟用。
- CI 只有在 Runner 確實被分配且至少一個 job step 已執行後，才可將 failure 當成程式修復觸發條件。Runner ID 為 0、steps 為空或 job 證據不完整時必須 fail closed，不得啟動修復 agent 或消耗重試標記。
- 定時 watchdog 只能偵測遠端提交停滯，無法確定原 AI 是否仍在長時間思考；所有 agent 應在每個完整工作切片後及長時間操作前推送 checkpoint。消失環境中未 push 的本地修改無法被其他 AI 還原。

具體執行與 endpoint 設定見 `docs/AI_AUTO_RESUME.md`；協議 schema 見 `docs/schemas/ai-agent-request-v1.schema.json` 和 `docs/schemas/ai-agent-response-v1.schema.json`。


## 10. 緊急暫停與中斷自動接手

本節區分「阻止 repository 變更」和「終止遠端 provider 運算」；兩者不是同一件事。

### 立即阻止新的接手與程式發布

1. 在目標任務的唯一 checkpoint 將 `Execution status` 改為 `PAUSED`，提交並 push 到該 task branch。Ledger 的任務狀態保持原本的 `IN_PROGRESS` 或 `BLOCKED`；checkpoint 的 `PAUSED` 與 Ledger 狀態不匹配，auto-resume detection 會 fail closed。Force/manual dispatch 也不能繞過這個狀態檢查。
2. 如果 `AI Auto Resume` workflow 已經啟動，前往 GitHub **Actions → AI Auto Resume → 正在執行的 run → Cancel workflow**，停止 runner 端工作。此 workflow 使用 `cancel-in-progress: false`，新觸發只會排隊，不會自動取消舊 run。
3. 即使沒有即時取消 runner，`publish` job 仍會重新核對 task branch SHA 和 main SHA。PAUSED checkpoint commit 會推進 task branch SHA (source SHA)，因此以舊 SHA 產生的 recovery patch 不能建立 recovery PR。
4. workflow 的 `release_lease` job 使用 `always()`，在已取得 lease 且沒有建立 recovery PR 時嘗試釋放租約。取消後仍應檢查 `locks/<TASK-ID>`；若 runner 未能完成 release，等待 lease TTL 到期，不要直接覆寫其他 holder 的 lease。
5. 若要全域停止未來的自動模型執行，移除或停用 Repository Variables/Actions Secrets 中的 agent/verifier endpoint 或 token。缺少完整 provider 設定時，workflow 只做 detection，不會啟動模型。

### 中斷能力的明確限制

- PAUSED 狀態會阻止新的 auto-resume candidate；推進 task branch SHA 會阻止已啟動 run 發布舊 patch；GitHub Actions 的 **Cancel workflow** 可停止 runner 端工作。
- Provider Protocol v1.0 是同步 HTTPS request/response，沒有獨立的 provider-side cancel endpoint。取消 GitHub run 會中止 runner 端請求，但不能單憑此事保證遠端 provider 已停止運算。Provider 必須在 HTTP client disconnect 時終止該次工作；若服務不支援，需在 provider 自身控制台另行取消。
- 本 repository 尚未配置 agent/verifier endpoint 或 token，因此目前沒有可執行的 live provider takeover。自動接手的停止路徑只以單元測試和 workflow 靜態 guard 模擬驗證；不得宣稱已測試真實遠端取消。

