// Taiwan public-works three-tier quality control (QC) platform.
//
// Three tiers: (1) contractor self-inspection, (2) supervision sampling /
// inspection, (3) owner (agency) verification and audit. The platform keeps
// the detail forms as the single source of truth and derives the summary
// register (總表) automatically, so the register can never drift from or omit
// detail records. Defects follow an enforced open -> improving -> recheck ->
// closed loop. It is an unofficial helper tool: it does not replace agency
// audit, supervision sign-off, or licensed engineer certification.

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::DefaultBodyLimit,
    http::StatusCode,
    response::{Html, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashSet};

const INDEX: &str = include_str!("index.html");
// 16 MiB: official PCCES ETenderSheet templates reach ~4 MB XML
// (architectural template validated 2026-12-31); service binds localhost.
const MAX_BODY: usize = 16 * 1024 * 1024;
const MAX_INSPECTIONS: usize = 2000;
const MAX_DEFECTS: usize = 2000;
const MAX_DOCS: usize = 2000;
const MAX_ROWS: usize = 500;

// ---------------- templates ----------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TplItem {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub criteria: String,
    pub criteria_en: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub photo: bool,
    #[serde(default)]
    pub hold: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub work: String,
    pub work_en: String,
    pub freq: String,
    pub freq_en: String,
    pub items: Vec<TplItem>,
}

fn it(id: &str, name: &str, en: &str, crit: &str, crit_en: &str, unit: &str,
      min: Option<f64>, max: Option<f64>, photo: bool, hold: bool) -> TplItem {
    TplItem { id: id.into(), name: name.into(), name_en: en.into(), criteria: crit.into(),
              criteria_en: crit_en.into(), unit: unit.into(), min, max, photo, hold }
}

pub fn templates() -> Vec<Template> {
    vec![
        Template { id: "concrete".into(), work: "混凝土工程".into(), work_en: "Concrete works".into(),
            freq: "每次澆置".into(), freq_en: "Each pour".into(), items: vec![
            it("c1","澆置前模板/鋼筋查驗完成","Pre-pour formwork/rebar check done","停留點，未查驗不得澆置","Hold point: no pour before check","",None,None,true,true),
            it("c2","混凝土坍度","Concrete slump","設計坍度±4cm（示範範圍）","Design slump ±4 cm (demo range)","cm",Some(8.0),Some(18.0),true,false),
            it("c3","混凝土溫度","Concrete temperature","≤32°C（示範上限）","≤32°C (demo limit)","°C",None,Some(32.0),false,false),
            it("c4","試體取樣組數","Cylinder samples taken","依規範頻率取樣並編號","Sampled & numbered per spec frequency","組",Some(1.0),None,true,false),
            it("c5","澆置連續性/搗實","Pour continuity & consolidation","無冷縫、充分搗實","No cold joints; fully consolidated","",None,None,true,false),
            it("c6","養護方式與期間","Curing method & duration","澆置後即養護，至少7天","Curing starts after pour, ≥7 days","天",Some(7.0),None,false,false),
        ]},
        Template { id: "rebar".into(), work: "鋼筋工程".into(), work_en: "Reinforcement works".into(),
            freq: "每區段澆置前".into(), freq_en: "Before each pour zone".into(), items: vec![
            it("r1","鋼筋規格/號數","Bar size / grade","與圖說相符，查驗合格證","Matches drawings; mill cert checked","",None,None,true,true),
            it("r2","主筋間距","Main bar spacing","設計值±10%（示範）","Design ±10% (demo)","cm",Some(5.0),Some(30.0),true,false),
            it("r3","保護層厚度","Concrete cover","設計值-0/+10mm（示範）","Design -0/+10 mm (demo)","mm",Some(20.0),Some(100.0),true,false),
            it("r4","搭接長度","Lap splice length","≥規範搭接長度","≥ required lap length","cm",Some(30.0),None,false,false),
            it("r5","箍筋間距與彎鉤","Stirrup spacing & hooks","間距與135°彎鉤符合圖說","Spacing & 135° hooks per drawings","cm",Some(5.0),Some(30.0),true,false),
            it("r6","綁紮牢固/墊塊","Tying & spacer blocks","無鬆動，墊塊足夠","Firmly tied; enough spacers","",None,None,false,false),
        ]},
        Template { id: "formwork".into(), work: "模板工程".into(), work_en: "Formwork".into(),
            freq: "每區段澆置前".into(), freq_en: "Before each pour zone".into(), items: vec![
            it("f1","模板尺寸/位置","Form dimensions / position","與圖說相符","Matches drawings","",None,None,true,true),
            it("f2","垂直度偏差","Plumb deviation","≤5mm/m（示範）","≤5 mm/m (demo)","mm",None,Some(5.0),false,false),
            it("f3","支撐系統穩固","Shoring stability","支撐間距/斜撐符合計畫","Shoring/bracing per plan","",None,None,true,false),
            it("f4","接縫密合/防漏漿","Joint tightness","無漏漿縫隙","No grout-leak gaps","",None,None,false,false),
            it("f5","拆模時間","Stripping time","達規定強度/齡期始拆模","Stripped only at required strength/age","天",Some(3.0),None,false,false),
        ]},
        Template { id: "earthwork".into(), work: "土方開挖與回填".into(), work_en: "Earthwork & backfill".into(),
            freq: "每層/每區段".into(), freq_en: "Each layer / zone".into(), items: vec![
            it("e1","開挖高程","Excavation level","設計高程±5cm（示範）","Design level ±5 cm (demo)","m",None,None,true,true),
            it("e2","邊坡/擋土支撐","Slope / shoring","依計畫施作，無崩塌徵兆","Per plan; no collapse signs","",None,None,true,false),
            it("e3","回填分層厚度","Backfill layer thickness","每層≤30cm（示範）","≤30 cm per layer (demo)","cm",None,Some(30.0),false,false),
            it("e4","壓實度","Compaction degree","≥95%（示範）","≥95% (demo)","%",Some(95.0),Some(110.0),true,false),
            it("e5","含水量控制","Moisture control","接近最佳含水量","Near optimum moisture","%",Some(5.0),Some(30.0),false,false),
        ]},
        Template { id: "asphalt".into(), work: "瀝青混凝土".into(), work_en: "Asphalt concrete".into(),
            freq: "每批/每日鋪築".into(), freq_en: "Each lot / paving day".into(), items: vec![
            it("a1","鋪築溫度","Paving temperature","≥120°C（示範）","≥120°C (demo)","°C",Some(120.0),Some(180.0),true,false),
            it("a2","鋪築厚度","Paving thickness","設計值±10%（示範）","Design ±10% (demo)","cm",Some(3.0),Some(15.0),true,true),
            it("a3","壓實度","Compaction degree","≥96%（示範）","≥96% (demo)","%",Some(96.0),Some(110.0),true,false),
            it("a4","平整度","Surface smoothness","符合規範容許值","Within spec tolerance","mm",None,Some(6.0),false,false),
            it("a5","接縫處理","Joint treatment","接縫密實平順","Joints tight & smooth","",None,None,true,false),
        ]},
        Template { id: "pipe".into(), work: "排水管線".into(), work_en: "Drainage pipelines".into(),
            freq: "每段管線".into(), freq_en: "Each pipe run".into(), items: vec![
            it("p1","管材規格/合格證","Pipe spec / certificate","與圖說相符","Matches drawings","",None,None,true,true),
            it("p2","管底高程/坡度","Invert level / slope","設計坡度±10%（示範）","Design slope ±10% (demo)","%",Some(0.1),Some(10.0),true,false),
            it("p3","接頭密合","Joint tightness","無滲漏、錯位","No leakage or offset","",None,None,true,false),
            it("p4","回填保護層","Bedding / cover","管頂保護厚度足夠","Adequate cover above pipe","cm",Some(30.0),None,false,false),
            it("p5","通水/試水","Flow / water test","通水順暢無阻塞","Free flow, no blockage","",None,None,true,false),
        ]},
        Template { id: "waterproof".into(), work: "防水工程".into(), work_en: "Waterproofing".into(),
            freq: "每區段施作前後".into(), freq_en: "Before/after each zone".into(), items: vec![
            it("w1","基面平整乾燥","Substrate flat & dry","無粉塵、含水率合格","Dust-free; moisture OK","",None,None,true,true),
            it("w2","防水材規格","Membrane/coating spec","與核定材料相符","Matches approved material","",None,None,true,false),
            it("w3","搭接寬度","Lap width","≥10cm（示範）","≥10 cm (demo)","cm",Some(10.0),None,false,false),
            it("w4","轉角補強","Corner reinforcement","陰陽角補強完成","Corners reinforced","",None,None,true,false),
            it("w5","試水結果","Water test result","蓄水24-48h無滲漏","24-48 h ponding, no leak","h",Some(24.0),Some(72.0),true,false),
        ]},
        Template { id: "steel".into(), work: "鋼構工程".into(), work_en: "Steel structures".into(),
            freq: "每節吊裝/焊接".into(), freq_en: "Each erection / weld lot".into(), items: vec![
            it("s1","構件規格/材證","Member spec / mill cert","與圖說相符","Matches drawings","",None,None,true,true),
            it("s2","高強度螺栓扭力","HS bolt torque","達設計扭力並標記","Design torque reached & marked","N·m",Some(50.0),None,true,false),
            it("s3","焊道外觀/檢測","Weld appearance / NDT","無裂紋，NDT合格","No cracks; NDT passed","",None,None,true,false),
            it("s4","垂直度偏差","Plumb deviation","≤H/500（示範）","≤H/500 (demo)","mm",None,Some(25.0),false,false),
            it("s5","防蝕塗裝膜厚","Coating thickness","達設計膜厚","Design film thickness reached","μm",Some(50.0),None,true,false),
        ]},
    ]
}

