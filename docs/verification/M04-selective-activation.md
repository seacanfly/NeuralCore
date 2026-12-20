# M04 選擇性稀疏激活操作手冊（PR #14 分支）

> **注意：此功能尚未合併 main，下面命令必須在功能分支執行。**  
> 本手冊描述的已知實作 head：bc35bc520d6d557d8766e40c57966a854817024e。執行前必須重新確認 PR #14 的 live head；若分支已更新，應以實際 head 和最新 CI 為準。
> **目前整合阻塞：**PR #14 與 live main 分岔且 mergeable=false；此外 v1.0 Top-K fixture 的 global budget 數字與 seed-inclusive 規則相衝突。測試前先讀 `workstreams/M04-001.md` 和 `docs/AI_INTERRUPTION_RECOVERY.md`，完成 branch sync／規格版本處理前，不要將舊 CI 當成目前 main 的驗證。

## 1. 測試這項功能解決什麼

M03 會傳遞事件，但不會決定收到訊號的候選神經元中哪些值得真正激活。M04 只處理活動前沿（active frontier），再透過 Top-K、threshold、InputGate 和預算限制選擇候選者。Trace 要能解釋選擇原因；continuation 要能在預算用完後安全續跑；品質指標要同時顯示相關項目找回率和錯誤激活率。

## 2. 前置條件和完整起點

- 作業系統：Windows 10／11 或 Ubuntu 24.04。
- 必要工具：Git（[官方下載](https://git-scm.com/downloads)）、Rustup（[官方安裝](https://rustup.rs/)）；Rust 1.100.1 stable、Cargo、rustfmt、Clippy。
- 必須有私有 Repository seacanfly/NeuralCore 的讀取權。
- 不需要外部 API key 或外部資料集。
- 所有命令從 Repository 根目錄執行。
- 這是 PR branch 測試，不是 main 測試；不可在 main 上執行這些命令並推斷 M04 存在。

從乾淨 clone 取得功能分支：

~~~bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git fetch origin
git switch --track origin/feat/M04-001-sparse-activation
git rev-parse HEAD
git --version
rustc --version
cargo --version
~~~

若本機已存在該分支，先從 Repository 根目錄確認沒有未提交工作：

~~~bash
git status --short
~~~

如果有任何輸出，先停止並保存工作，不要切換分支覆蓋它。若輸出為空，再執行：

~~~bash
git fetch origin
git switch feat/M04-001-sparse-activation
git pull --ff-only origin feat/M04-001-sparse-activation
git rev-parse HEAD
~~~

最後一行是本次測試的 exact commit SHA。不要用 reset --hard 或 git clean 清除工作。

確認 HEAD 是 PR #14 當前 head。若不是，先重新讀 PR #14 live 狀態；不要把舊 CI 當成新 commit 的測試證據。若分支需要同步 main，必須先保存現有工作並走安全同步流程，不可 force-push 或 reset。

## 3. 執行測試、Demo 和 Benchmark

先檢查格式並跑完整 suite：

~~~bash
cargo fmt --all -- --check
cargo test --test sparse_activation --locked -- --nocapture
~~~

執行 Demo：

~~~bash
cargo run --example sparse_activation_demo --locked
~~~

執行 100k／1M sparse-noise benchmark：

~~~bash
cargo bench --bench sparse_activation_baseline --locked
~~~

## 4. 每項測試在驗證什麼

目前 15 項 integration tests 的目的如下：

| 測試名稱 | 為什麼要測 |
|---|---|
| active_frontier_propagates_and_records_auditable_paths | 確認只沿活動前沿傳播，trace 記錄可稽核路徑，且不做全圖掃描。 |
| top_k_uses_score_then_neuron_id_and_seed_counts_in_global_budget | 確認 Top-K 依 score 排序，同分時以 ID 穩定決勝，seed 也計入全域預算。 |
| signed_inhibition_and_strict_threshold_match_reference_vectors | 確認興奮／抑制帶符號計算正確，threshold 邊界遵守凍結參考值。 |
| input_gate_rejection_is_traced_with_stable_reason | Gate 拒絕候選者時必須留有穩定 reason code，且不把它列入激活集合。 |
| duplicate_seeds_and_non_quiescent_graph_are_rejected_before_mutation | 重複 seed 或非靜止圖狀態必須在改變圖之前拒絕。 |
| per_step_event_budget_traces_discarded_due_events | 每步事件預算超限時，丟棄事件要留下 trace，不可靜默遺失。 |
| depth_limit_and_region_budget_are_enforced | 深度和每區域預算必須同時受到限制。 |
| continuation_resume_matches_uninterrupted_episode | 中斷後續跑的結果必須等同不中斷完整執行。 |
| one_hundred_fresh_runs_have_identical_activation_reports | 相同圖和輸入重跑 100 次，報告必須完全一致。 |
| quality_metrics_report_recall_and_false_activation_rate | 同時計算 Recall@K 和 False Activation Rate，避免只報找回率而隱藏錯誤激活。 |
| zero_step_budget_suspends_and_resume_with_wrong_graph_is_rejected | 零步預算會安全暫停；continuation 不可拿到另一張圖上續跑。 |
| per_region_budget_limits_each_region_independently | 不同區域分別受到自己的激活預算限制。 |
| global_activation_budget_includes_seed_and_traces_excess_candidate | 全域預算包含 seed，超額候選者必須被 trace 為 budget truncated。 |
| duplicate_policy_output_is_rejected_and_partial_report_is_preserved | Policy 回傳重複候選者時拒絕錯誤輸出，且保存已有部分報告。 |
| policy_failure_preserves_partial_report_and_continuation | Policy 失敗時保留已完成報告和可用 continuation，不丟失進度。 |

單獨定位測試時，在 Repository 根目錄執行以下命令格式，將測試名稱替換成表格中的精確名稱：

~~~bash
cargo test --test sparse_activation <測試名稱> --locked -- --exact --nocapture
~~~

## 5. 預期結果與錯誤回報

Demo 最後摘要必須是：

~~~text
summary activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2
~~~

Benchmark 的兩組固定 fixture 預期：
- 100k 和 1M 節點圖都只訪問 100 個可達節點；
- 處理 99 條邊／事件；
- activated=100、Recall@K=1.0、False Activation Rate=0.0；
- full graph scans=0。

執行時間會隨 CPU、OS、Rust 編譯器和主機負載改變，不能把不同硬體的時間直接當成等價性能比較。現有驗收仍有 trace 來源／突觸 ID 完整性、圖拓撲不變性的獨立證據，以及 CPU／Rust／peak-memory metadata 缺口；15 項測試通過不代表 Gate 已接受。

- cargo fmt exit code 0。
- integration suite：15 passed、0 failed（若新增測試，總數可以增加）。
- Demo／Benchmark exit code 0。
- PowerShell 用 $LASTEXITCODE；Bash 用 echo $?。
- 失敗時提供完整輸出、測試名稱、git rev-parse HEAD、OS、rustc／Cargo 版本；Benchmark 另外提供 CPU／記憶體資訊。
