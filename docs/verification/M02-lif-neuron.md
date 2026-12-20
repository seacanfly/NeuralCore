# M02 LIF 神經元操作手冊

## 1. 測試這項功能解決什麼

LIF（Leaky Integrate-and-Fire）是第一個可驗證的神經元模型。它讓輸入電流影響膜電位；膜電位達到門檻就發放 spike，之後進入 reset 和不應期。這些測試用解析參考值和邊界案例，確保計算沒有時間步、單位或數值錯誤，也確保錯誤輸入不會留下半更新的神經元狀態。

## 2. 前置條件和完整起點

- 作業系統：Windows 10／11 或 Ubuntu 24.04。
- 必要工具：Git、Rustup；Repository 固定 Rust 1.100.1 stable，包含 Cargo、rustfmt、Clippy。
- 不需要外部服務、API key 或資料集。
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

## 3. 執行測試

先跑全部 LIF unit tests：

~~~bash
cargo test --lib lif::tests --locked -- --nocapture
~~~

執行可直接觀察的固定輸入 Demo：

~~~bash
cargo run --example lif_demo --locked
~~~

若要跑整個 library 的所有 unit tests（不只 LIF），使用：

~~~bash
cargo test --lib --locked -- --nocapture
~~~

## 4. 每項測試在驗證什麼

目前 LIF 模組有 26 個 unit tests。每個案例都列在下面；單獨執行時使用完整命令格式：

~~~bash
cargo test --lib <測試名稱> --locked
~~~

例如：

~~~bash
cargo test --lib passive_leak_matches_analytic_reference --locked
~~~

| 測試名稱 | 為什麼要測 |
|---|---|
| resting_voltage_remains_at_equilibrium | 沒有輸入時，膜電位不能無故漂移。 |
| passive_leak_matches_analytic_reference | 沒有額外刺激時，漏電變化必須符合解析公式，避免積分公式錯誤。 |
| subthreshold_current_matches_analytic_reference | 未達發放門檻的輸入仍須符合數值參考值，不能提早發放或錯算膜電位。 |
| negative_current_hyperpolarizes_membrane | 負電流應使膜電位向更負方向變化，避免興奮／抑制符號反轉。 |
| accumulated_current_spikes_at_frozen_step_endpoint | 累積輸入必須在凍結的時間步端點正確發放。 |
| threshold_boundary_pair_is_stable_on_both_sides | 門檻上下兩側的結果必須區分正確，避免邊界比較錯一個方向。 |
| refractory_period_holds_reset_then_resumes_integration | 不應期內保持 reset 行為，期限過後恢復積分。 |
| partial_refractory_step_integrates_only_active_remainder | 不應期在一個時間步中結束時，只積分剩餘有效時間，避免多算不應期時間。 |
| zero_refractory_allows_at_most_one_spike_per_step | 即使不應期為零，一個時間步也不能重複發放多個 spike。 |
| non_finite_input_is_transactional | NaN／Infinity 輸入失敗時不能部分修改神經元狀態。 |
| overflowing_input_is_transactional | 輸入造成膜電位 overflow 時不能留下半更新狀態。 |
| time_overflow_is_transactional | 模擬時間增加後若 overflow，狀態必須保持原樣。 |
| time_step_below_f64_resolution_is_transactional | 時間步太小、無法改變 f64 時鐘時必須拒絕，避免時間永遠不前進。 |
| positive_refractory_below_f64_resolution_is_transactional | 正的不應期若小到 f64 無法表示其截止時間變化，必須安全拒絕。 |
| refractory_deadline_overflow_is_transactional | 不應期截止時間發生 overflow 時，不可提交部分狀態。 |
| reset_clears_spike_and_refractory_state | reset 後 spike counter 和不應期都必須清除，時間與初始膜電位要符合設定。 |
| time_step_below_equal_and_above_tau_matches_reference | 時間步小於、等於和大於時間常數時都要符合參考結果，避免只在單一比例下正確。 |
| every_numeric_parameter_rejects_non_finite_values | 每個數值參數都不能接受 NaN 或 Infinity。 |
| invalid_reset_is_transactional | reset 參數無效時，原狀態必須保持不變。 |
| spike_counter_overflow_is_transactional | spike 計數器到達型別上限時，必須回報錯誤而不能溢位或破壞狀態。 |
| non_positive_time_constant_resistance_and_negative_refractory_are_rejected | 時間常數和電阻必須為正，不應期不能為負。 |
| threshold_must_exceed_resting_and_reset_potentials | 門檻必須高於靜息電位和 reset 電位，防止一建立就處在不合理發放狀態。 |
| non_finite_initial_voltage_and_time_are_rejected | 初始化膜電位或時間不能接受 NaN／Infinity。 |
| negative_initial_time_is_rejected | 模擬開始時間不能是負數。 |
| invalid_parameters_are_rejected | 多個非法參數組合都必須在建立神經元時被拒絕。 |
| initial_voltage_at_threshold_is_rejected | 初始膜電位不能等於或高於發放門檻，避免初始化狀態繞過 spike 規則。 |

## 5. 預期結果與錯誤回報

Demo 應輸出一行摘要，且 spikes 僅包含 14.0 ms：

~~~text
model=neuralcore.lif steps=20 spikes=[14.0] final_time_ms=20.0 final_voltage_mv=-58.406401
~~~

final_voltage_mv 預期為 -58.406401（單位 mV，輸出六位小數）。如果不同，應視為 reference behavior regression，而不是自行修改文件數字。Demo exit code：0。

- cargo test --lib lif::tests --locked -- --nocapture 應顯示 26 passed、0 failed，exit code 0。
- 每個 targeted test 應顯示 1 passed、0 failed，exit code 0。
- PowerShell 用 $LASTEXITCODE；Bash 用 echo $? 讀取上一條命令退出碼。

失敗時提供完整錯誤輸出、失敗測試名、git rev-parse HEAD、OS、rustc --version。不要只提供截圖或只說「Demo 不對」。