fn template_by_id(id: &str) -> Option<Template> {
    templates().into_iter().find(|t| t.id == id)
}

// ---------------- data model ----------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProjectInfo {
    #[serde(default)] pub name: String,
    #[serde(default)] pub name_en: String,
    #[serde(default)] pub code: String,
    #[serde(default)] pub owner: String,
    #[serde(default)] pub supervisor: String,
    #[serde(default)] pub contractor: String,
    #[serde(default)] pub location: String,
    #[serde(default)] pub amount_wan: f64,
    #[serde(default)] pub start_date: String,
    #[serde(default)] pub end_date: String,
    #[serde(default)] pub qc_manager: String,
    #[serde(default)] pub site_engineer: String,
    #[serde(default)] pub is_synthetic: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanItem {
    pub id: String,
    pub kind: String, // quality | supervision
    pub chapter: String,
    #[serde(default)] pub chapter_en: String,
    #[serde(default = "def_pending")] pub status: String, // pending|submitted|approved|revising
    #[serde(default)] pub note: String,
}
fn def_pending() -> String { "pending".into() }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HoldPoint {
    pub id: String,
    pub work: String,
    #[serde(default)] pub stage: String,
    #[serde(default)] pub freq: String,
    #[serde(default)] pub responsible: String, // contractor|supervisor|owner
    #[serde(default)] pub notify_days: i64,
    #[serde(default)] pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemResult {
    pub item_id: String,
    #[serde(default)] pub value: String,
    #[serde(default = "def_item_pending")] pub result: String, // pass|fail|na|pending
    #[serde(default)] pub photo: bool,
    #[serde(default)] pub note: String,
}
fn def_item_pending() -> String { "pending".into() }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inspection {
    pub id: String,
    pub template_id: String,
    pub level: String, // self|supervision|owner
    #[serde(default)] pub date: String,
    #[serde(default)] pub location: String,
    #[serde(default)] pub inspector: String,
    #[serde(default = "def_draft")] pub status: String, // draft|pass|fail|conditional
    #[serde(default)] pub photos: i64,
    #[serde(default)] pub note: String,
    #[serde(default)] pub results: Vec<ItemResult>,
}
fn def_draft() -> String { "draft".into() }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DefectEvent {
    pub date: String,
    pub action: String,
    #[serde(default)] pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Defect {
    pub id: String,
    #[serde(default)] pub source_inspection: String,
    pub title: String,
    #[serde(default)] pub severity: String, // major|minor|general
    #[serde(default)] pub found_date: String,
    #[serde(default)] pub due_date: String,
    #[serde(default)] pub responsible: String,
    #[serde(default = "def_open")] pub status: String, // open|improving|recheck|closed
    #[serde(default)] pub improvement: String,
    #[serde(default)] pub recheck_date: String,
    #[serde(default)] pub recheck_result: String, // pass|fail|""
    #[serde(default)] pub closed_date: String,
    #[serde(default)] pub history: Vec<DefectEvent>,
}
fn def_open() -> String { "open".into() }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DocumentRec {
    pub id: String,
    #[serde(default)] pub category: String, // plan|inspection|test|photo|meeting|other
    pub title: String,
    #[serde(default)] pub date: String,
    #[serde(default)] pub version: String,
    #[serde(default = "def_pending")] pub status: String,
    #[serde(default)] pub reference: String,
    #[serde(default)] pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)] pub project: ProjectInfo,
    #[serde(default)] pub plans: Vec<PlanItem>,
    #[serde(default)] pub hold_points: Vec<HoldPoint>,
    #[serde(default)] pub inspections: Vec<Inspection>,
    #[serde(default)] pub defects: Vec<Defect>,
    #[serde(default)] pub documents: Vec<DocumentRec>,
}

// ---------------- dates ----------------

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    tw_data_utils::days_from_civil(y, m as u32, d as u32)
}
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    { let (y, m, d) = tw_data_utils::civil_from_days(z); (y, m as i64, d as i64) }
}
fn parse_date(s: &str) -> Option<i64> {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 { return None; }
    let (y, m, d): (i64, i64, i64) = (p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?);
    if !(1900..=2200).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None; }
    let days = days_from_civil(y, m, d);
    if civil_from_days(days) != (y, m, d) { return None; }
    Some(days)
}
fn today_days() -> i64 {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64).unwrap_or(0);
    (secs + 8 * 3600).div_euclid(86400) // Asia/Taipei
}

// ---------------- validation ----------------

fn check_id(id: &str, seen: &mut HashSet<String>, what: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > 64
        || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(format!("invalid {what} id: {id}"));
    }
    if !seen.insert(id.to_string()) { return Err(format!("duplicate {what} id: {id}")); }
    Ok(())
}
fn check_len(s: &str, max: usize, what: &str) -> Result<(), String> {
    if s.chars().count() > max { return Err(format!("{what} too long (>{max} chars)")); }
    Ok(())
}
fn check_opt_date(s: &str, what: &str) -> Result<(), String> {
    if !s.is_empty() && parse_date(s).is_none() {
        return Err(format!("{what} must be YYYY-MM-DD"));
    }
    Ok(())
}

fn validate(s: &State) -> Result<(), String> {
    check_len(&s.project.name, 200, "project name")?;
    check_opt_date(&s.project.start_date, "start_date")?;
    check_opt_date(&s.project.end_date, "end_date")?;
    if !s.project.amount_wan.is_finite() || !(0.0..=1e9).contains(&s.project.amount_wan) {
        return Err("amount_wan out of range".into());
    }
    if s.plans.len() > MAX_ROWS || s.hold_points.len() > MAX_ROWS {
        return Err("too many plan/hold-point rows".into());
    }
    if s.inspections.len() > MAX_INSPECTIONS { return Err("too many inspections".into()); }
    if s.defects.len() > MAX_DEFECTS { return Err("too many defects".into()); }
    if s.documents.len() > MAX_DOCS { return Err("too many documents".into()); }

    let mut seen = HashSet::new();
    for p in &s.plans {
        check_id(&p.id, &mut seen, "plan")?;
        if !["quality", "supervision"].contains(&p.kind.as_str()) {
            return Err(format!("plan {} bad kind", p.id));
        }
        if !["pending", "submitted", "approved", "revising"].contains(&p.status.as_str()) {
            return Err(format!("plan {} bad status", p.id));
        }
        check_len(&p.chapter, 200, "chapter")?;
    }
    seen.clear();
    for h in &s.hold_points {
        check_id(&h.id, &mut seen, "hold point")?;
        check_len(&h.work, 200, "hold point work")?;
        if !(0..=90).contains(&h.notify_days) { return Err("notify_days out of range".into()); }
    }
    seen.clear();
    for ins in &s.inspections {
        check_id(&ins.id, &mut seen, "inspection")?;
        if template_by_id(&ins.template_id).is_none() {
            return Err(format!("inspection {} unknown template {}", ins.id, ins.template_id));
        }
        if !["self", "supervision", "owner"].contains(&ins.level.as_str()) {
            return Err(format!("inspection {} bad level", ins.id));
        }
        if !["draft", "pass", "fail", "conditional"].contains(&ins.status.as_str()) {
            return Err(format!("inspection {} bad status", ins.id));
        }
        check_opt_date(&ins.date, "inspection date")?;
        if !(0..=10000).contains(&ins.photos) { return Err("photos out of range".into()); }
        if ins.results.len() > 100 { return Err("too many item results".into()); }
        for r in &ins.results {
            if !["pass", "fail", "na", "pending"].contains(&r.result.as_str()) {
                return Err(format!("inspection {} bad item result", ins.id));
            }
            check_len(&r.value, 100, "item value")?;
            check_len(&r.note, 500, "item note")?;
        }
    }
    seen.clear();
    for d in &s.defects {
        check_id(&d.id, &mut seen, "defect")?;
        check_len(&d.title, 300, "defect title")?;
        if !["major", "minor", "general", ""].contains(&d.severity.as_str()) {
            return Err(format!("defect {} bad severity", d.id));
        }
        if !["open", "improving", "recheck", "closed"].contains(&d.status.as_str()) {
            return Err(format!("defect {} bad status", d.id));
        }
        check_opt_date(&d.found_date, "found_date")?;
        check_opt_date(&d.due_date, "due_date")?;
        check_opt_date(&d.recheck_date, "recheck_date")?;
        check_opt_date(&d.closed_date, "closed_date")?;
        if d.status == "closed" && d.recheck_result != "pass" {
            return Err(format!("defect {} closed without passing recheck", d.id));
        }
        if d.history.len() > 200 { return Err("defect history too long".into()); }
    }
    seen.clear();
    for doc in &s.documents {
        check_id(&doc.id, &mut seen, "document")?;
        check_len(&doc.title, 300, "document title")?;
        check_opt_date(&doc.date, "document date")?;
        // reference is a free-text label only; reject path traversal attempts
        if doc.reference.contains("..") || doc.reference.starts_with('/') {
            return Err(format!("document {} reference must not be a path", doc.id));
        }
    }
    Ok(())
}

