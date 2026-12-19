# 專案狀態與工程基線

> 狀態基準日：2026-12-20
> 文件基線：0.6.1（AI-operated Git / adaptive planning）
> 當前能力階段：M02 / V0.2 — 單神經元 LIF 動力學（IN_PROGRESS；M01 ACCEPTED）
> M00 Gate：**ACCEPTED**
> 核心功能：M01 engineering workspace／API／CLI／CI 已 ACCEPTED；M02-001 LIF task brief、ADR-014 和 reference vectors v1.0.0 已凍結；LIF model、NeuronModel contract、batch runner、tests、demo 和 benchmark 正在獨立 task branch 實作，CI 驗證尚未完成

## 1. 專案現況摘要

NeuralCore 的最終目標、主要系統架構、模組化／熱替換標準、AI 自主開發與 Git 維護規則、依賴式路線圖及需求追蹤矩陣已建立。M00 的規格、治理、current-main 備份／恢復及獨立驗收均已通過。M01-001 已凍結 Rust 1.100.1 與 Windows/Linux target matrix，建立 workspace、library/CLI、deterministic tests 和 Rust CI，並由 PR #7 合併至 main `e12782434aad2f23e4991b818457162fd6c47c1b`。PR exact-head CI 與 post-merge fresh-checkout repeat 均在 Windows/Linux 通過；PR head 與 main commit 的 Git tree SHA 相同，完成 clean-clone reproducibility 驗證。

**實際狀態必須區分：**
- 已定義：文件中有要求，但不代表程式存在。
- IMPLEMENTED：程式／功能已存在。
- VERIFIED：凍結的測試和驗收證據實際通過。
- ACCEPTED：AI Verifier PASS 後，由 AI Gate Manager 記錄接受。

M01 workspace、engineering library/CLI smoke API 和測試已 ACCEPTED 並合併至 main `e12782434aad2f23e4991b818457162fd6c47c1b`。M02-001 task brief、ADR-014 和 reference vectors v1.0.0 已凍結；M02 implementation 正在 `feat/M02-001-lif-neuron-dynamics` 進行，尚未 VERIFIED／ACCEPTED。神經圖、突觸、學習算法及 hot-swap runtime 仍未實作。

## 2. Repository 與 CI 真實狀態

| 項目 | 已核實狀態 |
|---|---|
| GitHub repository | seacanfly/NeuralCore |
| Visibility | Private |
| Default branch | main |
| Live main HEAD | `3359de5639bbf5da4b532b7f77847f472f94f901`（M02 planning PR #8 squash merge；M01 PR #7 merge remains `e127824...`） |
| main branch protection | GitHub API 回報 protected:false；依 GOV-EXC-001 豁免 |
| PR #5 | 已合併；AI-owned Git／adaptive roadmap／traceability／backup workflow |
| PR #5 exact-head CI | Run 50526926199；Ubuntu／Windows 均 success |
| PR #5 main push CI | Run 50527229776；Ubuntu／Windows 均 success |
| Current-main Backup | Run 50533147905；completed/success；artifact 17327632295；restored HEAD `3359de5639bbf5da4b532b7f77847f472f94f901` |
| M01 post-merge Documentation CI | Run 50532117959；Ubuntu／Windows success on M01 merge tree |
| M01 Rust CI / clean-checkout repeat | Run 50532117464；Ubuntu／Windows success on M01 merge tree；same tree as tested PR head |
| Latest M02 PR #9 Documentation CI | Run 50534873103；Ubuntu／Windows success on `3ee153d1b5fe5a1d055e84c615e7f1af9e5152fd` |
| Latest M02 PR #9 Rust CI | Run 50534873128；Ubuntu／Windows failed at `cargo fmt --all -- --check`; remaining Rust steps not run |
| Latest main Documentation CI | Run 50533147961；Ubuntu／Windows success on `3359de5639bbf5da4b532b7f77847f472f94f901` |
| Latest main Rust CI | Run 50533147951；Ubuntu／Windows success on `3359de5639bbf5da4b532b7f77847f472f94f901` |
| Release / tags | 尚無正式產品 release |
| License | 未選擇；不得自行新增或宣稱開源 |

