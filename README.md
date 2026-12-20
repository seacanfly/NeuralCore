# NeuralCore

NeuralCore 是以 Rust 建立的模組化、稀疏神經計算核心研究專案。長期目標是形成可追溯的聯想、記憶、回憶、預測、泛化與持續學習能力；目前只把已由程式碼、測試、CI 和 Gate 證據證明的能力標為完成。

> **目前狀態（2026-12-20）**：M00–M03 已接受並合併；M04「選擇性稀疏激活」的規格已凍結並通過 Planning Gate，正在實作。M04 不能因規格或 CI 通過而提前標記完成。

## 狀態圖示

| 圖示 | 狀態 | 判定方式 |
|---|---|---|
| ✅ | 已完成（ACCEPTED） | 實作存在、必須測試通過、AI Verifier PASS，且 Gate 已接受並合併 |
| 🔄 | 正在進行（IN_PROGRESS） | 已開始實作；尚未完成全部驗收或尚未合併 |
| ❌ | 失敗／阻塞（BLOCKED） | 有必須處理的失敗、缺少依賴或證據；不可當成完成 |
| ⏳ | 尚未開始（PLANNED） | 已列入規劃，但尚未進入實作 |
| 🧪 | 已驗證、待接受（VERIFIED） | 技術測試已通過，但獨立驗證或 Gate 尚未完成 |

**重要：**只有 ✅ 代表該項能力已完成並接受。文件中寫了設計、任務 READY，或一般 CI 綠燈，都不等於功能完成。

## 功能進度總覽

| 功能 | 狀態 | 已完成的具體內容 | 對應測試／證據 |
|---|---|---|---|
| M00 專案規格、治理與恢復流程 | ✅ | 最終目標、需求追蹤、AI 開發委派、PR／Gate 流程、Git 備份與 clean restore | M00 Gate Review；PR #5；備份與恢復紀錄 |
| M01 Rust 工程基礎 | ✅ | Rust workspace、library／CLI、設定驗證、錯誤型別、health smoke API、固定 toolchain、Windows／Linux CI | 9 tests／OS；fmt、check、Clippy、test、doc、build、CLI smoke |
| M02 LIF 單神經元模型 | ✅ | 可替換的 `NeuronModel` contract、確定性 LIF、精確指數積分、batch runner、reset、spike／refractory 狀態 | 41 tests／OS；解析參考向量；Demo 在 14.0 ms 發放；benchmark |
| M03 稀疏神經圖與事件傳播 | ✅ | generation-safe neuron／synapse ID、有向稀疏鄰接、興奮／抑制突觸、延遲事件、確定性排序、事件取消、交易式 fan-out | 58 tests／OS；graph Demo；5-run benchmark；M03 Gate Review |
| M04 選擇性稀疏激活 | 🔄 | 正在加入 active-frontier engine、Top-K／threshold policy、InputGate、抑制、預算、路徑 trace、continuation、Recall@K／False Activation Rate | 已建立 M04 測試、Demo、100k／1M scaling benchmark；待 exact-head CI、獨立 Verifier 和 Gate |
| M05 狀態持久化與恢復 | ⏳ | 尚未實作 | 待規劃及凍結測試 |
| M06 突觸可塑性 | ⏳ | 尚未實作 STDP／Hebbian／穩態調節 | 待規劃及凍結測試 |
| M07 結構可塑性 | ⏳ | 尚未實作自動建邊、強化、削弱、修剪 | 待規劃及凍結測試 |
| M08–M17 知識、概念、回憶、預測、多模態、持續學習及自主能力 | ⏳ | 尚未實作；詳細依賴與需求見 Roadmap | 尚無完成證據 |

### 已接受的實作細節

**M01 — 工程底座**
- Rust 1.100.1 stable，Edition 2024，鎖定 `Cargo.lock`。
- Windows 2025（MSVC）及 Ubuntu 24.04（GNU）CI。
- CLI health smoke 預期輸出：`status=ready instance=local-smoke version=0.1.0`。

**M02 — LIF**
- 使用 f64 exact exponential integration。
- 驗證參數、初始狀態、輸入與數值溢位；錯誤輸入不會部分改變神經元狀態。
- 支援不應期與 reset；通用 batch runner 依賴 trait contract，而非綁定 LIF 實作。

**M03 — SparseGraph**
- neuron／synapse ID 以 slot + generation 防止舊 handle 被重用後誤指新節點。
- 邊為有向稀疏 adjacency；反向邊獨立，允許 self-edge；同一方向重複邊會被拒絕。
- 突觸將非負幅值與 Excitatory／Inhibitory polarity 分開；延遲採正整數 step。
- 事件只在 due step 投遞，順序固定為 target、source、synapse、event ID。
- 移除神經元／突觸會清除相連邊並留下 pending-event cancellation 記錄。
- Graph 不擁有或 step 具體神經元模型；LIF 與 graph 由呼叫端協調。

