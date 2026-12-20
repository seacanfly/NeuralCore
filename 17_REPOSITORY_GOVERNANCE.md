# Repository 治理、持續整合與品質閘門

## 1. 文件與程式碼的責任邊界

- 規格文件說明「應該如何運作」；實際 source code 和測試說明「目前做到了什麼」。
- `01_PROJECT_STATUS.md` 和 `PROJECT_LEDGER.md` 是目前實作狀態的權威紀錄。
- `09_ARCHITECTURE_DECISIONS.md` 記錄已批准的架構決策。
- `12_FINAL_TARGET_STATE.md` 是長期目標，不是已完成能力清單。
- 若文件與程式碼不一致，先停止相關擴展，建立差異紀錄和修正任務；不可默默選擇一方。

## 2. 建議 repository 根目錄

```text
NeuralCore/
├── AGENTS.md
├── README.md
├── Cargo.toml                 # workspace 建立後
├── Cargo.lock                 # 適用時提交
├── rust-toolchain.toml        # toolchain 固定後
├── .gitignore
├── .editorconfig
├── .github/
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── ISSUE_TEMPLATE/
├── docs/                      # 本文件包
├── crates/                    # 核心 crate（以實際架構決定）
├── tests/
├── benches/
├── examples/
└── scripts/
```

這是建議方向，不要求在 V0.1 一次建立所有目錄。每個資料夾只有在有實際用途時建立。

## 3. 必要 repository 保護

應建立 `.gitignore`，至少評估排除：

- `target/`、暫存、IDE cache 和作業系統生成檔；
- 本機 `.env`、密鑰、token、個人設定；
- 大型未授權資料集、使用者私有資料；
- 可再生成的 benchmark output 和模型快取。

不要把所有 checkpoint 一律忽略：應根據它們是否屬於可追溯的訓練產物，決定存 Git LFS、物件儲存或獨立備份。規則寫入文件並保持一致。

建議加入 `.editorconfig`，明確 UTF-8、LF、縮排及 Markdown/Rust 基本格式；Windows 開發者須避免 CRLF/LF 造成無關的大量 diff。

## 4. CI 品質閘門

Rust workspace 存在後，CI 至少應執行：

1. 格式檢查：`cargo fmt --all -- --check`；
2. 編譯檢查：`cargo check --workspace --all-targets`；
3. lint：`cargo clippy --workspace --all-targets -- -D warnings`；
4. 測試：`cargo test --workspace`；
5. 文件建置：`cargo doc --workspace --no-deps`；
6. 在可行時同時測試 Windows 和 Linux。

依賴安全審查、Miri、fuzz、長時間測試和性能 benchmark 可按 milestone 增加。CI 應固定 toolchain 或明確記錄使用的 stable 版本，避免不明原因的環境漂移。

CI 只能報告檢查結果，不能自動修補失敗、更新依賴、改寫測試或合併 PR。

## 5. 資料和訓練產物治理

每個持久化產物都要有：

- schema／format version；
- producer core version；
- encoder／representation-space ID 和版本（適用時）；
- algorithm/config version；
- provenance、建立時間和輸入範圍；
- 完整性校驗或等效損壞偵測方式；
- 備份、恢復和 migration 政策。

資料集需記錄來源、授權、隱私限制、切分方法和是否允許用於訓練。不可把評估集偷偷混入 replay buffer。

## 6. 依賴與版本治理

- 所有直接依賴要有明確用途；避免重複做同一件事的 crate。
- 依賴變更與功能變更分開審查。
- 在穩定 release 前，外部 API 和序列化格式需明確標示穩定程度。
- 需要破壞相容性時，增加版本、遷移程式和 fixture 測試。

## 7. 可觀測性和診斷

核心至少逐步提供結構化診斷資訊：事件數、active neuron 比例、spike 數、平均度數、建立／修剪連接數、權重分布、記憶體使用、預測誤差和錯誤計數。診斷資料不得含 API 密鑰、原始私密內容或不必要的個人資料。

## 8. AI 可修改範圍

AI 依 GOV-AUTONOMY-001 及 22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md 負責日常 Git/GitHub 操作、source/tests/docs、常規 CI、分支、commit、task-branch push、PR、合併、備份／恢復、依賴、ADR 和 Gate。Owner 不負責常規 code review、Git 命令、PR merge 或 Gate 簽核。AI 不得直接推送 main，不得改變 repository visibility、credentials/secrets、billing、外部部署權限或其他保留事項。CI 與平台設定的真實狀態必須如實記錄。


## 9. M00/M01 CI 和原型建立時機

正式政策見 `docs/PROTOTYPE_AND_CI_POLICY.md`。M00 的文件驗證 CI 和 main Bundle 備份／恢復 workflow 已運行並通過；M01 Rust workspace、library/CLI、deterministic tests 和 fmt/check/Clippy/test/doc/build/CLI smoke 的 Windows + Linux CI 已通過；AI Verifier PASS，M01 Gate Review ACCEPTED。M02-001 LIF implementation 已 ACCEPTED 並合併至 main（PR #9，merge commit `47652a6435f17e32b47500f465ce902c9fbcc3eb`）；post-merge Windows/Linux CI 和 Repository Backup 均通過。M03-001 task brief、ADR-015 和 reference vectors v1.0.0 已凍結；M03 implementation is ACCEPTED and merged by PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`; post-merge Windows/Linux Documentation CI, Rust CI and Repository Backup passed. M04-001 planning Gate is READY and PR #13 merged at `d6046cf5dce47a503d79c029f7bcbc266eceb28a`; final Windows/Linux Documentation/Rust CI and AI planning verifier passed. M04 implementation is IN_PROGRESS on PR #14 and remains unverified/unaccepted; M05 remains PLANNED.算法測試 fixture 必須在該算法開始前凍結，並隨該 milestone 實作，不建立過早且未經驗收的大型神經網絡原型。CD 不在 M00/M01 啟用，需等 M13 release candidate 和獨立批准。

## 10. 非約束性技術探索

`docs/research/TECHNOLOGY_RADAR.md` 收集神經元模型、塑性規則、表示學習、圖存儲、Rust 並行／測試工具和模型 adapter 候選。此雷達純屬參考，不自動授權引入依賴或改變架構。採用候選方案前必須做 license/MSRV/平台/維護狀態審查及有基線的實驗；AI Technical Lead 記錄 ADR，AI Verifier 核驗方案與結果。一般技術選型和依賴採用依委派由 AI 決策，不需 Owner 逐項批准。
