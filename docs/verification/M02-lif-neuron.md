# M02 LIF 神經元操作手冊

## 1. 測試這項功能解決什麼

LIF（Leaky Integrate-and-Fire）是第一個可驗證的神經元模型。它讓輸入電流影響膜電位；膜電位達到門檻就發放 spike，之後進入 reset 和不應期。這些測試用解析參考值和邊界案例，確保計算沒有時間步、單位或數值錯誤。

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
rustc --version
cargo --version
~~~

Rust 版本應為 1.100.1。若已有 clone，進入 Repository 根目錄後確認工作目錄沒有要保留的變更，再更新 main。

## 3. 執行測試

完整 LIF unit tests：

~~~bash
cargo test --lib --locked -- --nocapture
~~~

執行可直接觀察的固定輸入 Demo：

~~~bash
cargo run --example lif_demo --locked
~~~

## 4. 每項測試在驗證什麼

以下為最重要的 LIF reference／boundary 案例。每個命令都可單獨執行：

~~~bash
cargo test --lib resting_voltage_remains_at_equilibrium --locked
cargo test --lib passive_leak_matches_analytic_reference --locked
cargo test --lib subthreshold_current_matches_analytic_reference --locked
cargo test --lib accumulated_current_spikes_at_frozen_step_endpoint --locked
cargo test --lib threshold_boundary_pair_is_stable_on_both_sides --locked
cargo test --lib refractory_period_holds_reset_then_resumes_integration --locked
cargo test --lib partial_refractory_step_integrates_only_active_remainder --locked
cargo test --lib non_finite_input_is_transactional --locked
cargo test --lib overflowing_input_is_transactional --locked
cargo test --lib time_step_below_f64_resolution_is_transactional --locked
cargo test --lib every_numeric_parameter_rejects_non_finite_values --locked
cargo test --lib invalid_reset_is_transactional --locked
~~~

| 測試 | 為什麼要測 |
|---|---|
| resting_voltage_remains_at_equilibrium | 沒有輸入時，膜電位不能無故漂移。 |
| passive_leak_matches_analytic_reference | 沒有額外刺激時，漏電變化要符合解析公式。 |
| subthreshold_current_matches_analytic_reference | 未達發放門檻的輸入仍須符合數值參考值。 |
| accumulated_current_spikes_at_frozen_step_endpoint | 累積輸入要在凍結的時間步端點正確發放。 |
| threshold_boundary_pair_is_stable_on_both_sides | 門檻上下兩側的結果必須區分正確。 |
| refractory_period_holds_reset_then_resumes_integration | 不應期內保持 reset 行為，期限過後恢復積分。 |
| partial_refractory_step_integrates_only_active_remainder | 不應期在一個時間步中結束時，只積分剩餘有效時間。 |
| non_finite_input_is_transactional | NaN／Infinity 輸入失敗時不能部分修改神經元狀態。 |
| overflowing_input_is_transactional | 數值 overflow 不能留下半更新狀態。 |
| time_step_below_f64_resolution_is_transactional | 時間步太小、無法改變 f64 時鐘時必須拒絕。 |
| every_numeric_parameter_rejects_non_finite_values | 每個數值參數都不能接受非有限值。 |
| invalid_reset_is_transactional | reset 參數無效時，原狀態要保持不變。 |

## 5. 預期結果與錯誤回報

Demo 的固定輸出摘要：

~~~text
model=neuralcore.lif steps=20 spikes=[14.0] final_time_ms=20.0 final_voltage_mv=-58.406401
~~~

- Demo exit code：0。
- 每個 targeted test 都應顯示 ok，測試命令 exit code：0。
- 完整 cargo test --lib 可能包含其他模組測試，總數會隨新增功能改變；請看實際結果，不要把歷史測試總數當成固定門檻。
- PowerShell 用 $LASTEXITCODE；Bash 用 echo $? 讀取上一條命令退出碼。

失敗時提供完整錯誤輸出、失敗測試名、git rev-parse HEAD、OS、rustc --version。不要只提供截圖或只說「Demo 不對」。
