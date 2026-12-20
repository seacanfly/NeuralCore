# 專案狀態與工程基線

> 狀態基準日：2026-12-20
> 文件基線：0.6.1（AI-operated Git / adaptive planning）
> 當前能力階段：M04 / V0.4 — 選擇性稀疏激活（IN_PROGRESS；Planning Gate READY；PR #14 implementation branch active，15 tests PASS on Windows／Linux；Verifier／Gate pending）
> M00 Gate：**ACCEPTED**
> 核心功能：M00–M03 已 ACCEPTED 並合併。M04 第一版實作位於 PR #14，15 項 integration tests 已在 Windows／Linux 通過；PR 尚未合併，最終 Verifier／Gate 未完成。

## 1. 專案現況摘要

NeuralCore 的最終目標、主要系統架構、模組化／熱替換標準、AI 自主開發與 Git 維護規則、依賴式路線圖及需求追蹤矩陣已建立。M00 的規格、治理、current-main 備份／恢復及獨立驗收均已通過。M01-001 已凍結 Rust 1.100.1 與 Windows/Linux target matrix，建立 workspace、library/CLI、deterministic tests 和 Rust CI，並由 PR #7 合併至 main `e12782434aad2f23e4991b818457162fd6c47c1b`。PR exact-head CI 與 post-merge fresh-checkout repeat 均在 Windows/Linux 通過；PR head 與 main commit 的 Git tree SHA 相同，完成 clean-clone reproducibility 驗證。

**實際狀態必須區分：**
- 已定義：文件中有要求，但不代表程式存在。
- IMPLEMENTED：程式／功能已存在。
- VERIFIED：凍結的測試和驗收證據實際通過。
- ACCEPTED：AI Verifier PASS 後，由 AI Gate Manager 記錄接受。

M01 workspace、engineering library/CLI smoke API 和測試已 ACCEPTED 並合併至 main `e12782434aad2f23e4991b818457162fd6c47c1b`。M02-001 implementation 已 ACCEPTED 並由 PR #9 合併至 main `47652a6435f17e32b47500f465ce902c9fbcc3eb`；exact-head CI、AI Verifier、Gate、post-merge CI 和 backup 全部通過。M03-001 implementation 已通過 M03 Gate Review 並合併至 main；post-merge Documentation CI、Rust CI 和 Repository Backup 均通過。學習算法、持久化和 hot-swap runtime 仍未實作。

## 2. Repository 與 CI 真實狀態

| 項目 | 已核實狀態 |
|---|---|
| GitHub repository | seacanfly/NeuralCore |
| Visibility | Private |
| Default branch | main |
| Live main HEAD | `e85639c3f45242d2fd35bfc5ff2985377bd366fc`（PR #16 owner-readable feature verification／TDD standard merged） |
| main branch protection | GitHub API 回報 protected:false；依 GOV-EXC-001 豁免 |
| PR #5 | 已合併；AI-owned Git／adaptive roadmap／traceability／backup workflow |
| PR #5 exact-head CI | Run 50526926199；Ubuntu／Windows 均 success |
| PR #5 main push CI | Run 50527229776；Ubuntu／Windows 均 success |
| Current-main Backup | Run 50607779068；completed/success；artifact 17358528023；restored HEAD `d6046cf5dce47a503d79c029f7bcbc266eceb28a`；bundle SHA-256 `f38c4f4b5ae88cae4d5d673099f3d1d4e84baa705e28edbdbf499fc240c1df71` |
| M01 post-merge Documentation CI | Run 50532117959；Ubuntu／Windows success on M01 merge tree |
| M01 Rust CI / clean-checkout repeat | Run 50532117464；Ubuntu／Windows success on M01 merge tree；same tree as tested PR head |
| M02 exact-head Documentation CI | Run 50534950527；Ubuntu／Windows success on `84652b6b6fd9338a7ccc16ac1373f8345d5ad206` |
| M02 exact-head Rust CI | Run 50534950415；Ubuntu／Windows success on `84652b6b6fd9338a7ccc16ac1373f8345d5ad206` |
| Latest main Documentation CI | Run 50541246356；Ubuntu／Windows success on `d6046cf5dce47a503d79c029f7bcbc266eceb28a` |
| Latest main Rust CI | Run 50541246312；Ubuntu／Windows success on `d6046cf5dce47a503d79c029f7bcbc266eceb28a`；58 tests per OS，0 failures |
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
| LIF neuron | ACCEPTED and MERGED in PR #9 at `47652a6435f17e32b47500f465ce902c9fbcc3eb` | exact-head Windows/Linux CI, 41 tests, demo, benchmark, Verifier, Gate, post-merge CI and backup passed |
| Sparse graph / event propagation | ACCEPTED and merged in PR #11; post-merge CI and Repository Backup passed |

