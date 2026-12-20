# NeuralCore 功能驗收總表（Owner 版）

> 更新日：2026-12-20  
> Main：`e85639c3f45242d2fd35bfc5ff2985377bd366fc`  
> M04 PR #14 head：`bc35bc520d6d557d8766e40c57966a854817024e`（base `8c21632`；目前比 main `e85639c` 落後 1 commit，恢復開發前先安全同步）  
> 這份表的目的：不需要讀程式碼，也能知道每個功能做什麼、為什麼要做、完成了哪些事、測試在防什麼錯，以及怎麼親手重現。

## 1. 先看狀態

| 狀態 | 意思 |
|---|---|
| ✅ 已接受 | 已合併 main，測試和 Gate 全部通過 |
| 🧪 技術驗證通過 | 技術測試通過，但獨立 Gate 尚未接受 |
| 🔄 進行中 | 正在實作／補驗收；部分測試可以先 PASS |
| ❌ 失敗／阻塞 | 有目前仍未解決的必要失敗 |
| 🟡 已準備 | 規格和測試已凍結，但功能還沒實作 |
| ⏳ 尚未開始 | 只有計畫，尚未進入規格準備 |

測試結果另用 PASS／FAIL／NOT RUN／BLOCKED 標示。**功能狀態和測試結果不是同一件事。**

## 2. 功能驗收總表