// ---------------- inspection checking ----------------

#[derive(Clone, Debug, Serialize)]
pub struct Issue {
    pub code: String,     // missing_required|out_of_range|photo_missing|fail_item|no_photo|hold_not_passed
    pub item_id: String,
    pub message: String,
    pub message_en: String,
}

/// Fill-check one inspection against its template: required items, numeric
/// ranges, photo reminders, hold points. Pure function, unit-tested.
pub fn check_inspection(ins: &Inspection) -> Vec<Issue> {
    let mut issues = Vec::new();
    let Some(tpl) = template_by_id(&ins.template_id) else { return issues };
    let by_id: BTreeMap<&str, &ItemResult> =
        ins.results.iter().map(|r| (r.item_id.as_str(), r)).collect();
    for item in &tpl.items {
        let r = by_id.get(item.id.as_str());
        let result = r.map(|x| x.result.as_str()).unwrap_or("pending");
        if result == "pending" {
            issues.push(Issue { code: "missing_required".into(), item_id: item.id.clone(),
                message: format!("「{}」尚未填寫判定", item.name),
                message_en: format!("\"{}\" has no verdict yet", item.name_en) });
            continue;
        }
        if result == "fail" {
            issues.push(Issue { code: "fail_item".into(), item_id: item.id.clone(),
                message: format!("「{}」判定不合格，應開立缺失追蹤", item.name),
                message_en: format!("\"{}\" failed; open a defect to track it", item.name_en) });
        }
        if item.hold && result != "pass" && result != "na" {
            issues.push(Issue { code: "hold_not_passed".into(), item_id: item.id.clone(),
                message: format!("檢驗停留點「{}」未通過，不得進入下一階段", item.name),
                message_en: format!("Hold point \"{}\" not passed; do not proceed", item.name_en) });
        }
        // numeric range check when the item has bounds and a value is given
        if (item.min.is_some() || item.max.is_some()) && result != "na" {
            let val = r.map(|x| x.value.trim()).unwrap_or("");
            if val.is_empty() {
                issues.push(Issue { code: "missing_value".into(), item_id: item.id.clone(),
                    message: format!("「{}」應填實測值（{}）", item.name, item.unit),
                    message_en: format!("\"{}\" needs a measured value ({})", item.name_en, item.unit) });
            } else if let Ok(v) = val.parse::<f64>() {
                let lo = item.min.unwrap_or(f64::MIN);
                let hi = item.max.unwrap_or(f64::MAX);
                if v < lo || v > hi {
                    issues.push(Issue { code: "out_of_range".into(), item_id: item.id.clone(),
                        message: format!("「{}」實測值 {v}{} 超出示範範圍 {}~{}",
                            item.name, item.unit,
                            item.min.map(|x| x.to_string()).unwrap_or_else(|| "-".into()),
                            item.max.map(|x| x.to_string()).unwrap_or_else(|| "-".into())),
                        message_en: format!("\"{}\" value {v}{} is outside the demo range", item.name_en, item.unit) });
                }
            } else {
                issues.push(Issue { code: "not_numeric".into(), item_id: item.id.clone(),
                    message: format!("「{}」實測值應為數字", item.name),
                    message_en: format!("\"{}\" value must be numeric", item.name_en) });
            }
        }
        if item.photo && result != "na" && !r.map(|x| x.photo).unwrap_or(false) {
            issues.push(Issue { code: "photo_missing".into(), item_id: item.id.clone(),
                message: format!("「{}」建議附照片佐證", item.name),
                message_en: format!("\"{}\" should have a photo record", item.name_en) });
        }
    }
    if ins.photos <= 0 && ins.status != "draft" {
        issues.push(Issue { code: "no_photo".into(), item_id: String::new(),
            message: "本表尚無照片附件，請補附施工照片".into(),
            message_en: "No photos attached to this form yet".into() });
    }
    if ins.date.is_empty() {
        issues.push(Issue { code: "missing_date".into(), item_id: String::new(),
            message: "檢查日期未填".into(), message_en: "Inspection date is missing".into() });
    }
    if ins.inspector.trim().is_empty() {
        issues.push(Issue { code: "missing_inspector".into(), item_id: String::new(),
            message: "檢查人員未填".into(), message_en: "Inspector is missing".into() });
    }
    issues
}

// ---------------- defect closure loop ----------------

/// Enforced transitions: open -> improving -> recheck -> closed,
/// recheck -> open (failed recheck). Closing requires a passing recheck.
pub fn transition_defect(d: &Defect, to: &str, note: &str, date: &str)
    -> Result<Defect, String> {
    if parse_date(date).is_none() { return Err("date must be YYYY-MM-DD".into()); }
    let mut n = d.clone();
    match (d.status.as_str(), to) {
        ("open", "improving") => {
            if note.trim().is_empty() && d.improvement.trim().is_empty() {
                return Err("improvement description required".into());
            }
            if !note.trim().is_empty() { n.improvement = note.to_string(); }
        }
        ("improving", "recheck") => {
            if n.improvement.trim().is_empty() {
                return Err("improvement description required before recheck".into());
            }
        }
        ("recheck", "closed") => {
            n.recheck_result = "pass".into();
            n.recheck_date = date.to_string();
            n.closed_date = date.to_string();
        }
        ("recheck", "open") => {
            n.recheck_result = "fail".into();
            n.recheck_date = date.to_string();
            n.closed_date = String::new();
        }
        ("improving", "open") => { /* sent back */ }
        _ => return Err(format!("invalid transition {} -> {}", d.status, to)),
    }
    n.status = to.to_string();
    n.history.push(DefectEvent { date: date.to_string(),
        action: format!("{}->{}", d.status, to), note: note.to_string() });
    Ok(n)
}

// ---------------- summary register (總表) + dashboard ----------------

