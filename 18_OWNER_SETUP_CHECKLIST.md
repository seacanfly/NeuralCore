# 專案負責人初始設定與日常檢查清單

> 本文件是實際 repository 建立後由使用者／維護者執行的清單。AI 不可聲稱這些設定已完成，除非有可核實的設定證據。

## A. 建立安全基線

- [x] 在正式 Git repository 中放入整套 NeuralCore 文件。
- [x] 將文件包建立 commit，並已有可核對的 commit history。
- [x] 將遠端 repository 設為符合專案隱私需求的存取權限（目前為 Private）。
- [x] 設定 `main` 為預設分支。
- [x] Owner 已明確批准不啟用 GitHub 平台 branch protection／rulesets；真實狀態仍是 `protected: false`，例外記錄見 `docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md`。
- [x] 採 AI 自主管理補償流程：每項工作使用獨立分支、建立 PR、exact-head CI 必須成功、AI Verifier PASS 後由 AI Integrator 合併；AI 不得直接修改或推送 `main`。
- [x] Owner 已委派 AI 自主核對程式碼／測試、合併 PR 和 evidence-based Gate acceptance；無需 Owner 逐次 code review 或批准。
- [ ] 審查 AI／自動化帳號的實際權限，避免不必要的管理員或 bypass 權限。
- [ ] 將 Git bundle 保存到 Owner 控制的獨立備份位置，並在該位置做還原測試；目前只在本執行環境通過恢復測試。
- [ ] 確認沒有把 API key、token、密碼或私密資料放入 Git。

## B. 開始 Rust 開發前（M00 ACCEPTED 後；按 M01 執行）

- [ ] 確認 Windows 開發環境、Rust stable toolchain 和 Cargo 可用。
- [ ] 決定最低支援的 Rust toolchain，並建立 `rust-toolchain.toml`（作為獨立任務）。
- [ ] 建立最小 `.gitignore` 和 `.editorconfig`。
- [ ] 建立 Cargo workspace；提交適用的 `Cargo.lock`。
- [ ] 建立 Windows 和 Linux CI；若初期只能支援部分平台，清楚標記。
- [ ] 設定 fmt、check、clippy、test、doc 的 CI 品質閘門。
- [ ] 完成 M00 Gate Review；未 ACCEPTED 前不建立 Rust 核心實作任務。
- [ ] M00 ACCEPTED 後建立 M01 任務 brief（Rust workspace／toolchain／CI 基線）；LIF neuron step 屬於 M02，不能提前開始。
- [ ] 確認第一個開發分支不是 `main`。

## C. 每次讓 AI 開發前

- [ ] 確認只有一個明確 active task。
- [ ] 提供 `AGENTS.md`、`MODEL_PORTABLE_CONTEXT.md`、`PROJECT_LEDGER.md` 和任務 brief。
- [ ] 確認 AI 正在獨立分支／worktree。
- [ ] 檢查當前 branch、HEAD 和未提交差異。
- [ ] 寫清楚允許修改的檔案和不允許觸碰的範圍。
- [ ] R2/R3 變更已先審批。

## D. 每次 AI 工作完成後

- [ ] 閱讀完整 diff，而非只看 AI 摘要。
- [ ] 確認沒有無關檔案、刪除、秘密資料或依賴變更。
- [ ] 確認測試命令確實執行，且結果與報告一致。
- [ ] 確認 `PROJECT_LEDGER.md` 和狀態文件已更新。
- [ ] 確認 commit 位於正確的任務分支。
- [ ] 由使用者／維護者決定是否合併；不讓 AI 自行批准自己的重大變更。
- [ ] 整合後確認 CI 並建立安全恢復點。

## E. 定期維護

- [ ] 定期檢查依賴更新與安全公告，透過獨立 PR 處理。
- [ ] 定期確認遠端和離線備份可恢復。
- [ ] 定期確認 GOV-EXC-001 與 GOV-AUTONOMY-001 的 AI task branch／PR／CI／Verifier／Integrator 流程仍被遵守；若 Owner 改變決定，再檢查 GitHub branch protection／CI 權限。
- [ ] 檢查長期 active task、過期分支和未決 ADR。
- [ ] 定期檢查資料格式遷移、checkpoint 讀取和恢復能力。
- [ ] 審查 benchmark，避免沒有數據支撐的性能／智能宣稱。

## 目前已核實的狀態（2026-12-20）

GitHub repository 為 [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private，預設分支 `main`，稽核時的 main HEAD 為 `950b7b86bcab8355a5a98889af144c6af3604695`。Documentation CI Run `50513484944` 已在 Ubuntu 與 Windows 成功。GitHub branch API 回報 `protected: false`；Rulesets API 提示需升級 GitHub Pro 或將 repository 設為 Public。官方方案文件指出 Private repository 的 protected branches／rulesets 需要 Pro、Team 或 Enterprise。**請勿為了啟用保護而自行把 repository 改成 Public。**

已驗證的 bundle 位於目前工作環境的 `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`，SHA-256 為 `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11`；可透過 `git clone --branch main <bundle-path> <restore-dir>` 恢復到相同 commit。Owner 仍需把 bundle 下載並保存在自己的獨立位置，且確認還原測試。Owner 電腦上的本地 `origin` 和工作目錄狀態尚未核實。

目前 M00 仍為 `IN_PROGRESS`；平台 branch protection 和 required checks 已由 Owner 明確豁免；GOV-EXC-001 與 GOV-AUTONOMY-001 已記錄 AI 自主管理流程。Bundle 恢復已驗證；AI Verifier／Gate Manager 仍須完成 M00 Gate Review。M01 Rust 開發保持 LOCKED。