| 功能／狀態 | 為什麼需要（白話） | 已完成的具體內容 | 自動測試：測什麼、為什麼 | 手動定位：執行什麼、預期看到什麼 | 證據／限制 |
|---|---|---|---|---|---|
| **專案規格、AI 開發治理（M00）** ✅ | 讓不同 AI 按同一套規則工作，不會各自解讀進度、亂改主線或把未測功能說成完成。 | 已建立需求、架構、AI 權限、分支／PR／Gate、備份與恢復制度。這是開發治理，不是神經網絡程式。 | Documentation CI＋`python scripts/validate_docs.py`：檢查必要文件、需求 ID、流程規則和文件連結，避免文件缺漏或互相連錯。 | 在 repo 根目錄執行 `python scripts/validate_docs.py`。預期：輸出驗證摘要、exit code 0。 | M00 Gate Review：`docs/gates/M00_GATE_REVIEW_2026-12-20.md`。 |
| **Rust 工程底座／Library／CLI（M01）** ✅ | 先有可靠的工程地基，後續功能才能用相同工具編譯、測試和在 Windows／Linux 執行。 | Rust 1.100.1、Edition 2024、workspace、public library、CLI、設定驗證、錯誤型別和雙平台 CI。 | `cargo test --workspace --locked`：確認整個目前主線可測；`cargo check`／Clippy／build：抓編譯、型別和 lint 問題。主線完整回歸目前是 58 tests，不把 58 全部算成 M01 專屬測試。 | 執行 `cargo run --locked -- health manual-check`。預期：`status=ready instance=manual-check version=0.1.0`，exit code 0。 | PR #7；M01 Gate Review。 |
| **Core health API／CLI** ✅ | 讓外部程式或使用者可以確認核心是否正常啟動，而不是只知道程式沒有崩潰。 | `NeuralCore`、`HealthCheck`、`health <instance-name>`、輸入名稱驗證與穩定 exit code。 | CLI integration tests 3 項：驗證正常 health、未知命令、非法 instance name；防止錯誤輸入被當成成功。 | 正常：`cargo run --locked -- health manual-check` → `status=ready instance=manual-check version=0.1.0`。負向：`cargo run --locked -- unknown-command` → usage/error，exit code 2。 | 主線 Rust CI；`tests/cli.rs`。 |
| **單一神經元 LIF 模型（M02）** ✅ | 模擬一個神經元如何累積輸入、達到門檻後發出訊號，再回到重置狀態。這是網絡最基本的運算單位。 | 精確指數積分、電壓／時間／電流等單位、閾值、reset、不應期和部分時間步處理。 | 解析參考值與 unit tests：檢查靜息平衡、漏電公式、閾值與不應期；防止公式或時間步計算錯誤。 | `cargo run --example lif_demo --locked`。預期：`model=neuralcore.lif steps=20 spikes=[14.0] final_time_ms=20.0 final_voltage_mv=-58.406401`。 | PR #9；M02 Gate Review；LIF reference vectors。 |
| **可替換神經元介面／批次執行（M02）** ✅ | 讓以後可以換不同神經元模型，而不用把整個引擎綁死在 LIF；批次執行也要知道失敗在哪一步。 | `NeuronModel` trait、generic `run_sequence`、有序結果、錯誤時保留先前成功的進度。 | `tests/neuron.rs` 6 項：測不同模型能否接入、批次失敗索引／部分進度、相同輸入的 100 次確定性與 reset。 | `cargo test --test neuron -- --nocapture`。預期：6 passed、0 failed；也可單獨執行下方「M02 測試定位表」中的命名案例。 | 主線 Rust CI；`tests/neuron.rs`。 |
| **Generation-safe 神經元／突觸 ID（M03）** ✅ | 刪除一個節點後，若重用它的記憶體位置，舊 ID 不能錯誤指向新節點。 | Slot + generation ID、slot reuse、stale handle 拒絕及 generation 溢位保護。 | `neuron_and_synapse_ids_reuse_slots_with_new_generations`：確認舊 ID 不會認錯新節點；防止資料關聯串錯。 | `cargo test --test sparse_graph neuron_and_synapse_ids_reuse_slots_with_new_generations`。預期：該測試 `ok`，exit code 0。 | `tests/sparse_graph.rs`；M03 Gate Review。 |
| **稀疏神經圖／突觸生命週期（M03）** ✅ | 神經元之間要有真正的連接；但不應預先建立所有節點互連，否則規模一大就浪費資源。 | 有向 sparse adjacency、唯一方向邊、反向邊／自連接、突觸權重／興奮抑制／延遲、查詢／更新／刪除。 | `tests/sparse_graph.rs`：測唯一邊、反向和自連接、權重更新、刪除後無懸空邊；防止網絡拓撲損壞。 | `cargo test --test sparse_graph directed_edges_are_unique_but_reverse_and_self_edges_are_allowed`。預期：該測試 `ok`。 | 主線 12 項 sparse graph integration tests；M03 reference vectors。 |
| **延遲事件傳播與穩定排序（M03）** ✅ | 神經元發出訊號後，其他節點應按突觸延遲收到；同一時間多個訊號也必須有固定處理順序。 | M03 scheduler、事件 ID、due step、fan-out、fan-in 穩定排序、刪除後取消待處理事件。 | 單一延遲、branch/fan-in 排序、刪除後取消、100 次重複 trace；防止事件提早／遺失／次序漂移。 | `cargo run --example sparse_graph_demo --locked`。預期事件依 step 2、3、4 送達，最後 `summary neurons=4 synapses=4 pending_events=0 current_step=4`。 | PR #11；M03 Gate Review；M03 benchmark。 |
| **選擇性稀疏激活／競爭抑制（M04-001）** 🔄 | M03 會送到訊號，但還需要決定「哪些收到訊號的神經元真的要被激活」，避免整張網絡無差別運算。 | PR #14 已加入 active frontier、Top-K／threshold policy、InputGate、深度／事件／全域／分區預算、trace、continuation、Recall@K／False Activation Rate、Demo 和 benchmark。 | 15 個 M04 integration tests 在 PR head `bc35bc5` 的 Windows／Ubuntu CI 均 PASS。測前沿、排序、抑制／閾值、Gate、budget、錯誤策略、續跑、確定性與品質指標。個別案例見第 5 節。 | 先切到 `feat/M04-001-sparse-activation`，再執行 `cargo test --test sparse_activation --locked -- --nocapture`、`cargo run --example sparse_activation_demo --locked`、`cargo bench --bench sparse_activation_baseline --locked`。Demo 預期 `activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2`。 | [PR #14](https://github.com/seacanfly/NeuralCore/pull/14)；[Rust CI #50616938288](https://github.com/seacanfly/NeuralCore/actions/runs/50616938288)；[Docs CI #50616938272](https://github.com/seacanfly/NeuralCore/actions/runs/50616938272)。測試通過不等於 Gate 接受；尚有 trace 完整性和 benchmark 環境資訊等驗收缺口需 Verifier 核對。 |
| **持久化／快照／恢復（M05）** ⏳ | 關閉程式或重啟電腦後，重要狀態仍應能保存並正確恢復。 | 尚未實作。 | 尚無此功能的接受測試；規格階段需先定義 round-trip、檔案損壞、版本遷移和中斷寫入案例。 | 尚無可執行命令；實作前不得編造手動步驟。 | 只有規劃；未有 accepted M05 task／Gate。 |
| **STDP／Hebbian 學習與結構成長（M06／M07）** ⏳ | 讓經常相關的神經元連接能調整，並在有需要時新增或修剪連接。 | 尚未實作。 | 尚無接受測試；未來需測權重更新方向、上下界、錯誤增邊、修剪與預算。 | 尚無可執行命令。 | 未開始。 |
| **知識、概念、回憶、預測、多模態與自主能力（M08–M17）** ⏳ | 讓系統逐步從單純訊號傳播走向可追溯知識、聯想和預測。 | 尚未實作；各子能力需分別拆列和驗收，不能以一個 M 編號宣稱整段完成。 | 各能力尚無接受測試；必須按各自的資料、holdout、baseline 和指標凍結測試。 | 尚無可執行命令。 | 長期目標，不是目前功能。 |

