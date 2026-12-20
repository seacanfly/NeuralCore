# M04 選擇性稀疏激活操作手冊

> **狀態：PR 開發中，尚未合併／接受。** 本手冊測試 M04-001 的實作，不代表 M04 Gate 已通過。
> 本文件包含完整前置條件、clone、版本、命令、測試目的、預期結果和失敗回報方式。

## 1. 測試這項功能在做什麼

M03 已能讓神經元透過稀疏圖傳遞延遲事件，但不會決定哪些接收端應真正激活。M04 只處理事件觸及的 active frontier，透過 Top-K／threshold policy、InputGate 和資源預算選擇候選者，並在 trace 中保留來源、突觸、事件和決策理由。這避免每輪掃描整張圖，也讓激活與抑制可被稽核。引擎熱路徑使用 O(1) pending-event presence，不呼叫會遍歷整張 adjacency map 計算最大度數的 `SparseGraph::stats()`。

## 2. 前置條件和完整起點

- 支援的作業系統：Windows 2025（x86_64-pc-windows-msvc）及 Ubuntu 24.04（x86_64-unknown-linux-gnu）；CI 在兩者執行。
- 必要工具及版本：Git；Rustup；Rust 1.100.1 stable；Cargo；rustfmt；Clippy。Repository 的 `rust-toolchain.toml` 自動選擇版本並安裝所需元件。
- 私有倉庫讀取權限：`https://github.com/seacanfly/NeuralCore`。
- 不需要 GPU、外部 API key、資料集、額外環境變數或第三方 Rust crate。
- M04 的區域分配使用 immutable `RegionAssignments`（`Arc<BTreeMap<NeuronId, RegionId>>`）；續跑必須傳入同一共享 handle 的 clone。若要變更任何區域分配，建立新 handle，舊 continuation 會拒絕它。
- 所有命令均從 Repository 根目錄執行。

從父目錄開始，在 PowerShell 或 Bash 執行：

```bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git fetch origin
git switch --detach af12dc78514205b588b8e8f3244b4ae933fc9901
git status --short
git rev-parse HEAD
rustc --version --verbose
cargo --version
```

本手冊的程式碼基準 commit 是 `af12dc78514205b588b8e8f3244b4ae933fc9901`，包含 M04 程式碼、21 項 integration tests 和 benchmark metadata 改善。執行 `git rev-parse HEAD` 必須得到同一 SHA。若未來程式碼改變，必須同步更新本手冊 SHA；不能把舊 commit 的結果當成新程式碼的證據。

若使用既有 clone，先從 Repository 根目錄執行 `git status --short`。只要有任何輸出，就先保存／提交自己的工作並停止，不可直接切換分支或覆蓋檔案；只有輸出為空時，才可執行 `git fetch origin`，再按本節指定 SHA checkout。

## 3. 執行測試、Demo 和 Benchmark

M04 專項：

```bash
cargo test --test sparse_activation --locked
```

預期 21 passed、0 failed、exit code 0。