#[derive(Clone, Debug, Default, Serialize)]
pub struct WorkSummary {
    pub template_id: String,
    pub work: String,
    pub work_en: String,
    pub self_count: i64,
    pub supervision_count: i64,
    pub owner_count: i64,
    pub pass_count: i64,
    pub fail_count: i64,
    pub draft_count: i64,
    pub item_total: i64,
    pub item_pass: i64,
    pub item_fail: i64,
    pub last_date: String,
    pub open_defects: i64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Summary {
    pub works: Vec<WorkSummary>,
    pub total_inspections: i64,
    pub by_level: BTreeMap<String, i64>,
    pub completion_pct: f64,     // non-draft / total inspections
    pub item_pass_pct: f64,      // pass items / judged items
    pub open_defects: i64,
    pub overdue_defects: i64,
    pub closed_defects: i64,
    pub defects_by_severity: BTreeMap<String, i64>,
    pub trend: Vec<TrendPoint>,  // by month found vs closed
    pub documents: i64,
    pub plans_approved_pct: f64,
    pub hold_points: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct TrendPoint {
    pub month: String,
    pub found: i64,
    pub closed: i64,
}

/// Derive the summary register from detail records only — never hand-entered.
pub fn summarize(s: &State, today: i64) -> Summary {
    let mut sum = Summary::default();
    let mut per_work: BTreeMap<String, WorkSummary> = BTreeMap::new();
    for tpl in templates() {
        per_work.insert(tpl.id.clone(), WorkSummary {
            template_id: tpl.id.clone(), work: tpl.work.clone(), work_en: tpl.work_en.clone(),
            ..Default::default() });
    }
    let mut judged = 0i64;
    let mut item_pass = 0i64;
    let mut non_draft = 0i64;
    for ins in &s.inspections {
        sum.total_inspections += 1;
        *sum.by_level.entry(ins.level.clone()).or_insert(0) += 1;
        if ins.status != "draft" { non_draft += 1; }
        if let Some(w) = per_work.get_mut(&ins.template_id) {
            match ins.level.as_str() {
                "self" => w.self_count += 1,
                "supervision" => w.supervision_count += 1,
                "owner" => w.owner_count += 1,
                _ => {}
            }
            match ins.status.as_str() {
                "pass" | "conditional" => w.pass_count += 1,
                "fail" => w.fail_count += 1,
                _ => w.draft_count += 1,
            }
            if ins.date > w.last_date { w.last_date = ins.date.clone(); }
            for r in &ins.results {
                w.item_total += 1;
                match r.result.as_str() {
                    "pass" => { w.item_pass += 1; judged += 1; item_pass += 1; }
                    "fail" => { w.item_fail += 1; judged += 1; }
                    _ => {}
                }
            }
        }
    }
    // open defects attributed to a work via their source inspection
    let ins_tpl: BTreeMap<&str, &str> = s.inspections.iter()
        .map(|i| (i.id.as_str(), i.template_id.as_str())).collect();
    let mut trend_map: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for d in &s.defects {
        if d.status == "closed" {
            sum.closed_defects += 1;
        } else {
            sum.open_defects += 1;
            *sum.defects_by_severity.entry(
                if d.severity.is_empty() { "general".into() } else { d.severity.clone() })
                .or_insert(0) += 1;
            if let Some(due) = parse_date(&d.due_date) {
                if due < today { sum.overdue_defects += 1; }
            }
            if let Some(tpl) = ins_tpl.get(d.source_inspection.as_str()) {
                if let Some(w) = per_work.get_mut(*tpl) { w.open_defects += 1; }
            }
        }
        if d.found_date.len() >= 7 {
            trend_map.entry(d.found_date[..7].to_string()).or_insert((0, 0)).0 += 1;
        }
        if d.closed_date.len() >= 7 {
            trend_map.entry(d.closed_date[..7].to_string()).or_insert((0, 0)).1 += 1;
        }
    }
    sum.trend = trend_map.into_iter()
        .map(|(month, (found, closed))| TrendPoint { month, found, closed }).collect();
    sum.works = per_work.into_values()
        .filter(|w| w.self_count + w.supervision_count + w.owner_count > 0 || w.open_defects > 0)
        .collect();
    sum.completion_pct = if sum.total_inspections > 0 {
        non_draft as f64 * 100.0 / sum.total_inspections as f64 } else { 0.0 };
    sum.item_pass_pct = if judged > 0 { item_pass as f64 * 100.0 / judged as f64 } else { 0.0 };
    sum.documents = s.documents.len() as i64;
    sum.hold_points = s.hold_points.len() as i64;
    sum.plans_approved_pct = if s.plans.is_empty() { 0.0 } else {
        s.plans.iter().filter(|p| p.status == "approved").count() as f64
            * 100.0 / s.plans.len() as f64 };
    sum
}

// ---------------- example (synthetic demo data) ----------------

fn plan(id: &str, kind: &str, ch: &str, en: &str, status: &str) -> PlanItem {
    PlanItem { id: id.into(), kind: kind.into(), chapter: ch.into(), chapter_en: en.into(),
               status: status.into(), note: String::new() }
}
fn hp(id: &str, work: &str, stage: &str, freq: &str, resp: &str, days: i64) -> HoldPoint {
    HoldPoint { id: id.into(), work: work.into(), stage: stage.into(), freq: freq.into(),
                responsible: resp.into(), notify_days: days, note: String::new() }
}
fn res(item: &str, value: &str, result: &str, photo: bool) -> ItemResult {
    ItemResult { item_id: item.into(), value: value.into(), result: result.into(),
                 photo, note: String::new() }
}
fn ins(id: &str, tpl: &str, level: &str, date: &str, loc: &str, who: &str,
       status: &str, photos: i64, results: Vec<ItemResult>) -> Inspection {
    Inspection { id: id.into(), template_id: tpl.into(), level: level.into(),
        date: date.into(), location: loc.into(), inspector: who.into(),
        status: status.into(), photos, note: String::new(), results }
}

pub fn example_state() -> State {
    State {
        project: ProjectInfo {
            name: "示範工程：河濱公園排水改善工程（合成資料）".into(),
            name_en: "Demo project: Riverside Park Drainage Improvement (synthetic data)".into(),
            code: "DEMO-QC-2026".into(),
            owner: "示範市政府工務局".into(),
            supervisor: "示範工程顧問公司".into(),
            contractor: "示範營造股份有限公司".into(),
            location: "示範市河濱公園".into(),
            amount_wan: 8600.0,
            start_date: "2026-09-01".into(),
            end_date: "2027-06-30".into(),
            qc_manager: "品管人員（示範）".into(),
            site_engineer: "工地主任（示範）".into(),
            is_synthetic: true,
        },
        plans: vec![
            plan("qp1","quality","品質計畫：管理責任與組織","Quality plan: responsibility & organization","approved"),
            plan("qp2","quality","品質計畫：施工要領與品質管理標準","Quality plan: methods & QC standards","approved"),
            plan("qp3","quality","品質計畫：材料及施工檢驗程序","Quality plan: material & work inspection procedures","approved"),
            plan("qp4","quality","品質計畫：自主檢查表與停留點","Quality plan: self-check forms & hold points","submitted"),
            plan("qp5","quality","品質計畫：不合格品管制與矯正預防","Quality plan: nonconformance & corrective action","revising"),
            plan("sp1","supervision","監造計畫：監造組織與權責","Supervision plan: organization & duties","approved"),
            plan("sp2","supervision","監造計畫：抽查程序及標準","Supervision plan: sampling procedures & standards","approved"),
            plan("sp3","supervision","監造計畫：材料設備抽驗","Supervision plan: material/equipment sampling","submitted"),
            plan("sp4","supervision","監造計畫：品質稽核與缺失追蹤","Supervision plan: quality audit & defect tracking","pending"),
        ],
        hold_points: vec![
            hp("h1","鋼筋工程","澆置前查驗","每區段澆置前","supervisor",1),
            hp("h2","混凝土工程","澆置前查驗","每次澆置","supervisor",1),
            hp("h3","土方開挖與回填","開挖面查驗","每區段","owner",2),
            hp("h4","排水管線","管線埋設前查驗","每段管線","supervisor",1),
            hp("h5","防水工程","施作前基面查驗","每區段","supervisor",1),
            hp("h6","瀝青混凝土","試鋪段查驗","試鋪段","owner",3),
        ],
        inspections: vec![
            ins("i1","rebar","self","2026-11-03","A區基礎","品管人員（示範）","pass",6,vec![
                res("r1","","pass",true),res("r2","15","pass",true),res("r3","50","pass",true),
                res("r4","45","pass",false),res("r5","15","pass",true),res("r6","","pass",false)]),
            ins("i2","rebar","supervision","2026-11-04","A區基礎","監造工程師（示範）","conditional",4,vec![
                res("r1","","pass",true),res("r2","15","pass",true),res("r3","38","fail",true),
                res("r4","45","pass",false),res("r5","15","pass",true),res("r6","","pass",false)]),
            ins("i3","concrete","self","2026-11-05","A區基礎","品管人員（示範）","pass",8,vec![
                res("c1","","pass",true),res("c2","13","pass",true),res("c3","27","pass",false),
                res("c4","2","pass",true),res("c5","","pass",true),res("c6","7","pass",false)]),
            ins("i4","concrete","supervision","2026-11-05","A區基礎","監造工程師（示範）","pass",5,vec![
                res("c1","","pass",true),res("c2","12","pass",true),res("c3","26","pass",false),
                res("c4","2","pass",true),res("c5","","pass",true),res("c6","7","pass",false)]),
            ins("i5","earthwork","self","2026-10-20","B區開挖","品管人員（示範）","pass",5,vec![
                res("e1","","pass",true),res("e2","","pass",true),res("e3","25","pass",false),
                res("e4","97","pass",true),res("e5","14","pass",false)]),
            ins("i6","pipe","self","2026-11-18","C區排水","品管人員（示範）","fail",3,vec![
                res("p1","","pass",true),res("p2","0.4","fail",true),res("p3","","pass",true),
                res("p4","40","pass",false),res("p5","","pending",false)]),
            ins("i7","pipe","owner","2026-11-20","C區排水","主辦機關查驗（示範）","conditional",4,vec![
                res("p1","","pass",true),res("p2","0.8","pass",true),res("p3","","pass",true),
                res("p4","40","pass",false),res("p5","","pass",true)]),
            ins("i8","formwork","self","2026-12-02","D區擋土牆","品管人員（示範）","draft",0,vec![
                res("f1","","pass",true),res("f2","","pending",false),res("f3","","pending",false),
                res("f4","","pending",false),res("f5","","na",false)]),
            ins("i9","asphalt","supervision","2026-12-10","園區道路","監造工程師（示範）","pass",6,vec![
                res("a1","145","pass",true),res("a2","5","pass",true),res("a3","97.5","pass",true),
                res("a4","4","pass",false),res("a5","","pass",true)]),
            ins("i10","waterproof","self","2026-12-15","管理中心屋頂","品管人員（示範）","pass",7,vec![
                res("w1","","pass",true),res("w2","","pass",true),res("w3","12","pass",false),
                res("w4","","pass",true),res("w5","48","pass",true)]),
        ],
        defects: vec![
            Defect { id: "d1".into(), source_inspection: "i2".into(),
                title: "A區基礎鋼筋保護層不足（示範）".into(), severity: "major".into(),
                found_date: "2026-11-04".into(), due_date: "2026-11-11".into(),
                responsible: "示範營造股份有限公司".into(), status: "closed".into(),
                improvement: "調整墊塊並重新綁紮，複測保護層50mm（示範）".into(),
                recheck_date: "2026-11-08".into(), recheck_result: "pass".into(),
                closed_date: "2026-11-08".into(),
                history: vec![
                    DefectEvent{date:"2026-11-04".into(),action:"open".into(),note:"監造抽查開立".into()},
                    DefectEvent{date:"2026-11-06".into(),action:"open->improving".into(),note:"調整墊塊".into()},
                    DefectEvent{date:"2026-11-07".into(),action:"improving->recheck".into(),note:"申請複查".into()},
                    DefectEvent{date:"2026-11-08".into(),action:"recheck->closed".into(),note:"複查合格".into()},
                ]},
            Defect { id: "d2".into(), source_inspection: "i6".into(),
                title: "C區排水管坡度不足（示範）".into(), severity: "major".into(),
                found_date: "2026-11-18".into(), due_date: "2026-12-05".into(),
                responsible: "示範營造股份有限公司".into(), status: "improving".into(),
                improvement: "重新調整管底高程中（示範）".into(),
                recheck_date: String::new(), recheck_result: String::new(),
                closed_date: String::new(),
                history: vec![
                    DefectEvent{date:"2026-11-18".into(),action:"open".into(),note:"自主檢查不合格".into()},
                    DefectEvent{date:"2026-11-25".into(),action:"open->improving".into(),note:"重新調整管底高程".into()},
                ]},
            Defect { id: "d3".into(), source_inspection: "i8".into(),
                title: "D區模板支撐斜撐不足（示範）".into(), severity: "minor".into(),
                found_date: "2026-12-02".into(), due_date: "2026-12-20".into(),
                responsible: "示範營造股份有限公司".into(), status: "open".into(),
                improvement: String::new(), recheck_date: String::new(),
                recheck_result: String::new(), closed_date: String::new(),
                history: vec![
                    DefectEvent{date:"2026-12-02".into(),action:"open".into(),note:"查驗開立".into()},
                ]},
            Defect { id: "d4".into(), source_inspection: "i9".into(),
                title: "園區道路接縫不平順（示範）".into(), severity: "general".into(),
                found_date: "2026-12-10".into(), due_date: "2027-01-10".into(),
                responsible: "示範營造股份有限公司".into(), status: "recheck".into(),
                improvement: "接縫重新整平完成（示範）".into(),
                recheck_date: String::new(), recheck_result: String::new(),
                closed_date: String::new(),
                history: vec![
                    DefectEvent{date:"2026-12-10".into(),action:"open".into(),note:"監造抽查開立".into()},
                    DefectEvent{date:"2026-12-16".into(),action:"open->improving".into(),note:"重新整平".into()},
                    DefectEvent{date:"2026-12-22".into(),action:"improving->recheck".into(),note:"申請複查".into()},
                ]},
        ],
        documents: vec![
            DocumentRec{id:"doc1".into(),category:"plan".into(),title:"品質計畫書（示範）".into(),date:"2026-09-15".into(),version:"V2".into(),status:"approved".into(),reference:"QP-001".into(),note:String::new()},
            DocumentRec{id:"doc2".into(),category:"plan".into(),title:"監造計畫書（示範）".into(),date:"2026-09-20".into(),version:"V1".into(),status:"approved".into(),reference:"SP-001".into(),note:String::new()},
            DocumentRec{id:"doc3".into(),category:"test".into(),title:"混凝土試體抗壓報告（示範）".into(),date:"2026-12-03".into(),version:"".into(),status:"approved".into(),reference:"LAB-1128".into(),note:String::new()},
            DocumentRec{id:"doc4".into(),category:"inspection".into(),title:"鋼筋查驗紀錄彙整（示範）".into(),date:"2026-11-04".into(),version:"".into(),status:"submitted".into(),reference:"INS-R-01".into(),note:String::new()},
            DocumentRec{id:"doc5".into(),category:"photo".into(),title:"施工照片-基礎工程（示範）".into(),date:"2026-11-05".into(),version:"".into(),status:"submitted".into(),reference:"PH-011".into(),note:String::new()},
            DocumentRec{id:"doc6".into(),category:"meeting".into(),title:"品質檢討會議紀錄（示範）".into(),date:"2026-12-01".into(),version:"".into(),status:"approved".into(),reference:"MTG-03".into(),note:String::new()},
        ],
    }
}


// ---------------- flagship: roles, audit readiness, integrity ----------------
// Pain points addressed: cumbersome paperwork (derived register), records
// that may not match reality (SHA-256 fingerprint + fail-without-defect and
// hold-point findings), weak defect tracking (deadline risk buckets).
// A fingerprint detects change against a recorded value; without a trusted
// timestamp/signature it cannot prove authenticity (cannot_judge).

#[derive(Clone, Debug, Serialize)]
pub struct RoleInfo {
    pub tier: i64, pub level: String, pub actor_zh: String, pub actor_en: String,
    pub duties_zh: Vec<String>, pub duties_en: Vec<String>,
    pub forms_zh: Vec<String>, pub forms_en: Vec<String>,
}
pub fn roles() -> Vec<RoleInfo> {
    vec![
        RoleInfo { tier: 1, level: "self".into(),
            actor_zh: "施工團隊（承攬廠商）".into(), actor_en: "Contractor team".into(),
            duties_zh: vec!["品質計畫".into(),"自主檢查".into(),"材料試驗".into(),"不合格品管制與改善".into()],
            duties_en: vec!["Quality plan".into(),"Self-inspection".into(),"Material testing".into(),"Nonconformance control & improvement".into()],
            forms_zh: vec!["自主檢查表".into(),"試驗報告".into(),"施工照片".into()],
            forms_en: vec!["Self-inspection form".into(),"Test reports".into(),"Site photos".into()] },
        RoleInfo { tier: 2, level: "supervision".into(),
            actor_zh: "監造單位".into(), actor_en: "Supervision unit".into(),
            duties_zh: vec!["監造計畫".into(),"抽查驗".into(),"材料設備抽驗".into(),"缺失追蹤與複查".into()],
            duties_en: vec!["Supervision plan".into(),"Sampling inspections".into(),"Material/equipment sampling".into(),"Defect tracking & recheck".into()],
            forms_zh: vec!["監造抽查表".into(),"抽驗紀錄".into(),"缺失改善追蹤表".into()],
            forms_en: vec!["Supervision sampling form".into(),"Sampling records".into(),"Defect closure register".into()] },
        RoleInfo { tier: 3, level: "owner".into(),
            actor_zh: "主辦機關".into(), actor_en: "Owner agency".into(),
            duties_zh: vec!["查驗".into(),"工程查核".into(),"品質稽核".into()],
            duties_en: vec!["Verification".into(),"Project audit".into(),"Quality audit".into()],
            forms_zh: vec!["主辦查驗表".into(),"查核缺失紀錄".into()],
            forms_en: vec!["Owner verification form".into(),"Audit defect records".into()] },
    ]
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub code: String, pub severity: String, // critical|warning|cannot_judge
    pub message: String, pub message_en: String, pub ref_id: String,
}
fn finding(code: &str, sev: &str, zh: String, en: String, ref_id: &str) -> Finding {
    Finding { code: code.into(), severity: sev.into(), message: zh, message_en: en,
              ref_id: ref_id.into() }
}

pub fn state_fingerprint(s: &State) -> String {
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(s).unwrap_or_default();
    Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn audit_readiness(s: &State, today: i64) -> serde_json::Value {
    let mut findings: Vec<Finding> = Vec::new();
    let (mut n_self, mut n_sup, mut n_owner) = (0i64, 0i64, 0i64);
    for i in &s.inspections {
        match i.level.as_str() { "self" => n_self += 1, "supervision" => n_sup += 1,
                                 "owner" => n_owner += 1, _ => {} }
    }
    let mut missing_tiers: Vec<&str> = Vec::new();
    for (lvl, n, zh, en) in [("self", n_self, "第一級自主檢查", "Tier-1 self-inspection"),
                             ("supervision", n_sup, "第二級監造抽查", "Tier-2 supervision sampling"),
                             ("owner", n_owner, "第三級主辦查驗", "Tier-3 owner verification")] {
        if n == 0 { missing_tiers.push(lvl);
            findings.push(finding("missing_tier", "cannot_judge",
                format!("尚無{zh}紀錄，該層級無法判讀（cannot_judge，不代表合格）"),
                format!("No {en} records; that tier is cannot_judge, not a pass"), lvl)); }
    }
    // document completeness: required register categories
    let required = ["plan", "inspection", "test", "photo", "meeting"];
    let present: Vec<&str> = required.iter().cloned()
        .filter(|c| s.documents.iter().any(|d| &d.category == c)).collect();
    let missing_cats: Vec<&str> = required.iter().cloned()
        .filter(|c| !present.contains(c)).collect();
    for c in &missing_cats {
        findings.push(finding("missing_document_category", "warning",
            format!("文件清冊缺「{c}」類別，查核時文件完整性不足"),
            format!("Document register has no \"{c}\" category; audit file is incomplete"), c));
    }
    let doc_pct = present.len() as f64 * 100.0 / required.len() as f64;
    // defect deadline risk
    let (mut overdue, mut due_soon, mut no_due, mut open_major) = (0i64, 0i64, 0i64, 0i64);
    let mut closure_days: Vec<i64> = Vec::new();
    for d in &s.defects {
        if d.status != "closed" {
            if d.severity == "major" { open_major += 1;
                findings.push(finding("open_major_defect", "critical",
                    format!("重大缺失未結案：{}", d.title),
                    format!("Major defect still open: {}", d.title), &d.id)); }
            match parse_date(&d.due_date) {
                None => { no_due += 1;
                    findings.push(finding("defect_no_due_date", "cannot_judge",
                        format!("缺失未定改善期限，逾期與否無法判讀：{}", d.title),
                        format!("Defect has no due date; overdue status is cannot_judge: {}", d.title), &d.id)); }
                Some(due) if due < today => { overdue += 1;
                    findings.push(finding("defect_overdue", "critical",
                        format!("缺失逾期 {} 天未結案：{}", today - due, d.title),
                        format!("Defect {} days overdue: {}", today - due, d.title), &d.id)); }
                Some(due) if due - today <= 7 => { due_soon += 1;
                    findings.push(finding("defect_due_soon", "warning",
                        format!("缺失將於 {} 天內到期：{}", due - today, d.title),
                        format!("Defect due in {} days: {}", due - today, d.title), &d.id)); }
                _ => {}
            }
        } else if let (Some(f), Some(c)) = (parse_date(&d.found_date), parse_date(&d.closed_date)) {
            if c >= f { closure_days.push(c - f); }
        }
    }
    // record-consistency: failed forms/items with no linked defect; hold fails
    let linked: HashSet<&str> = s.defects.iter().map(|d| d.source_inspection.as_str()).collect();
    let (mut fail_no_defect, mut hold_fail, mut photo_missing_forms, mut drafts) = (0i64, 0i64, 0i64, 0i64);
    for i in &s.inspections {
        if i.status == "draft" { drafts += 1; }
        let has_fail = i.status == "fail" || i.results.iter().any(|r| r.result == "fail");
        if has_fail && !linked.contains(i.id.as_str()) { fail_no_defect += 1;
            findings.push(finding("fail_without_defect", "warning",
                format!("檢查表 {} 有不合格項目但未開立缺失追蹤", i.id),
                format!("Form {} has failed items but no linked defect", i.id), &i.id)); }
        let issues = check_inspection(i);
        if issues.iter().any(|x| x.code == "hold_not_passed") { hold_fail += 1;
            findings.push(finding("hold_point_not_passed", "critical",
                format!("檢查表 {} 檢驗停留點未通過，不得進入下一階段", i.id),
                format!("Form {} hold point not passed; do not proceed", i.id), &i.id)); }
        if issues.iter().any(|x| x.code == "photo_missing" || x.code == "no_photo") {
            photo_missing_forms += 1; }
    }
    let plans_total = s.plans.len() as i64;
    let plans_approved = s.plans.iter().filter(|p| p.status == "approved").count() as i64;
    if plans_total > 0 && plans_approved < plans_total {
        findings.push(finding("plans_not_approved", "warning",
            format!("品質/監造計畫僅 {plans_approved}/{plans_total} 章核定"),
            format!("Only {plans_approved}/{plans_total} plan chapters approved"), ""));
    }
    let empty = s.inspections.is_empty();
    let score: Option<f64> = if empty { None } else {
        let mut sc = 100.0f64;
        sc -= (overdue as f64 * 10.0).min(30.0);
        sc -= (open_major as f64 * 8.0).min(24.0);
        sc -= (no_due as f64 * 5.0).min(15.0);
        sc -= missing_cats.len() as f64 * 6.0;
        sc -= missing_tiers.len() as f64 * 10.0;
        sc -= (fail_no_defect as f64 * 8.0).min(16.0);
        sc -= (hold_fail as f64 * 10.0).min(20.0);
        if plans_total > 0 { sc -= (1.0 - plans_approved as f64 / plans_total as f64) * 15.0; }
        sc -= drafts as f64 / s.inspections.len() as f64 * 10.0;
        Some((sc.max(0.0) * 10.0).round() / 10.0)
    };
    let status = if empty { "cannot_judge" }
        else if findings.iter().any(|f| f.severity == "critical" || f.severity == "warning") {
            "attention" } else { "ready" };
    let avg_closure: Option<f64> = if closure_days.is_empty() { None } else {
        Some((closure_days.iter().sum::<i64>() as f64 / closure_days.len() as f64 * 10.0).round() / 10.0) };
    let open_total = s.defects.iter().filter(|d| d.status != "closed").count() as i64;
    json!({
        "status": status,
        "score_pct": score,
        "score_note_zh": "就緒分數為本平台彙整指標，非官方查核分數；無檢查紀錄時 cannot_judge，不給分",
        "score_note_en": "Readiness score is a platform indicator, not an official audit score; with no inspection records it is cannot_judge and unscored",
        "findings": findings,
        "tiers": {"self": n_self, "supervision": n_sup, "owner": n_owner,
                  "missing_tiers": missing_tiers},
        "documents": {"required_categories": required, "present_categories": present,
                      "missing_categories": missing_cats, "completeness_pct": doc_pct,
                      "total": s.documents.len()},
        "deadlines": {"overdue": overdue, "due_soon_7d": due_soon,
                      "no_due_date": no_due, "open_major": open_major, "open_total": open_total},
        "statistics": {"avg_closure_days": avg_closure,
                       "closure_sample": closure_days.len(),
                       "draft_inspections": drafts,
                       "fail_without_defect": fail_no_defect,
                       "hold_point_failures": hold_fail,
                       "photo_missing_forms": photo_missing_forms},
        "integrity": {"algorithm": "SHA-256",
                      "state_sha256": state_fingerprint(s),
                      "records": {"inspections": s.inspections.len(),
                                  "defects": s.defects.len(),
                                  "documents": s.documents.len()},
                      "note_zh": "指紋可比對紀錄是否被更動；無可信時間戳/電子簽章時，真實性 cannot_judge",
                      "note_en": "Fingerprint detects change vs a recorded value; without a trusted timestamp/signature, authenticity is cannot_judge"},
        "cannot_judge_note": "cannot_judge 不代表合格/安全；缺紀錄不臆測",
        "is_synthetic": s.project.is_synthetic,
    })
}

// ---------------- persistence (fixed filename, atomic write) ----------------

fn data_file() -> std::path::PathBuf {
    let dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "data".into());
    std::path::Path::new(&dir).join("state.json")
}
fn save_state(s: &State) -> Result<(), String> {
    validate(s)?;
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    if text.len() > MAX_BODY { return Err("state too large".into()); }
    let path = data_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}
fn load_state() -> Option<State> {
    let path = data_file();
    let meta = std::fs::metadata(&path).ok()?;
    if meta.len() as usize > MAX_BODY { return None; }
    let text = std::fs::read_to_string(&path).ok()?;
    let s: State = serde_json::from_str(&text).ok()?;
    validate(&s).ok()?;
    Some(s)
}

// ---------------- CSV export ----------------

fn csv_cell(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else { s.to_string() }
}
fn export_csv(s: &State, kind: &str) -> String {
    let mut out = String::from("\u{feff}"); // BOM for Excel zh-TW
    match kind {
        "summary" => {
            out.push_str("工項,自主檢查,監造抽查,主辦查驗,合格表,不合格表,草稿,項目合格,項目不合格,最近檢查,未結缺失\n");
            for w in summarize(s, today_days()).works {
                out.push_str(&format!("{},{},{},{},{},{},{},{},{},{},{}\n",
                    csv_cell(&w.work), w.self_count, w.supervision_count, w.owner_count,
                    w.pass_count, w.fail_count, w.draft_count, w.item_pass, w.item_fail,
                    w.last_date, w.open_defects));
            }
        }
        "defects" => {
            out.push_str("編號,缺失,等級,發現日,期限,責任單位,狀態,改善,複查日,複查結果,結案日\n");
            for d in &s.defects {
                out.push_str(&[d.id.clone(), d.title.clone(), d.severity.clone(),
                    d.found_date.clone(), d.due_date.clone(), d.responsible.clone(),
                    d.status.clone(), d.improvement.clone(), d.recheck_date.clone(),
                    d.recheck_result.clone(), d.closed_date.clone()]
                    .iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
                out.push('\n');
            }
        }
        "documents" => {
            out.push_str("編號,分類,文件名稱,日期,版次,狀態,文號/編號,備註\n");
            for d in &s.documents {
                out.push_str(&[d.id.clone(), d.category.clone(), d.title.clone(),
                    d.date.clone(), d.version.clone(), d.status.clone(),
                    d.reference.clone(), d.note.clone()]
                    .iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
                out.push('\n');
            }
        }
        _ => { // inspections register
            out.push_str("編號,工項,層級,日期,位置,檢查人員,判定,照片數,備註\n");
            for i in &s.inspections {
                let work = template_by_id(&i.template_id).map(|t| t.work).unwrap_or_default();
                out.push_str(&[i.id.clone(), work, i.level.clone(), i.date.clone(),
                    i.location.clone(), i.inspector.clone(), i.status.clone(),
                    i.photos.to_string(), i.note.clone()]
                    .iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
                out.push('\n');
            }
        }
    }
    out
}

// ---------------- PCCES plan generator (v1.2.0 main-system module) ----------------
mod pcces;
async fn api_pcces_catalog() -> impl IntoResponse { Json(pcces::catalog_json()) }
async fn api_pcces_example() -> impl IntoResponse {
    Json(json!({"format": "csv", "content": pcces::example_csv(),
        "note_zh": "合成示範 PCCES 工項，非正式預算書", "creator": "HHHuang", "license": "MIT"}))
}
async fn api_pcces_plan(Json(req): Json<pcces::PccesReq>) -> impl IntoResponse {
    match pcces::generate(&req) {
        Ok(v) => Json(v).into_response(),
        Err(m) => err(m).into_response(),
    }
}

// ---------------- API ----------------

fn err(msg: impl Into<String>) -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::BAD_REQUEST, Json(json!({"error": msg.into()})))
}

async fn api_templates() -> impl IntoResponse { Json(json!({"templates": templates()})) }
async fn api_example() -> impl IntoResponse {
    let s = example_state();
    Json(json!({"state": s, "summary": summarize(&s, today_days()),
               "readiness": audit_readiness(&s, today_days())}))
}
async fn api_get_state() -> impl IntoResponse {
    match load_state() {
        Some(s) => Json(json!({"state": s, "saved": true,
                               "summary": summarize(&s, today_days()),
                               "readiness": audit_readiness(&s, today_days())})),
        None => { let s = example_state();
                  Json(json!({"state": s, "saved": false,
                              "summary": summarize(&s, today_days()),
                              "readiness": audit_readiness(&s, today_days())})) }
    }
}
async fn api_put_state(Json(s): Json<State>) -> impl IntoResponse {
    match save_state(&s) {
        Ok(()) => Json(json!({"ok": true, "summary": summarize(&s, today_days())})).into_response(),
        Err(m) => err(m).into_response(),
    }
}

#[derive(Deserialize)]
struct AnalyzeReq {
    state: State,
    #[serde(default)] today: String,
}
async fn api_analyze(Json(req): Json<AnalyzeReq>) -> impl IntoResponse {
    if let Err(m) = validate(&req.state) { return err(m).into_response(); }
    let today = parse_date(&req.today).unwrap_or_else(today_days);
    let checks: BTreeMap<String, Vec<Issue>> = req.state.inspections.iter()
        .map(|i| (i.id.clone(), check_inspection(i))).collect();
    Json(json!({"summary": summarize(&req.state, today), "checks": checks,
                "readiness": audit_readiness(&req.state, today)})).into_response()
}

#[derive(Deserialize)]
struct TransitionReq {
    defect: Defect,
    to: String,
    #[serde(default)] note: String,
    date: String,
}
async fn api_transition(Json(req): Json<TransitionReq>) -> impl IntoResponse {
    match transition_defect(&req.defect, &req.to, &req.note, &req.date) {
        Ok(d) => Json(json!({"defect": d})).into_response(),
        Err(m) => err(m).into_response(),
    }
}

#[derive(Deserialize)]
struct ExportReq {
    kind: String,
    state: State,
}
async fn api_export(Json(req): Json<ExportReq>) -> impl IntoResponse {
    if let Err(m) = validate(&req.state) { return err(m).into_response(); }
    if !["summary", "inspections", "defects", "documents"].contains(&req.kind.as_str()) {
        return err(format!("unknown export kind: {}", req.kind)).into_response();
    }
    Json(json!({"content": export_csv(&req.state, &req.kind),
                "filename": format!("qc-{}.csv", req.kind)})).into_response()
}

async fn api_roles() -> impl IntoResponse {
    Json(json!({"roles": roles(),
        "note_zh": "三級品管角色分工；本平台不取代主辦機關查核、監造簽認或技師簽證",
        "note_en": "Three-tier QC roles; this platform does not replace agency audit, supervision sign-off, or licensed engineer certification",
        "creator": "HHHuang", "license": "MIT"}))
}
async fn api_readiness_get() -> impl IntoResponse {
    let (s, saved) = match load_state() { Some(s) => (s, true), None => (example_state(), false) };
    Json(json!({"saved": saved, "readiness": audit_readiness(&s, today_days())}))
}
async fn api_readiness_post(Json(req): Json<AnalyzeReq>) -> impl IntoResponse {
    if let Err(m) = validate(&req.state) { return err(m).into_response(); }
    let today = parse_date(&req.today).unwrap_or_else(today_days);
    Json(json!({"readiness": audit_readiness(&req.state, today)})).into_response()
}
async fn health() -> impl IntoResponse {
    Json(json!({"status": "ok", "service": "taiwan-qc-platform",
                "version": env!("CARGO_PKG_VERSION")}))
}



// ---- Batch C flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造",
        "pmtiles_note_en": "Not a GIS tile service; PMTiles not applicable, declared cannot_judge, never fabricated",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/templates", get(api_templates))
        .route("/api/example", get(api_example))
        .route("/api/state", get(api_get_state).put(api_put_state))
        .route("/api/analyze", post(api_analyze))
        .route("/api/defect/transition", post(api_transition))
        .route("/api/export", post(api_export))
        .route("/api/roles", get(api_roles))
        .route("/api/readiness", get(api_readiness_get).post(api_readiness_post))
        .route("/api/pcces/catalog", get(api_pcces_catalog))
        .route("/api/pcces/example", get(api_pcces_example))
        .route("/api/pcces/plan", post(api_pcces_plan))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        ;
    let port: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8912);
    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    println!("taiwan-qc-platform listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

// ---------------- tests ----------------

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> i64 { parse_date("2026-12-25").unwrap() }

    #[test]
    fn example_summary_register() {
        let s = example_state();
        assert!(s.project.is_synthetic);
        validate(&s).unwrap();
        let sum = summarize(&s, today());
        assert_eq!(sum.total_inspections, 10);
        assert_eq!(sum.by_level["self"], 6);
        assert_eq!(sum.by_level["supervision"], 3);
        assert_eq!(sum.by_level["owner"], 1);
        assert!((sum.completion_pct - 90.0).abs() < 1e-9);
        assert!((sum.item_pass_pct - 47.0 * 100.0 / 49.0).abs() < 1e-9);
        assert_eq!((sum.open_defects, sum.closed_defects, sum.overdue_defects), (3, 1, 2));
        assert_eq!(sum.defects_by_severity["major"], 1);
        assert_eq!(sum.trend.len(), 2);
        assert_eq!((sum.trend[0].month.as_str(), sum.trend[0].found, sum.trend[0].closed),
                   ("2026-11", 2, 1));
        assert_eq!((sum.trend[1].found, sum.trend[1].closed), (2, 0));
        assert!((sum.plans_approved_pct - 5.0 * 100.0 / 9.0).abs() < 1e-9);
        let rebar = sum.works.iter().find(|w| w.template_id == "rebar").unwrap();
        assert_eq!((rebar.self_count, rebar.supervision_count, rebar.owner_count), (1, 1, 0));
        assert_eq!((rebar.item_pass, rebar.item_fail, rebar.open_defects), (11, 1, 0));
        assert_eq!(rebar.last_date, "2026-11-04");
        let pipe = sum.works.iter().find(|w| w.template_id == "pipe").unwrap();
        assert_eq!((pipe.self_count, pipe.owner_count, pipe.fail_count, pipe.open_defects),
                   (1, 1, 1, 1));
    }

    #[test]
    fn summary_derives_from_detail() {
        // Adding one detail form must change the register with no manual edit.
        let mut s = example_state();
        let before = summarize(&s, today());
        s.inspections.push(ins("ix", "steel", "owner", "2026-12-24", "E區", "查驗", "pass", 2,
            vec![res("s1", "", "pass", true)]));
        let after = summarize(&s, today());
        assert_eq!(after.total_inspections, before.total_inspections + 1);
        assert_eq!(after.by_level["owner"], before.by_level["owner"] + 1);
        let steel = after.works.iter().find(|w| w.template_id == "steel").unwrap();
        assert_eq!(steel.owner_count, 1);
    }

    #[test]
    fn fill_check_rules() {
        let s = example_state();
        // i6: one failed item + one pending item
        let i6 = s.inspections.iter().find(|i| i.id == "i6").unwrap();
        let issues6 = check_inspection(i6);
        let codes: Vec<&str> = issues6.iter().map(|x| x.code.as_str()).collect();
        assert!(codes.contains(&"fail_item"), "{codes:?}");
        assert!(codes.contains(&"missing_required"), "{codes:?}");
        // i8 draft: three pending items, no photo complaint while draft
        let i8 = s.inspections.iter().find(|i| i.id == "i8").unwrap();
        let issues = check_inspection(i8);
        assert_eq!(issues.iter().filter(|x| x.code == "missing_required").count(), 3);
        assert!(!issues.iter().any(|x| x.code == "no_photo"));
        // out-of-range + photo reminder + hold point
        let bad = ins("bad", "concrete", "self", "2026-12-01", "X", "甲", "pass", 0, vec![
            res("c1", "", "fail", false), res("c2", "25", "pass", false),
            res("c3", "40", "pass", false), res("c4", "", "pass", false),
            res("c5", "", "pass", true), res("c6", "3", "pass", false)]);
        let codes: Vec<String> = check_inspection(&bad).iter().map(|x| x.code.clone()).collect();
        for want in ["fail_item", "hold_not_passed", "out_of_range", "missing_value",
                     "photo_missing", "no_photo"] {
            assert!(codes.iter().any(|c| c == want), "missing {want} in {codes:?}");
        }
        // clean form has no issues
        let i3 = s.inspections.iter().find(|i| i.id == "i3").unwrap();
        assert!(check_inspection(i3).is_empty(), "{:?}", check_inspection(i3));
    }

    #[test]
    fn defect_closure_loop() {
        let mut d = example_state().defects.into_iter().find(|d| d.id == "d3").unwrap();
        assert_eq!(d.status, "open");
        // cannot skip steps
        assert!(transition_defect(&d, "closed", "", "2026-12-26").is_err());
        assert!(transition_defect(&d, "recheck", "", "2026-12-26").is_err());
        // improvement text required
        assert!(transition_defect(&d, "improving", "", "2026-12-26").is_err());
        d = transition_defect(&d, "improving", "補強斜撐", "2026-12-26").unwrap();
        d = transition_defect(&d, "recheck", "申請複查", "2026-12-28").unwrap();
        // failed recheck reopens
        let reopened = transition_defect(&d, "open", "斜撐仍不足", "2026-12-29").unwrap();
        assert_eq!(reopened.status, "open");
        assert_eq!(reopened.recheck_result, "fail");
        // passing recheck closes with dates + history
        d = transition_defect(&d, "closed", "複查合格", "2026-12-29").unwrap();
        assert_eq!(d.status, "closed");
        assert_eq!(d.recheck_result, "pass");
        assert_eq!(d.closed_date, "2026-12-29");
        assert_eq!(d.history.len(), 4);
        // closed is terminal
        assert!(transition_defect(&d, "open", "", "2026-12-30").is_err());
    }

    #[test]
    fn validation_rejects_bad_input() {
        let mut s = example_state();
        s.inspections[0].template_id = "nope".into();
        assert!(validate(&s).is_err());
        let mut s2 = example_state();
        s2.defects[0].recheck_result = "fail".into(); // closed without pass
        assert!(validate(&s2).is_err());
        let mut s3 = example_state();
        s3.documents[0].reference = "../../etc/passwd".into();
        assert!(validate(&s3).is_err());
        let mut s4 = example_state();
        s4.inspections[1].id = s4.inspections[0].id.clone();
        assert!(validate(&s4).is_err());
        let mut s5 = example_state();
        s5.inspections[0].date = "2026-02-30".into();
        assert!(validate(&s5).is_err());
    }

    #[test]
    fn csv_exports() {
        let s = example_state();
        let sum = export_csv(&s, "summary");
        assert!(sum.contains("鋼筋工程,1,1,0"));
        assert!(export_csv(&s, "defects").contains("d1"));
        assert!(export_csv(&s, "documents").contains("QP-001"));
        assert!(export_csv(&s, "inspections").contains("i10"));
        assert_eq!(templates().len(), 8);
        for t in templates() {
            assert!(!t.items.is_empty());
            assert!(t.items.iter().all(|i| !i.name_en.is_empty() && !i.criteria_en.is_empty()));
        }
    }

    #[test]
    fn flagship_readiness_example() {
        let s = example_state();
        let r = audit_readiness(&s, parse_date("2026-12-25").unwrap());
        assert_eq!(r["status"], "attention"); // overdue + open major in demo data
        assert!(r["score_pct"].as_f64().unwrap() < 100.0);
        assert_eq!(r["tiers"]["self"], 6);
        assert_eq!(r["tiers"]["owner"], 1);
        assert_eq!(r["deadlines"]["overdue"], 2);
        assert_eq!(r["deadlines"]["open_major"], 1);
        assert_eq!(r["documents"]["completeness_pct"], 100.0);
        assert_eq!(r["statistics"]["avg_closure_days"], 4.0); // d1: 11-04 -> 11-08
        assert_eq!(r["integrity"]["state_sha256"].as_str().unwrap().len(), 64);
        let codes: Vec<&str> = r["findings"].as_array().unwrap().iter()
            .map(|f| f["code"].as_str().unwrap()).collect();
        assert!(codes.contains(&"defect_overdue"), "{codes:?}");
        assert!(codes.contains(&"plans_not_approved"), "{codes:?}");
    }

    #[test]
    fn flagship_readiness_empty_is_cannot_judge() {
        let r = audit_readiness(&State::default(), today());
        assert_eq!(r["status"], "cannot_judge");
        assert!(r["score_pct"].is_null());
        assert_eq!(r["tiers"]["missing_tiers"].as_array().unwrap().len(), 3);
        assert_eq!(r["documents"]["missing_categories"].as_array().unwrap().len(), 5);
        assert!(r["statistics"]["avg_closure_days"].is_null());
    }

    #[test]
    fn flagship_fingerprint_and_roles() {
        let mut s = example_state();
        let a = state_fingerprint(&s);
        assert_eq!(a, state_fingerprint(&example_state())); // deterministic
        s.defects[0].title.push_str("改");
        assert_ne!(a, state_fingerprint(&s)); // tamper-evident vs recorded value
        let rs = roles();
        assert_eq!(rs.len(), 3);
        assert_eq!((rs[0].level.as_str(), rs[1].level.as_str(), rs[2].level.as_str()),
                   ("self", "supervision", "owner"));
    }

    #[test]
    fn flagship_fail_without_defect_and_no_due() {
        let mut s = example_state();
        s.defects.retain(|d| d.source_inspection != "i6"); // unlink i6 failure
        s.defects[0].due_date = String::new();
        if s.defects[0].status == "closed" { s.defects[0].status = "open".into(); }
        let r = audit_readiness(&s, today());
        let codes: Vec<&str> = r["findings"].as_array().unwrap().iter()
            .map(|f| f["code"].as_str().unwrap()).collect();
        assert!(codes.contains(&"fail_without_defect"), "{codes:?}");
        assert!(codes.contains(&"defect_no_due_date"), "{codes:?}");
    }
}
