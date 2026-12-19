# 專案狀態與基線

> 狀態基準日：2026-12-20  
> 當前階段：M00 / V0.0 — 規格凍結與工程治理準備  
> 實作狀態：尚無已驗收的 Rust 核心程式碼

## 1. 目前已完成

- 已建立 GitHub repository [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，visibility 為 Private，預設分支為 `main`。PR #1 已合併；PR #2 已合併；M00-002 merge commit 為 `f46124649eca5610001f692078c1a081fcd367de`。Owner 電腦上的 local `origin` 與 working tree 尚未核實；目前遠端 HEAD 以 `PROJECT_LEDGER.md`／GitHub live ref 為準。
- 已建立 `.gitignore`、`.gitattributes`、`.editorconfig`、根目錄 `AGENTS.md`、PR/Issue 模板。
- 已補齊所有流程引用的任務、變更、交接、ADR、Benchmark、事故和 Gate Review 模板。
- 已新增非約束性技術探索雷達，以及原型／測試／CI/CD 時機政策。
- GitHub Actions 文件驗證 workflow 已啟用；PR #1 合併後 main push Run [50520259956](https://github.com/seacanfly/NeuralCore/actions/runs/50520259956) 的 Ubuntu／Windows jobs 成功；PR #1 最終 head Run [50520201234](https://github.com/seacanfly/NeuralCore/actions/runs/50520201234) 的兩平台 jobs 亦成功。依 Owner 決策，CI 不設為平台 required checks；AI Integrator 會在合併前核驗最新 PR exact-head 的 Ubuntu／Windows jobs。
- PR #2 最終 exact-head Documentation CI Run [50521886175](https://github.com/seacanfly/NeuralCore/actions/runs/50521886175) 通過：21 個必需文件、M00–M17 階段順序及 Markdown 本地連結；Ubuntu／Windows jobs 均 success。PR #2 已合併至 main；其 merge commit 的 push CI Run [50521947610](https://github.com/seacanfly/NeuralCore/actions/runs/50521947610) 的 Ubuntu／Windows jobs 均 completed/success。此處記錄的是 GitHub CI 結果，未聲稱在 Owner 本地執行。

- 已確定專案方向：建立可持續學習、能自行調整神經元連接的動態神經計算系統。
- 已選定 Rust 作為核心實作語言，理由是執行效率、無 GC 的可預測性，以及編譯期記憶體安全檢查。
- 已選擇以脈衝神經元為起點，先採用 LIF 作為容易驗證的基線模型。
- 已確定稀疏動態神經圖、可塑突觸、自動生長與修剪、稀疏激活為核心機制。
- 已確定採取 A+B 演進策略：先形成可運行的知識學習核心，長期逐步演進為更自主的認知系統。
- 已確定最終輸入目標包含原始多模態資料；不把任何外部語言模型或 embedding 供應商設為永久依賴。
- 已確定初期由可驗證的外部回饋和基準測試協助學習，之後逐步提高自主程度。
- 已建立模型無關的接口、開發階段、驗收原則和 AI 協作規範。
- 已新增全系統模組化／運行時熱替換架構標準 `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md` 與 ADR-011；PR #2 已合併；AI Verifier 對架構內容 PASS，PR 最終 HEAD `42b46496ca190d19c5d88e7df5c60b543f3fb0f2` 的 CI Run `50521886175` 在 Ubuntu／Windows 均通過。

## 2. 尚未完成／不可宣稱已完成

以下目前都只是設計目標，尚未有可運行實作或測量結果：

- LIF 神經元模擬器。
- 突觸訊號傳播與事件排程。
- STDP、Hebbian、reward-modulated plasticity、homeostasis。
- 神經元與突觸的動態生長、修剪及容量管理。
- 文字／圖片／聲音等感知編碼器。
- 概念識別、知識主張、來源追蹤與矛盾管理。
- 工作、情節、語義記憶及記憶重放。
- 回憶、預測、推理和持續學習測試。
- 快照、載入、版本遷移、長期可靠性測試。
- 百萬或千萬級神經元的性能、記憶體與擴展性數據。

**任何 AI 助手都不可將上述項目描述成已完成。**

## 3. 當前成熟度

| 領域 | 狀態 | 下一個可驗收成果 |
|---|---|---|
| 願景與需求 | 已建立初版 | 需求審查與版本化 |
| 架構 | ADR-011 與模組化／熱替換規範已合併至 main；runtime 尚未實作 | 依 ADR-011 分階段固化契約、registry、遷移和 runtime switching |
| Rust 專案 | 未建立 | Cargo workspace 與 CI |
| 神經元模擬 | 未實作 | 單元測試通過的 LIF |
| 動態突觸 | 未實作 | 可重現的訊號傳播 |
| 學習算法 | 未實作 | 可驗證的基礎 STDP／Hebbian |
| 知識與記憶 | 未實作 | 第一版知識事件與來源追蹤 |
| 模型適配器 | 未實作 | 至少一個可替換的示範 adapter |
| 自主認知 | 研究目標 | 先建立有限、可測的預測與聯想 |
| 大規模擴展 | 研究目標 | 以基準測試決定架構優化 |

## 4. 當前應採用的工程策略

1. 不先追求「像人腦」的外觀，而是逐個驗證神經動力學、稀疏傳播、可塑性及記憶機制。
2. 每個階段都要有可執行的示例和自動測試，不能只提交架構空殼。
3. 不以神經元／突觸數量增加作為學習成功指標。
4. 不讓外部模型直接任意修改核心神經圖；輸入必須通過版本化、可驗證的事件接口。
5. 任何性能聲稱都必須附帶硬體、參數、資料規模、測量方法和結果。

## 5. 開發治理基線

已建立 AI 自主管理工作流程與多角色治理。Owner 已委派常規技術決策、PR 合併和 evidence-based milestone acceptance 給 AI；AI Verifier 獨立核對，AI Integrator 依 exact-head CI 成功結果合併，AI Gate Manager 按硬性條件接受階段。GitHub `main` 仍為 `protected: false`；分支保護豁免見 GOV-EXC-001，AI 操作授權見 GOV-AUTONOMY-001。

## 6. 下一個允許的開發任務

目前仍在 M00，不能直接開始 Rust 核心實作。AI 將完成最終文件一致性檢查、M01 Brief 與 M00 Gate Review；所有硬性條件通過後由 AI Gate Manager 接受 M00，再自動開始 M01。

M00 被接受後，下一步只允許執行 **M01：建立 Rust workspace、工具鏈、CI 和品質基線**，不實作 LIF。只有 M01 被接受後，才可進入 **M02：單神經元 LIF 動力學**。詳細工作範圍和驗收門檻以 `19_MILESTONE_EXECUTION_SPEC.md` 為準。


## 7. 新增的強制階段 Gate 制度（文件 0.4.0）

路線圖已細化為 M00–M17，明確規定每階段前置條件、非目標、交付物、測試和量化驗收標準。每階段先凍結 Benchmark Specification；mandatory criteria 通過後標記 VERIFIED，再由 AI Verifier 獨立核對，AI Gate Manager 記錄 ACCEPTED。未 ACCEPTED 前下一階段鎖定。

**目前階段仍是 M00。** 文件治理已委派 AI 自主管理；GitHub main push 與 PR CI 有成功證據；Bundle 已完成 SHA-256、bundle verify、restore clone 和 docs validator 測試。PR #1 已合併；M00-002 架構標準 PR #2 已合併，AI Verifier PASS，最終 PR exact-head CI Ubuntu／Windows 均成功；PR merge commit 的 main push CI Run `50521947610` 在 Ubuntu／Windows 均 completed/success。舊 Bundle 不包含目前 main，M00 Gate 前仍需補做最新 main 的 bundle／restore 證據。舊 Bundle 恢復測試的 commit 為 `950b7b86bcab8355a5a98889af144c6af3604695`，早於 PR #1 與 PR #2 merge commits，因此不能稱為目前 main 的最新完整備份；M00 Gate 前仍需補做最新 main 的 bundle／restore 證據。M01 保持 LOCKED。

## 8. 2026-12-20 GitHub 遠端與備份稽核

| 項目 | 狀態 |
|---|---|
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| Default branch / M00-002 merge | `main` / `f46124649eca5610001f692078c1a081fcd367de`（PR #2 squash merge commit） |
| Owner 本地 clone 的 origin | UNKNOWN；未檢查 Owner 電腦上的 local clone |
| GitHub main branch protection | 未啟用；GOV-EXC-001 豁免；依 GOV-AUTONOMY-001 由 AI Integrator 合併 PR |
| Documentation CI | PR #2 exact-head Run `50521886175` Ubuntu／Windows success；main push Run `50521947610` 對 merge commit `f46124649eca5610001f692078c1a081fcd367de`，Ubuntu／Windows success |
| Required status checks | 不設為平台強制條件；AI Integrator 手動檢查 exact-head workflow jobs |
| Git bundle | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle` |
| Bundle SHA-256 | `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` |
| Bundle restore | `git bundle verify`、`git clone --branch main`、恢復後 `python scripts/validate_docs.py` 均通過 |
| Cargo workspace / Rust CI | 未建立；屬 M01，需 M00 AI Gate acceptance 後開始 |

Rust workspace / Cargo CI 不存在；屬於 M01。M02 LIF、神經圖與學習功能均維持未實作。M00 狀態仍是 `IN_PROGRESS`。
