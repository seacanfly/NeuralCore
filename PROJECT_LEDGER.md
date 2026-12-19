# NeuralCore 專案即時狀態帳本

> 此文件是跨 AI 交接的單一狀態摘要。每次接受任務、開始實作、完成驗收或發生事故時更新。
> 文件基線：0.5.0。軟體 milestone 與文件版本是兩個不同概念。

## 1. 當前狀態

| 欄位 | 值 |
|---|---|
| 專案階段 | M00 / V0.0 — 規格凍結與工程治理準備 |
| 核心實作 | 尚無已驗收 Rust 核心實作；熱替換目前是規格，不是程式功能 |
| 目前 active task | M00-002 — Modular and runtime hot-swap architecture standard |
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| 預設分支 | `main` |
| PR #1 | 已於 2026-12-20（JST）合併；merge commit `76fb19098a071df06a1460103fb6003513a53218` |
| M00-002 branch／PR | `docs/m00-modular-hot-swap-architecture` / [PR #2](https://github.com/seacanfly/NeuralCore/pull/2)，OPEN；head SHA 和 exact-head CI 以 live PR 查詢為準 |
| PR #2 task base main HEAD | `76fb19098a071df06a1460103fb6003513a53218` |
| 本地 clone 的 branch／origin／工作目錄 | UNKNOWN；尚未檢查 Owner 電腦上的本地 Git 狀態 |
| main branch protection | 未啟用；GitHub API 回報 `protected: false`；GOV-EXC-001 記錄 Owner 豁免，GOV-AUTONOMY-001 授權 AI 執行精確 head CI／Verifier／Integrator 流程 |
| 已完成的 main CI | [Run 50520259956](https://github.com/seacanfly/NeuralCore/actions/runs/50520259956)，commit `76fb19098a071df06a1460103fb6003513a53218`，Ubuntu／Windows jobs success |
| PR #1 最終 head CI | [Run 50520201234](https://github.com/seacanfly/NeuralCore/actions/runs/50520201234)，head `b80c0a68e8881f9e9712327dc42980ef9d9f331c`，Ubuntu／Windows jobs success |
| PR #2 latest CI | Architecture content head `6f88d40590faaeeb8367445650bb7f03c04ef48f` Run `50521695028` Ubuntu／Windows success；後續 audit/status-only commit 的 exact-head CI 必須在整合前重新核對 [PR #2 Checks](https://github.com/seacanfly/NeuralCore/pull/2) |
| 最近更新 | 2026-12-20：PR #1 已合併；M00-002 已加入全系統模組化／熱替換規範和 ADR-011，PR #2 等待 CI／AI Verifier |

## 2. 目前已確認

- Rust 是核心語言基線；第一個神經元模型採 LIF 作為可驗證起點。
- 目標是稀疏、動態、可塑的神經圖與持續學習系統。
- 外部模型只透過可替換 adapter 接入；不把供應商 SDK 寫入核心。
- 知識主張需保留來源、上下文、不確定性和矛盾狀態。
- 神經共同激活不等於事實或因果。
- AI Technical Lead 可在既定目標內自主作技術／架構決策並記錄 ADR；AI 不可直接寫入 `main`，PR 合併需符合 GOV-AUTONOMY-001。
- 新增 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`：強制規定 contracts/ports、module registry、version negotiation、state/data revisions、atomic activation、generation drain、rollback、Rust plugin ABI safety 和 H0–H3 hot-swap availability levels。
- ADR-011 已接受；主要能力的目標包括 network instance、neuron model、graph/compute backend、activation/plasticity/learning algorithms、encoder、dataset、knowledge/memory/retrieval、persistence、scheduler、I/O 和 observability。
- H0–H2 以 host process 不重啟為目標；H3 host/runtime/ABI 不相容升級允許受控重啟或 rolling replacement。
- PR #2 只修改文件和文件驗證器，不包含 Rust 神經引擎、插件載入器或熱替換執行碼。

## 3. 目前未完成／不可宣稱已完成

- M00-002 PR #2 的最新 exact-head CI、獨立 AI Verifier 檢查和整合。
- 更新到包含目前 main HEAD 的最新 Git bundle，並重新驗證 restore clone；現有 Bundle 是歷史恢復點，不是目前 main 的最新完整備份。
- 完成 M00 AI Gate Review；所有 mandatory criteria 通過後由 AI Gate Manager 記錄 ACCEPTED。
- 建立 Rust workspace／工程品質基線（M01；M00 Gate 尚未接受）。
- LIF、稀疏神經圖、STDP、結構可塑性、知識輸入、記憶、encoder、runtime module registry、真正的 hot-swap 和持久化均未實作。
- 大規模神經元效能和學習 benchmark 屬於未來階段。

## 4. Active Task 登記

| 欄位 | 值 |
|---|---|
| Task ID | M00-002 |
| Task | Modular and runtime hot-swap architecture standard |
| Owner | Project owner；常規架構決策依 GOV-AUTONOMY-001 委派 AI |
| AI／工具 | AI Technical Lead + GitHub repository integration + independent AI Verifier |
| Milestone | M00 |
| Branch／PR | `docs/m00-modular-hot-swap-architecture` / [PR #2](https://github.com/seacanfly/NeuralCore/pull/2) |
| PR HEAD | Tracked live in PR #2; AI Integrator must re-read exact latest head SHA before merge |
| Base commit | `76fb19098a071df06a1460103fb6003513a53218` |
| 風險級別 | R2 architecture/interface contract; documentation-only change under GOV-AUTONOMY-001 |
| 允許修改路徑 | Task brief、21、02、03、05、06、09、12、19、AGENTS、README、00_START_HERE、01、PROJECT_LEDGER、M00 Gate Review、M01 brief、docs validator |
| 狀態 | 架構內容已由 AI Verifier PASS（content head `6f88d40590faaeeb8367445650bb7f03c04ef48f`，Run `50521695028`）；後續 audit/status-only commits 的 exact-head CI 待確認；未合併、未宣稱 runtime 已實作 |

## 5. 已驗收功能登記

目前沒有已驗收的 Rust 功能。之後只登記狀態為 `VERIFIED` 的成果，並附測試證據和 commit hash。Architecture specification/ADR 是文件交付，不代表對應 runtime capability 已 implemented 或 hot-swappable。

## 6. 未解決問題／風險

- main 目前沒有平台層保護，GitHub branch API 明確回報 `protected: false`；GOV-EXC-001 與 GOV-AUTONOMY-001 定義 AI 管理的 task branch → PR → exact-head CI → AI verification → AI merge 補償流程。這不是平台技術防護。
- GitHub Rulesets API 的方案限制僅作背景記錄；不升級方案、不改變 Private visibility。
- PR CI checks 不設為平台 required status checks；AI Integrator 必須對最新 exact PR head 核驗所有 workflow jobs success 後才能合併。
- 現有 Bundle：`/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`，SHA-256 `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11`，恢復 commit `950b7b86bcab8355a5a98889af144c6af3604695`。它早於 PR #1 merge commit `76fb19098a071df06a1460103fb6003513a53218`，僅可作歷史恢復點；Gate 接受前需更新並驗證涵蓋 current main 的 Bundle。
- 本地 clone 的 `origin`、未提交變更與目前 branch 尚未從 Owner 電腦確認。
- 不同 encoder 的 representation space 不可僅憑相同維度視為相容；新模型替換需 alignment 或 migration。
- Rust native ABI 不穩定；尚未選定具體 WASM runtime、IPC framework 或 plugin host。選型留給適用 milestone 的 benchmark/security review。
- 熱切換的 latency、throughput、memory overhead 和可接受 cutover 需要在相應 benchmark 凍結後實測，不能預設性能數字。
- 大規模神經元效能仍屬待測研究目標。

## 7. 更新規則

- 不要用推測填寫 commit、測試結果或完成狀態。
- 任務完成但測試未跑，只能標記 `IMPLEMENTED` 或 `IN_PROGRESS`，不能標記 `VERIFIED`。
- 換 AI 前更新 active task、branch、HEAD、未完成項目和失敗測試。
- 若文件狀態與實際 Git／測試不同，以實際檢查結果為準，並立刻修正帳本。

## 8. 強制里程碑鎖狀態

| 欄位 | 值 |
|---|---|
| Current milestone | M00 / V0.0 |
| Current milestone status | IN_PROGRESS — PR #1 merged; M00-002 architecture spec/ADR-011 proposed in PR #2; architecture verifier PASS; awaiting final exact-head CI and current-main backup/restore refresh |
| Previous milestone | N/A |
| Next milestone | M01 / V0.1，LOCKED |
| Next milestone unlock condition | M00 全部 Gate criteria 通過，AI Verifier PASS，AI Gate Manager 記錄 ACCEPTED |
| Frozen benchmark/spec | M00 文件一致性、AI 委派政策、CI／PR 流程、分支保護例外、backup recovery evidence 和 modular/runtime hot-swap architecture |
| AI Gate Manager acceptance record | PENDING；待 M00 Gate Review 完成，不需 Owner 逐次手動簽核 |

## 9. 里程碑規則

- 一次只允許一個 active milestone。
- 任何 AI 不可提前實作 LOCKED milestone。
- `VERIFIED` 不等於 `ACCEPTED`；AI Verifier 確認證據後，只有 AI Gate Manager 可記錄 Gate `ACCEPTED`。
- 每個 Gate Review 和 Benchmark Spec 保存於 repository，並關聯 commit/hash。
- 如果 Gate 失敗，保持在同一 milestone，記錄根因並修復；不跳階。

## 10. GitHub 遠端、CI 與備份稽核（2026-12-20）

| 項目 | 實際狀態／證據 |
|---|---|
| GitHub repository | [https://github.com/seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| Default branch | `main` |
| PR #1 merge commit／M00-002 base | `76fb19098a071df06a1460103fb6003513a53218` |
| Repository object format | SHA-1；歷史 backup bundle 亦明確記錄 SHA-1 |
| Owner 電腦上的 local `origin` | UNKNOWN；需要在 Owner 本地 clone 執行 `git remote -v` 核實 |
| Branch protection | **未啟用**；GitHub API 回傳 `protected: false` |
| Rulesets | API 讀取回傳 403；依先前已核實之方案限制，目前不升級方案、不公開 repository |
| Documentation workflow | `.github/workflows/docs-ci.yml`，狀態 `active`；權限 `contents: read`，checkout action 固定至完整 commit SHA |
| 最新已完成 main CI | [Run 50520259956](https://github.com/seacanfly/NeuralCore/actions/runs/50520259956)，push 事件，commit `76fb19098a071df06a1460103fb6003513a53218`；Ubuntu／Windows success |
| PR #1 exact-head CI | [Run 50520201234](https://github.com/seacanfly/NeuralCore/actions/runs/50520201234)，commit `b80c0a68e8881f9e9712327dc42980ef9d9f331c`；Ubuntu／Windows success |
| PR #2 exact-head CI | [PR #2 Checks](https://github.com/seacanfly/NeuralCore/pull/2)；合併前需對最新 live head 確認所有 jobs success |
| Required status checks | 平台未設定；依 GOV-AUTONOMY-001，由 AI Integrator 手動核驗 exact-head jobs |
| 歷史 Git bundle | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` |
| 歷史 Bundle SHA-256 | `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` |
| 歷史 Bundle ref／恢復 commit | `refs/heads/main` → `950b7b86bcab8355a5a98889af144c6af3604695`；restore 已實測通過，但 Bundle 不包含 PR #1 merge |
| 最新 main Bundle | 尚未建立／驗證；是 M00 Gate 的未完成項 |
| Cargo workspace / Rust CI | 未建立，留給 M01（M00 ACCEPTED 後） |
| Feature prototype | 不提前建立；按 M02 及後續階段規格建立小型、可驗收原型 |
| CD / release publish | 未建立；待 M13 release gate 與必要授權 |

### M00 Gate 狀態

M00 仍為 `IN_PROGRESS`。PR #1 已合併；main push 和 PR #1 final-head CI 的 Ubuntu／Windows jobs 均成功。M00-002 的規範已加入 PR #2，尚待最新 exact-head CI、獨立 AI Verifier 核對，以及更新至 current main 的 Bundle/restore 證據。M01 維持 LOCKED。

## 11. 目前 Gate 狀態

M00 目前仍為 `IN_PROGRESS`。M00-002 的 PR #2 正在進行；待最新 exact-head 雙平台 CI、AI Verifier 對規格和 diff 的獨立核對、最新 main Bundle／restore 證據，以及 Gate Manager 最終記錄。全部 mandatory criteria 通過後可由 AI Gate Manager 記錄 ACCEPTED 並自動開始 M01；無需 Owner 審查程式碼或批准常規合併。