## 3. M01–M03：手動重現步驟

以下命令由 repository 根目錄執行；Windows PowerShell 和 Linux Bash 均可。主線目前使用 Rust 1.100.1 stable。

### M00：文件規則驗證

```bash
python scripts/validate_docs.py
```

預期 exit code 0。這只驗證文件規則和連結，不是神經功能測試。

### M01：工程底座與 CLI

```bash
rustc --version
cargo test --workspace --locked
cargo run --locked -- health manual-check
```

預期 Rust 版本為 1.100.1；測試全通過；CLI 顯示：

```text
status=ready instance=manual-check version=0.1.0
```

再單獨執行負向案例：

```bash
cargo run --locked -- unknown-command
```

預期顯示 usage/error，exit code 2。PowerShell 用 `$LASTEXITCODE` 查看；Bash 用 `echo $?` 查看。

### M02：LIF Demo 與模型／Batch 測試

```bash
cargo run --example lif_demo --locked
cargo test --test neuron -- --nocapture
```

預期 Demo 顯示 steps=20、spike time=14.0 ms；neuron integration suite 為 6 passed、0 failed。

可單獨定位關鍵案例：

```bash
cargo test --lib resting_voltage_remains_at_equilibrium
cargo test --lib passive_leak_matches_analytic_reference
cargo test --lib partial_refractory_step_integrates_only_active_remainder
cargo test --test neuron batch_failure_reports_index_and_preserves_only_prior_progress
cargo test --test neuron identical_sequences_are_deterministic_for_one_hundred_runs
```

### M03：稀疏圖／延遲事件 Demo 與測試

```bash
cargo test --test sparse_graph -- --nocapture
cargo run --example sparse_graph_demo --locked
```

Demo 的預期事件：
- step 2：A → C，-0.250 nA（抑制）
- step 3：A → B，+0.500 nA（興奮）
- step 4：B → D，+0.750 nA（興奮）
- step 4：C → D，-0.125 nA（抑制）

最後一行必須是：

```text
summary neurons=4 synapses=4 pending_events=0 current_step=4
```

可單獨定位：