Documentation CI 檢查治理文件、需求追蹤 ID、M00–M17 規劃標題順序、AI operating policy、Rust/backup workflow safeguards 和 Markdown 本地連結；M01 Rust CI 另在 Windows／Linux 執行 format、check、Clippy、test、doc、build 和 CLI smoke。兩者均不驗證神經算法。

## 3. 已建立並接受的正式設計

- 最終目標和功能需求：`02_VISION_REQUIREMENTS.md`，G1–G7、FR-001 至 FR-017。
- 非功能要求：NFR-001 至 NFR-010，涵蓋安全、穩定、性能、擴展、跨平台、維護、可觀測、重現、替換和熱切換。
- 主要分層架構：`03_SYSTEM_ARCHITECTURE.md`。
- 學習與訓練設計：`04_LEARNING_AND_TRAINING.md`。
- 資料模型與接口：`05_DATA_MODEL_AND_INTERFACES.md`。
- 測試策略：`07_TESTING_AND_METRICS.md`、`20_EVALUATION_AND_GATE_POLICY.md`。
- 最終目標：`12_FINAL_TARGET_STATE.md`，FTS-001 至 FTS-008。
- 模組化與熱替換規範：`21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`、ADR-011。
- AI 全權 Git／開發／整合和成果回報：GOV-AUTONOMY-001、ADR-012、`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`。
- 需求追蹤：`23_REQUIREMENTS_TRACEABILITY_MATRIX.md`，連接 FR／FTS／NFR、模組、依賴、測試和 Gate。
- M00 Gate：`docs/gates/M00_GATE_REVIEW_2026-12-20.md`，ACCEPTED。
- M01 任務：`tasks/M01-001-rust-workspace-quality-baseline.md`，ACCEPTED；PR #7；Gate Review `docs/gates/M01_GATE_REVIEW_2026-12-20.md`。

以上是已接受的設計和治理成果，不是神經計算功能已實現的證據。

## 4. 核心功能實作狀態

| 領域 | 目前狀態 | 預期驗證方向 |
|---|---|---|
| Rust workspace / toolchain / CI | ACCEPTED and MERGED in PR #7; PR-head CI and post-merge fresh-checkout repeat PASS on Windows/Linux | exact toolchain、fmt/check/clippy/test/doc/build/CLI、clean-checkout repeat |
| LIF neuron | IN_PROGRESS on PR #9 (`3ee153d1`); implementation exists on task branch, not merged/accepted; latest Rust CI blocked at formatting | 解析／數值 reference、spike/reset/refractory; exact-head Windows/Linux CI and Gate pending |
| Sparse graph / event propagation | NOT IMPLEMENTED | 手算圖 fixture、事件順序、delay、ID lifecycle |
| Sparse activation | NOT IMPLEMENTED | active-frontier counters、precision/recall、false activation |
| Persistence / migration | NOT IMPLEMENTED | snapshot round-trip、corruption、interrupted write、restore |
| Plasticity / structural growth | NOT IMPLEMENTED | STDP/Hebbian vectors、bounded growth、prune、budget |
| Knowledge / provenance | NOT IMPLEMENTED | schema、idempotency、source-chain、conflicting claims |
| Concept / assembly | NOT IMPLEMENTED | novelty、ambiguity、false merge/split、holdout |
| Recall / prediction / replay | NOT IMPLEMENTED | Recall@K、prediction baseline、continual-learning retention |
| Runtime registry / hot swap | NOT IMPLEMENTED | conformance、H0–H2 live switch、migration、drain、rollback |
| Multimodal / self-supervised / autonomy | NOT IMPLEMENTED | modality holdout、self-supervised controls、controlled autonomy |
| Scale / long-run reliability | NOT IMPLEMENTED | hardware benchmark、resource curve、soak/recovery |

## 5. AI 的操作責任與 Owner 回報方式

Owner 已委派 AI 負責所有日常 Git/GitHub 和工程操作：檢查、branch/worktree、commit、task-branch push、PR、exact-head CI、AI Verifier、AI merge、備份／恢復、ledger 和常規維護。AI 不得直接寫入 main；main 的平台保護豁免狀態不變。

Owner 不需要：
- 閱讀或審查 source diff；
- 手動建立 branch、commit、push、PR 或執行 Git 命令；
- 按 Merge、批准一般技術方案或簽 Gate；
- 自行跑本可由 AI／CI 自動化的測試。

