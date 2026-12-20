# M00 文件規則驗證操作手冊

## 1. 測試這份文件解決什麼

這個檢查確認 Repository 的開發規則和文件連結是否完整，尤其防止功能狀態表再次出現多個版本、測試操作手順被拆散、文件連結失效。它不測試 Rust 神經計算功能。

## 2. 前置條件和完整起點

- 作業系統：Windows 10／11 PowerShell，或 Linux Bash。
- 必要工具：Git（[官方下載](https://git-scm.com/downloads)）、Python 3.9 或更新版本（[官方下載](https://www.python.org/downloads/)；驗證器使用 Python 3.9 開始支援的內建泛型型別語法）。
- Python 只使用標準函式庫，不需要額外 pip 套件；此測試不需要 Rust／Cargo。
- 必須能讀取私有 Repository：seacanfly/NeuralCore。
- 所有命令從 Repository 根目錄執行。

從乾淨環境取得 main：

~~~bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git switch main
git pull --ff-only origin main
git rev-parse HEAD
git --version
python --version
~~~

如已經有本機 clone，必須從 Repository 根目錄執行以下命令。先看工作目錄是否乾淨：

~~~bash
git status --short
~~~

如果有任何輸出，先停止，不要切分支或覆蓋檔案；先自行保存未提交工作。只有輸出為空時才執行：

~~~bash
git switch main
git pull --ff-only origin main
git rev-parse HEAD
~~~

最後一行顯示本次測試實際使用的 commit SHA。不要用 reset --hard 或 git clean 清除工作。

## 3. 執行測試

在 Repository 根目錄執行：

~~~bash
python scripts/validate_docs.py
~~~

## 4. 每項測試在驗證什麼

| 測試 | 為什麼要測 |
|---|---|
| 必需文件檢查 | 防止 AI 刪掉或漏交付規格、工作流程、測試手冊和模板。 |
| M00–M17 標題順序檢查 | 防止路線圖被不一致地改寫或漏掉階段。 |
| 功能唯一來源檢查 | 防止 README 再出現第二份功能表或完整手動步驟；防止其他文件冒用 Catalog 標題。 |
| Catalog／操作手冊連結檢查 | 防止總表連到不存在的操作手冊，或手冊缺少自足所需的章節。 |
| Markdown 本地連結檢查 | 防止文件連結指向不存在的檔案或 Repository 外路徑。 |
| 既有架構／需求規則檢查 | 防止已接受的 Rust、M02／M03 規格、M04 planning 和 AI 權限要求被無意破壞。 |

## 5. 預期結果與錯誤回報

成功時 exit code 必須是 0，並看到以下摘要（檔案數字可能隨新增規範文件而增加）：

~~~text
PASS: <數量> required files present.
PASS: milestone sequence is exactly M00 through M17.
PASS: local Markdown links resolve inside the repository.
~~~

若失敗，請提供完整終端輸出、所在 commit（執行 git rev-parse HEAD）、OS 和 Python 版本。不要只截取最後一行。這個檢查沒有額外需要 Owner 執行的修復命令。
