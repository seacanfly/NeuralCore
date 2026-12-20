# M02 可替換神經元介面與 Batch Runner 操作手冊

## 1. 測試這項功能解決什麼

引擎不能永遠綁定 LIF 一種神經元。NeuronModel 契約讓不同模型以相同介面執行；Batch Runner 讓一組輸入依順序執行，若中途失敗，必須回報失敗索引並保留已完成進度，而不是假裝整批成功或把狀態弄亂。

## 2. 前置條件和完整起點

- 作業系統：Windows 10／11 或 Ubuntu 24.04。
- 必要工具：Git、Rustup；Repository 固定 Rust 1.100.1 stable，含 Cargo。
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

Rust 版本應為 1.100.1。如已經有本機 clone，必須從 Repository 根目錄執行以下命令。先看工作目錄是否乾淨：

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

## 3. 執行完整測試

~~~bash
cargo test --test neuron --locked -- --nocapture
~~~

目前這個 integration suite 包含 6 項測試。可用以下命令單獨定位每個案例：

~~~bash
cargo test --test neuron generic_runner_accepts_a_non_lif_model --locked
cargo test --test neuron generic_runner_accepts_a_trait_object --locked
cargo test --test neuron batch_failure_reports_index_and_preserves_only_prior_progress --locked
cargo test --test neuron batch_results_match_equivalent_single_steps --locked
cargo test --test neuron identical_sequences_are_deterministic_for_one_hundred_runs --locked
cargo test --test neuron reset_clears_refractory_and_spike_counter_through_trait --locked
~~~

## 4. 每項測試在驗證什麼

| 測試 | 為什麼要測 |
|---|---|
| generic_runner_accepts_a_non_lif_model | 確認 runner 可接入非 LIF 的另一種模型實作，不會被具體型別綁死。 |
| generic_runner_accepts_a_trait_object | 確認透過 trait object 動態使用模型時，仍可正常執行序列。 |
| batch_failure_reports_index_and_preserves_only_prior_progress | 確認輸入出錯時指出精確索引，並只保留失敗前已完成的步驟。 |
| batch_results_match_equivalent_single_steps | 確認一次批次執行和逐步呼叫的結果完全一致。 |
| identical_sequences_are_deterministic_for_one_hundred_runs | 確認相同輸入重複 100 次得到相同報告和最終狀態。 |
| reset_clears_refractory_and_spike_counter_through_trait | 確認透過共用契約 reset 後，spike counter、不應期和時間狀態都正確清除。 |

## 5. 預期結果與錯誤回報

- 完整 suite：6 passed、0 failed，exit code 0。
- 每個 targeted test：單項顯示 ok，exit code 0。
- PowerShell 用 $LASTEXITCODE；Bash 用 echo $?。

失敗時提供完整測試輸出、測試名稱、git rev-parse HEAD、OS、rustc --version。特別注意 batch failure 案例：失敗本身是預期測試輸入，但 integration test 必須成功驗證錯誤索引與部分進度。