Owner 需要收到：
1. 目前進度及完成的功能；
2. 每項功能實際狀態；
3. 測試內容、目的、資料／fixture／seed、精確命令和環境；
4. PASS／FAIL／BLOCKED／NOT RUN、exit code、測量結果和證據連結；
5. 需要真實設備／GUI／外部環境時的手動驗證步驟、預期結果及失敗資訊；
6. 剩餘風險、限制和 AI 的下一步。

高影響保留事項仍按 GOV-AUTONOMY-001 取得操作專屬授權，例如改變最終目標、公開 repository、權限／secrets、付費服務、授權法律事項、不可逆資料或共享 Git 歷史破壞、外部部署副作用。

## 6. 路線圖與依賴 Gate

M00–M17 是可調整的規劃索引，不是不可修改的線性合同。AI Technical Lead 可以基於最終目標和技術證據調整順序、拆分／合併階段和並行互不依賴的工作。只有真實依賴能力尚未 ACCEPTED 時，才阻止依賴它的工作。每次重排必須同步 ADR、roadmap、23_REQUIREMENTS_TRACEABILITY_MATRIX.md、task brief 和 ledger，不能降低最終需求。

M00 與 M01 均已 ACCEPTED 並合併。M01 PR-head 與 post-merge clean-checkout CI 在 Windows/Linux 全數通過，PR head 和 main commit 的 Git tree 相同。M02-001 LIF task brief、ADR-014 和 reference vectors v1.0.0 保持凍結；實作正在 PR #9 的 task branch 進行，尚未 VERIFIED／ACCEPTED。最新 Documentation CI 通過；Rust CI 在 Windows/Linux 的 cargo fmt 檢查失敗，後續步驟尚未執行。M02 不包含神經圖或學習算法。

## 7. M00 Gate 和備份證據

- M00 Gate Review：ACCEPTED，證據見 `docs/gates/M00_GATE_REVIEW_2026-12-20.md`。
- M00-003：VERIFIED / MERGED，PR #5。
- Historical M00-003 backup：Run 50527229691；artifact ID 17324609397；source `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff`。
- Latest main backup after M01 merge：Run 50532117387；artifact ID 17327710578；restored HEAD `e12782434aad2f23e4991b818457162fd6c47c1b`。
- M01 post-merge Documentation CI：Run 50532117959；Ubuntu／Windows PASS。
- M01 post-merge Rust CI / clean-checkout repeat：Run 50532117464；Ubuntu／Windows PASS。
- M01 Gate Review：`docs/gates/M01_GATE_REVIEW_2026-12-20.md`，ACCEPTED；PR #7 squash merge `e12782434aad2f23e4991b818457162fd6c47c1b`.
- SHA-256、bundle verify、clean restore、HEAD check 和恢復副本的 docs validator 均 PASS。
- Artifact 保留 90 天並存放於 GitHub Actions；不宣稱它是跨供應商／離線異地備份。

## 8. 下一步

M02-001 — LIF neuron dynamics (READY)：
1. 在 `feat/M02-001-lif-neuron-dynamics` task branch 建立實作分支（本 planning PR 合併後）。
2. 實作 replaceable `NeuronModel` trait、LIF parameters/state/errors、單步更新和 generic batch runner。
3. 按 ADR-014 使用 f64 exact exponential integration，遵守 frozen step-end spike timestamp 和 refractory semantics。
4. 依 M02 reference vectors 實作解析／數值、threshold、reset、refractory、invalid input、overflow、transactionality 和 determinism tests。
5. 加入 fake second neuron implementation，證明 batch runner 不依賴 LIF concrete type。
6. 提供 deterministic demo 和 informational benchmark baseline；不宣稱未測性能。
7. 執行 Windows/Linux exact-head CI、fresh-checkout repeat、AI Verifier 和 M02 Gate。

M02 不得實作 synapses、sparse graph、event propagation、STDP、plasticity、knowledge、memory 或 hot-swap runtime。

不得在 M01 實作 LIF、神經圖、spikes、plasticity、knowledge、memory 或 hot-swap runtime。這些能力依實際依賴 Gate 後續開工。
