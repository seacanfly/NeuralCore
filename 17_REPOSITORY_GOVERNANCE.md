# Repository 治理、持續整合與品質閘門

## 1. 文件與程式碼的責任邊界

- docs/FEATURE_VERIFICATION_CATALOG.md：全 Repository 唯一逐功能進度表。
- docs/verification/*.md：每項已實作／進行中能力的完整自足測試操作手冊。
- PROJECT_LEDGER.md：active task、依賴、PR／CI／Gate／備份事件索引；不複製功能狀態矩陣。
- workstreams/<TASK-ID>.md：單一 active task 的唯一執行 checkpoint；不作功能進度表。
- 01_PROJECT_STATUS.md：穩定工程基線和權限邊界，不記錄 live main SHA 或功能狀態快照。
- 06_ROADMAP_AND_ACCEPTANCE.md：階段規劃和依賴，不記錄功能完成度。
- 12_FINAL_TARGET_STATE.md、23_REQUIREMENTS_TRACEABILITY_MATRIX.md：最終需求和追蹤關係。
- docs/AI_INTERRUPTION_RECOVERY.md：AI 無回應、逾時、模型切換和工作接手的唯一強制續接流程。

程式碼和測試是真實實作證據；文件不能將規劃描述成已交付能力。

## 2. Repository 結構

保留目前已建立的 Rust workspace、src/、tests/、examples/、benches/、docs/、tasks/、workstreams/、templates/、.github/ 和 scripts/。新增工作類文件前先檢查是否已有相同用途的權威文件，避免建立重複來源。

## 3. Repository 保護與主分支流程

Owner 已批准不啟用平台 branch protection（GOV-EXC-001），GitHub live API 曾回報 protected: false。這代表 GitHub 平台不會強制 PR-only 或必需 CI；不能在文件中聲稱 main 受到平台技術保護。

補償流程是強制的：隔離 task branch／worktree → scoped commits → PR → exact-head CI → 獨立 AI Verifier → AI Integrator merge → post-merge CI → backup／Ledger update。AI 不得直接寫入 main，不得用 force push 或 history rewrite 覆蓋共享工作。

## 4. CI 品質閘門

- Documentation CI：文件、Catalog 唯一來源、runbook 自足性、恢復規則、需求追蹤與本地連結。
- Rust CI：fmt、check、Clippy、unit/integration tests、doc、build、CLI smoke、適用的 Demo／Benchmark smoke。
- Repository Backup：main bundle、bundle verify、clean restore、恢復副本驗證和 artifact 上傳。
- 所有 CI 證據必須指向精確 commit SHA；新 commit 不可沿用舊 head 的 PASS。
- CI 綠色不代表獨立 Verifier 或 Gate ACCEPTED。

## 5. 資料、訓練產物和恢復

Git bundle／GitHub Actions artifact 可協助恢復程式碼與文件，但 Actions artifact 仍存於 GitHub，不等於跨供應商／離線備份。大型資料集、神經狀態和 checkpoint 必須另訂版本、checksum、加密、保留和恢復政策；未實際驗證的備份層標記 PENDING。

AI 任務中斷時，不依賴聊天歷史。每個 active task 必須有已 push 的 workstreams/<TASK-ID>.md checkpoint；完整恢復程序見 docs/AI_INTERRUPTION_RECOVERY.md。

## 6. 依賴、版本和安全

- Rust toolchain 以 rust-toolchain.toml 為準。
- 新依賴必須記錄用途、授權、維護狀態、MSRV、平台和安全影響。
- GitHub Actions 使用 pinned commit SHA 和 least-privilege permissions。
- Secrets 不得寫入檔案、commit、issue、測試 fixture 或普通 log。
- CI 不自動修補、改寫測試、更新依賴或合併 PR。

## 7. 可觀測性

逐步提供結構化診斷資訊，包括事件數、活動神經元比例、spike 數、平均度數、權重分布、記憶體、錯誤計數及資料版本。不得將 secrets、原始私密資料或不必要個人資料寫入 log。

## 8. AI 可修改範圍

AI 依 GOV-AUTONOMY-001 管理日常 Git/GitHub、程式碼、測試、文件、branch、commit、task-branch push、PR、CI、merge、備份／恢復、ADR 和 Gate。Owner 保留事項仍需逐項授權。

## 9. CI、原型和 M04 狀態

正式 CI／prototype 規則見 docs/PROTOTYPE_AND_CI_POLICY.md。M04 planning Gate READY 與 M04 implementation 是兩回事：實作已存在於 PR #14 分支，但尚未合併／接受；PR branch 目前與 live main 分岔且有 frozen budget vector 歧義。每次接手先重新查 PR／branch／CI，再按 M04 workstream checkpoint 執行恢復；不得將歷史 CI 當成同步後的證據。

## 10. 非約束性技術探索

docs/research/TECHNOLOGY_RADAR.md 是候選方向，不自動授權引入依賴或改變架構。正式採用仍需任務、證據、必要 ADR、授權／安全檢查和獨立驗證。
