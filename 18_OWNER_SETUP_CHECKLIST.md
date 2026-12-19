# 專案負責人初始設定與日常檢查清單

> 本文件是實際 repository 建立後由使用者／維護者執行的清單。AI 不可聲稱這些設定已完成，除非有可核實的設定證據。

## A. 建立安全基線

- [ ] 在正式 Git repository 中放入整套 NeuralCore 文件。
- [ ] 將文件包本身建立第一個 commit，記錄該 commit hash。
- [ ] 將遠端 repository 設為符合專案隱私需求的存取權限。
- [ ] 設定 `main` 為預設分支。
- [ ] 保護 `main`：禁止直接 push、禁止 force push、禁止刪除主分支。
- [ ] 要求 Pull Request／Merge Request 和人工審查。
- [ ] 對必要 CI checks 設為合併前必須通過。
- [ ] 確認 AI／自動化帳號沒有不必要的管理員權限。
- [ ] 建立 repository 外的獨立備份；至少做一次還原測試。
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
- [ ] 檢查 branch protection 和 CI 權限是否仍有效。
- [ ] 檢查長期 active task、過期分支和未決 ADR。
- [ ] 定期檢查資料格式遷移、checkpoint 讀取和恢復能力。
- [ ] 審查 benchmark，避免沒有數據支撐的性能／智能宣稱。

## 初始狀態紀錄

截至文件基線 0.4.0，本地 Git repository 已初始化於 `main`，初始文件基線 commit 為 `46fd8039eb709a0c078031f48f474a502f6f8ee1`。交付目錄包含 `.gitignore`、`.gitattributes`、`.editorconfig`、文件驗證腳本、最小 GitHub Actions 文件 CI、PR/Issue 模板及技術探索資料。已建立 `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`，通過 bundle verify、獨立 clone 和還原 clone 的文件驗證；該備份仍位於同一執行環境，不是異地備份。

建議 GitHub 遠端在負責人另行決定公開前先設為 Private；目前未選定 License，不應自行添加 License 或對外宣稱開源。建立遠端後，請更新 `PROJECT_LEDGER.md`，記錄 repository URL、visibility、branch protection/ruleset 證據、CI run URL/ID 和獨立備份還原證據。
