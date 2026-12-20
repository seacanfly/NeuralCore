# M03 Generation-safe ID 生命週期操作手冊

## 1. 測試這項功能解決什麼

圖中的神經元或突觸被刪除後，系統可能重用同一個 slot。如果只用 slot number，舊 ID 就可能錯誤指向新物件。Generation-safe ID 會把 slot 和 generation 一起識別，讓舊 ID 永遠不會冒充新物件。

## 2. 前置條件和完整起點

- 作業系統：Windows 10／11 或 Ubuntu 24.04。
- 必要工具：Git（[官方下載](https://git-scm.com/downloads)）、Rustup（[官方安裝](https://rustup.rs/)）；Repository 固定 Rust 1.100.1 stable，含 Cargo。
- 不需要外部 API、資料集或環境變數。
- 功能已合併 main。
- 所有命令從 Repository 根目錄執行。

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

Rust 版本應為 1.100.1。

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

## 3. 執行測試

先跑完整 sparse graph integration suite：

~~~bash
cargo test --test sparse_graph --locked -- --nocapture
~~~

再單獨定位 ID 生命週期案例：

~~~bash
cargo test --test sparse_graph neuron_and_synapse_ids_reuse_slots_with_new_generations --locked -- --exact --nocapture
~~~

## 4. 每項測試在驗證什麼

| 測試 | 為什麼要測 |
|---|---|
| neuron_and_synapse_ids_reuse_slots_with_new_generations | 刪除神經元／突觸後重用 slot，確認新 generation 增加、舊 handle 回報 stale ID、新 handle 可正常查詢。 |

這個案例同時覆蓋 neuron ID 和 synapse ID，避免只有其中一種物件受到保護。

## 5. 預期結果與錯誤回報

- Targeted test 顯示 ok，exit code 0。
- 完整 sparse_graph suite 應顯示 12 passed、0 failed（若主線新增測試，總數可增加；不得因數量不同而刪測試）。
- PowerShell 用 $LASTEXITCODE；Bash 用 echo $?。
- 測試失敗時提供完整輸出、git rev-parse HEAD、OS、rustc --version 和 Cargo 版本。

若舊 ID 可以查到新物件，或新 ID generation 沒有改變，這是功能錯誤，不能只用 CI 其他測試通過來忽略。
