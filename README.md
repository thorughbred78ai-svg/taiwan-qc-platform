# Taiwan QC Platform — Three-tier quality control, closed loop

![Demo](docs/demo.gif)

## Docker (one command)

```bash
docker run --rm -p 127.0.0.1:8912:8912 ghcr.io/thorughbred78ai-svg/taiwan-qc-platform:latest
# then open http://127.0.0.1:8912/
```

Or build locally: `docker compose up --build`. The container binds
`0.0.0.0:8912` internally; the example publishes on loopback only.
This service has no login by default — do not expose it to the public
internet without a reverse proxy / access control. Docker 一鍵啟動如上；
預設僅綁本機，對外暴露前請加存取控制。


> **Pain point:** Paper QC forms lose defects between tiers. This digitizes self-inspection, supervision sampling and owner audit with auto registers and defect closure.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-qc-platform && cd taiwan-qc-platform && cargo run --release → http://127.0.0.1:8912`

![screenshot](docs/screenshot.png)

## Use cases / When to use

- Digitize three-tier QC inspections and force defect closure across tiers.
- Draft supervision, quality and construction plans from PCCES BOQ files.
- Generate inspection tables and summary registers for public-works projects.

Not for: Drafts and readiness checks only; formal standards, frequencies and approvals must be confirmed against the contract and current regulations (cannot_judge where unspecified).

## Architecture

![Taiwan QC Platform architecture: contractor self-inspection, supervision sampling and owner audit feed one Rust platform with templates, hold points, auto summary registers, a forced defect-closure loop and PCCES plan drafts, outputting a dashboard, CSV/PDF exports and JSON state.](docs/architecture.png)

<details>
<summary>Architecture diagram source (Mermaid)</summary>

```mermaid
flowchart LR
  T1[Tier 1 contractor] --> QC[Rust QC platform]
  T2[Tier 2 supervision] --> QC
  T3[Tier 3 owner audit] --> QC
  QC --> LOOP[Defect closure loop]
  QC --> OUT[Dashboard + CSV/PDF + JSON state]
```

</details>


