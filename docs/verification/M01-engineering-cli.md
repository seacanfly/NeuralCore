# M01 工程底座與 CLI 操作手冊

## 1. 測試這項功能解決什麼

M01 建立可在不同電腦重現的 Rust 工程底座，以及一個可查詢核心狀態的 health CLI。測試不只確認命令能執行，也要確保設定驗證和公開 library API 穩定、錯誤輸入不會被誤判為成功。

## 2. 前置條件和完整起點

- 作業系統：Windows 10／11 或 Ubuntu 24.04。GitHub CI 的 Windows runner 為 windows-2025。
- 必要工具：Git（[官方下載](https://git-scm.com/downloads)）、Rustup（[官方安裝](https://rustup.rs/)）；Rust toolchain 由 Repository 的 rust-toolchain.toml 固定為 Rust 1.100.1 stable，包含 Cargo、rustfmt、Clippy。
- 不需要額外 Rust crate、API 金鑰、資料集或環境變數。
- Repository：seacanfly/NeuralCore；本功能已合併 main。
- 所有命令從 Repository 根目錄執行。

乾淨取得 main：

~~~bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git switch main
git pull --ff-only origin main
git rev-parse HEAD
git --version
rustc --version
cargo --version
~~~

如已經有本機 clone，必須從 Repository 根目錄執行以下命令。先看工作目錄是否乾淨：

~~~bash
git status --short
~~~

如果有任何輸出，先停止，不要切分支或覆蓋檔案；先自行保存未提交工作。只有輸出為空時才執行：

~~~bash
git switch main
git pull --ff-only origin main
git rev-parse HEAD
~~~

最後一行顯示本次測試實際使用的 commit SHA。不要用 reset --hard 或 git clean 清除工作。

預期 Rust 輸出以 rustc 1.100.1 開頭。第一次執行時 rustup 可能會先安裝 Repository 指定工具鏈。

## 3. 執行測試

執行下面全部九項 M01 自動測試。它們分別驗證 CLI（3 項）、公開 library API（2 項）和設定驗證（4 項）；所有命令都從 Repository 根目錄執行：

~~~bash
cargo test --test cli health_command_returns_ready_status --locked
cargo test --test cli unsupported_command_returns_exit_code_two --locked
cargo test --test cli invalid_instance_name_returns_exit_code_two --locked
cargo test --test public_api public_library_api_creates_a_ready_context --locked
cargo test --test public_api public_library_api_rejects_invalid_configuration --locked
cargo test --lib accepts_a_valid_instance_name --locked
cargo test --lib rejects_empty_and_whitespace_names --locked
cargo test --lib rejects_names_over_sixty_four_bytes --locked
cargo test --lib rejects_control_characters --locked
~~~

## 4. 每項測試在驗證什麼

| 測試名稱 | 為什麼要測 |
|---|---|
| health_command_returns_ready_status | 確認正確 CLI 命令回報 ready，且標準輸出文字穩定。 |
| unsupported_command_returns_exit_code_two | 確認未知命令會輸出錯誤並回傳 exit code 2，不會假裝成功。 |
| invalid_instance_name_returns_exit_code_two | 確認空白 instance name 被拒絕，且回傳穩定錯誤碼。 |
| public_library_api_creates_a_ready_context | 確認其他 Rust 程式使用公開 library API 時，能建立正確的 ready context。 |
| public_library_api_rejects_invalid_configuration | 確認公開 API 不會接受非法設定，避免只有 CLI 驗證而 library 入口漏掉防護。 |
| accepts_a_valid_instance_name | 確認合法 instance name 可以通過設定驗證。 |
| rejects_empty_and_whitespace_names | 確認空字串和只有空白的名稱不能建立實例。 |
| rejects_names_over_sixty_four_bytes | 確認名稱長度超過 64 bytes 時會被拒絕，避免不受控輸入。 |
| rejects_control_characters | 確認控制字元不會混入識別名稱或後續輸出。 |

## 5. 預期結果與錯誤回報

本節同時包含手動 Smoke 操作。

手動查詢健康狀態：

~~~bash
cargo run --locked -- health manual-check
~~~

預期標準輸出：

~~~text
status=ready instance=manual-check version=0.1.0
~~~

exit code：0。

未知命令是負向測試，預期回傳非 0。可單獨執行：

~~~bash
cargo run --locked -- unknown-command
~~~

預期 stderr 有 usage／error 文字，exit code：2。這個命令本身回傳 2 是預期行為；真正的 automated test unsupported_command_returns_exit_code_two 應該通過並回傳 0。

- 上述九個 targeted commands 各自應顯示 1 passed、0 failed，exit code 0；這九項是 M01 測試，不代表整個 library suite 只有九項測試。
- PowerShell 在命令後立即執行 $LASTEXITCODE 查看退出碼；Bash 在命令後立即執行 echo $?。
- 若只執行一個 targeted test，結果需顯示 1 passed, 0 failed，exit code 0。

失敗時提供完整輸出、失敗測試名稱、git rev-parse HEAD、OS、rustc --version 和 cargo --version。CLI 的錯誤測試若回傳 0，即代表測試失敗，不能把預期錯誤命令本身當成正常成功。
