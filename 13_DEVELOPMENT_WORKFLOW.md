# 開發流程與任務生命週期

> 文件版本：0.4.0  
> 適用對象：使用任何 AI 模型、IDE、程式碼代理或人工開發者  
> 核心原則：小步、可驗證、可回滾；沒有證據就不宣稱完成。

## 1. 流程總覽

任何程式碼或架構工作都必須依照以下流程。文件小修可以簡化測試，但不得跳過狀態檢查和差異檢查。

1. **讀取基線**：讀 `AGENTS.md`、`00_START_HERE.md`、`PROJECT_LEDGER.md`、相關規格和 `docs/AI_INTERRUPTION_RECOVERY.md`；若任務已存在，先讀唯一的 `workstreams/<TASK-ID>.md`。
2. **檢查現況**：查看 Git 狀態、目前分支、最新 commit、實際程式碼、測試和未提交變更。
3. **建立單一任務**：明確寫出目標、非目標、允許修改範圍、風險級別和驗收條件，並確認 Catalog 的唯一功能列及其自足測試操作手冊；用 `templates/WORKSTREAM_CHECKPOINT.md` 建立唯一 task checkpoint。
4. **先凍結測試案例**：定義測試輸入、預期結果、測試目的、資料／seed、指標和門檻；正式功能預設採 TDD。
5. **基線驗證**：先執行與任務相關的現有測試，記錄原本就存在的失敗。
6. **提出方案**：列出預計改動、介面影響、資料格式影響、風險和回滾方式。
7. **確認授權邊界**：依 GOV-AUTONOMY-001 判斷是否屬於 AI 常設委派範圍；僅保留的高影響操作才等待 Owner 授權。
8. **隔離實作**：在獨立分支或 worktree 中，一次完成一個小而完整的增量；每個完整切片後更新 checkpoint、commit 並 push，避免只把長時間工作留在本地。
9. **TDD 小步循環**：先讓下一個案例因功能尚未實作而 RED，再寫最小程式令它 GREEN，最後 REFACTOR 並重跑測試。
10. **驗證變更**：執行格式、靜態檢查、單元／整合／回歸測試及適用的安全檢查。
11. **審查差異**：逐檔檢查 diff，確認沒有越界改動、秘密資料、非預期刪除或生成檔案。
12. **更新唯一驗收來源**：只更新 `docs/FEATURE_VERIFICATION_CATALOG.md` 中受影響的唯一功能列，並更新其自足操作手冊；README、Ledger、Status、Roadmap 和報告不得建立第二份逐功能狀態表。
13. **AI 驗證與整合**：AI Verifier 獨立核對 brief、feature card、diff、測試與風險；全部通過後由 AI Integrator 依精確 head SHA 合併 PR。不得直接寫入 `main`。
14. **建立整合恢復點**：整合後記錄 merge commit、post-merge CI、備份和測試結果，更新 `PROJECT_LEDGER.md`。此步不能取代任務開始前及每個工作切片後的持久化 checkpoint。

## 2. 任務大小與工作粒度

- 一個任務應只有一個主要成果，例如「實作 LIF 的單步更新」，而不是「完成整個神經引擎」。
- 若任務涉及多個互不依賴的功能，先拆成多個任務。
- 一次 AI 工作階段只應持有一個主要任務；互不依賴的任務可由不同代理在隔離 branch/worktree 並行，使用單一 Integrator。額外發現的問題先記錄為新任務，不順手擴大範圍。
- 預設只修改任務允許清單中的檔案。若因一致性／測試需要修改清單外文件，AI Technical Lead 更新 task brief 並說明理由，AI Verifier 檢查擴展範圍；超出當前 milestone 的功能不提前實作。
- 若需要大幅重構才能完成任務，暫停實作，先提交變更提案。

## 3. 每個任務的標準輸入

任務開始前必須有以下資訊；缺少非關鍵資訊時可提出明確假設，但不能假裝已知：