```bash
cargo test --test sparse_graph neuron_and_synapse_ids_reuse_slots_with_new_generations
cargo test --test sparse_graph directed_edges_are_unique_but_reverse_and_self_edges_are_allowed
cargo test --test sparse_graph single_edge_is_delivered_only_at_its_due_step
cargo test --test sparse_graph branch_fan_in_is_delivered_in_stable_source_order
cargo test --test sparse_graph removing_synapse_cancels_its_pending_events
cargo test --test sparse_graph removing_neuron_removes_incident_edges_and_cancels_queued_events
cargo test --test sparse_graph repeated_runs_produce_identical_event_traces
cargo test --test sparse_graph accepted_lif_spike_maps_to_integer_graph_step
```

### M04：只在 PR #14 功能分支重現

M04 尚未合併 main。先切到正確分支：

```bash
git fetch origin
git switch --track origin/feat/M04-001-sparse-activation
```

若本機分支已存在，使用 `git switch feat/M04-001-sparse-activation`。

再執行：

```bash
cargo fmt --all -- --check
cargo test --test sparse_activation --locked -- --nocapture
cargo run --example sparse_activation_demo --locked
cargo bench --bench sparse_activation_baseline --locked
```

測試預期為 15 passed、0 failed。Demo 最後摘要：

```text
summary activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2
```

Benchmark 使用兩張固定圖：100,000 個節點（100 個可達）和 1,000,000 個節點（仍只有 100 個可達）；兩者預期都訪問 100 個節點、處理 99 條邊、Recall@K=1.0、False Activation Rate=0。Benchmark 時間會隨硬體和作業系統改變，不能把不同機器的微秒數直接當成快慢結論。

**目前 M04 已知驗收缺口：**現有 15 項測試通過，但 trace 對來源／突觸 ID 的完整斷言、激活前後圖拓撲與突觸參數不變的獨立案例，仍需 Verifier 逐項核對；目前 benchmark 的 CI 輸出也尚未完整記錄 CPU／Rust／記憶體峰值。這些缺口不會因 CI 全綠而自動消失。

## 4. Benchmarks 與自動測試的分別

| 類型 | 用途 | 是否等於功能驗收 |
|---|---|---|
| 自動測試 | 程式自動判斷預期行為是否正確 | 是必要證據，但仍需符合全部驗收條件 |
| Demo | 快速展示如何呼叫和觀察功能 | 否 |
| Benchmark | 量時間、吞吐量、記憶體和規模成本 | 只有凍結的 correctness／threshold 項目可作驗收；速度數字本身不等於功能正確 |
| 手動 smoke | Owner 以少數命令確認外部可觀察行為 | 是補充證據，不取代自動測試 |

## 5. 名詞小字典（不需要先懂神經科學）

- **Neuron（神經元）：**計算中的一個節點；接收訊號，依規則決定是否發出訊號。
- **Synapse（突觸）：**兩個神經元之間的連接；保存方向、強度、興奮／抑制類型和延遲。
- **Spike／Event（脈衝／事件）：**一個神經元發出的訊號，以及訊號在網絡中傳遞的紀錄。
- **LIF：**一種簡化神經元模型；可以理解成「慢慢累積輸入，達到門檻就發訊號」。
- **Sparse（稀疏）：**只保存真正存在的連接，不假設每個節點都連到所有其他節點。
- **Active frontier（活動前沿）：**本輪真的收到訊號、因此值得繼續處理的那小部分節點。
- **Top-K：**在候選者中挑分數最高的 K 個；例如 K=2 就只保留前兩名。
- **InputGate：**候選者進入下一步前的門禁；可以允許或拒絕。
- **Budget（預算）：**限制單次運算能處理多少節點、事件或步數，避免無限制擴張。
- **Recall@K：**應該找回的相關項目，有多少出現在前 K 名。
- **False Activation Rate：**不相關項目中，有多少被錯誤激活。

## 6. 本表維護規則

每次功能任務都要先更新此表的功能項目與測試計畫，再開始實作；完成後補實際結果和精確 commit／CI／Gate 證據。詳細強制規則見 [FEATURE_VERIFICATION_STANDARD.md](FEATURE_VERIFICATION_STANDARD.md)；可複製模板見 [FEATURE_VERIFICATION_CARD.md](../templates/FEATURE_VERIFICATION_CARD.md)。
