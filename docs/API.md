# API 說明 / API Reference — taiwan-qc-platform

台灣公共工程三級品管平台 / Taiwan Public-Works Three-Tier Quality Control Platform · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8912`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

公共工程三級品管：自主檢查、監造抽查、主辦機關查核、總表彙整、缺失改善閉環、文件清冊與CSV匯出，8種工項範本。Self-inspection, supervision sampling, owner audit, summary register, defect closure loop, document register and CSV export with 8 work templates.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8912
curl http://127.0.0.1:8912/api/health
```

環境變數 / Environment: `PORT`（預設8912）、`IDLE_TIMEOUT_SECS`（預設600，0停用）、`DATA_DIR`（預設`data`，存檔`state.json`）。

## 端點 / Endpoints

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
| GET | `/api/roles` | 三級品管角色分工（一級自主/二級監造/三級主辦） | - | JSON {roles[{tier,level,actor_zh/en,duties,forms}]} |
| GET | `/api/readiness` | 查核就緒度（存檔或示範，標 saved） | - | JSON {saved,readiness} |
| GET | `/api/pcces/catalog` | PCCES 種子對照目錄（21類）＋綱要規範逐章建表第1-3批42章（正式標準 cannot_judge 待契約核定） | - | JSON {rules[],chapters[],batches[],roadmap_zh} |
| GET | `/api/pcces/example` | 合成示範 PCCES CSV | - | JSON {format,content} |
| POST | `/api/pcces/plan` | PCCES 工項對照並產生監造/品質/施工計畫草稿與檢查抽查表 | {format:"auto|csv|tsv|xml",content,project{name,owner,supervisor,contractor,location,duration,spec_version}} | JSON {summary,items,tables,documents{quality_plan_md,supervision_plan_md,construction_plan_md,tables_csv}} |
| POST | `/api/readiness` | 查核就緒度（不存檔）：文件完整性、期限風險、缺層級 cannot_judge、SHA-256 紀錄指紋、統計 | {state,today?} | JSON {readiness{status,score_pct,findings,tiers,documents,deadlines,statistics,integrity}} |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8912/api/health
curl http://127.0.0.1:8912/api/templates
curl http://127.0.0.1:8912/api/example
curl http://127.0.0.1:8912/api/state
curl http://127.0.0.1:8912/api/roles
curl http://127.0.0.1:8912/api/readiness
curl http://127.0.0.1:8912/api/pcces/catalog
curl http://127.0.0.1:8912/api/pcces/example
# analyze/export/transition需帶完整state或defect物件，先由/api/example或/api/state取得再修改送回
```

## 輸入輸出 / Input & output

State各欄位皆有預設（空物件可解析，但彙整無意義）；實務上先GET /api/example或/api/state取得完整state，修改後再POST /api/analyze或PUT /api/state。請求body上限2MiB。錯誤回400 JSON {error}。PUT覆寫單機存檔，呼叫前先備份並經使用者確認；defect/transition本身不存檔，須再PUT回state才持久化。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語 `{error,error_zh}`）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 單機單使用者、無登入與權限分級；綁定127.0.0.1，請勿直接對外開放。
- 文件管理僅清冊與文號索引，不上傳/保存檔案實體；照片僅記錄張數與勾選，不保存影像。
- 範本檢查標準為示範範圍，非規範值；使用前請依契約與核定計畫調整。
- 無電子簽章，表單效力依各機關規定辦理。

- 僅綁127.0.0.1、免金鑰、無外部請求。PUT /api/state為覆寫型寫入，Agent須先備份並取得使用者確認；範本標準為示範值，判定結果須經品管人員確認。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.
