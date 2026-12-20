# NeuralCore 開發總路線圖與強制驗收閘門

> 文件版本：0.4.0  
> 狀態基準日：2026-12-20  
> 規範等級：**強制**  
> 當前軟體階段：**M04 / V0.4 — 選擇性稀疏激活（IN_PROGRESS；Planning Gate READY；PR #14 active；15 tests PASS on Windows／Linux；final Verifier／Gate pending）**

## 1. 本文件的目的

本文件描述當前開發路線和能力 Gate。所有 AI／貢獻者不得虛報功能或繞過必要前置條件；但 M00–M17 是可調整的規劃索引，不是不可改變的線性合同。AI Technical Lead 可依最終需求、實驗和實際依賴調整算法、階段順序及並行工作，規範見 22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md。

每個里程碑的詳細規格見 `19_MILESTONE_EXECUTION_SPEC.md`；測試和證據規則見 `20_EVALUATION_AND_GATE_POLICY.md`。長期擴展 Gate 的最低實測規模目前訂為 2,000 萬有效神經元和 1 億有效突觸，並須在明確記錄的參考硬體上完成真實計算與保存恢復。

**核心規則：某項工作真實依賴的前置能力未 ACCEPTED 前，不得開始依賴它的實作。**互不依賴的任務可在隔離分支並行；AI Verifier 和 AI Gate Manager 依 GOV-AUTONOMY-001 自主核驗／接受，無需 Owner 手動簽核。

## 2. 狀態定義與階段轉移

### 2.1 任務／里程碑狀態

| 狀態 | 含義 | 可否進入下一階段 |
|---|---|---:|
| `PLANNED` | 已列入路線圖，尚未滿足開始條件 | 否 |
| `READY` | 前置階段已接受，任務 Brief、測試和範圍已凍結 | 否 |
| `IN_PROGRESS` | 正在按核准範圍實作 | 否 |
| `IMPLEMENTED` | 程式或交付物已存在，但驗收證據未完整 | 否 |
| `VERIFIED` | 所有預先定義的技術驗收條件均有證據且通過 | 否，仍需 AI Gate Manager 決策 |
| `ACCEPTED` | AI Verifier 確認證據後，由 AI Gate Manager 正式接受此階段 | **是** |
| `BLOCKED` | 因失敗、依賴或未決決策而停止 | 否 |
| `DEFERRED` | 有明確理由暫緩，不代表通過 | 否 |
| `REJECTED` | 方案／實驗被拒絕或未達研究假設 | 否 |

標準轉移：`PLANNED → READY → IN_PROGRESS → IMPLEMENTED → VERIFIED → ACCEPTED`。任何驗收失敗轉為 `BLOCKED`，修復後回到該階段重新驗證。AI 不得自行把狀態改成 `ACCEPTED`。

### 2.2 嚴格放行規則

1. 開始階段時，先凍結該階段的目標、非目標、測試資料版本、指標、門檻、硬體條件（如適用）和允許修改範圍。
2. 實作期間不能為了讓結果通過而改測試答案、降低門檻、刪除測試或更換 holdout 資料。
3. 若發現驗收規格錯誤，先停工並提交變更提案；修改後提高規格版本並重新執行整套測試。已看過的測試集不得繼續當作未見 holdout。
4. 所有必過項目都通過、報告完整、diff 審查完成，才能標為 `VERIFIED`。
5. 只有 AI Verifier 對照凍結標準核對證據、且 AI Gate Manager 記錄決議後才能標為 `ACCEPTED`；無需 Owner 逐次簽核。
6. 只有真實依賴能力 `ACCEPTED`，依賴它的任務才可從 `PLANNED` 轉為 `READY`；不相關工作不受該 Gate 阻塞。
7. 某項目標不適用時必須寫出理由、影響和替代驗證方式，由 AI Technical Lead 提案並由 AI Verifier 檢查；涉及改變最終目標時才需要 Owner 決策。
8. 研究階段若假設失敗，可以接受「實驗完整且結論可信」的研究報告，但不能把未達到的能力標為完成，也不能因此宣稱最終目標已達成。

## 3. 當前規劃索引（依賴關係優先，不代表固定線性順序）