- Task ID、目標 milestone、需求 ID；
- 問題描述、預期行為、非目標；
- 允許修改和禁止修改的路徑；
- 相關 API、資料格式和 ADR；
- 驗收條件和要執行的測試；
- 風險級別、是否需要批准；
- 當前分支、基準 commit、工作目錄是否乾淨。

使用 `templates/TASK_BRIEF.md`。

## 4. 任務開始前的基線檢查

在任何修改前，代理應執行並報告等價於以下檢查（若環境或 Git 版本不同，可使用等價命令）：

```bash
git status --short --branch
git branch --show-current
git log -5 --oneline
git diff --stat
git diff --check
```

若工作目錄有使用者或其他代理尚未提交的變更：

- 不得覆蓋、重設、格式化或清理這些變更；
- AI 優先使用獨立 clone/worktree 和 task branch，從已驗證遠端基線繼續；
- 如果任務確實依賴不可存取的 local-only 內容，明確記錄 BLOCKED 原因，再只詢問該項必要存取，不得要求 Owner 做常規 Git 清理；
- 不得以「讓測試通過」為理由丟棄既有工作。

若目前已在其他 AI 的工作分支，除非使用者明確要求，不能擅自切換或重寫該分支。

## 5. 實作循環：TDD 為正式功能預設流程

每一個小增量遵循 Red → Green → Refactor：

1. 從已凍結的功能卡／Task Brief 選一個小行為和對應驗收案例。
2. **RED：先新增測試，再執行它。**確認測試因缺少該行為而失敗；若是編譯錯誤、fixture 錯誤或測試本身寫錯，先修正測試，不算有效 RED。
3. **GREEN：實作最小變更。**只處理該案例，不提前實作未要求的未來能力。
4. **REFACTOR：**整理命名、結構和重複程式；整理後立即重跑該測試。
5. 執行同模組測試，再執行受影響的 integration／regression tests。
6. 更新唯一 Catalog 對應列與自足操作手冊：測試目的、完整命令、預期／實際結果、exit code 和 exact commit。

TDD 不代表一次寫完全部測試後才寫整個功能；要先凍結完整驗收矩陣，再逐項測試先行、垂直切片。Demo 不能取代 Test；Benchmark 需在實作前凍結 fixture／metric 並先量 baseline。

### 5.1 例外規則

- 不確定算法或研究假設：可在隔離的 exploratory spike 中先試驗；必須標成 EXPERIMENTAL，不混入正式功能分支，也不宣稱完成。研究結論確定後，先凍結測試和門檻，再用 TDD 寫正式版本。
- 沒有測試的舊程式：先寫 characterization tests 記錄目前行為，再進行重構。
- GUI／硬體／外部系統：先凍結可觀察驗收條件和測試替身；自動測試能覆蓋的部分仍先寫測試，真機手動步驟另外記錄。

禁止先大規模產生程式碼，再補上只為迎合現有程式的測試。不得因測試失敗而刪除案例或調低門檻。

## 6. Rust 專案建議驗證命令