Workspace 回歸：

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
```

每條命令都應 exit code 0。Workspace tests 同時保護 M00–M03 回歸和 M04 行為。

## 4. 每項測試在驗證什麼

| 精確測試名稱 | 測試情境和目的 |
|---|---|
| `active_frontier_propagates_and_records_auditable_paths` | Fan-out／fan-in 傳播；驗證 active frontier、分數、深度、primary path、事件來源和突觸 ID，避免全圖掃描或 trace 缺資料。 |
| `activation_preserves_graph_topology_and_synapse_identity` | 激活前後比較 neuron／synapse 數量、outgoing adjacency 和 SynapseId，防止激活改動 M03 圖拓撲。 |
| `top_k_uses_score_then_neuron_id_and_seed_counts_in_global_budget` | 驗證 score 排序、同分 NeuronId tie-break、seed 計入全局預算、Top-K 淘汰的穩定 `policy_rejected` reason code，以及通過選擇後按 NeuronId 排程。 |
| `signed_inhibition_and_strict_threshold_match_reference_vectors` | 驗證興奮／抑制電流加總和 threshold 嚴格大於邊界。 |
| `input_gate_rejection_is_traced_with_stable_reason` | Gate 拒絕時必須有穩定 reason code，且候選者不得被激活。 |
| `duplicate_seeds_and_non_quiescent_graph_are_rejected_before_mutation` | 重複 seed／非靜止圖必須在改變 graph step、pending queue 或 spike marker 前拒絕。 |
| `per_step_event_budget_traces_discarded_due_events` | 每步事件超預算時必須記錄 BudgetTruncated，不可靜默丟失或重排。 |
| `depth_limit_and_region_budget_are_enforced` | 驗證最大傳播深度和每區域激活預算。 |
| `continuation_resume_matches_uninterrupted_episode` | 暫停後以同一 graph／immutable RegionAssignments／policy／gate 恢復，結果必須等同不中斷執行。 |
| `one_hundred_fresh_runs_have_identical_activation_reports` | 100 次重建 fixture，檢查激活集合、trace 和統計完全一致。 |
| `quality_metrics_report_recall_and_false_activation_rate` | 同時衡量 Recall@K 和 False Activation Rate，防止只靠少激活來假裝品質改善。 |
| `zero_step_budget_suspends_and_resume_with_wrong_graph_is_rejected` | 零步預算安全暫停，並拒絕把 continuation 用在另一個 graph 實例。 |
| `per_region_budget_limits_each_region_independently` | 不同區域分別計算 budget，防止超額激活。 |
| `global_activation_budget_includes_seed_and_traces_excess_candidate` | seed 計入全局預算；超額候選者必須有 BudgetTruncated trace。 |
| `duplicate_policy_output_is_rejected_and_partial_report_is_preserved` | Policy 重複回傳候選者時拒絕非法輸出，保留已完成進度。 |
| `policy_failure_preserves_partial_report_and_continuation` | Policy 執行失敗時保留 partial report 和 continuation。 |
| `continuation_rejects_external_graph_mutation_before_resume` | 同一 graph 實例在暫停後新增 neuron／synapse，resume 必須以 `ContinuationGraphModified` 拒絕，避免沿用已改變的拓撲或事件狀態。 |
| `continuation_rejects_synapse_parameter_update_after_suspend` | 暫停後修改既有突觸的 polarity／weight／delay，resume 必須拒絕。 |
| `continuation_rejects_synapse_removal_after_suspend` | 暫停後刪除已排程事件所依賴的突觸，resume 必須拒絕，不可繼續使用已變更的事件佇列。 |
| `continuation_rejects_changed_future_region_assignment` | 暫停後改用新的 immutable `RegionAssignments` map，即使修改的是尚未觸及的未來候選者，resume 也必須拒絕。 |
| `failed_graph_mutation_does_not_invalidate_continuation` | 無效的 synapse 更新不得增加 graph mutation revision；原 continuation 仍可正常恢復。 |

單獨執行某一項測試（從 Repository 根目錄）：

```bash
cargo test --test sparse_activation <精確測試名稱> --locked -- --exact --nocapture
```

## 5. 預期結果與錯誤回報

- M04 專項測試應為 21 passed、0 failed，exit code 0。
- Workspace 的 fmt、check、Clippy、test、doc 和 build 命令均應 exit code 0。
- 若任一命令非 0，視為該項驗證 FAIL；不要以後續命令成功掩蓋前一項失敗。
- Demo 與 Benchmark 的可觀察預期值列在下一節和 Benchmark 節；耗時及記憶體是環境依賴數值，不是固定門檻。
- 失敗時保存完整命令、輸出、exact commit SHA、OS 和工具版本；Benchmark 另提供完整 per-run 結果。

## 6. Demo（示例，不是 correctness test）

```bash
cargo run --example sparse_activation_demo --locked
```

預期最後摘要：

```text
summary activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2
```

Demo 只展示使用方式和可讀 trace，不取代自動化測試。

## 7. Benchmark（性能觀察，不是 correctness test）

```bash
cargo bench --bench sparse_activation_baseline --locked
```

固定 workload：
- Base：100,000 neurons；100 reachable nodes；99 chain edges；99,900 isolated nodes。
- Noise ×10：1,000,000 neurons；仍只有 100 reachable nodes 和 99 chain edges；999,900 isolated nodes。
- 每組 5 次，分開輸出 fixture 建置耗時與純 ActivationEngine 執行耗時，兩者各自輸出所有單次數值和 median；ActivationEngine 計時不包含 graph fixture 建置或品質指標計算。
- 兩組都必須得到 visited=100、processed edges/events=99、activated=100、Recall@K=1.0、False Activation Rate=0.0、full graph scans=0。
- 輸出 OS、CPU model、architecture、Rust 和 Cargo toolchain version，以及平台可取得的 process peak working set，並列出 activated、inhibited 和 budget-truncated counts。
- 時間與記憶體會隨硬體／OS／負載變化，不設絕對速度門檻；fixture 行為或稀疏工作量 assertion 失敗時必須以非零 exit code 結束。

## 8. Exit code 與失敗回報

PowerShell 每條命令後立即查看 `$LASTEXITCODE`；Bash 每條命令後立即查看 `echo $?`。0 表示成功，非 0 表示失敗。不要只看終端最後一行。

失敗時提供：
1. `git rev-parse HEAD` 完整輸出；
2. OS 版本、CPU 型號、`rustc --version --verbose`、`cargo --version`；
3. 完整命令和完整錯誤輸出；
4. integration test 的精確測試名稱及 assertion；
5. benchmark 的完整 per-run 和 summary 輸出。

不要刪除測試、修改預期值或降低 budget 來讓結果變綠。測試通過也不等於 M04 已被 Gate 接受。
