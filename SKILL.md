---
name: taiwan-qc-platform
description: "公共工程三級品管：自主檢查、監造抽查、主辦機關查核、總表彙整、缺失改善閉環、文件清冊與CSV匯出，8種工項範本。Self-inspection, supervision sampling, owner audit, summary register, defect closure loop, document register and CSV export with 8 work templates. 使用者要做三級品管檢查表彙整、缺失改善狀態流轉、品管總表/趨勢統計或匯出清冊時。Use for three-tier QC summary, defect transitions and register export."
---

# 台灣公共工程三級品管平台（taiwan-qc-platform）

**Taiwan Public-Works Three-Tier Quality Control Platform** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-qc-platform

## 用途與觸發時機 / Purpose & when to use

公共工程三級品管：自主檢查、監造抽查、主辦機關查核、總表彙整、缺失改善閉環、文件清冊與CSV匯出，8種工項範本。Self-inspection, supervision sampling, owner audit, summary register, defect closure loop, document register and CSV export with 8 work templates.

觸發：使用者要做三級品管檢查表彙整、缺失改善狀態流轉、品管總表/趨勢統計或匯出清冊時。Use for three-tier QC summary, defect transitions and register export.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-qc-platform.git
cd taiwan-qc-platform
cargo run --release   # http://127.0.0.1:8912（binary名稱 taiwan-qc-platform）
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8912/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設8912）、`IDLE_TIMEOUT_SECS`（預設600，0停用）、`DATA_DIR`（預設`data`，存檔`state.json`）。
另有 `systemd/` socket activation 單位（127.0.0.1:8912、閒置600秒自動停）可供本機常駐喚醒。

服務僅綁 `127.0.0.1:8912`、無登入、無需 Authorization header。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查 | - | JSON {status,service,version} |
| GET | `/api/templates` | 8種工項範本 | - | JSON {templates[{id,work,work_en,freq,freq_en,items[{id,name,criteria,unit,min,max,photo,hold}]}]} |
| GET | `/api/example` | 合成示範工程+總表彙整 | - | JSON {state,summary} |
| GET | `/api/state` | 讀取存檔（無存檔回示範） | - | JSON {state,saved,summary} |
| PUT | `/api/state` | 覆寫存檔（寫入DATA_DIR/state.json） | State JSON {project,plans[],hold_points[],inspections[],defects[],documents[]} | JSON {ok,summary} |
| POST | `/api/analyze` | 總表彙整+逐表填寫檢核（不存檔） | {state,today?:"YYYY-MM-DD"} | JSON {summary,checks{inspection_id:[{code,item_id,message,message_en}]}} |
| POST | `/api/defect/transition` | 缺失狀態流轉（回傳更新後缺失，不存檔） | {defect,to,note?,date:"YYYY-MM-DD"} | JSON {defect} |
| POST | `/api/export` | CSV匯出 | {kind:"summary|inspections|defects|documents",state} | JSON {content,filename} |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8912/api/health
curl http://127.0.0.1:8912/api/templates
curl http://127.0.0.1:8912/api/example
curl http://127.0.0.1:8912/api/state
# analyze/export/transition需帶完整state或defect物件，先由/api/example或/api/state取得再修改送回
```

## 輸入輸出 / Input & output notes

State各欄位皆有預設（空物件可解析，但彙整無意義）；實務上先GET /api/example或/api/state取得完整state，修改後再POST /api/analyze或PUT /api/state。請求body上限2MiB。錯誤回400 JSON {error}。PUT覆寫單機存檔，呼叫前先備份並經使用者確認；defect/transition本身不存檔，須再PUT回state才持久化。

## 限制 / Limitations

- 單機單使用者、無登入與權限分級；綁定127.0.0.1，請勿直接對外開放。
- 文件管理僅清冊與文號索引，不上傳/保存檔案實體；照片僅記錄張數與勾選，不保存影像。
- 範本檢查標準為示範範圍，非規範值；使用前請依契約與核定計畫調整。
- 無電子簽章，表單效力依各機關規定辦理。

## 安全 / Safety

僅綁127.0.0.1、免金鑰、無外部請求。PUT /api/state為覆寫型寫入，Agent須先備份並取得使用者確認；範本標準為示範值，判定結果須經品管人員確認。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣公共工程三級品管平台，本機 Rust axum 服務（`http://127.0.0.1:8912`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Public-Works Three-Tier Quality Control Platform, a local Rust axum service at `http://127.0.0.1:8912`. Health-check first, call the endpoints above, and report results together with the stated limitations.