僅在 Rust workspace 已建立且對應工具存在時執行。若 workspace 尚不存在，不可聲稱已執行：

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
```

其他工具（例如 `cargo audit`、`cargo deny`、Miri、fuzzing）應在其配置和目的已被記錄後使用。不要為了讓單次任務通過而任意更新 toolchain、所有依賴或鎖檔。

## 7. 完成定義（Definition of Done）

任務只有在以下條件全數適用且通過後才可標記 `VERIFIED`：

- [ ] 實際需求和非目標符合任務 brief；
- [ ] 沒有未批准的越界修改；
- [ ] 相關測試已實際執行並通過；
- [ ] 新增錯誤路徑、邊界條件和資源限制有測試；
- [ ] 公開 API、資料格式及演算法行為有文件；
- [ ] 沒有秘密資料或不必要的本機生成檔案進入 repository；
- [ ] `git diff --check` 通過，整份 diff 已由 AI Verifier 檢查；
- [ ] 相關狀態、Roadmap、ADR 和變更紀錄已更新；
- [ ] 有可追溯的 commit 或明確說明尚未提交；
- [ ] 未完成事項和未執行測試均已明確列出。
- [ ] 每個受影響功能在 Catalog 只有唯一一列，並連結到包含全部前置與步驟的自足操作手冊；README 等其他文件沒有複製進度表。
- [ ] 每項新增正式行為都有測試先行的 RED → GREEN → REFACTOR 紀錄；若採研究原型例外，已標記 EXPERIMENTAL 並說明正式驗收計畫。
- [ ] Demo、Benchmark、Automated Test 和 Manual Smoke 分類正確，沒有混稱。

`IMPLEMENTED` 代表程式已存在；`VERIFIED` 代表驗收證據完整。兩者不可混用。

## 8. 開發交付報告

每次任務結束必須使用 `templates/IMPLEMENTATION_REPORT.md` 的欄位回報。至少列出：實際修改檔案、執行過的精確命令、每項結果、測試目的、未執行測試、剩餘風險、commit hash、當前 milestone 狀態；Owner-facing 摘要必須以簡單中文說明本次改動，並直接連結 Catalog 唯一功能列及完整操作手冊；不得在報告中重建第二份進度表或零碎測試手順。

## 9. 需要 Owner 授權的保留事項

一般技術選型、R2 架構決策、公開 API／schema 設計、依賴選擇、常規重構、測試策略、PR 合併和 milestone acceptance 均已委派 AI 自主處理，須留下 ADR／測試證據，不需要逐項詢問 Owner。

只有 GOV-AUTONOMY-001 第 6 節保留的行為（例如改變最終目標、公開私有內容、付費採購、憑證／權限處理、不可逆批量資料破壞、共享歷史重寫、未授權外部部署）必須先取得明確授權。


## 10. 強制里程碑鎖（不可由任一 AI 豁免）

- 開始任務前先從 `PROJECT_LEDGER.md` 讀取 current tasks、依賴圖和 Gate decision。
- 依 `06_ROADMAP_AND_ACCEPTANCE.md`、`19_MILESTONE_EXECUTION_SPEC.md` 和 `23_REQUIREMENTS_TRACEABILITY_MATRIX.md`，只處理前置依賴已 ACCEPTED 的工作。
- 某能力只有在 mandatory criteria 通過、AI Verifier PASS、AI Gate Manager 記錄 ACCEPTED 後，才可解鎖依賴它的工作；不相關工作可並行，不需要 Owner 手動簽核。
- 實作前凍結 Benchmark Specification；若門檻或測試集尚未凍結，任務只能做規格準備。
- Gate Review 必須填寫 `templates/MILESTONE_GATE_REVIEW.md`，記錄 Verifier 與 Gate Manager 結論、commit、原始測試結果和證據位置。
- 任何 mandatory criterion 失敗或不可驗證，該能力改為 BLOCKED；只阻塞依賴它的工作，其他獨立工作流可繼續。
- 不允許「大部分通過」「之後再補」作為 Gate 通過理由。


## 11. AI 中斷與續接（強制）

任務開始前建立並 push 唯一的 workstreams/<TASK-ID>.md；每個邏輯切片、長時間操作前、測試／CI／PR 狀態變化後，以及模型上下文即將耗盡時更新。Checkpoint 必須記錄最後持久化 commit、遠端 branch／PR、exact-head CI、已完成工作、未完成／未提交內容、阻塞和唯一下一步。

如果出現 Message delivery timed out、工具無回應或模型切換，接手 AI 不能從聊天最後一句直接繼續。必須先按 docs/AI_INTERRUPTION_RECOVERY.md 唯讀核對 live main、task branch、PR、Actions runs 和 checkpoint，再執行唯一下一個安全動作。工具呼叫超時不代表遠端操作失敗；先查遠端是否已建立 commit／PR／merge，再決定是否重試。

未提交／未 push 的工作不能保證在執行環境消失後恢復。不可用 reset、clean、rebase、force push 或刪除 branch 來整理中斷現場。
