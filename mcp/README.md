# MCP 調用說明 / MCP Invocation — taiwan-qc-platform

台灣公共工程三級品管平台 / Taiwan Public-Works Three-Tier Quality Control Platform · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8912`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_qc_platform_get_api_health` | GET `/api/health` | 健康檢查 |
| `taiwan_qc_platform_get_api_templates` | GET `/api/templates` | 8種工項範本 |
| `taiwan_qc_platform_get_api_example` | GET `/api/example` | 合成示範工程+總表彙整 |
| `taiwan_qc_platform_get_api_state` | GET `/api/state` | 讀取存檔（無存檔回示範） |
| `taiwan_qc_platform_put_api_state` | PUT `/api/state` | 覆寫存檔（寫入DATA_DIR/state.json） |
| `taiwan_qc_platform_post_api_analyze` | POST `/api/analyze` | 總表彙整+逐表填寫檢核（不存檔） |
| `taiwan_qc_platform_post_api_defect_transition` | POST `/api/defect/transition` | 缺失狀態流轉（回傳更新後缺失，不存檔） |
| `taiwan_qc_platform_post_api_export` | POST `/api/export` | CSV匯出 |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8912`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 設定範例 / Configuration example（通用 wrapper 概念示意，非本 repo 提供的程式）

```json
{
  "mcpServers": {
    "taiwan-qc-platform": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8912"],
      "env": {}
    }
  }
}
```

實際欄位依你使用的 MCP host / wrapper 文件為準；重點是 base URL 指向本機服務且不內嵌任何金鑰。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8912/api/health
curl http://127.0.0.1:8912/api/templates
curl http://127.0.0.1:8912/api/example
curl http://127.0.0.1:8912/api/state
# analyze/export/transition需帶完整state或defect物件，先由/api/example或/api/state取得再修改送回
```

## 限制 / Limitations

- 單機單使用者、無登入與權限分級；綁定127.0.0.1，請勿直接對外開放。
- 文件管理僅清冊與文號索引，不上傳/保存檔案實體；照片僅記錄張數與勾選，不保存影像。
- 範本檢查標準為示範範圍，非規範值；使用前請依契約與核定計畫調整。
- 無電子簽章，表單效力依各機關規定辦理。
