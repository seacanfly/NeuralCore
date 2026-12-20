# M01 工程底座與 CLI 操作手冊

## 1. 測試這項功能解決什麼

M01 建立可在不同電腦重現的 Rust 工程底座，以及一個可查詢核心狀態的 health CLI。這些測試確保程式可編譯、外部呼叫有穩定結果，錯誤輸入不會被誤判成成功。

## 2. 前置條件和完整起點

- 作業系統：Windows 2025／Windows 10／11，或 Ubuntu 24.04。
- 必要工具：Git、Rustup；Rust toolchain 由 Repository 的 rust-toolchain.toml 固定為 Rust 1.100.1 stable，包含 Cargo、rustfmt、Clippy。
- 不需要額外 Rust crate、API 金鑰、資料集或環境變數。
- Repository：seacanfly/NeuralCore；本功能已合併 main。
- 所有命令從 Repository 根目錄執行。

乾淨取得 main：

~~~bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git switch main
git pull --ff-only origin main
rustc --version
cargo --version
~~~

預期 Rust 輸出以 rustc 1.100.1 開頭。第一次執行時 rustup 可能會先安裝 Repository 指定工具鏈。

## 3. 執行測試

先跑 CLI integration suite：

~~~bash
cargo test --test cli --locked -- --nocapture
~~~

再手動查詢健康狀態：

~~~bash
cargo run --locked -- health manual-check
~~~

再獨立執行錯誤案例（它預期回傳非 0，不要把它和其他命令放在會因錯誤自動中止的批次腳本）：

~~~bash
cargo run --locked -- unknown-command
~~~

## 4. 每項測試在驗證什麼

| 測試名稱 | 精確定位命令 | 為什麼要測 |
|---|---|---|
| health_command_returns_ready_status | cargo test --test cli health_command_returns_ready_status --locked | 確認正確命令回報 ready，且輸出文字穩定。 |
| unsupported_command_returns_exit_code_two | cargo test --test cli unsupported_command_returns_exit_code_two --locked | 確認未知命令會輸出錯誤並回傳 exit code 2，不會假裝成功。 |
| invalid_instance_name_returns_exit_code_two | cargo test --test cli invalid_instance_name_returns_exit_code_two --locked | 確認非法 instance name 被拒絕，且回傳穩定錯誤碼。 |

## 5. 預期結果與錯誤回報

- CLI suite：3 passed、0 failed，exit code 0。
- health command 標準輸出：

~~~text
status=ready instance=manual-check version=0.1.0
~~~

  exit code：0。
- unknown command：標準錯誤有 usage／error 文字，exit code：2。
- PowerShell 在命令後立即執行 $LASTEXITCODE 查看退出碼；Bash 在命令後立即執行 echo $?。

失敗時提供完整輸出、測試名稱、git rev-parse HEAD、OS、rustc --version 和 cargo --version。CLI 的錯誤測試若回傳 0，即代表測試失敗，不能把預期錯誤命令本身當成正常成功。