**M04 — 當前正在實作**
- 不建立第二套事件排程器；沿用 M03 的事件 ID、延遲及投遞順序。
- 只處理 seed 與事件到達的 active frontier，不允許掃描整張圖。
- signed current 按 M03 delivery order 累加；抑制電流會降低分數。
- Top-K per region、strict-threshold inhibition、可替換 InputGate。
- depth、per-step event、global activation、per-region activation、per-call step-advance budgets。
- trace 要指出來源 event、source、synapse、target、depth、score、primary path、decision。
- continuation 只在記憶體中續跑；M05 v1.0 只允許保存已完成且 quiescent 的 episode。

## 自動測試與證據

| 功能 | 測試內容 | 已記錄結果 |
|---|---|---|
| M01 | toolchain、格式、編譯、Clippy、測試、文件、build、CLI smoke | 9 passed／0 failed per OS |
| M02 | LIF 解析／數值向量、threshold boundary、refractory、invalid input、transactionality、100-run determinism、generic runner | 41 passed／0 failed per OS；14.0 ms Demo |
| M03 | ID generation／slot reuse、edge uniqueness、polarity、delay、排序、取消、overflow transactionality、LIF integration、100-run determinism | 58 passed／0 failed per OS；Demo 與 5-run benchmark PASS |
| M04 | active frontier、Top-K tie-break、signed inhibition、strict threshold、InputGate、event/depth budgets、continuation/resume、100-run determinism、Recall／FAR | 🔄 測試程式已建立；尚待 CI 執行及 Gate 接受 |

M03 Gate 的 58 項測試分組為：library/domain unit 35、CLI integration 3、neuron integration 6、public API 2、sparse graph integration 12。以上是 M03 接受記錄中的測試結果，不是本次新執行的本機測試。

### 目前主線 CI

