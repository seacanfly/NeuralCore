# 專案狀態與基線

> 狀態基準日：2026-12-20  
> 當前階段：M00 / V0.0 — 規格凍結與工程治理準備  
> 實作狀態：尚無已驗收的 Rust 核心程式碼

## 1. 目前已完成

- 已建立 GitHub repository [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，visibility 為 Private，預設分支為 `main`；2026-12-20 稽核時 main HEAD 為 `950b7b86bcab8355a5a98889af144c6af3604695`。Owner 電腦上的 local `origin` 與 working tree 尚未核實。
- 已建立 `.gitignore`、`.gitattributes`、`.editorconfig`、根目錄 `AGENTS.md`、PR/Issue 模板。
- 已補齊所有流程引用的任務、變更、交接、ADR、Benchmark、事故和 Gate Review 模板。
- 已新增非約束性技術探索雷達，以及原型／測試／CI/CD 時機政策。
- GitHub Actions 文件驗證 workflow 已啟用；main push Run [50513484944](https://github.com/seacanfly/NeuralCore/actions/runs/50513484944) 及 PR Run [50516676065](https://github.com/seacanfly/NeuralCore/actions/runs/50516676065) 均在 Ubuntu 與 Windows 成功。依 Owner 決策，CI 不設為平台 required checks，合併前由 Owner 手動確認。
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

已新增跨 AI 任務流程、風險分級、備份／恢復、交接模板和 repository 治理文件。2026-12-20 稽核確認 Documentation CI 的 main push 與本次 PR run 均在 GitHub 遠端通過。Owner 已明確決定不啟用 GitHub 平台 branch protection；`main` 的 API 狀態仍為 `protected: false`，PR／CI／人工審查流程屬補償性協作規則，不是平台強制防護。決策見 `docs/decisions/GOV-EXC-001-main-branch-protection-waiver.md`。

## 6. 下一個允許的開發任務

目前仍在 M00，不能直接開始 Rust 核心實作。Owner 已批准以人工 PR 流程代替 GitHub 平台分支保護；CI 已有 main push 和 PR 的雙平台成功紀錄。仍須完成 Owner 控制的獨立備份保存／恢復演練及 M00 Gate Review。

M00 被接受後，下一步只允許執行 **M01：建立 Rust workspace、工具鏈、CI 和品質基線**，不實作 LIF。只有 M01 被接受後，才可進入 **M02：單神經元 LIF 動力學**。詳細工作範圍和驗收門檻以 `19_MILESTONE_EXECUTION_SPEC.md` 為準。


## 7. 新增的強制階段 Gate 制度（文件 0.4.0）

路線圖已細化為 M00–M17，明確規定每階段的前置條件、必做項目、禁止提前實作的範圍、交付物和量化驗收標準。每階段必須先凍結 Benchmark Specification；全部 mandatory criteria 通過後才可標記 VERIFIED，再由專案負責人接受為 ACCEPTED。未接受前下一階段鎖定。詳細資料見 `06_ROADMAP_AND_ACCEPTANCE.md`、`19_MILESTONE_EXECUTION_SPEC.md` 和 `20_EVALUATION_AND_GATE_POLICY.md`。

**目前階段仍是 M00。** GitHub 遠端、雙平台 main push 與 PR CI、Bundle 恢復，以及 Owner 對不啟用平台分支保護的正式例外決定均已記錄。Owner 的獨立備份副本尚未核實，亦尚無 Owner Gate Review。不可將文件或 CI 通過誤報為 M00 ACCEPTED。


## 8. 2026-12-20 GitHub 遠端與備份稽核

| 項目 | 狀態 |
|---|---|
| GitHub repository | [seacanfly/NeuralCore](https://github.com/seacanfly/NeuralCore)，Private |
| Default branch / audit HEAD | `main` / `950b7b86bcab8355a5a98889af144c6af3604695` |
| Owner 本地 clone 的 origin | UNKNOWN，需在 Owner 電腦檢查 |
| GitHub main branch protection | 未啟用；Owner 已批准例外 GOV-EXC-001，採人工 PR／CI／Owner review 流程 |
| GitHub Rulesets | 目前 Private repository entitlement 不允許；API 回覆需升級 GitHub Pro 或公開 repository。不得擅自改變 visibility |
| Documentation CI | main push Run `50513484944`、PR Run `50515593449` 均成功；Ubuntu 與 Windows jobs 均通過 |
| Required status checks | 不設定為平台強制條件；Owner 接受以人工方式檢查 PR CI 成功 |
| Git bundle | `/mnt/data/NeuralCore_backups/NeuralCore-main-2026-12-20.bundle`；SHA-256 `caeb75ce2c15547592b57b3519a58e215873f647d3164b7f7419e9a06805dc11` |
| Bundle restore | `git clone --branch main <bundle-path> <restore-dir>` 已實測恢復到相同 commit |
| Owner 獨立備份 | 尚未核實，Owner 需下載後保存至自己的電腦以外／帳戶以外的位置 |

Rust workspace / Cargo CI 不存在；屬於 M01，必須等待 M00 被 Owner 接受後再開始。M02 LIF、神經圖與學習功能均維持未實作。M00 狀態仍是 `IN_PROGRESS`。