**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣公共工程三級品管平台（taiwan-qc-platform）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-qc-platform)](https://github.com/thorughbred78ai-svg/taiwan-qc-platform/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-qc-platform.git && cd taiwan-qc-platform && cargo run --release`，然後開啟 <http://127.0.0.1:8912>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-qc-platform/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。

> **非官方工具聲明**：本平台與任何機關無隸屬關係，**不取代主辦機關查核、監造簽認或技師簽證**；檢查標準為示範範圍，實際應依契約、圖說、施工規範與核定之品質計畫／監造計畫辦理。內建範例為合成示範資料，非真實工程。

Rust axum 單一服務（綁 `127.0.0.1:8912`，前端內嵌 binary、無外部圖表庫/CDN、離線可用、免金鑰），針對實務上「總表、自主檢查表、抽查驗表未落實、查核易開缺失」的問題設計：

- **三級品管**：第一級施工團隊自主檢查、第二級監造抽查、第三級主辦機關查驗／查核，同一平台分層記錄
- **工程基本資料與計畫架構**：工程編號、主辦／監造／承攬、地點、金額、工期、品管人員／工地主任；品質計畫與監造計畫章節清單與核定狀態追蹤（未送審／已送審／已核定／修正中）
- **檢驗停留點與抽查頻率**：停留階段、頻率、查驗單位、提前通知天數；停留點未通過不得進入下一階段
- **範本庫一鍵產生**：混凝土、鋼筋、模板、土方開挖與回填、瀝青混凝土、排水管線、防水、鋼構共 8 種常見工項，各含檢查項目、示範標準、實測值範圍、照片與停留點標記，可一鍵產生自主檢查表／監造抽查表／主辦查驗表
- **總表自動彙整**：總表由明細檢查表即時推導（各工項三級張數、合格／不合格、項目合格數、最近檢查、未結缺失），不需人工填寫，避免漏填與明細不一致
- **填寫檢核**：必填未判定、實測值缺漏／非數字／超出示範範圍、停留點未通過、不合格項目提醒開缺失、照片附件提醒，填寫當下即時提示（後端檢核邏輯，前端即時顯示）
- **缺失閉環**：待改善 → 改善中（須填改善方式）→ 待複查 → 複查合格結案；複查不合格退回待改善；狀態轉換由後端強制驗證，不可跳步結案，全程歷程留痕
- **統計儀表板**：表單完成率、項目合格率、計畫核定率、未結／逾期缺失、每月缺失開立／結案趨勢
- **文件管理**：分類（計畫書／檢查紀錄／試驗報告／施工照片／會議紀錄／其他）、搜尋、版次與文號索引；匯出 CSV（總表／檢查清冊／缺失／文件，UTF-8 BOM 供 Excel），PDF 以列印視窗輸出
- **雙語介面**：繁體中文 / English 即時切換（字典式 i18n、localStorage、MutationObserver，含 placeholder/tooltip/alert/confirm；選項 value 與儲存資料不變）
- **持久化**：後端 JSON（`data/state.json`，固定檔名防路徑穿越、原子寫入、2MB 上限、結構驗證）

## 三級品管制度說明

台灣公共工程品質管理制度分為三級：

| 層級 | 執行者 | 重點 |
|---|---|---|
| 第一級 | 施工團隊（承攬廠商） | 品質計畫、自主檢查表、材料試驗、不合格品管制與矯正預防 |
| 第二級 | 監造單位 | 監造計畫、抽查驗、材料設備抽驗、缺失追蹤與複查 |
| 第三級 | 主辦機關 | 查驗、工程查核、品質稽核 |

實務常見缺失包括：自主檢查表未依停留點落實、抽查頻率不足、總表與明細不一致或漏填、缺失改善未複查即結案。本平台以「明細為唯一來源、總表自動彙整、缺失強制閉環、填寫即時檢核」對應這些問題，但制度責任仍在各級執行者與核定文件，本工具僅為輔助記錄與提醒。

## 範例與驗證

內建示範工程「河濱公園排水改善工程（合成資料）」：10 張檢查表（自主 6／監造 3／主辦 1）、4 件缺失（未結 3、逾期 2、已結案 1，以 2026-12-25 計）、品質／監造計畫 9 章（核定率 55.6%）、停留點 6 處、文件 6 件；表單完成率 90%、項目合格率 95.9%（47/49）。以上數字亦為 `cargo test` 迴歸基準（總表彙整、填寫檢核、缺失閉環、驗證拒絕、CSV 匯出、查核就緒度、指紋與角色共 13 項測試）。

**PCCES 計畫書產生器（v1.4.0，逐章建表42章＋官方公開範本驗證，待確認）**：貼上/選擇 PCCES 預算書匯出檔（CSV/TSV/XML，僅本機處理），自動對照工項（21 類種子目錄＋42章逐章建表（第1批03/31/32/33、第2批05/07/08/09、第3批22/23/26/34；正式數值標準待契約版本核定，cannot_judge），未對照 cannot_judge）、依數量估算檢驗批數，產生監造/品質/施工計畫書 Markdown 草稿與品質管理標準/材料抽驗/自主檢查/監造抽查/主辦查驗/停留點/送審表格（JSON+CSV）。正式標準與頻率須依契約施工規範逐章核定（建表路線見 [docs/PCCES-PLAN.md](docs/PCCES-PLAN.md)，四類官方範本驗證見 [docs/PCCES-DEMO-CASE.md](docs/PCCES-DEMO-CASE.md)）；草稿不取代簽認/查核/簽證。API：`GET /api/pcces/catalog|example`、`POST /api/pcces/plan`。

**旗艦查核就緒度（v1.1.0）/ Audit readiness:** `GET /api/roles` 三級角色分工；`GET/POST /api/readiness` 文件完整性（計畫/檢查/試驗/照片/會議五類）、缺失期限風險（逾期/7天內到期/未定期限=cannot_judge）、缺層級紀錄 cannot_judge（不代表合格）、不合格未開缺失與停留點未通過提醒、平均結案天數、SHA-256 紀錄指紋（僅比對更動，無可信時間戳/簽章時真實性 cannot_judge）。就緒分數為平台指標，非官方查核分數；無紀錄不給分。不蒐集個資、僅綁 127.0.0.1、示範資料為合成資料。

## API

```bash


curl http://127.0.0.1:8912/api/health
curl http://127.0.0.1:8912/api/templates        # 8 種工項範本
curl http://127.0.0.1:8912/api/example          # 合成示範工程 + 總表彙整
curl http://127.0.0.1:8912/api/state            # 讀取存檔（無存檔回示範）
curl -X PUT http://127.0.0.1:8912/api/state -H 'content-type: application/json' -d @state.json
curl -X POST http://127.0.0.1:8912/api/analyze -H 'content-type: application/json' \
  -d '{"state": {...}, "today": "2026-12-25"}'  # 總表彙整 + 逐表填寫檢核
curl -X POST http://127.0.0.1:8912/api/defect/transition -H 'content-type: application/json' \
  -d '{"defect": {...}, "to": "improving", "note": "改善方式", "date": "2026-12-26"}'
curl -X POST http://127.0.0.1:8912/api/export -H 'content-type: application/json' \
  -d '{"kind": "summary|inspections|defects|documents", "state": {...}}'
```

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/summary`、`/defects`、`/templates` 指令查詢與缺失變更訂閱推播。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## 建置與執行

```bash
cargo build --release
./target/release/taiwan-qc-platform
# 開啟 http://127.0.0.1:8912
cargo test   # 總表彙整、填寫檢核、缺失閉環、驗證、CSV
```

環境變數：`PORT`（預設 8912）、`DATA_DIR`（預設 `data`）、`IDLE_TIMEOUT_SECS`（預設 600，設 0 停用閒置自動停）。allocator 為 mimalloc（feature `mimalloc`，預設啟用；`--no-default-features` 可停用）。

## systemd socket activation（閒置自動停）

程式支援 systemd socket activation（無額外依賴）：由 `taiwan-qc-platform.socket` 常駐監聽 `127.0.0.1:8912`，第一個連線才喚醒 service（fd 3 傳入 listening socket）；閒置超過 `IDLE_TIMEOUT_SECS` 秒（service 預設 600）自行 exit 0，service 設 `MIMALLOC_ARENA_EAGER_COMMIT=0`、`MIMALLOC_PURGE_DELAY=0`。unit 範例在 [`systemd/`](systemd/)（路徑為作者機器佈局，複製後請改 ExecStart / WorkingDirectory）：

```bash
cp systemd/taiwan-qc-platform.{service,socket} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-qc-platform.socket
```

## 限制

- 單機單使用者、無登入與權限分級；綁定 127.0.0.1，請勿直接對外開放
- 文件管理僅清冊與文號索引，不上傳／保存檔案實體；照片僅記錄張數與勾選，不保存影像
- 範本檢查標準為示範範圍，非規範值；使用前請依契約與核定計畫調整
- 無電子簽章，表單效力依各機關規定辦理

---

## English

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-qc-platform)](https://github.com/thorughbred78ai-svg/taiwan-qc-platform/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-qc-platform.git && cd taiwan-qc-platform && cargo run --release`, then open <http://127.0.0.1:8912>. Prebuilt Linux x86_64 binaries are on the [Releases](https://github.com/thorughbred78ai-svg/taiwan-qc-platform/releases) page.

Creator: HHHuang. License: MIT (see LICENSE).

> **Unofficial tool**: not affiliated with any agency and **does not replace agency audit, supervision sign-off, or licensed engineer certification**. Criteria shown are demo ranges; follow the contract, drawings, specifications, and approved quality/supervision plans. The built-in example is synthetic demo data, not a real project.

A single Rust axum service (binds `127.0.0.1:8912`, front end embedded in the binary, no chart library/CDN, works offline, no API key) built for the practical failure mode of Taiwan public-works QC — summary registers and self/sampling forms not kept up, so audits keep finding defects:

- **Three tiers**: Tier 1 contractor self-inspection, Tier 2 supervision sampling, Tier 3 owner verification/audit, recorded side by side
- **Project info & plan structure**: code, owner/supervision/contractor, location, amount, period, QC engineer/site manager; quality-plan and supervision-plan chapter checklists with approval status
- **Hold points & sampling frequency**: hold stage, frequency, inspecting party, advance-notice days; work must not proceed past a failed hold point
- **One-click template library**: 8 common work items — concrete, reinforcement, formwork, earthwork & backfill, asphalt concrete, drainage pipelines, waterproofing, steel structures — each with check items, demo criteria, measured-value ranges, photo and hold-point flags; generate self/supervision/owner forms in one click
- **Auto-derived summary register**: per-work tier counts, pass/fail forms, item pass counts, latest inspection, and open defects are derived live from detail forms — no manual register entry, no omissions or drift
- **Fill-in checks**: missing verdicts, missing/non-numeric/out-of-demo-range values, failed hold points, failed items prompting defect creation, and photo reminders, checked on the back end and shown as you type
- **Defect closure loop**: open → improving (improvement required) → recheck → closed on pass; failed recheck reopens. Transitions are enforced by the back end — no skipping to closed — with a full event history
- **Dashboard**: form completion, item pass rate, plan approval rate, open/overdue defects, monthly opened/closed trend
- **Document register**: categories (plans/inspection records/test reports/site photos/meeting minutes/other), search, version and reference index; CSV export (register/inspection list/defects/documents, UTF-8 BOM for Excel); PDF via the print view
- **Bilingual UI**: Traditional Chinese / English instant switch (dictionary i18n, localStorage, MutationObserver, including placeholder/tooltip/alert/confirm; option values and stored data unchanged)
- **Persistence**: back-end JSON (`data/state.json`, fixed filename against path traversal, atomic write, 2 MB cap, structural validation)

## The three-tier QC system

Taiwan public-works quality management has three tiers:

| Tier | Who | Focus |
|---|---|---|
| 1 | Contractor team | Quality plan, self-inspection forms, material testing, nonconformance control |
| 2 | Supervision unit | Supervision plan, sampling inspections, material/equipment sampling, defect tracking and recheck |
| 3 | Owner (agency) | Verification, project audit, quality audit |

Common audit findings include self-inspection not following hold points, insufficient sampling frequency, registers drifting from or omitting detail forms, and defects closed without recheck. This platform answers with a single source of detail forms, an auto-derived register, an enforced defect loop, and live fill-in checks — while responsibility remains with each tier and the approved documents.

## Example and verification

Built-in demo project "Riverside Park Drainage Improvement (synthetic data)": 10 inspection forms (self 6 / supervision 3 / owner 1), 4 defects (3 open, 2 overdue, 1 closed as of 2026-12-25), 9 quality/supervision plan chapters (55.6% approved), 6 hold points, 6 documents; form completion 90%, item pass rate 95.9% (47/49). These numbers are the `cargo test` regression baseline (6 tests: register derivation, fill-in checks, defect loop, validation, CSV export).

## API

```bash
curl http://127.0.0.1:8912/api/health
curl http://127.0.0.1:8912/api/templates        # 8 work-item templates
curl http://127.0.0.1:8912/api/example          # synthetic demo + summary
curl http://127.0.0.1:8912/api/state            # saved state (demo if none)
curl -X PUT http://127.0.0.1:8912/api/state -H 'content-type: application/json' -d @state.json
curl -X POST http://127.0.0.1:8912/api/analyze -H 'content-type: application/json' \
  -d '{"state": {...}, "today": "2026-12-25"}'  # register + per-form checks
curl -X POST http://127.0.0.1:8912/api/defect/transition -H 'content-type: application/json' \
  -d '{"defect": {...}, "to": "improving", "note": "improvement", "date": "2026-12-26"}'
curl -X POST http://127.0.0.1:8912/api/export -H 'content-type: application/json' \
  -d '{"kind": "summary|inspections|defects|documents", "state": {...}}'
```

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/summary`, `/defects`, `/templates` queries plus defect-change subscription pushes. Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## Build and run

```bash
cargo build --release
./target/release/taiwan-qc-platform
# open http://127.0.0.1:8912
cargo test   # register, fill-in checks, defect loop, validation, CSV
```

Environment: `PORT` (default 8912), `DATA_DIR` (default `data`), `IDLE_TIMEOUT_SECS` (default 600; 0 disables idle exit). Allocator is mimalloc (feature `mimalloc`, on by default; `--no-default-features` disables it).

## systemd socket activation (idle stop)

The binary supports systemd socket activation with no extra dependencies: `taiwan-qc-platform.socket` listens on `127.0.0.1:8912` and wakes the service on first connection (listening socket passed as fd 3); after `IDLE_TIMEOUT_SECS` idle seconds (600 in the unit) it exits 0. The service sets `MIMALLOC_ARENA_EAGER_COMMIT=0` and `MIMALLOC_PURGE_DELAY=0`. Example units are in [`systemd/`](systemd/) (paths follow the author's machine; adjust ExecStart / WorkingDirectory):

```bash
cp systemd/taiwan-qc-platform.{service,socket} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-qc-platform.socket
```

## Limitations

- Single machine, single user, no login or roles; binds 127.0.0.1 — do not expose directly
- Document management is a register/reference index only; no file uploads. Photos are counts/checkboxes, not stored images
- Template criteria are demo ranges, not specification values; adjust to the contract and approved plans before use
- No electronic signature; form validity follows each agency's rules

<!-- related-projects -->
## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8912`，呼叫前先 `curl http://127.0.0.1:8912/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8912` or map it with a generic wrapper).

## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

## Batch C flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造。
- 離線行為：本機服務（127.0.0.1:8912）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png（本批以本機 headless Chromium 重拍，見 FLAGSHIP-PARITY）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