- [main Documentation CI — 50541246356](https://github.com/seacanfly/NeuralCore/actions/runs/50541246356)：PASS，Ubuntu／Windows。
- [main Rust CI — 50541246312](https://github.com/seacanfly/NeuralCore/actions/runs/50541246312)：PASS，Ubuntu／Windows，測試、格式、Clippy、文件、build、CLI、LIF／SparseGraph Demo 與 benchmark jobs 均成功。
- [main Repository Backup — 50541246285](https://github.com/seacanfly/NeuralCore/actions/runs/50541246285)：PASS。
- [2026-12-20 scheduled backup — 50607779068](https://github.com/seacanfly/NeuralCore/actions/runs/50607779068)：PASS；備份 artifact `17358528023`，對應 main HEAD `d6046cf5dce47a503d79c029f7bcbc266eceb28a`，有效期至 2027-03-20。

主線 CI 只證明主線當前已有程式可以建置及通過相應檢查；它不代表 M04 尚未合併的實作已通過 CI。

## 手動重現測試手順

以下命令均在 repository 根目錄執行。Windows PowerShell、Linux shell 均可使用；專案指定 Rust 1.100.1 stable。手動操作是為了重現 Demo 和觀察結果，不需要手動修改程式碼或操作 Git。

### 1. 確認環境

```powershell
rustc --version
cargo --version
```

預期 Rust compiler 顯示 `rustc 1.100.1`。若版本不同，先依 [rust-toolchain.toml](rust-toolchain.toml) 安裝／切換工具鏈。

### 2. 執行完整品質檢查與測試

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --all-targets --locked
```

預期：每條命令 exit code 為 0；Clippy 不得有 warning；測試摘要應顯示 0 failed。這組命令驗證整個 workspace，不等同於某個學習能力的品質 benchmark。

### 3. 重現 M01 CLI smoke

```powershell
cargo run --locked -- health local-smoke
```

預期輸出：

```text
status=ready instance=local-smoke version=0.1.0
```

錯誤命令的負向測試：

```powershell
cargo run --locked -- unknown-command
```

預期 exit code 為 2，並輸出 usage／error 訊息。

### 4. 重現 M02 LIF 神經元 Demo

```powershell
cargo run --example lif_demo --locked
```

預期：固定 20-step 輸入序列只在 14.0 ms 發生一次 spike。這個 Demo 驗證單一 LIF 模型的凍結輸入序列，不代表已實現學習。

### 5. 重現 M03 稀疏圖與事件傳播 Demo

```powershell
cargo run --example sparse_graph_demo --locked
```

預期最後一行：

```text
summary neurons=4 synapses=4 pending_events=0 current_step=4
```

可在前面的輸出中查看 event ID、source、target、synapse、delivery step 和 signed current。預期延遲事件依 step 到達，最後沒有 pending event。

### 6. 重現 M04 選擇性激活 Demo（實作分支 CI 通過後）

```powershell
cargo run --example sparse_activation_demo --locked
```

預期摘要行：

```text
summary activated=4 visited_nodes=4 edges=4 events=4 full_graph_scans=0 pending_events=0 current_step=2
```

逐行 trace 應包括 seed、兩個第一層候選及一個 fan-in 目標；最後目標分數為 1.25 nA、depth 為 2。此步驟只有在 M04 實作分支已通過相應 CI 並合併後，才能在 main checkout 執行。

### 7. 重現 M04 個別驗收案例（實作分支 CI 通過後）

```powershell
cargo test --test sparse_activation active_frontier_propagates_and_records_auditable_paths -- --exact --nocapture
cargo test --test sparse_activation top_k_uses_score_then_neuron_id_and_seed_counts_in_global_budget -- --exact --nocapture
cargo test --test sparse_activation signed_inhibition_and_strict_threshold_match_reference_vectors -- --exact --nocapture
cargo test --test sparse_activation input_gate_rejection_is_traced_with_stable_reason -- --exact --nocapture
cargo test --test sparse_activation per_step_event_budget_traces_discarded_due_events -- --exact --nocapture
cargo test --test sparse_activation depth_limit_and_region_budget_are_enforced -- --exact --nocapture
cargo test --test sparse_activation continuation_resume_matches_uninterrupted_episode -- --exact --nocapture
cargo test --test sparse_activation one_hundred_fresh_runs_have_identical_activation_reports -- --exact --nocapture
cargo test --test sparse_activation quality_metrics_report_recall_and_false_activation_rate -- --exact --nocapture
```

每條命令預期顯示 1 passed、0 failed。這些測試分別重現活動前沿與 trace、Top-K tie-break、抑制與 threshold、gate 拒絕、事件預算、depth／region budget、續跑一致性、100 次確定性，以及 Recall@K／False Activation Rate。

### 8. 重現 M04 100k／1M 稀疏擴展 benchmark（實作分支 CI 通過後）

```powershell
cargo bench --bench sparse_activation_baseline --locked
```

benchmark 會對兩種固定圖各執行 5 次：
- Base：100,000 個神經元，只有 100 個可達節點、99 條鏈路，其餘 99,900 個為孤立節點。
- Noise ×10：1,000,000 個神經元，可達子圖仍是同一個 100 節點／99 邊鏈，其餘 999,900 個為孤立節點。

兩種 fixture 的預期結果均為 visited nodes = 100、processed edges = 99、activated = 100、Recall@K = 1.0、False Activation Rate = 0.0、full graph scan = 0。執行時間依 CPU、OS 和記憶體而變，不設絕對速度門檻。

### 9. 如何回報手動重現失敗

請保留完整命令與終端輸出，並提供 OS、`rustc --version`、失敗命令的 exit code。不要為了重現測試而刪除 build 產物、修改 frozen fixture 或更改測試期望值。

## 文件與開發入口

- [00_START_HERE.md](00_START_HERE.md)：跨模型開發入口與文件閱讀順序。
- [PROJECT_LEDGER.md](PROJECT_LEDGER.md)：目前任務、分支、commit、Gate 和 CI 的即時狀態。
- [01_PROJECT_STATUS.md](01_PROJECT_STATUS.md)：已實作能力與工程成熟度。
- [06_ROADMAP_AND_ACCEPTANCE.md](06_ROADMAP_AND_ACCEPTANCE.md)：里程碑狀態與驗收規則。
- [07_TESTING_AND_METRICS.md](07_TESTING_AND_METRICS.md)：測試策略與學習指標。
- [23_REQUIREMENTS_TRACEABILITY_MATRIX.md](23_REQUIREMENTS_TRACEABILITY_MATRIX.md)：需求、模組、測試和 Gate 對照。
- [docs/BUILDING_AND_TESTING.md](docs/BUILDING_AND_TESTING.md)：安裝、建置與 CI 命令。
- [M04 Task Brief](tasks/M04-001-sparse-activation.md)、[ADR-016](docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md)、[M04 frozen reference vectors](docs/benchmarks/M04-001-sparse-activation-reference-vectors.md)。

## Repository 與架構邊界

- GitHub repository：[`seacanfly/NeuralCore`](https://github.com/seacanfly/NeuralCore)，Private；default branch：`main`。
- main branch protection 未啟用，依 [GOV-EXC-001](docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md) 豁免。AI 仍必須使用 task branch、PR、exact-head CI、獨立驗證及 Gate；不直接提交 main。
- 專案目前沒有第三方 Rust dependency；核心禁止 unsafe code。
- 模組化／熱替換目前是強制架構規格，不表示 registry、plugin loader、state migration 或 runtime hot-swap 已經實作。
- 尚無正式產品 release；License 尚未選擇，不得自行新增或宣稱開源。
- 本機 clone 的未提交變更無法透過 GitHub 連線查看；遠端狀態不能冒充使用者電腦的 working tree 狀態。

