# 專案狀態與基線

> 狀態基準日：2026-12-20  
> 當前階段：M00 / V0.0 — 規格凍結與工程治理準備  
> 實作狀態：尚無已驗收的 Rust 核心程式碼

## 1. 目前已完成

- 已建立本地 Git repository，預設分支 `main`，object format 為 `sha1`；初始文件基線 commit 為 `46fd8039eb709a0c078031f48f474a502f6f8ee1`；沒有設定遠端 `origin`。
- 已建立 `.gitignore`、`.gitattributes`、`.editorconfig`、根目錄 `AGENTS.md`、PR/Issue 模板。
- 已補齊所有流程引用的任務、變更、交接、ADR、Benchmark、事故和 Gate Review 模板。
- 已新增非約束性技術探索雷達，以及原型／測試／CI/CD 時機政策。
- 已建立 GitHub Actions 文件驗證 workflow（Ubuntu + Windows）；workflow 尚未在遠端實際執行。
- `python scripts/validate_docs.py` 本地通過：20 個必需文件、M00–M17 階段順序、Markdown 本地連結。

- 已確定專案方向：建立可持續學習、能自行調整神經元連接的動態神經計算系統。
- 已選定 Rust 作為核心實作語言，理由是執行效率、無 GC 的可預測性，以及編譯期記憶體安全檢查。
- 已選擇以脈衝神經元為起點，先採用 LIF 作為容易驗證的基線模型。
- 已確定稀疏動態神經圖、可塑突觸、自動生長與修剪、稀疏激活為核心機制。
- 已確定採取 A+B 演進策略：先形成可運行的知識學習核心，長期逐步演進為更自主的認知系統。
- 已確定最終輸入目標包含原始多模態資料；不把任何外部語言模型或 embedding 供應商設為永久依賴。
- 已確定初期由可驗證的外部回饋和基準測試協助學習，之後逐步提高自主程度。
- 已建立模型無關的接口、開發階段、驗收原則和 AI 協作規範。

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
| 架構 | 已建立初版 | 固化模組邊界與 API |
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

已新增跨 AI 任務流程、風險分級、主分支保護建議、備份／恢復、交接模板和 repository 治理文件。這些是文件規範，**不代表 GitHub branch protection、CI 或備份已在實際程式碼倉庫啟用**。實際配置狀態記錄於 `PROJECT_LEDGER.md`，並需由使用者檢查。

## 6. 下一個允許的開發任務

目前仍在 M00，不能直接開始 Rust 核心實作。先完成 `19_MILESTONE_EXECUTION_SPEC.md` 中 M00 的所有 Gate 條件，尤其是正式 Repository 的保護、CI 狀態確認、獨立備份還原演練及負責人簽核。

M00 被接受後，下一步只允許執行 **M01：建立 Rust workspace、工具鏈、CI 和品質基線**，不實作 LIF。只有 M01 被接受後，才可進入 **M02：單神經元 LIF 動力學**。詳細工作範圍和驗收門檻以 `19_MILESTONE_EXECUTION_SPEC.md` 為準。


## 7. 新增的強制階段 Gate 制度（文件 0.4.0）

路線圖已細化為 M00–M17，明確規定每階段的前置條件、必做項目、禁止提前實作的範圍、交付物和量化驗收標準。每階段必須先凍結 Benchmark Specification；全部 mandatory criteria 通過後才可標記 VERIFIED，再由專案負責人接受為 ACCEPTED。未接受前下一階段鎖定。詳細資料見 `06_ROADMAP_AND_ACCEPTANCE.md`、`19_MILESTONE_EXECUTION_SPEC.md` 和 `20_EVALUATION_AND_GATE_POLICY.md`。

**目前階段仍是 M00。** 文檔已新增階段規格，但尚未完成實際 Git Repository 的 branch protection／CI／備份演練，也沒有 Rust 實作；不可將文件完成誤報為 M00 ACCEPTED。


## 7. 0.4.0 Repository bootstrap 狀態

| 項目 | 狀態 |
|---|---|
| 本地 Git repository / `main` | 已建立 |
| 初始 commit | `46fd8039eb709a0c078031f48f474a502f6f8ee1` |
| Git bundle 備份 | 已建立；verify 和 restore clone 的文件檢查通過；不等於異地備份 |
| GitHub remote | 未設定 |
| GitHub branch ruleset / PR protection | 未設定，因尚無遠端 repository |
| 文件 CI workflow | 已寫入本地 `.github/workflows/docs-ci.yml` |
| 遠端 CI run | 未執行／未驗證 |
| Cargo workspace / Rust CI | 不存在；屬 M01，M00 接受後建立 |
| 神經元算法原型 | 未建立；依 M02+ 階段按需建立 |
| Continuous Delivery | 未啟用；待 M13 release gate 與獨立批准 |

本文件不把本地 workflow 文件等同於已執行的 GitHub CI，也不把本地 Git bundle 等同於異地備份。