| 順序 | 階段 | 主要成果 | 狀態 |
|---:|---|---|---|
| 00 | M00 / V0.0 規格凍結與治理準備 | 最終目標、治理委派、可審計 Git 基線、需求追蹤及驗收制度 | `ACCEPTED`（M00-003 merged；PR/CI、AI Verifier、current-main backup/restore 均有證據） |
| 01 | M01 / V0.1 Rust 工程與品質基線 | 可重現、可測試、跨平台的 Rust workspace | `ACCEPTED`（PR #7；exact-head Documentation CI／Rust CI Windows／Linux PASS；AI Verifier PASS；Gate Review recorded） |
| 02 | M02 / V0.2 單神經元動力學 | 正確、確定性的 LIF 神經元 | `ACCEPTED`（PR #9 merged；post-merge CI and backup PASS） |
| 03 | M03 / V0.3 稀疏神經圖與脈衝傳播 | generation-safe IDs、有向 sparse adjacency、突觸和確定性延遲事件 | `ACCEPTED`（PR #11 merged；post-merge CI and backup PASS） |
| 04 | M04 / V0.4 選擇性稀疏激活 | 活動前沿、抑制、激活預算與路徑追蹤 | `IN_PROGRESS`（PR #14 active；15 integration tests pass on both OS; remaining evidence review and Gate pending） |
| 05 | M05 / V0.5 狀態持久化與恢復 | 版本化快照、原子保存、恢復一致性 | `PLANNED` |
| 06 | M06 / V0.6 固定拓撲突觸可塑性 | STDP、Hebbian、穩態調節 | `PLANNED` |
| 07 | M07 / V0.7 結構可塑性 | 突觸自動形成、強化、削弱、修剪與容量限制 | `PLANNED` |
| 08 | M08 / V0.8 知識輸入與來源追蹤 | observation、claim、evidence、provenance | `PLANNED` |
| 09 | M09 / V0.9 概念表示與神經元群組 | 概念重用、新穎性、歧義與 assembly 映射 | `PLANNED` |
| 10 | M10 / V0.10 聯想與選擇性回憶 | 部分線索回憶、候選排序、可解釋路徑 | `PLANNED` |
| 11 | M11 / V0.11 預測與回饋學習 | 預測誤差、eligibility、獎勵調節 | `PLANNED` |
| 12 | M12 / V0.12 持續學習與記憶鞏固 | replay、抗遺忘、重複輸入處理 | `PLANNED` |
| 13 | M13 / V1.0 第一個完整知識學習核心 | 端到端持續學習、回憶、預測、持久化 | `PLANNED` |
| 14 | M14 / V1.x 多模型與多模態適配 | 可替換模型、文字以外的模態接入 | `PLANNED` |
| 15 | M15 / V2.x 自監督表示與自主概念形成研究 | 不依賴人工語義標籤的表示學習實驗 | `PLANNED` |
| 16 | M16 / V3.x 大規模、高效能與分區研究 | 百萬至千萬級擴展的實測證據 | `PLANNED` |
| 17 | M17 / V4.x 主動學習與受控自主認知研究 | 缺口發現、資訊選擇、長期目標與安全修正 | `PLANNED` |

> 版本號是里程碑標籤，不代表每個功能都能在一個小版本中完成。只有 Gate 通過後才建立對應 tag。不可為了版本整齊而提前發布。

## 4. 每個階段不可缺少的交付物

每階段除了功能本身，必須提交：

- `MILESTONE_BRIEF`：該階段凍結的目標、非目標、範圍和依賴。
- `TEST_PLAN`：測試案例、資料集版本、種子、指標和通過門檻。
- `IMPLEMENTATION`：最小完整實作，不接受只有空模組或 TODO 的假完成。
- `TEST_EVIDENCE`：精確命令、完整結果、環境、失敗紀錄。
- `BENCHMARK_REPORT`：適用時附基準測試和資源使用。
- `DOC_UPDATE`：API、資料結構、算法、限制與操作方式。
- `DIFF_REVIEW`：逐檔說明修改和確認沒有越界。
- `GATE_REVIEW`：填寫 `templates/MILESTONE_GATE_REVIEW.md`。
- `LEDGER_UPDATE`：更新 `PROJECT_LEDGER.md`、`01_PROJECT_STATUS.md` 和本文件狀態。

## 5. 跨階段不可變要求

以下是全程不可以被某一個 AI 悄悄移除的系統要求：