| M03 implementation exact-head Documentation CI (historical) | Run 50538477269; Ubuntu／Windows PASS on code head `8804c06915b742a89405b77ad5661efacdadd305` |
| M04 planning exact-head CI | Documentation `50541120645` and Rust `50541120650`; Ubuntu／Windows PASS on final PR #13 head `063b58534fcd9e656c62f46f70c0469ca2a2b8a1` |
| M03 implementation exact-head Rust CI (historical) | Run 50538477293; Ubuntu／Windows PASS; 58 tests per OS, 0 failures; demo and benchmark PASS |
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

M00 與 M01 均已 ACCEPTED 並合併。M01 PR-head 與 post-merge clean-checkout CI 在 Windows/Linux 全數通過，PR head 和 main commit 的 Git tree 相同。M02-001 LIF implementation 已 ACCEPTED 並由 PR #9 合併至 main；post-merge Windows/Linux Rust CI、Documentation CI 和 Repository Backup 均通過。M03-001 task brief、ADR-015、reference vectors v1.0.0 已凍結；M03 implementation is ACCEPTED and merged in PR #11; post-merge Windows/Linux Documentation CI, Rust CI and Repository Backup all passed.

## 7. M00 Gate 和備份證據

- M00 Gate Review：ACCEPTED，證據見 `docs/gates/M00_GATE_REVIEW_2026-12-20.md`。
- M00-003：VERIFIED / MERGED，PR #5。
- Historical M00-003 backup：Run 50527229691；artifact ID 17324609397；source `bf4b3b90b5b26f7e7a97175aaed5239c3a83d7ff`。
- Historical main backup after M02 implementation merge：Run 50535697839；artifact ID 17327794960；restored HEAD `47652a6435f17e32b47500f465ce902c9fbcc3eb`。
- M01 post-merge Documentation CI：Run 50532117959；Ubuntu／Windows PASS。
- M01 post-merge Rust CI / clean-checkout repeat：Run 50532117464；Ubuntu／Windows PASS。
- M01 Gate Review：`docs/gates/M01_GATE_REVIEW_2026-12-20.md`，ACCEPTED；PR #7 squash merge `e12782434aad2f23e4991b818457162fd6c47c1b`.
- SHA-256、bundle verify、clean restore、HEAD check 和恢復副本的 docs validator 均 PASS。
- Artifact 保留 90 天並存放於 GitHub Actions；不宣稱它是跨供應商／離線異地備份。

## 8. 下一步

M03-001 — Sparse graph and deterministic spike-event propagation is ACCEPTED and merged:
- Gate Review: `docs/gates/M03_GATE_REVIEW_2026-12-20.md` — ACCEPTED.
- PR #11 merge commit: `f5537ed2581bad56cc1555b5d57c4946ad346d1c`.
- Post-merge Documentation CI: run `50539177281`; Ubuntu／Windows PASS.
- Post-merge Rust CI: run `50539177331`; Ubuntu／Windows PASS; 58 tests per OS.
- Repository Backup: run `50539177249`; artifact `17330263047`; clean restore and restored docs validation PASS.
- M03 acceptance unlocked M04 and M05 planning. M04 is READY and selected as the next implementation task. M05 remains PLANNED; there is no accepted M05 task brief/ADR/reference-vector set on main.


## 9. Owner-readable feature/test reporting standard

Every independently verifiable capability must have a row in `docs/FEATURE_VERIFICATION_CATALOG.md` and a completed feature card. Each row explains the purpose, concrete delivered behavior, test names and why each test exists, exact manual reproduction steps, expected outputs, test status and evidence. Production implementation uses TDD by default. The binding rules are in `docs/FEATURE_VERIFICATION_STANDARD.md` and `AGENTS.md`.

Current snapshot: M04 PR #14 head `bc35bc520d6d557d8766e40c57966a854817024e`; exact-head Rust CI #50616938288 and Docs CI #50616938272 passed on Windows／Ubuntu; 15 integration tests passed per OS. PR and final Gate are still open/pending; do not mark M04 ACCEPTED.


## 10. Feature verification and TDD rules

PR #16 merged to main `e85639c3f45242d2fd35bfc5ff2985377bd366fc`. Every future independently verifiable function must have a plain-language row in `docs/FEATURE_VERIFICATION_CATALOG.md` and a detailed feature card using `templates/FEATURE_VERIFICATION_CARD.md`. Production implementation uses test-first TDD by default. Exact rules are mandatory in `AGENTS.md` and `docs/FEATURE_VERIFICATION_STANDARD.md`.

The same main commit passed post-merge Documentation CI #50619529479 and Rust CI #50619529457 on Windows／Ubuntu; Repository Backup #50619529428 passed (artifact `17362824461`). M04 remains in PR #14 and is not accepted. Its branch is one commit behind this main; synchronize safely before resuming feature work.
