# 專案狀態與工程基線

> 狀態基準日：2026-12-20  
> 遠端 main 基線：`d6046cf5dce47a503d79c029f7bcbc266eceb28a`  
> 當前實作工作：M04-001 — Selective sparse activation（IN_PROGRESS；M04 planning Gate READY）  
> M00–M03：均已 ACCEPTED 並合併。

## 1. 狀態規則

| 圖示 | 狀態 | 含義 |
|---|---|---|
| ✅ | ACCEPTED | 實作、測試、獨立 Verifier、Gate 全部完成並合併 |
| 🧪 | VERIFIED | 技術驗收證據通過，尚未完成 Gate 接受 |
| 🔄 | IN_PROGRESS | 實作已開始，驗收未完成 |
| ❌ | BLOCKED | 依賴、測試或必要證據失敗／缺失 |
| ⏳ | PLANNED | 尚未開始 |

只有 ✅ 代表能力已完成。READY 表示任務 brief 和驗收方案凍結，不代表程式已實作。

## 2. Repository / CI live baseline

| 項目 | 狀態 |
|---|---|
| Repository | `seacanfly/NeuralCore`（Private） |
| Default branch | `main` |
| main HEAD | `d6046cf5dce47a503d79c029f7bcbc266eceb28a` |
| main branch protection | `protected: false`；GOV-EXC-001 waiver，AI 必須以 task branch／PR／CI／Verifier 補償 |
| Open PRs at recovery start | 0 |
| M04 implementation branch | `feat/M04-001-sparse-activation`，起始時與 main 同為上述 HEAD |
| Documentation CI | [50541246356](https://github.com/seacanfly/NeuralCore/actions/runs/50541246356)：Ubuntu／Windows PASS |
| Rust CI | [50541246312](https://github.com/seacanfly/NeuralCore/actions/runs/50541246312)：Ubuntu／Windows PASS |
| Push backup | [50541246285](https://github.com/seacanfly/NeuralCore/actions/runs/50541246285)：PASS |
| Scheduled backup | [50607779068](https://github.com/seacanfly/NeuralCore/actions/runs/50607779068)：PASS；artifact `17358528023`，source HEAD 為目前 main |
| License / Release | 尚未選擇 License；尚無正式產品 release |

Connected GitHub repository 只能證明遠端 ref／commit；無法讀取 Owner 電腦上未 push 的 local-only commits 或 working tree。

## 3. 能力實作狀態

| 能力 | 狀態 | 具體成果 | 測試／驗收記錄 |
|---|---|---|---|
| M00 規格、治理、AI 開發委派與備份制度 | ✅ | 最終需求、風險規則、PR/Gate 流程、adaptive roadmap、traceability、backup workflow | M00 Gate ACCEPTED；PR #5；verified recovery |
| M01 Rust engineering baseline | ✅ | Rust 1.100.1 workspace、library/CLI、config validation、health smoke、跨平台 CI | 9 tests／OS；fmt/check/Clippy/test/doc/build/CLI smoke |
| M02 LIF neuron | ✅ | NeuronModel contract、f64 exact exponential integration、refractory/reset、generic batch runner | 41 tests／OS；analytic vectors；14.0 ms spike Demo；benchmark |
| M03 sparse graph/event propagation | ✅ | generation-safe IDs、directed sparse adjacency、synapse lifecycle、delayed deterministic scheduler、cancellation | 58 tests／OS；fresh-checkout repeat；Demo、5-run benchmark；Gate ACCEPTED |
| M04 selective sparse activation | 🔄 | 開始實作 active frontier、Top-K/threshold、InputGate、signed inhibition、budgets、trace、continuation、quality metrics | M04 frozen vectors v1.0.0；實作分支待 exact-head CI、fresh checkout、Verifier、Gate |
| M05 persistence | ⏳ | 尚未實作 | 待規劃 |
| M06–M07 plasticity / structural growth | ⏳ | 尚未實作 | 待規劃 |
| M08–M17 knowledge、concept、recall、prediction、multimodal、autonomy、scale | ⏳ | 尚未實作 | 待規劃 |
| Runtime hot-swap | ⏳ | 架構要求已接受，runtime 尚未實作 | H0–H2 live switch／migration／drain／rollback 尚無實作測試 |

## 4. M01–M03 已接受的實際功能與證據

### M01 — Rust engineering baseline
- Rust 1.100.1 stable，Edition 2024；固定 Windows 2025／Ubuntu 24.04 target。
- Public library、CLI health smoke、輸入設定驗證、明確錯誤型別及 deterministic tests。
- PR #7 merge：`e12782434aad2f23e4991b818457162fd6c47c1b`；9 tests／OS，clean-checkout repeat PASS。

### M02 — LIF neuron
- `NeuronModel` contract 允許呼叫端替換模型，不綁定 LIF。
- LIF 使用 f64 exact exponential integration；有參數／初始狀態／非有限輸入／overflow 驗證、refractory 及 reset。
- 通用 batch runner 保留明確的 partial-progress 錯誤語義。
- PR #9 merge：`47652a6435f17e32b47500f465ce902c9fbcc3eb`；41 tests／OS；Demo 固定序列在 14.0 ms 發 spike；Verifier／Gate／post-merge CI／backup PASS。

### M03 — sparse graph and event propagation
- slot + generation handles，避免刪除重用後 stale ID 誤指新 entity。
- 有向稀疏 adjacency；一個 ordered pair 一條邊；反向邊獨立；self-edge 明確允許。
- 非負 weight 與 polarity 分離，正整數 step delay。
- M03 scheduler 負責 event ID、delay、deterministic delivery order；Graph 不 step 具體 neuron model。
- 刪除 node／synapse 會移除 incident edges 並記錄 pending event cancellations。
- PR #11 merge：`f5537ed2581bad56cc1555b5d57c4946ad346d1c`；58 tests／OS（35 unit、3 CLI、6 neuron、2 public API、12 graph）；100-run deterministic replay；Demo、5-run benchmark、fresh-checkout repeat、Verifier／Gate PASS。

## 5. M04-001 當前任務

- 狀態：**IN_PROGRESS**。Planning Gate 在 PR #13 合併後為 READY；這只是實作放行，不是 M04 ACCEPTED。
- 起始 main：`d6046cf5dce47a503d79c029f7bcbc266eceb28a`。
- 任務書：`tasks/M04-001-sparse-activation.md`。
- ADR：`docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`。
- Frozen test vectors：`docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0。
- Requirements：FR-004、FR-015；NFR-001/002/003/005/006/008。
- 必須只處理 accepted seeds 和 event-reached frontier；禁止 graph-wide scan。
- 必須符合 signed-current 累加、Top-K tie-break、strict threshold、InputGate、depth/event/global/per-region/per-call budgets、continuation/resume、trace、Recall@K/FAR、100-run determinism、100k/1M scaling。
- M05 v1.0 不序列化 live continuation，只支持 completed quiescent episode。

### M04 測試執行方法

在實作分支 CI 通過並合併後，Owner 可依 README 的「手動重現測試手順」執行：
- `cargo test --test sparse_activation -- --nocapture`
- `cargo run --example sparse_activation_demo --locked`
- `cargo bench --bench sparse_activation_baseline --locked`

在實作 Gate 前，這些只屬於待驗證的實作／測試，不標記為已通過。

## 6. Gate 和狀態同步規則

- PLANNED → READY → IN_PROGRESS → IMPLEMENTED → VERIFIED → ACCEPTED。
- 技術測試通過不等於 Gate ACCEPTED；只有 Verifier PASS + Gate Manager 記錄才能解鎖依賴能力。
- 未通過必過項目時標記 BLOCKED（README 用 ❌），保留測試輸出並修復。
- 每個任務結束更新 README、PROJECT_LEDGER、01_PROJECT_STATUS、Roadmap、需求追蹤矩陣、task brief、Gate report 與 changelog。
