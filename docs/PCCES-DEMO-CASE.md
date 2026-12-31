# PCCES 公開範本驗證示範案例 / Public PCCES Template Validation (v1.4.0)

Creator: HHHuang · MIT（本文件與程式碼）· 驗證日期 2026-12-31

## 來源 / Source

行政院公共工程委員會公共工程雲端服務網「各工程種類基本資料庫與預算書
編列範本 - 各工程 EXCEL 暨 XML 檔下載」：
https://pcic.pcc.gov.tw/pwc-web/service/tec0503

下載四類範本（建築、公路、水土保持、水利工程），取其中預算書 XML
（`*_ap_bdgt.xml`，ETenderSheet 格式，Pcces 4.3 匯出）驗證。
**官方範本檔案本身未納入本 repo**：授權/再散布條件未明示，
僅記錄檔名、大小與 SHA-256 供重現；使用者請至官方頁面自行下載。

## 驗證發現與修正 / Findings & fixes

1. **巢狀 PayItem**：真實 ETenderSheet 將葉工項巢狀放在 mainItem 之內。
   原容錯解析（掃到第一個 `</PayItem>`）會把主項與第一個葉工項併成一筆、
   漏掉該葉工項。已改為堆疊掃描，僅取葉工項，排除 mainItem/subtotal；
   讀取 `itemNo`/`refItemCode` 屬性與 zh-TW Description/Unit。
2. **大小上限**：建築範本 XML 約 4.0 MB / 395 萬字元，超過原 1.5M 字元與
   2 MiB body 上限。上限提高為 6M 字元 / 16 MiB（服務僅綁 127.0.0.1）。
3. **對照缺口**：範本使用舊編碼分區。補 02 基地／既有設施類別
   （鋼管樁/鑽掘樁/集水槽等）、15 機械/16 電氣編碼後備、04 圬工、
   01 品質管理試驗、臨時擋土樁/告示牌/施工圍籬關鍵字。

## 結果 / Results（2026-12-31 本機隔離埠實測）

| 範本 | XML 大小 | 葉工項 | 關鍵字對照 | 編碼對照 | 管理費 | 未對照 cannot_judge | 類別 | 逐章建表命中 |
|---|---|---|---|---|---|---|---|---|
| 建築工程 Architectural | 4,061,897 B | 624 | 404 | 201 | 0 | 19 | 18 | 38/42 |
| 公路工程 Road | 2,680,735 B | 678 | 510 | 164 | 0 | 4 | 18 | 36/42 |
| 水土保持 WaterConservation | 2,592,743 B | 944 | 551 | 332 | 49 | 12 | 17 | 34/42 |
| 水利工程 Water | 972,604 B | 303 | 209 | 46 | 48 | 0 | 8 | 11/42 |

四範本皆成功產生監造/品質/施工計畫 Markdown 草稿與表格 CSV
（品質管理標準表 50–105 列、停留點 8–19 列，依範本而異）。
未對照主因：06 木作、13 特殊構造、11 設備、14 昇降等尚未建表分區，
列入三計畫附錄人工補表，不代表不需檢查。

SHA-256（`*_ap_bdgt.xml`）：
- Architectural `0f4459191b31f1b00467564c779d5636677d19058336599cf3a7a247db8c387c`
- Road `17bcacd2defd409949cf5a9871ff4bdbef5b84cc67a555b754d7583488f0084c`
- WaterConservation `ad45e259418e5cc903bc64f804ccfa3d312df7a84768d530509a1ec02553bc21`
- Water `498b0ad3a0a36c88b108cb6491bd24d4e7d8bea6320e746953b04e56624c95ce`

## 誠實限制 / Limitations

- 範本為編列範本：數量/單價多為 0，故檢驗批數估算多為 cannot_judge；
  本驗證證明的是**解析與對照**，非數量/金額正確性。
- 範本年代較早（XML 內建立日期 2015 年前後、壓縮檔 2017 年），
  編碼與工項僅供示範，正式工程以契約 PCCES 檔為準。
- 正式標準/頻率/試驗方法仍須依契約施工規範版本逐章核定
  （`standard_status=cannot_judge`）；對照率僅供草稿完整度參考，
  不代表規範符合度。草稿不取代簽認/查核/技師簽證。
- 重現方式：官方頁下載範本 → 解壓 `*_ap_bdgt.xml` → 首頁 PCCES 卡
  選擇檔案，或 `POST /api/pcces/plan`（format=xml）。
