# M03 稀疏圖、突觸與延遲事件排程操作手冊

## 1. 測試這項功能解決什麼

稀疏圖保存神經元之間真實存在的連線，而不是建立所有節點的完全互連。突觸要保存方向、強度、興奮／抑制類型和延遲。事件排程器則確保訊號只在應到達的步數送達，同時保持順序穩定；刪除神經元或突觸後，相關排隊事件必須取消。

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

## 3. 執行完整測試和 Demo

~~~bash
cargo test --test sparse_graph --locked -- --nocapture
cargo run --example sparse_graph_demo --locked
~~~

## 4. 每項測試在驗證什麼

| 測試名稱 | 為什麼要測 |
|---|---|
| directed_edges_are_unique_but_reverse_and_self_edges_are_allowed | 同方向重複邊必須拒絕，但反方向邊和自連接必須允許。 |
| synapse_update_preserves_identity_and_changes_signed_current | 更新突觸權重／極性／延遲時，突觸 ID 不變，帶符號電流要正確改變。 |
| invalid_edges_do_not_mutate_graph | 非法權重、零延遲或 stale neuron ID 不能讓圖留下部分修改。 |
| pending_event_keeps_synapse_values_from_scheduling_time | 已排程事件應使用排程時的突觸參數，不受之後更新影響；後續事件則使用新值。 |
| single_edge_is_delivered_only_at_its_due_step | 事件不可提早送達，且在正確 due step 送達一次。 |
| branch_fan_in_is_delivered_in_stable_source_order | 分支和匯入多條路徑時，事件排序固定，興奮／抑制值正確。 |
| scheduler_rejects_duplicate_emission_and_out_of_order_drain | 同一來源同一步不可重複發送，排程器不可倒序 drain。 |
| removing_synapse_cancels_its_pending_events | 突觸刪除後，透過該突觸排隊的事件必須取消。 |
| removing_neuron_removes_incident_edges_and_cancels_queued_events | 神經元刪除後，所有關聯邊和相關事件都必須移除，其他無關邊仍保留。 |
| repeated_runs_produce_identical_event_traces | 相同輸入重複 100 次必須得到一致的事件 trace。 |
| accepted_lif_spike_maps_to_integer_graph_step | LIF 的 spike 時間要正確映射成圖的整數模擬步數。 |

單獨執行任一案例的命令格式如下，將最後的測試名稱替換成表格中的精確名稱：

~~~bash
cargo test --test sparse_graph <測試名稱> --locked -- --exact --nocapture
~~~

例如：

~~~bash
cargo test --test sparse_graph single_edge_is_delivered_only_at_its_due_step --locked -- --exact --nocapture
~~~

## 5. 預期結果與錯誤回報

Demo 的事件摘要應反映以下送達順序：

| Delivery step | 事件 | 電流 | 意義 |
|---:|---|---:|---|
| 2 | A → C | -0.250 nA | 抑制 |
| 3 | A → B | +0.500 nA | 興奮 |
| 4 | B → D | +0.750 nA | 興奮 |
| 4 | C → D | -0.125 nA | 抑制 |

最後一行必須是：

~~~text
summary neurons=4 synapses=4 pending_events=0 current_step=4
~~~

- 完整 suite 目前為 12 passed、0 failed；未來增加測試時總數可增加。
- Demo exit code 0。
- PowerShell 用 $LASTEXITCODE；Bash 用 echo $?。
- 失敗時提供完整輸出、失敗測試名稱、git rev-parse HEAD、OS、rustc 和 Cargo 版本。

如果事件早到、晚到、順序不穩、刪除後還能送達，或最後 pending_events 不為 0，都屬於需要修復的行為問題。
