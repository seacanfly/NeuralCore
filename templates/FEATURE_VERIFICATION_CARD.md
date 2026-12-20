# 功能驗收卡（每項可獨立驗收的能力一張）

> 複製本檔並命名為 `<功能 ID>-FEATURE-CARD.md`。Owner-facing 部分必須用簡單中文撰寫。

## 1. 功能識別

- Feature ID：
- Milestone：
- Requirement IDs：
- Status：`PLANNED | READY | IN_PROGRESS | IMPLEMENTED | VERIFIED | ACCEPTED | BLOCKED`
- Branch / exact commit：
- Owner-facing title：

## 2. 一句話說明（白話）

這個功能做什麼？

## 3. 為什麼需要

- 要解決的問題：
- 沒有這個功能會怎樣：
- 使用者會觀察到什麼改變：

## 4. 已交付的具體行為

| 行為 ID | 已完成行為（只寫實際存在的） | 對應程式位置 | 還沒做的部分 |
|---|---|---|---|
| F-01 | | | |

## 5. 自動測試對照表

| Test ID | 測試檔案／函式名稱 | 測試輸入／情境 | 為什麼要測（防止什麼錯） | 精確命令 | 預期結果 | 實際狀態／證據 |
|---|---|---|---|---|---|---|
| T-01 | | | | | | NOT RUN |

要求：
- 每個 mandatory acceptance criterion 至少對應一項測試或有理由的 N/A。
- 測試名稱要可直接搜尋；測試目的不可只寫「驗證功能正常」。
- 預期與實際結果分開記錄。
- 記錄固定資料／fixture 版本、seed、OS、Rust toolchain 和 exit code。
- 一個測試若同時驗證多個不同規則，應考慮拆開，以便 Owner 定位失敗原因。

## 6. 手動重現步驟（Owner 可以照抄）

- 前置條件：
- Repository 根目錄／需要切換的 branch：
- 工具版本：

| 步驟 | 要輸入的完整命令／操作 | 預期看到什麼 | 成功判定 |
|---|---|---|---|
| 1 | | | |
| 2 | | | |

- 最後預期輸出：
- 預期 exit code：
- PowerShell exit code 查法：
- Bash exit code 查法：
- 若失敗，請提供的完整 log：

若功能沒有直接的 UI／CLI 操作入口，必須建立 Demo／example／test harness；如仍無法提供，寫明原因和替代驗證路徑，不得編造命令。

## 7. Demo、Benchmark 與資源（如適用）

| 項目 | 設定／結果 |
|---|---|
| Demo 命令與目的 | |
| Benchmark fixture／版本／checksum | |
| Dataset／seed | |
| OS／CPU／RAM／Rust／編譯模式 | |
| Repetitions | |
| Metrics／units／thresholds | |
| Actual results | |
| Peak working set／memory | |
| 限制與可比較範圍 | |

Demo 只展示用法；Benchmark 只證明已量測的項目。二者不可冒充自動正確性測試。

## 8. 驗收證據

| 項目 | 精確值／連結 |
|---|---|
| Tested commit SHA | |
| PR | |
| Windows exact-head CI | |
| Linux exact-head CI | |
| Fresh-checkout repeat | |
| AI Verifier | |
| AI Gate Manager | |
| Known failures／NOT RUN／BLOCKED | |

## 9. 限制、風險與回滾

- 已知限制：
- 未完成驗收：
- 風險：
- 回滾方式：

## 10. Owner-facing 摘要

- 這次實際完成：
- 這次測試證明：
- 還沒證明／尚未完成：
- 最容易手動重現的步驟：