1. 核心計算不得綁定某一家 AI 廠商、單一模型或雲端服務。
2. 核心採 Rust；外部模型、感知器、研究工具透過版本化 adapter 接入。
3. 優先使用安全 Rust；`unsafe` 必須有獨立 R2 提案和 safety argument。
4. 神經圖是動態稀疏圖；不可因方便改成每輪掃描全部神經元的固定全連接方案。
5. 新連接必須受證據、預算、去重和穩態限制；不可單純因兩個節點同時激活就無限制連接。
6. 神經活動關聯不代表語義真實性或因果性；知識主張保留來源和不確定性。
7. 任何新知識不得無痕覆蓋衝突舊知識；所有永久資料須可追溯、版本化和恢復。
8. 選擇性激活需同時測量相關項目的命中率與無關項目的誤激活率，不能只追求低激活比例。
9. 學習成效必須以回憶、泛化、預測、抗遺忘等 benchmark 驗證，神經元／突觸數量增加不算學習成功。
10. 數千萬神經元是長期研究目標，不是未經硬體測試的性能承諾。
11. 所有主要能力必須遵守 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`：依賴版本化契約、可獨立替換；H0–H2 以不中止 host 的運行時切換為目標，並具備狀態遷移、atomic activation、generation drain 和 rollback 證據。

## 6. 階段失敗時的處置

若任何必過條件未達標：

1. 將失敗能力標記為 BLOCKED，保留失敗測試、log、資料版本和 commit。
2. 分類根因：設計、實作、測試、資料、環境或研究假設。
3. 建立修復該能力的任務；除非確有依賴，不阻塞其他獨立工作流。
4. 若需改變算法／接口／門檻，提交版本化提案和 ADR；AI Technical Lead 可在既定最終目標內自主決策，AI Verifier 獨立核驗。
5. 修復後重跑該能力的 mandatory tests 和相關回歸。
6. 通過後 AI Verifier 檢查 Gate 證據，AI Gate Manager 記錄 ACCEPTED，解鎖依賴該能力的工作。

## 7. 目前真正允許做什麼

M00–M03 均已 ACCEPTED 並合併。M04-001 planning PR #13 的 Planning Gate READY 代表規格已凍結，不代表功能完成。第一版實作目前在 PR #14，head `bc35bc520d6d557d8766e40c57966a854817024e`；Rust CI #50616938288 和 Docs CI #50616938272 已在 Ubuntu／Windows 通過，15 項 M04 tests／OS 全部 PASS。PR 尚未合併，獨立 Verifier／implementation Gate 仍待完成。

當前允許：
- 開始 M04-001 實作：其 task brief、ADR-016、reference vectors v1.0.0 已凍結，planning PR #13 已合併且 final Windows/Linux CI 通過；使用獨立 `feat/M04-001-sparse-activation` 分支；
- M04 實作必須保持 active-frontier-only processing、M03 event ordering、Top-K／threshold policy、input gate、depth/event/activation/region/step budgets、trace、continuation 和 Recall@K／False Activation Rate 驗證；
- M05 仍為 PLANNED；可以獨立建立 planning task，但在 M05 brief／ADR／vectors／acceptance thresholds 凍結並通過 planning Gate 前不得開始 M05 implementation；
- 依 GOV-AUTONOMY-001 執行後續任務分支、PR、CI、Verifier 和 Gate。

M02-001 LIF implementation 已 ACCEPTED 並合併至 main；post-merge Documentation CI、Rust CI 和 Repository Backup 均 PASS。M03-001 task brief、ADR-015、reference vectors v1.0.0 已凍結；M03 implementation is ACCEPTED and merged; post-merge CI/backup passed. M04 is READY for implementation; M05 remains PLANNED without an accepted detailed task. 學習算法、知識、記憶、模型整合和認知功能尚未實作。

## 8. 權威文件

- 全系統可替換／熱切換架構：`21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`
- 階段細節：`19_MILESTONE_EXECUTION_SPEC.md`
- 評估方法和 Gate 規則：`20_EVALUATION_AND_GATE_POLICY.md`
- 最終目標：`12_FINAL_TARGET_STATE.md`
- 架構決策：`09_ARCHITECTURE_DECISIONS.md`
- 實際進度：`PROJECT_LEDGER.md` 與 `01_PROJECT_STATUS.md`
- AI 行為、Git 委派和 Owner 回報：`AGENTS.md`、`13_DEVELOPMENT_WORKFLOW.md`、`14_CHANGE_CONTROL_AND_AGENT_SAFETY.md`、`22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md`。
- 需求追蹤：`23_REQUIREMENTS_TRACEABILITY_MATRIX.md`。


## 9. Owner-facing feature and test documentation

All future capabilities must be documented by independently verifiable function, not only by milestone number. `docs/FEATURE_VERIFICATION_CATALOG.md` is the sole per-feature progress table. Each implemented/in-progress row links to a self-contained operation guide in `docs/verification/`; no README, Ledger, Status or Roadmap duplicate is allowed. The binding content and self-sufficiency rules are in `docs/FEATURE_VERIFICATION_STANDARD.md`. TDD is the default production implementation process.
