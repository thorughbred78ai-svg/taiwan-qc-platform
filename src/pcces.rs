// PCCES BOQ -> supervision / quality / construction plan draft generator.
//
// Main-system module (v1.3.0): parse a PCCES budget/BOQ export (CSV/TSV/XML),
// classify each pay item against a seed rule catalog, estimate inspection
// lots from quantities, and generate the three plan drafts plus inspection /
// sampling tables. The seed catalog is intentionally incomplete: exact
// specification chapters, standards and frequencies must be confirmed against
// the contract drawings/specification version. Unmatched items and unknown
// standards are `cannot_judge`, never silently treated as covered or safe.
// Specification chapters are tabled in three batches (42 chapters:
// batch1 03/31/32/33, batch2 05/07/08/09, batch2 22/23/26/34 -- see
// chapters()). Chapter rows carry check/test/frequency-basis structure;
// formal numeric standards remain cannot_judge until confirmed against
// the contract specification version, never fabricated.

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

pub const MAX_PCCES_ITEMS: usize = 5000;
pub const MAX_PCCES_CHARS: usize = 6_000_000;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct PccesProject {
    #[serde(default)] pub name: String,
    #[serde(default)] pub owner: String,
    #[serde(default)] pub supervisor: String,
    #[serde(default)] pub contractor: String,
    #[serde(default)] pub location: String,
    #[serde(default)] pub duration: String,
    /// Contract specification name/version; empty = cannot_judge.
    #[serde(default)] pub spec_version: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PccesReq {
    #[serde(default = "def_auto")] pub format: String, // auto|csv|tsv|xml
    pub content: String,
    #[serde(default)] pub project: PccesProject,
}
fn def_auto() -> String { "auto".into() }

#[derive(Clone, Debug, Default, Serialize)]
pub struct BoqItem {
    pub no: String,
    pub code: String,
    pub name: String,
    pub unit: String,
    pub qty: Option<f64>,
    pub unit_price: Option<f64>,
    pub amount: Option<f64>,
    pub note: String,
    pub category: String,
    pub category_en: String,
    pub division: String,
    pub spec_ref: String,
    /// matched | code_only | management | cannot_judge
    pub match_status: String,
    pub confidence: String, // high|medium|none
    pub estimated_lots: Option<u64>,
    pub lot_basis: String,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub id: &'static str,
    pub category: &'static str,
    pub category_en: &'static str,
    pub division: &'static str,
    pub keywords: &'static [&'static str],
    pub code_prefixes: &'static [&'static str],
    pub material: &'static [&'static str],
    pub construction: &'static [&'static str],
    pub standard: &'static str,
    pub frequency: &'static str,
    pub lot_size: Option<f64>,
    pub lot_unit: &'static str,
    pub hold_points: &'static [&'static str],
    pub records: &'static [&'static str],
    pub submittals: &'static [&'static str],
}

const STD: &str = "依契約圖說、施工規範核定值（種子目錄未載正式值，須逐章建表確認）";

pub fn catalog() -> Vec<Rule> {
    vec![
        Rule { id:"management", category:"間接／管理費用（非檢驗工項）", category_en:"Indirect / management (non-inspection)",
            division:"01", keywords:&["間接工程","品管費","品質管理，試驗","安全衛生","保險費","稅捐","營業稅","管理費","利潤","合計","總價"],
            code_prefixes:&[], material:&[], construction:&["核對計價依據與契約約定"], standard:STD,
            frequency:"依契約計價期程", lot_size:None, lot_unit:"", hold_points:&[],
            records:&["計價單"], submittals:&["契約計價文件"] },
        Rule { id:"manhole", category:"人孔／陰井／集水井", category_en:"Manholes / catch basins",
            division:"33", keywords:&["人孔","陰井","集水井","檢查井","污水井"],
            code_prefixes:&["334"], material:&["預鑄構件規格與合格證","鑄鐵蓋規格與載重等級"],
            construction:&["基礎高程與水平","井身垂直度與接縫","井蓋高程與路面齊平","通水與淤積檢查"],
            standard:STD, frequency:"每座全數自主檢查；監造抽查（種子建議）", lot_size:Some(10.0), lot_unit:"座",
            hold_points:&["基礎完成、井身組裝前"], records:&["自主檢查表","監造抽查紀錄","施工照片"],
            submittals:&["預鑄構件型錄與合格證","施工詳圖"] },
        Rule { id:"rebar", category:"鋼筋工程", category_en:"Reinforcement",
            division:"03", keywords:&["鋼筋","鋼線網","續接器"],
            code_prefixes:&["032"], material:&["鋼筋規格/號數與材證","拉力/彎曲試驗報告"],
            construction:&["主筋間距與號數","保護層厚度","搭接/續接長度","箍筋間距與彎鉤","綁紮牢固與墊塊"],
            standard:STD, frequency:"每區段澆置前全數自主檢查；材料依批抽驗（種子建議）",
            lot_size:Some(50.0), lot_unit:"t", hold_points:&["澆置前鋼筋查驗（停留點）"],
            records:&["鋼筋自主檢查表","監造抽查紀錄","試驗報告"], submittals:&["鋼筋材證","續接器試驗報告"] },
        Rule { id:"formwork", category:"模板工程", category_en:"Formwork",
            division:"03", keywords:&["模板","清水模"],
            code_prefixes:&["031"], material:&["模板材質與厚度","支撐系統規格"],
            construction:&["模板尺寸與位置","垂直度與平整度","支撐/斜撐穩固","接縫密合防漏漿","拆模齡期/強度"],
            standard:STD, frequency:"每區段澆置前全數自主檢查（種子建議）",
            lot_size:Some(500.0), lot_unit:"m2", hold_points:&["澆置前模板查驗（停留點）"],
            records:&["模板自主檢查表","監造抽查紀錄"], submittals:&["模板支撐計算/施工圖"] },
        Rule { id:"concrete", category:"混凝土工程", category_en:"Concrete",
            division:"03", keywords:&["混凝土","預拌","水泥砂漿","灌漿"],
            code_prefixes:&["033"], material:&["配比設計與核定","水泥/骨材/摻料合格證","坍度與溫度","試體取樣編號"],
            construction:&["澆置前查驗完成","澆置連續性與搗實","養護方式與期間","拆模後外觀缺陷"],
            standard:STD, frequency:"每次澆置自主檢查；試體依澆置量分批（種子估算）",
            lot_size:Some(100.0), lot_unit:"m3", hold_points:&["澆置前查驗（停留點）"],
            records:&["混凝土自主檢查表","試體試驗報告","澆置紀錄"], submittals:&["配比設計書","材料合格證"] },
        Rule { id:"steel", category:"鋼構工程", category_en:"Steel structures",
            division:"05", keywords:&["鋼構","鋼骨","鋼樑","鋼柱","高強度螺栓","焊接","鋼板"],
            code_prefixes:&["05"], material:&["構件規格與材證","螺栓/焊材合格證"],
            construction:&["吊裝垂直度","螺栓扭力與標記","焊道外觀與非破壞檢測","防蝕塗裝膜厚"],
            standard:STD, frequency:"每節吊裝/每批焊接自主檢查（種子建議）",
            lot_size:Some(50.0), lot_unit:"t", hold_points:&["吊裝前構件查驗"],
            records:&["鋼構自主檢查表","NDT報告","扭力紀錄"], submittals:&["製作圖","焊接程序書","材證"] },
        Rule { id:"waterproof", category:"防水工程", category_en:"Waterproofing",
            division:"07", keywords:&["防水","止水帶","填縫"],
            code_prefixes:&["07"], material:&["防水材規格與合格證","試驗報告"],
            construction:&["基面平整乾燥","搭接寬度","轉角補強","試水/蓄水結果"],
            standard:STD, frequency:"每區段施作前後自主檢查（種子建議）",
            lot_size:Some(500.0), lot_unit:"m2", hold_points:&["防水施作前基面查驗","覆蓋前試水"],
            records:&["防水自主檢查表","試水紀錄"], submittals:&["材料型錄與試驗報告","施工詳圖"] },
        Rule { id:"asphalt", category:"瀝青混凝土路面", category_en:"Asphalt pavement",
            division:"32", keywords:&["瀝青混凝土","瀝青","柏油","AC路面"],
            code_prefixes:&["321"], material:&["瀝青配比與核定","粒料試驗報告"],
            construction:&["鋪築溫度","鋪築厚度","壓實度與鑽心","平整度","接縫處理"],
            standard:STD, frequency:"每批/每日鋪築自主檢查；鑽心依面積分批（種子估算）",
            lot_size:Some(1000.0), lot_unit:"m2", hold_points:&["鋪築前基層查驗"],
            records:&["瀝青自主檢查表","壓實度/鑽心報告"], submittals:&["配比設計書","試驗報告"] },
        Rule { id:"pipe", category:"管線／下水道工程", category_en:"Pipelines / sewer",
            division:"33", keywords:&["管線","下水道","排水管","污水管","涵管","管涵","推進工法","明挖"],
            code_prefixes:&["33"], material:&["管材規格與合格證","接頭配件規格"],
            construction:&["管底高程與坡度","接頭密合與錯位","回填分層與保護層","通水/試水/CCTV（依契約）"],
            standard:STD, frequency:"每段管線自主檢查；試水依段落（種子估算）",
            lot_size:Some(100.0), lot_unit:"m", hold_points:&["回填前管線查驗（停留點）"],
            records:&["管線自主檢查表","試水紀錄","施工照片"], submittals:&["管材合格證","施工詳圖"] },
        Rule { id:"earthwork", category:"土方開挖與回填", category_en:"Earthwork & backfill",
            division:"31", keywords:&["土方","開挖","回填","夯實","壓實","整地","棄土","借土"],
            code_prefixes:&["31"], material:&["回填料來源與試驗","最佳含水量/最大乾密度"],
            construction:&["開挖高程與範圍","邊坡/擋土支撐","回填分層厚度","壓實度試驗","含水量控制"],
            standard:STD, frequency:"每層/每區段自主檢查；壓實度依體積分批（種子估算）",
            lot_size:Some(500.0), lot_unit:"m3", hold_points:&["基礎開挖完成查驗"],
            records:&["土方自主檢查表","壓實度報告"], submittals:&["土方計畫","試驗報告"] },
        Rule { id:"pavement", category:"鋪面／人行道工程", category_en:"Pavement / sidewalk",
            division:"32", keywords:&["鋪面","人行道","地磚","透水磚","緣石","混凝土路面","級配粒料","底層"],
            code_prefixes:&["32"], material:&["鋪面材料規格與合格證","級配粒料試驗"],
            construction:&["基層壓實與高程","鋪築厚度與平整度","接縫與坡度排水"],
            standard:STD, frequency:"每區段自主檢查（種子估算）",
            lot_size:Some(1000.0), lot_unit:"m2", hold_points:&["鋪築前基層查驗"],
            records:&["鋪面自主檢查表","試驗報告"], submittals:&["材料合格證"] },
        Rule { id:"landscape", category:"植栽綠化工程", category_en:"Landscape planting",
            division:"32", keywords:&["植栽","喬木","灌木","草皮","綠化","客土","植草","植生"],
            code_prefixes:&[], material:&["苗木規格/樹徑/樹高","客土品質"],
            construction:&["植穴尺寸與排水","種植深度與支撐","澆水與養護"],
            standard:STD, frequency:"每批進場查驗；種植區段自主檢查（種子建議）",
            lot_size:Some(100.0), lot_unit:"株", hold_points:&["苗木進場查驗"],
            records:&["植栽自主檢查表","進場查驗紀錄"], submittals:&["苗木清單與照片"] },
        Rule { id:"electrical", category:"電氣工程", category_en:"Electrical",
            division:"26", keywords:&["電氣","配電","照明","電纜","開關箱","接地","避雷"],
            code_prefixes:&["26","16"], material:&["設備規格與合格證","電纜/開關試驗報告"],
            construction:&["配管配線與標示","接地電阻量測","絕緣電阻量測","送電功能測試"],
            standard:STD, frequency:"每系統/每迴路自主檢查（種子建議）",
            lot_size:None, lot_unit:"", hold_points:&["送電前查驗"],
            records:&["電氣自主檢查表","量測紀錄"], submittals:&["設備型錄","單線圖"] },
        Rule { id:"plumbing", category:"給排水衛生工程", category_en:"Plumbing",
            division:"22", keywords:&["給水","排水設備","衛生設備","泵浦","水箱"],
            code_prefixes:&["22"], material:&["管材/設備規格與合格證"],
            construction:&["配管坡度與支撐","試壓/試水","設備功能測試"],
            standard:STD, frequency:"每系統自主檢查（種子建議）",
            lot_size:None, lot_unit:"", hold_points:&["隱蔽前試壓查驗"],
            records:&["給排水自主檢查表","試壓紀錄"], submittals:&["設備型錄"] },
        Rule { id:"hvac", category:"空調通風工程", category_en:"HVAC",
            division:"23", keywords:&["空調","通風","風管","冰水主機"],
            code_prefixes:&["23","15"], material:&["設備規格與合格證"],
            construction:&["風管安裝與漏風","設備試運轉","風量/溫度量測"],
            standard:STD, frequency:"每系統自主檢查（種子建議）",
            lot_size:None, lot_unit:"", hold_points:&["隱蔽前風管查驗"],
            records:&["空調自主檢查表","試運轉紀錄"], submittals:&["設備型錄","計算書"] },
        Rule { id:"openings", category:"門窗／玻璃工程", category_en:"Doors / windows / glazing",
            division:"08", keywords:&["鋁門","鋁窗","門窗","防火門","玻璃","百葉"],
            code_prefixes:&["08"], material:&["門窗規格/型錄與合格證","玻璃規格與合格證","五金配件規格"],
            construction:&["框體固定與垂直水平","開啟/關閉功能","填縫防水","玻璃安裝與保護"],
            standard:STD, frequency:"每樘/每區段自主檢查（種子建議）",
            lot_size:Some(50.0), lot_unit:"樘", hold_points:&["框體安裝完成、填縫前查驗"],
            records:&["門窗自主檢查表","進場查驗紀錄"], submittals:&["門窗型錄與施工詳圖","玻璃合格證"] },
        Rule { id:"finishes", category:"裝修工程", category_en:"Finishes",
            division:"09", keywords:&["磁磚","油漆","塗裝","天花","隔間","粉刷","地坪","砌紅磚","砌磚","圬工"],
            code_prefixes:&["09"], material:&["材料規格與合格證","色樣核定"],
            construction:&["基面處理","平整度/垂直度","接縫與收邊","外觀缺陷"],
            standard:STD, frequency:"每區段自主檢查（種子估算）",
            lot_size:Some(500.0), lot_unit:"m2", hold_points:&["大面積施作前樣板查驗"],
            records:&["裝修自主檢查表"], submittals:&["材料型錄與色樣"] },
        Rule { id:"traffic", category:"交通維持／標誌標線", category_en:"Traffic maintenance / signs",
            division:"34", keywords:&["交通維持","標誌","標線","號誌","護欄","反光"],
            code_prefixes:&["34"], material:&["標誌/標線材料規格","反光性能試驗"],
            construction:&["設置位置與尺寸","夜間可視性","交維設施完整性"],
            standard:STD, frequency:"每日巡查交維；標線每區段（種子建議）",
            lot_size:Some(1000.0), lot_unit:"m", hold_points:&["交維佈設完成查驗"],
            records:&["交維巡查紀錄","標線自主檢查表"], submittals:&["交通維持計畫"] },
        Rule { id:"survey", category:"測量放樣", category_en:"Survey & layout",
            division:"01", keywords:&["測量","放樣","控制點","水準點"],
            code_prefixes:&[], material:&["儀器校正證明"],
            construction:&["控制點複測","放樣位置與高程複核"],
            standard:STD, frequency:"每區段放樣後複核（種子建議）",
            lot_size:None, lot_unit:"", hold_points:&["重要結構放樣複核"],
            records:&["測量紀錄"], submittals:&["測量計畫","儀器校正證明"] },
        Rule { id:"sitework", category:"基地／既有設施工程", category_en:"Site / existing conditions",
            division:"02", keywords:&["鋼管樁","鑽掘樁","基樁","打樁","集水槽","排水口","水泥處理土壤","透水管","地工織物","擋土牆"],
            code_prefixes:&["02"], material:&["材料/構件規格與合格證","試驗報告"],
            construction:&["位置高程與尺寸","施工完整性","鄰近設施保護","排水通暢"],
            standard:STD, frequency:"每區段/每支自主檢查；試驗依契約（種子建議）",
            lot_size:None, lot_unit:"", hold_points:&["重要基礎/樁基施作前查驗"],
            records:&["自主檢查表","試驗報告","施工照片"], submittals:&["施工計畫/詳圖","材料合格證"] },
        Rule { id:"temporary", category:"假設工程／安全防護", category_en:"Temporary works / safety",
            division:"01", keywords:&["假設","施工圍籬","圍籬","鷹架","施工架","支撐架","安全網","擋土支撐","臨時擋土","擋土樁","鋼板樁","鋼軌樁","工程告示牌","施工護欄"],
            code_prefixes:&["015","022","023"], material:&["構件規格與合格證"],
            construction:&["組搭穩固與斜撐","防護設施完整性","定期巡檢"],
            standard:STD, frequency:"組搭完成及定期巡檢（種子建議）",
            lot_size:None, lot_unit:"", hold_points:&["使用前查驗"],
            records:&["假設工程檢查表","巡檢紀錄"], submittals:&["施工圖/計算書"] },
    ]
}

// ---- Specification chapter tables, batches 1-3 (hh-spec chapter tabling) ----
// Structure per chapter: material checks, construction checks, test
// methods, frequency basis, hold point. Formal numeric standards are NOT
// embedded: they depend on the contract specification version, so every
// row reports standard_status=cannot_judge until Frank/engineer confirms
// the adopted version and values. Chapter codes follow the public-works
// outline-specification division numbering used by PCCES codes.
#[derive(Clone, Debug)]
pub struct Chapter {
    pub batch: u8,
    pub division: &'static str,
    pub chapter: &'static str,
    pub title: &'static str,
    pub rule_id: &'static str,
    pub material: &'static [&'static str],
    pub construction: &'static [&'static str],
    pub tests: &'static [&'static str],
    pub frequency_basis: &'static str,
    pub hold_point: &'static str,
}
#[allow(clippy::too_many_arguments)]
fn ch(batch:u8,division:&'static str,chapter:&'static str,title:&'static str,rule_id:&'static str,
      material:&'static [&'static str],construction:&'static [&'static str],tests:&'static [&'static str],
      frequency_basis:&'static str,hold_point:&'static str)->Chapter{
    Chapter{batch,division,chapter,title,rule_id,material,construction,tests,frequency_basis,hold_point}
}
pub fn chapters() -> Vec<Chapter> { vec![
 // Batch 1: 03 / 31 / 32 / 33
 ch(1,"03","03110","模板工程","formwork",&["模板材質厚度","支撐規格"],&["尺寸位置","垂直平整","支撐斜撐","接縫密合","拆模時機"],&["目視量測","支撐查驗"],"每區段澆置前全數","澆置前查驗"),
 ch(1,"03","03210","鋼筋工程","rebar",&["規格號數材證","續接器合格證"],&["間距號數","保護層","搭接續接","箍筋彎鉤","墊塊綁紮"],&["拉力試驗","彎曲試驗","續接試驗"],"材料依批；澆置前全數","澆置前查驗"),
 ch(1,"03","03310","混凝土工程","concrete",&["配比核定","水泥骨材摻料合格證"],&["澆置連續搗實","養護","拆模外觀"],&["坍度","溫度","試體抗壓"],"每次澆置；試體依澆置量分批","澆置前查驗"),
 ch(1,"03","03390","混凝土養護與修補","concrete",&["養護材規格","修補材合格證"],&["養護期間方式","缺陷修補程序"],&["外觀檢查","強度確認"],"每區段澆置後","拆模後查驗"),
 ch(1,"31","31110","整地工程","earthwork",&["回填料來源"],&["高程範圍","排水坡度"],&["高程量測"],"每區段","整地完成查驗"),
 ch(1,"31","31210","土方開挖","earthwork",&["擋土支撐規格"],&["開挖高程","邊坡支撐","地下水處理"],&["高程量測","支撐巡檢"],"每區段/每日","基礎開挖完成查驗"),
 ch(1,"31","31220","回填與夯實","earthwork",&["回填料試驗","最佳含水量最大乾密度"],&["分層厚度","含水量控制"],&["壓實度試驗","含水量試驗"],"壓實度依體積分批","回填前查驗"),
 ch(1,"32","32120","瀝青混凝土路面","asphalt",&["配比核定","粒料試驗"],&["鋪築溫度厚度","接縫","平整度"],&["壓實度鑽心","厚度量測"],"每批/每日；鑽心依面積分批","鋪築前基層查驗"),
 ch(1,"32","32130","級配粒料底層","pavement",&["級配粒料試驗"],&["鋪築厚度","高程坡度"],&["壓實度","級配分析"],"每區段分批","鋪面施作前查驗"),
 ch(1,"32","32140","混凝土鋪面與人行道","pavement",&["鋪面材料合格證"],&["厚度平整","接縫排水"],&["試體抗壓","平整度量測"],"每區段","鋪築前基層查驗"),
 ch(1,"32","32910","植栽工程","landscape",&["苗木規格","客土品質"],&["植穴排水","種植深度支撐","養護澆水"],&["進場查驗","存活巡查"],"每批進場；種植區段","苗木進場查驗"),
 ch(1,"33","33110","給水管線","pipe",&["管材合格證","接頭配件"],&["管底高程坡度","接頭密合","回填保護"],&["試壓","通水"],"每段管線","回填前查驗"),
 ch(1,"33","33310","污水下水道","pipe",&["管材合格證"],&["坡度高程","接頭錯位","回填分層"],&["試水","CCTV（依契約）"],"每段管線","回填前查驗"),
 ch(1,"33","33410","雨水下水道與人孔","manhole",&["預鑄構件合格證","鑄鐵蓋載重等級"],&["基礎高程","井身垂直接縫","井蓋齊平"],&["通水檢查"],"每座全數","井身組裝前查驗"),
 // Batch 2: 05 / 07 / 08 / 09
 ch(2,"05","05120","結構鋼構","steel",&["構件材證","螺栓焊材合格證"],&["吊裝垂直","螺栓扭力標記","焊道外觀"],&["非破壞檢測","扭力查驗"],"每節吊裝/每批焊接","吊裝前構件查驗"),
 ch(2,"05","05210","鋼承板與鋼格柵","steel",&["鋼承板規格材證"],&["鋪設固定","搭接支承"],&["目視量測"],"每區段","混凝土澆置前查驗"),
 ch(2,"05","05500","金屬製品與欄杆","steel",&["金屬材規格","防蝕塗裝規格"],&["固定牢固","垂直水平","塗裝膜厚"],&["膜厚量測"],"每區段","安裝完成查驗"),
 ch(2,"07","07110","防水工程","waterproof",&["防水材合格證試驗報告"],&["基面平整乾燥","搭接寬度","轉角補強"],&["試水蓄水"],"每區段施作前後","覆蓋前試水"),
 ch(2,"07","07210","保溫隔熱","waterproof",&["保溫材規格合格證"],&["鋪設密合","接縫處理"],&["厚度量測"],"每區段","覆蓋前查驗"),
 ch(2,"07","07610","金屬屋面與泛水","waterproof",&["金屬板規格","泛水收邊詳圖"],&["搭接固定","泛水密合"],&["淋水試驗（依契約）"],"每區段","屋面完成查驗"),
 ch(2,"08","08110","門工程","openings",&["門規格型錄","五金規格"],&["框體固定","開啟功能","填縫防水"],&["功能測試"],"每樘/每區段","填縫前查驗"),
 ch(2,"08","08510","窗工程","openings",&["窗規格型錄","氣密水密試驗報告（依契約）"],&["框體垂直水平","開啟功能","填縫防水"],&["功能測試","淋水（依契約）"],"每樘/每區段","填縫前查驗"),
 ch(2,"08","08810","玻璃工程","openings",&["玻璃規格合格證"],&["安裝固定","保護措施"],&["外觀檢查"],"每區段","安裝完成查驗"),
 ch(2,"09","09210","粉刷工程","finishes",&["砂漿材料合格證"],&["基面處理","平整垂直","養護"],&["平整度量測"],"每區段","大面積施作前樣板"),
 ch(2,"09","09310","磁磚工程","finishes",&["磁磚規格合格證","色樣核定"],&["鋪貼平整","接縫收邊","空鼓檢查"],&["敲擊檢查"],"每區段","大面積施作前樣板"),
 ch(2,"09","09510","天花工程","finishes",&["天花材規格合格證"],&["吊筋骨架","平整接縫","設備開口配合"],&["目視量測"],"每區段","封板前查驗"),
 ch(2,"09","09610","地坪工程","finishes",&["地坪材規格合格證"],&["基面平整","鋪設接縫"],&["平整度量測"],"每區段","施作前基面查驗"),
 ch(2,"09","09910","油漆塗裝","finishes",&["塗料規格合格證","色樣核定"],&["基面處理","塗布道數","外觀缺陷"],&["膜厚（依契約）"],"每區段","大面積施作前樣板"),
 // Batch 3: 22 / 23 / 26 / 34
 ch(3,"22","22110","給水設備","plumbing",&["管材設備合格證"],&["配管支撐","坡度"],&["試壓","通水功能"],"每系統","隱蔽前試壓"),
 ch(3,"22","22130","排水衛生設備","plumbing",&["管材設備合格證"],&["坡度支撐","存水彎通氣"],&["試水","通水功能"],"每系統","隱蔽前試水"),
 ch(3,"22","22310","熱水與泵浦設備","plumbing",&["設備規格合格證"],&["安裝固定","配管連接"],&["試運轉","功能測試"],"每系統/每台","試運轉查驗"),
 ch(3,"23","23010","空調設備","hvac",&["設備規格合格證","計算書"],&["安裝固定","配管配電配合"],&["試運轉","溫度量測"],"每系統/每台","試運轉查驗"),
 ch(3,"23","23310","風管工程","hvac",&["風管材規格"],&["安裝支撐","接縫密合","保溫"],&["漏風試驗（依契約）","風量量測"],"每系統","隱蔽前查驗"),
 ch(3,"23","23510","冰水與冷卻系統","hvac",&["主機規格合格證"],&["配管保溫","控制連動"],&["試運轉","效能紀錄"],"每系統","試運轉查驗"),
 ch(3,"26","26010","電氣配管配線","electrical",&["電纜管材合格證"],&["配管配線標示","彎曲固定"],&["絕緣電阻量測"],"每迴路","隱蔽前查驗"),
 ch(3,"26","26210","配電設備","electrical",&["開關箱設備合格證","單線圖"],&["安裝固定","接線標示"],&["絕緣量測","功能測試"],"每台/每系統","送電前查驗"),
 ch(3,"26","26510","照明設備","electrical",&["燈具規格合格證"],&["安裝位置","迴路控制"],&["照度量測（依契約）","功能測試"],"每區段/每迴路","送電功能查驗"),
 ch(3,"26","26610","接地與避雷","electrical",&["接地材規格"],&["接地極埋設","導體連接"],&["接地電阻量測"],"每系統","回填/送電前查驗"),
 ch(3,"34","34010","交通維持","traffic",&["交維設施規格","交維計畫核定"],&["佈設完整","夜間可視","巡查維護"],&["每日巡查"],"每日巡查","佈設完成查驗"),
 ch(3,"34","34410","交通標誌","traffic",&["標誌材料規格","反光性能試驗"],&["設置位置尺寸","固定牢固"],&["反光量測（依契約）"],"每面/每區段","設置完成查驗"),
 ch(3,"34","34420","交通標線","traffic",&["標線材料規格"],&["線形寬度","厚度","夜間可視"],&["厚度反光量測（依契約）"],"每區段","劃設完成查驗"),
 ch(3,"34","34710","護欄與防護設施","traffic",&["護欄規格合格證"],&["設置位置","固定連接","端部處理"],&["目視量測"],"每區段","設置完成查驗"),
]}
pub fn chapter_json(c:&Chapter)->serde_json::Value{ json!({
 "batch":c.batch,"division":c.division,"chapter":c.chapter,"title":c.title,"rule_id":c.rule_id,
 "material_checks":c.material,"construction_checks":c.construction,"test_methods":c.tests,
 "frequency_basis":c.frequency_basis,"hold_point":c.hold_point,
 "standard":STD,"standard_status":"cannot_judge",
 "standard_note_zh":"正式數值標準/頻率須依契約採用之施工規範版本逐章核定，未核定前 cannot_judge，不代表免檢或合格"})}

fn classify(item: &mut BoqItem) {
    let rules = catalog();
    let name = item.name.clone();
    // Longest keyword wins (e.g. 瀝青混凝土 asphalt beats 混凝土 concrete).
    let mut best_kw: Option<&Rule> = None;
    let mut best_kw_len = 0;
    for r in &rules {
        for k in r.keywords {
            if name.contains(k) && k.chars().count() > best_kw_len {
                best_kw = Some(r); best_kw_len = k.chars().count();
            }
        }
    }
    if let Some(r) = best_kw {
        apply_rule(item, r, if r.id == "management" { "management" } else { "matched" }, "high");
        return;
    }
    let code: String = item.code.chars().filter(|c| c.is_ascii_digit()).collect();
    // Longest code-prefix match wins (e.g. 032 rebar before 03 concrete).
    let mut best: Option<&Rule> = None;
    let mut best_len = 0;
    for r in &rules {
        for p in r.code_prefixes {
            if code.starts_with(p) && p.len() > best_len { best = Some(r); best_len = p.len(); }
        }
    }
    if let Some(r) = best {
        apply_rule(item, r, "code_only", "medium");
        return;
    }
    item.category = "未對照（cannot_judge）".into();
    item.category_en = "Unmatched (cannot_judge)".into();
    item.division = String::new();
    item.spec_ref = "cannot_judge：種子目錄無對應規則，須人工對照契約施工規範章節".into();
    item.match_status = "cannot_judge".into();
    item.confidence = "none".into();
    item.lot_basis = "cannot_judge".into();
}

fn apply_rule(item: &mut BoqItem, r: &Rule, status: &str, confidence: &str) {
    item.category = r.category.into();
    item.category_en = r.category_en.into();
    item.division = r.division.into();
    item.spec_ref = format!("綱要規範第{}篇相關章（種子對照，正式章節/版本待逐章建表確認）", r.division);
    item.match_status = status.into();
    item.confidence = confidence.into();
    match (r.lot_size, item.qty) {
        (Some(size), Some(qty)) if qty > 0.0 && unit_matches(&item.unit, r.lot_unit) => {
            item.estimated_lots = Some(((qty / size).ceil() as u64).max(1));
            item.lot_basis = format!("種子估算：每{} {}一批（非正式規範頻率）", trim_num(size), r.lot_unit);
        }
        (Some(size), _) => {
            item.estimated_lots = None;
            item.lot_basis = format!("cannot_judge：數量/單位與種子分批基準（每{} {}）不一致", trim_num(size), r.lot_unit);
        }
        _ => {
            item.estimated_lots = None;
            item.lot_basis = "依系統/區段/期程，數量分批 cannot_judge".into();
        }
    }
}

fn unit_matches(unit: &str, lot_unit: &str) -> bool {
    let u = unit.trim().to_lowercase().replace('²', "2").replace('³', "3");
    let aliases: &[&str] = match lot_unit {
        "m2" => &["m2", "㎡", "平方公尺"],
        "m3" => &["m3", "㎥", "立方公尺"],
        "m" => &["m", "公尺", "米"],
        "t" => &["t", "噸", "ton"],
        "座" => &["座", "處"],
        "株" => &["株", "棵"],
        "樘" => &["樘", "扇", "組"],
        _ => &[lot_unit],
    };
    aliases.iter().any(|a| u == *a)
}

fn trim_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 { format!("{}", v.round() as i64) } else { format!("{v}") }
}
fn fmt_qty(v: Option<f64>) -> String {
    match v { Some(q) => trim_num((q * 1000.0).round() / 1000.0), None => "cannot_judge".into() }
}

// ---------------- parsing ----------------

fn parse_num(s: &str) -> Option<f64> {
    let t: String = s.trim().replace(',', "").replace('，', "").chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    if t.is_empty() || t == "-" || t == "." { None } else { t.parse().ok() }
}

fn split_delimited(content: &str, delim: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = content.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') { cell.push('"'); chars.next(); }
                else { quoted = false; }
            } else { cell.push(c); }
        } else if c == '"' && cell.trim().is_empty() {
            quoted = true; cell.clear();
        } else if c == delim {
            row.push(cell.trim().to_string()); cell = String::new();
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') { chars.next(); }
            row.push(cell.trim().to_string()); cell = String::new();
            if row.iter().any(|x| !x.is_empty()) { rows.push(row); }
            row = Vec::new();
        } else { cell.push(c); }
    }
    row.push(cell.trim().to_string());
    if row.iter().any(|x| !x.is_empty()) { rows.push(row); }
    rows
}

fn header_field(h: &str) -> Option<&'static str> {
    let t = h.trim().to_lowercase().replace([' ', '_'], "");
    Some(match t.as_str() {
        "項次" | "序號" | "no" | "seq" | "itemno" => "no",
        "pcces編碼" | "編碼" | "代碼" | "code" | "pccescode" | "itemcode" => "code",
        "項目及說明" | "項目" | "工項" | "名稱" | "name" | "description" | "item" => "name",
        "單位" | "unit" => "unit",
        "數量" | "契約數量" | "qty" | "quantity" => "qty",
        "單價" | "unitprice" | "price" => "unit_price",
        "複價" | "金額" | "amount" | "total" => "amount",
        "備註" | "說明" | "note" | "remark" => "note",
        _ => return None,
    })
}

pub fn parse_delimited(content: &str, format: &str) -> Result<Vec<BoqItem>, String> {
    let first = content.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let delim = if format == "tsv" || first.contains('\t') { '\t' }
        else if first.matches(';').count() > first.matches(',').count() { ';' } else { ',' };
    let rows = split_delimited(content, delim);
    if rows.is_empty() { return Err("PCCES 內容為空 / empty PCCES content".into()); }
    let header: Vec<Option<&'static str>> = rows[0].iter().map(|h| header_field(h)).collect();
    let has_header = header.iter().filter(|h| h.is_some()).count() >= 2;
    let default_order = ["no", "name", "unit", "qty", "unit_price", "amount", "note"];
    let mut items = Vec::new();
    for row in rows.iter().skip(if has_header { 1 } else { 0 }) {
        let mut item = BoqItem::default();
        for (i, cell) in row.iter().enumerate() {
            let field = if has_header { header.get(i).copied().flatten() }
                        else { default_order.get(i).copied() };
            match field {
                Some("no") => item.no = cell.clone(),
                Some("code") => item.code = cell.clone(),
                Some("name") => item.name = cell.clone(),
                Some("unit") => item.unit = cell.clone(),
                Some("qty") => item.qty = parse_num(cell),
                Some("unit_price") => item.unit_price = parse_num(cell),
                Some("amount") => item.amount = parse_num(cell),
                Some("note") => item.note = cell.clone(),
                _ => {}
            }
        }
        // PCCES code sometimes hides in the note column.
        if item.code.is_empty() {
            let digits: String = item.note.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 6 { item.code = digits; }
        }
        if item.name.trim().is_empty() { continue; }
        items.push(item);
        if items.len() > MAX_PCCES_ITEMS {
            return Err(format!("工項超過上限 {MAX_PCCES_ITEMS} / too many items"));
        }
    }
    if items.is_empty() { return Err("未解析到工項（需含項目及說明欄）/ no BOQ items parsed".into()); }
    Ok(items)
}

fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"")
     .replace("&apos;", "'").replace("&amp;", "&").trim().to_string()
}

fn xml_field(block: &str, lower: &str, aliases: &[&str]) -> String {
    for a in aliases {
        // child element <a>value</a>
        let open = format!("<{}", a.to_lowercase());
        if let Some(pos) = lower.find(&open) {
            if let Some(gt) = lower[pos..].find('>') {
                let start = pos + gt + 1;
                if let Some(end) = lower[start..].find("</") {
                    let v = xml_unescape(&block[start..start + end]);
                    if !v.is_empty() { return v; }
                }
            }
        }
        // attribute a="value"
        let attr = format!("{}=\"", a.to_lowercase());
        if let Some(pos) = lower.find(&attr) {
            let start = pos + attr.len();
            if let Some(end) = lower[start..].find('"') {
                let v = xml_unescape(&block[start..start + end]);
                if !v.is_empty() { return v; }
            }
        }
    }
    String::new()
}

pub fn parse_xml(content: &str) -> Result<Vec<BoqItem>, String> {
    let lower_all = content.to_lowercase();
    if lower_all.contains("<!doctype") || lower_all.contains("<!entity") {
        return Err("XML 含 DOCTYPE/ENTITY，已拒絕（XXE 防護）/ DOCTYPE/ENTITY rejected".into());
    }
    let tags = ["payitem", "boqitem", "item", "detail", "row", "工項", "明細"];
    let mut blocks: Vec<String> = Vec::new();
    // Real PCCES ETenderSheet XML nests leaf PayItems inside mainItem
    // PayItems. A naive first-close scan would merge a main item with its
    // first leaf and drop that leaf, so scan with a stack and keep only
    // leaf PayItems (itemKind != mainItem/subtotal). Validated against the
    // official PCC templates (see docs/PCCES-DEMO-CASE.md).
    if lower_all.contains("<payitem") {
        let mut stack: Vec<(usize, bool)> = Vec::new(); // (start, has_child)
        let mut from = 0;
        while from < lower_all.len() {
            let next_open = lower_all[from..].find("<payitem").map(|p| from + p);
            let next_close = lower_all[from..].find("</payitem>").map(|p| from + p);
            match (next_open, next_close) {
                (Some(o), c) if c.map_or(true, |c| o < c) => {
                    if let Some(gt) = lower_all[o..].find(">") {
                        let tag_end = o + gt + 1;
                        if lower_all[o..tag_end].ends_with("/>") {
                            blocks.push(content[o..tag_end].to_string());
                        } else {
                            if let Some(top) = stack.last_mut() { top.1 = true; }
                            stack.push((o, false));
                        }
                        from = tag_end;
                    } else { break; }
                }
                (_, Some(c)) => {
                    let end = c + "</payitem>".len();
                    if let Some((start, has_child)) = stack.pop() {
                        if !has_child {
                            let block = &content[start..end];
                            let bl = block.to_lowercase();
                            if !bl.contains("itemkind=\"mainitem\"")
                                && !bl.contains("itemkind=\"subtotal\"") {
                                blocks.push(block.to_string());
                            }
                        }
                    }
                    from = end;
                }
                _ => break,
            }
        }
    }
    for tag in tags {
        if tag == "payitem" && !blocks.is_empty() { break; }
        let open = format!("<{tag}");
        let close = format!("</{tag}>");
        let mut from = 0;
        while let Some(pos) = lower_all[from..].find(&open) {
            let start = from + pos;
            // self-closing <tag .../>
            if let Some(gt) = lower_all[start..].find('>') {
                let tag_end = start + gt + 1;
                if lower_all[start..tag_end].ends_with("/>") {
                    blocks.push(content[start..tag_end].to_string());
                    from = tag_end;
                    continue;
                }
                if let Some(end) = lower_all[tag_end..].find(&close) {
                    let block_end = tag_end + end + close.len();
                    blocks.push(content[start..block_end].to_string());
                    from = block_end;
                    continue;
                }
            }
            break;
        }
        if !blocks.is_empty() { break; }
    }
    if blocks.is_empty() {
        return Err("XML 中未找到工項節點（PayItem/Item/Detail/工項等）/ no item nodes in XML".into());
    }
    let mut items = Vec::new();
    for block in &blocks {
        let lower = block.to_lowercase();
        let name = xml_field(block, &lower, &["name", "description", "項目及說明", "項目", "工項名稱", "名稱"]);
        if name.is_empty() { continue; }
        items.push(BoqItem {
            no: xml_field(block, &lower, &["no", "seq", "itemno", "項次", "序號"]),
            code: xml_field(block, &lower, &["refitemcode", "code", "pccescode", "itemcode", "編碼", "pcces編碼"]).trim().to_string(),
            name,
            unit: xml_field(block, &lower, &["unit", "單位"]),
            qty: parse_num(&xml_field(block, &lower, &["qty", "quantity", "數量", "契約數量"])),
            unit_price: parse_num(&xml_field(block, &lower, &["unitprice", "price", "單價"])),
            amount: parse_num(&xml_field(block, &lower, &["amount", "total", "複價", "金額"])),
            note: xml_field(block, &lower, &["note", "remark", "備註"]),
            ..Default::default()
        });
        if items.len() > MAX_PCCES_ITEMS {
            return Err(format!("工項超過上限 {MAX_PCCES_ITEMS} / too many items"));
        }
    }
    if items.is_empty() { return Err("XML 工項缺少名稱欄 / XML items missing name".into()); }
    Ok(items)
}

pub fn parse_pcces(req: &PccesReq) -> Result<Vec<BoqItem>, String> {
    if req.content.chars().count() > MAX_PCCES_CHARS {
        return Err("PCCES 內容過大 / PCCES content too large".into());
    }
    let trimmed = req.content.trim_start_matches('\u{feff}').trim_start();
    let is_xml = req.format == "xml" || (req.format == "auto" && trimmed.starts_with('<'));
    let mut items = if is_xml { parse_xml(&req.content)? }
                    else { parse_delimited(&req.content, &req.format)? };
    for item in &mut items { classify(item); }
    Ok(items)
}

// ---------------- plan generation ----------------

#[derive(Default)]
struct CatAgg {
    rule_id: String,
    category: String,
    spec_ref: String,
    item_count: usize,
    lots: u64,
    lots_unknown: usize,
    items: Vec<String>,
}

fn aggregate(items: &[BoqItem]) -> Vec<CatAgg> {
    let rules = catalog();
    let mut map: BTreeMap<String, CatAgg> = BTreeMap::new();
    for item in items {
        if item.match_status == "cannot_judge" || item.match_status == "management" { continue; }
        let rule = rules.iter().find(|r| r.category == item.category);
        let key = item.category.clone();
        let agg = map.entry(key).or_insert_with(|| CatAgg {
            rule_id: rule.map(|r| r.id.to_string()).unwrap_or_default(),
            category: item.category.clone(),
            spec_ref: item.spec_ref.clone(),
            ..Default::default()
        });
        agg.item_count += 1;
        match item.estimated_lots {
            Some(l) => agg.lots += l,
            None => agg.lots_unknown += 1,
        }
        agg.items.push(format!("{} {}（{} {}）", item.no, item.name, fmt_qty(item.qty), item.unit));
    }
    map.into_values().collect()
}

fn rule_of<'a>(rules: &'a [Rule], agg: &CatAgg) -> Option<&'a Rule> {
    rules.iter().find(|r| r.id == agg.rule_id)
}

fn lots_text(agg: &CatAgg) -> String {
    if agg.lots > 0 && agg.lots_unknown == 0 { format!("約{}批（種子估算）", agg.lots) }
    else if agg.lots > 0 { format!("約{}批＋{}工項 cannot_judge", agg.lots, agg.lots_unknown) }
    else { "cannot_judge".into() }
}

fn md_cell(s: &str) -> String { s.replace('|', "／").replace('\n', " ") }
fn csv_cell(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

fn project_lines(p: &PccesProject) -> String {
    let v = |s: &str| if s.trim().is_empty() { "（待填）".to_string() } else { s.to_string() };
    format!("- 工程名稱：{}\n- 主辦機關：{}\n- 監造單位：{}\n- 承攬廠商：{}\n- 工程地點：{}\n- 工期：{}\n- 契約施工規範版本：{}\n",
        v(&p.name), v(&p.owner), v(&p.supervisor), v(&p.contractor), v(&p.location), v(&p.duration),
        if p.spec_version.trim().is_empty() { "cannot_judge（未提供，正式標準/頻率須依契約版本確認）".into() } else { p.spec_version.clone() })
}

const DRAFT_NOTE: &str = "> 草稿：由 PCCES 工項自動對照種子目錄產生。正式標準、頻率與章節須依契約圖說、施工規範版本逐項核定；未對照工項為 cannot_judge，不代表不需檢查。本草稿不取代監造簽認、主辦查核或技師簽證。\n";

fn unmatched_lines(items: &[BoqItem]) -> String {
    let un: Vec<&BoqItem> = items.iter().filter(|i| i.match_status == "cannot_judge").collect();
    if un.is_empty() { return "（無；全部工項已對照種子目錄，仍須人工複核）\n".into(); }
    let mut s = String::new();
    for i in un {
        s.push_str(&format!("- {} {}（{} {}，編碼{}）：cannot_judge，須人工對照規範章節後補列檢查/抽查表\n",
            i.no, i.name, fmt_qty(i.qty), i.unit, if i.code.is_empty() { "無" } else { &i.code }));
    }
    s
}

pub fn generate(req: &PccesReq) -> Result<serde_json::Value, String> {
    let items = parse_pcces(req)?;
    let rules = catalog();
    let aggs = aggregate(&items);
    let matched = items.iter().filter(|i| i.match_status == "matched").count();
    let code_only = items.iter().filter(|i| i.match_status == "code_only").count();
    let management = items.iter().filter(|i| i.match_status == "management").count();
    let unmatched = items.iter().filter(|i| i.match_status == "cannot_judge").count();

    // --- tables (structured) ---
    let mut quality_rows = Vec::new();
    let mut material_rows = Vec::new();
    let mut self_rows = Vec::new();
    let mut supervision_rows = Vec::new();
    let mut owner_rows = Vec::new();
    let mut hold_rows = Vec::new();
    let mut submittal_rows = Vec::new();
    for agg in &aggs {
        let Some(r) = rule_of(&rules, agg) else { continue };
        for m in r.material {
            quality_rows.push(json!({"category": agg.category, "spec_ref": agg.spec_ref,
                "item": format!("材料：{m}"), "standard": r.standard, "frequency": r.frequency,
                "estimated_lots": lots_text(agg), "tier": "一級自主／二級抽驗",
                "record": r.records.join("、")}));
            material_rows.push(json!({"category": agg.category, "item": m,
                "standard": r.standard, "frequency": r.frequency, "estimated_lots": lots_text(agg)}));
        }
        for c in r.construction {
            quality_rows.push(json!({"category": agg.category, "spec_ref": agg.spec_ref,
                "item": format!("施工：{c}"), "standard": r.standard, "frequency": r.frequency,
                "estimated_lots": lots_text(agg), "tier": "一級自主／二級抽查",
                "record": r.records.join("、")}));
            self_rows.push(json!({"category": agg.category, "item": c,
                "standard": r.standard, "frequency": r.frequency, "estimated_lots": lots_text(agg)}));
            supervision_rows.push(json!({"category": agg.category, "item": c,
                "standard": r.standard, "frequency": format!("抽查：{}", r.frequency),
                "estimated_lots": lots_text(agg), "record": "施工品質抽查紀錄表"}));
        }
        owner_rows.push(json!({"category": agg.category,
            "item": "查驗停留點執行、抽查紀錄完整性與缺失改善追蹤",
            "standard": "依核定監造/品質計畫", "frequency": "依查核計畫（cannot_judge：未提供查核期程）"}));
        for h in r.hold_points {
            hold_rows.push(json!({"category": agg.category, "hold_point": h,
                "notify": "提前通知監造（天數依核定計畫）", "gate": "未查驗通過不得進入下一階段"}));
        }
        for s in r.submittals {
            submittal_rows.push(json!({"category": agg.category, "document": s,
                "timing": "施作/進場前送審核定"}));
        }
    }

    // --- specification chapter rows (batches 1-3) for matched categories ---
    let matched_rule_ids: std::collections::BTreeSet<&str> =
        aggs.iter().map(|a| a.rule_id.as_str()).collect();
    let chapter_rows: Vec<serde_json::Value> = chapters().iter()
        .filter(|c| matched_rule_ids.contains(c.rule_id))
        .map(|c| { let mut v = chapter_json(c);
            v["category"] = json!(aggs.iter().find(|a| a.rule_id==c.rule_id).map(|a| a.category.clone()).unwrap_or_default());
            v["item"] = json!(format!("{} {}", c.chapter, c.title));
            v["frequency"] = json!(c.frequency_basis);
            v["record"] = json!("自主檢查表/監造抽查紀錄/試驗報告");
            v }).collect();
    let batches_matched: Vec<u8> = { let mut b: Vec<u8> = chapter_rows.iter()
        .filter_map(|r| r["batch"].as_u64().map(|x| x as u8)).collect();
        b.sort_unstable(); b.dedup(); b };

    // --- markdown drafts ---
    let proj = project_lines(&req.project);
    let un = unmatched_lines(&items);
    let mut quality_md = format!("# 品質計畫書（草稿）\n\n{DRAFT_NOTE}\n## 一、工程概要\n{proj}\n## 二、品管組織\n（待填：品管人員、專任工程人員、自主檢查分工）\n\n## 三、品質管理標準表\n| 工項類別 | 規範對照 | 管理項目 | 管理標準 | 檢查頻率 | 估計批數 | 紀錄 |\n|---|---|---|---|---|---|---|\n");
    for row in &quality_rows {
        quality_md.push_str(&format!("| {} | {} | {} | {} | {} | {} | {} |\n",
            md_cell(row["category"].as_str().unwrap_or("")), md_cell(row["spec_ref"].as_str().unwrap_or("")),
            md_cell(row["item"].as_str().unwrap_or("")), md_cell(row["standard"].as_str().unwrap_or("")),
            md_cell(row["frequency"].as_str().unwrap_or("")), md_cell(row["estimated_lots"].as_str().unwrap_or("")),
            md_cell(row["record"].as_str().unwrap_or(""))));
    }
    quality_md.push_str("\n## 三之一、綱要規範逐章建表（第1-3批對照）\n| 批 | 章節 | 章名 | 材料檢查 | 施工檢查 | 試驗方法 | 頻率基準 | 停留點 | 標準狀態 |\n|---|---|---|---|---|---|---|---|---|\n");
    for row in &chapter_rows {
        let join = |k:&str| row[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("、")).unwrap_or_default();
        quality_md.push_str(&format!("| {} | {} | {} | {} | {} | {} | {} | {} | cannot_judge（待契約版本核定） |\n",
            row["batch"], md_cell(row["chapter"].as_str().unwrap_or("")), md_cell(row["title"].as_str().unwrap_or("")),
            md_cell(&join("material_checks")), md_cell(&join("construction_checks")), md_cell(&join("test_methods")),
            md_cell(row["frequency_basis"].as_str().unwrap_or("")), md_cell(row["hold_point"].as_str().unwrap_or(""))));
    }
    if chapter_rows.is_empty() { quality_md.push_str("| - | cannot_judge | 無對照章節 | - | - | - | - | - | cannot_judge |\n"); }
    quality_md.push_str("\n## 四、材料及施工檢驗程序\n（材料進場查驗→取樣送驗→判定→不合格管制，依上表頻率執行）\n\n## 五、自主檢查表\n（依工項類別分表，檢查項目同上表「施工」列）\n\n## 六、不合格品管制與矯正預防\n（不合格標示隔離、開立缺失、改善複查閉環）\n\n## 七、內部品質稽核\n（待填：稽核期程與稽核人員）\n\n## 八、文件紀錄管理\n（檢查表、試驗報告、照片、缺失紀錄建檔）\n\n## 附錄：未對照工項（cannot_judge）\n");
    quality_md.push_str(&un);

    let mut supervision_md = format!("# 監造計畫書（草稿）\n\n{DRAFT_NOTE}\n## 一、工程概要\n{proj}\n## 二、監造組織與分工\n（待填：監造主任、現場監造人員、專長分工）\n\n## 三、計畫書審查\n（施工計畫、品質計畫、分項計畫審查程序與時限）\n\n## 四、材料設備抽驗表\n| 工項類別 | 抽驗項目 | 標準 | 頻率 | 估計批數 |\n|---|---|---|---|---|\n");
    for row in &material_rows {
        supervision_md.push_str(&format!("| {} | {} | {} | {} | {} |\n",
            md_cell(row["category"].as_str().unwrap_or("")), md_cell(row["item"].as_str().unwrap_or("")),
            md_cell(row["standard"].as_str().unwrap_or("")), md_cell(row["frequency"].as_str().unwrap_or("")),
            md_cell(row["estimated_lots"].as_str().unwrap_or(""))));
    }
    supervision_md.push_str("\n## 五、施工抽查表\n| 工項類別 | 抽查項目 | 標準 | 頻率 | 估計批數 | 紀錄 |\n|---|---|---|---|---|---|\n");
    for row in &supervision_rows {
        supervision_md.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n",
            md_cell(row["category"].as_str().unwrap_or("")), md_cell(row["item"].as_str().unwrap_or("")),
            md_cell(row["standard"].as_str().unwrap_or("")), md_cell(row["frequency"].as_str().unwrap_or("")),
            md_cell(row["estimated_lots"].as_str().unwrap_or("")), md_cell(row["record"].as_str().unwrap_or(""))));
    }
    supervision_md.push_str("\n## 六、檢驗停留點\n| 工項類別 | 停留點 | 通知 | 管制 |\n|---|---|---|---|\n");
    for row in &hold_rows {
        supervision_md.push_str(&format!("| {} | {} | {} | {} |\n",
            md_cell(row["category"].as_str().unwrap_or("")), md_cell(row["hold_point"].as_str().unwrap_or("")),
            md_cell(row["notify"].as_str().unwrap_or("")), md_cell(row["gate"].as_str().unwrap_or(""))));
    }
    supervision_md.push_str("\n## 七、不合格與缺失追蹤\n（開立缺失、限期改善、複查結案；逾期升級通報主辦）\n\n## 八、文件紀錄管理\n（監造報表、抽查紀錄、試驗報告審查建檔）\n\n## 附錄：未對照工項（cannot_judge）\n");
    supervision_md.push_str(&un);

    let mut construction_md = format!("# 施工計畫書（草稿）\n\n{DRAFT_NOTE}\n## 一、工程概要\n{proj}\n## 二、施工組織、人力與機具\n（待填：工地主任、施工人員、主要機具清單）\n\n## 三、分項施工要領\n");
    for agg in &aggs {
        let Some(r) = rule_of(&rules, agg) else { continue };
        construction_md.push_str(&format!("\n### {}（{}工項，{}）\n- 對應工項：{}\n- 施工要點：{}\n- 檢查標準：{}\n- 自主檢查頻率：{}（{}）\n- 停留點：{}\n- 送審文件：{}\n",
            agg.category, agg.item_count, agg.spec_ref, agg.items.join("；"),
            r.construction.join("、"), r.standard, r.frequency, lots_text(agg),
            if r.hold_points.is_empty() { "無（依核定計畫）".into() } else { r.hold_points.join("、") },
            r.submittals.join("、")));
    }
    construction_md.push_str("\n## 四、施工進度與分區分段\n（待填：預定進度表、里程碑、分區順序；PCCES數量僅供分批估算）\n\n## 五、材料送審與進場查驗\n（依品質計畫材料表，進場前送審核定）\n\n## 六、安全衛生、交通維持與環境保護\n（待填：依契約與法規；交維工項另見分項要領）\n\n## 七、緊急應變\n（待填：通報流程、搶修機具材料）\n\n## 附錄：未對照工項（cannot_judge）\n");
    construction_md.push_str(&un);

    // --- CSV of all tables ---
    let mut csv = String::from("\u{feff}表別,工項類別,項目,標準,頻率,估計批數,紀錄\n");
    let mut push_csv = |kind: &str, rows: &[serde_json::Value]| {
        for row in rows {
            csv.push_str(&[kind, row["category"].as_str().unwrap_or(""),
                row["item"].as_str().unwrap_or(row["hold_point"].as_str().unwrap_or(row["document"].as_str().unwrap_or(""))),
                row["standard"].as_str().unwrap_or(""), row["frequency"].as_str().unwrap_or(""),
                row["estimated_lots"].as_str().unwrap_or(""), row["record"].as_str().unwrap_or("")]
                .iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
            csv.push('\n');
        }
    };
    push_csv("品質管理標準", &quality_rows);
    push_csv("材料抽驗", &material_rows);
    push_csv("自主檢查", &self_rows);
    push_csv("監造抽查", &supervision_rows);
    push_csv("主辦查驗", &owner_rows);
    push_csv("停留點", &hold_rows);
    push_csv("送審文件", &submittal_rows);
    push_csv("綱要規範逐章建表", &chapter_rows);

    Ok(json!({
        "schema": "tw-pcces-plan/1",
        "status": if unmatched > 0 { "attention" } else { "draft" },
        "summary": {"total_items": items.len(), "matched": matched, "code_only": code_only,
            "management": management, "unmatched_cannot_judge": unmatched,
            "categories": aggs.len(), "spec_chapters_matched": chapter_rows.len(), "spec_batches_matched": batches_matched,
            "coverage_note_zh": "種子目錄對照率僅供草稿完整度參考，不代表規範符合度",
            "spec_version": if req.project.spec_version.trim().is_empty() { "cannot_judge" } else { req.project.spec_version.as_str() }},
        "items": items,
        "tables": {"quality_standards": quality_rows, "material_inspection": material_rows,
            "self_inspection": self_rows, "supervision_sampling": supervision_rows,
            "owner_audit": owner_rows, "hold_points": hold_rows, "submittals": submittal_rows, "spec_chapters": chapter_rows},
        "documents": {"quality_plan_md": quality_md, "supervision_plan_md": supervision_md,
            "construction_plan_md": construction_md, "tables_csv": csv},
        "limits_zh": "草稿：正式標準/頻率/章節須依契約施工規範逐章核定；未對照=cannot_judge，不代表不需檢查；不取代監造簽認/主辦查核/技師簽證；勿貼個資/機密",
        "limits_en": "Draft only: formal standards/frequencies/chapters must be confirmed against the contract specification; unmatched = cannot_judge, not exempt; does not replace supervision sign-off, agency audit or engineer certification",
        "creator": "HHHuang", "license": "MIT"
    }))
}

pub fn catalog_json() -> serde_json::Value {
    let rules: Vec<_> = catalog().iter().map(|r| json!({
        "id": r.id, "category": r.category, "category_en": r.category_en, "division": r.division,
        "keywords": r.keywords, "code_prefixes": r.code_prefixes,
        "material": r.material, "construction": r.construction,
        "standard": r.standard, "frequency": r.frequency,
        "lot_size": r.lot_size, "lot_unit": r.lot_unit,
        "hold_points": r.hold_points, "records": r.records, "submittals": r.submittals,
    })).collect();
    let chs: Vec<_> = chapters().iter().map(chapter_json).collect();
    let batch_counts = |b:u8| chapters().iter().filter(|c| c.batch==b).count();
    json!({"schema": "tw-pcces-catalog/2", "rules": rules, "chapters": chs,
        "batches": [{"batch":1,"divisions":"03/31/32/33","chapters":batch_counts(1)},
                    {"batch":2,"divisions":"05/07/08/09","chapters":batch_counts(2)},
                    {"batch":3,"divisions":"22/23/26/34","chapters":batch_counts(3)}],
        "roadmap_zh": "綱要規範逐章建表第1-3批已建（03/31/32/33、05/07/08/09、22/23/26/34）；正式數值標準/頻率須依契約規範版本核定後才移除 cannot_judge；後續批次01/04/06/10-14/21/27/28/35/40未建表=cannot_judge",
        "note_zh": "種子目錄：標準/頻率為待核定草稿，未建表章節 cannot_judge",
        "creator": "HHHuang", "license": "MIT"})
}

pub fn example_csv() -> &'static str {
    "項次,PCCES編碼,項目及說明,單位,數量,單價,複價,備註\n\
1,0231100002,土方開挖,m3,1250.5,285.5,357018,\n\
2,0311000001,模板組立,m2,860,620,533200,\n\
3,0321000001,鋼筋 SD420,t,42.5,28500,1211250,\n\
4,0331000001,預拌混凝土 280kgf/cm2,m3,420.75,3650,1535738,\n\
5,3341000001,污水管線埋設,m,680,4200,2856000,\n\
6,3342000001,預鑄人孔,座,18,85000,1530000,\n\
7,3212000001,瀝青混凝土鋪築,m2,3200,780,2496000,\n\
8,0711000001,防水塗佈,m2,540,450,243000,\n\
9,3291000001,喬木植栽,株,120,6500,780000,\n\
10,2651000001,照明設備,式,1,450000,450000,\n\
11,,特殊景觀造景工程,式,1,900000,900000,合成示範未對照工項\n\
12,,間接工程費,式,1,873648,873648,\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(content: &str) -> PccesReq {
        PccesReq { format: "auto".into(), content: content.into(),
            project: PccesProject { name: "合成示範工程".into(), ..Default::default() } }
    }

    #[test]
    fn example_plan_generation() {
        let v = generate(&req(example_csv())).unwrap();
        assert_eq!(v["summary"]["total_items"], 12);
        assert_eq!(v["summary"]["unmatched_cannot_judge"], 1);
        assert_eq!(v["summary"]["management"], 1);
        assert_eq!(v["summary"]["spec_version"], "cannot_judge");
        let items = v["items"].as_array().unwrap();
        let concrete = items.iter().find(|i| i["name"].as_str().unwrap().contains("混凝土")).unwrap();
        assert_eq!(concrete["category"], "混凝土工程");
        assert_eq!(concrete["estimated_lots"], 5); // ceil(420.75/100)
        let rebar = items.iter().find(|i| i["name"].as_str().unwrap().contains("鋼筋")).unwrap();
        assert_eq!(rebar["category"], "鋼筋工程"); // keyword beats 03 concrete
        assert!(!v["tables"]["quality_standards"].as_array().unwrap().is_empty());
        assert!(!v["tables"]["supervision_sampling"].as_array().unwrap().is_empty());
        assert!(!v["tables"]["hold_points"].as_array().unwrap().is_empty());
        for doc in ["quality_plan_md", "supervision_plan_md", "construction_plan_md"] {
            let md = v["documents"][doc].as_str().unwrap();
            assert!(md.contains("草稿"), "{doc}");
            assert!(md.contains("cannot_judge"), "{doc}");
            assert!(md.contains("特殊景觀造景工程"), "{doc} unmatched listed");
        }
        assert!(v["documents"]["tables_csv"].as_str().unwrap().contains("監造抽查"));
    }

    #[test]
    fn xml_and_code_only_and_xxe() {
        let xml = r#"<?xml version="1.0"?><BOQ><PayItem><No>1</No><Code>0331000001</Code><Name>結構體工程</Name><Unit>m3</Unit><Quantity>250</Quantity></PayItem><PayItem no="2" name="未知工項" unit="式" qty="1"/></BOQ>"#;
        let v = generate(&req(xml)).unwrap();
        assert_eq!(v["summary"]["total_items"], 2);
        assert_eq!(v["summary"]["code_only"], 1); // 033 -> concrete by code
        assert_eq!(v["summary"]["unmatched_cannot_judge"], 1);
        let xxe = r#"<!DOCTYPE x [<!ENTITY e "boom">]><BOQ><PayItem><Name>x</Name></PayItem></BOQ>"#;
        assert!(generate(&req(xxe)).is_err());
    }

    #[test]
    fn unit_mismatch_lots_cannot_judge() {
        let csv = "項次,項目及說明,單位,數量\n1,預拌混凝土,式,1\n";
        let v = generate(&req(csv)).unwrap();
        let item = &v["items"][0];
        assert_eq!(item["category"], "混凝土工程");
        assert!(item["estimated_lots"].is_null());
        assert!(item["lot_basis"].as_str().unwrap().contains("cannot_judge"));
    }

    #[test]
    fn spec_chapters_three_batches() {
        let chs = chapters();
        assert_eq!(chs.len(), 42);
        for b in 1..=3u8 { assert!(chs.iter().filter(|c| c.batch==b).count() >= 14, "batch {b}"); }
        let rule_ids: std::collections::BTreeSet<&str> = catalog().iter().map(|r| r.id).collect();
        for c in &chs {
            assert!(rule_ids.contains(c.rule_id), "{}", c.chapter);
            assert!(!c.material.is_empty() && !c.construction.is_empty() && !c.tests.is_empty());
            assert_eq!(chapter_json(c)["standard_status"], "cannot_judge");
        }
        let v = generate(&req(example_csv())).unwrap();
        assert!(v["summary"]["spec_chapters_matched"].as_u64().unwrap() >= 10);
        assert_eq!(v["summary"]["spec_batches_matched"], json!([1,2,3]));
        let asphalt = v["items"].as_array().unwrap().iter()
            .find(|i| i["name"].as_str().unwrap().contains("瀝青")).unwrap();
        assert_eq!(asphalt["category"], "瀝青混凝土路面");
        assert!(v["documents"]["quality_plan_md"].as_str().unwrap().contains("綱要規範逐章建表"));
        assert!(v["documents"]["tables_csv"].as_str().unwrap().contains("綱要規範逐章建表"));
        let c = catalog_json();
        assert_eq!(c["chapters"].as_array().unwrap().len(), 42);
    }


    #[test]
    fn etender_nested_leaf_payitems_only() {
        // Synthetic ETenderSheet-shaped sample (structure mirrors the
        // official PCC template; values are invented, not copied).
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ETenderSheet xmlns="http://pcstd.pcc.gov.tw/2003/eTender" documentType="budget">
<DetailList>
<PayItem itemKey="1" itemNo="一" refItemCode="                    " itemKind="mainItem">
<Description language="zh-TW">假設工程</Description><Description language="en"></Description>
<Unit language="zh-TW"></Unit><Quantity>1</Quantity><Price>0</Price>
<PayItem itemKey="2" itemNo="1" refItemCode="0225526021" itemKind="analysis">
<Description language="zh-TW">臨時擋土樁設施，鋼軌樁</Description><Description language="en"></Description>
<Unit language="zh-TW">M</Unit><Quantity>120</Quantity><Price>0</Price><Amount>0</Amount><Remark></Remark>
</PayItem>
<PayItem itemKey="3" itemNo="2" refItemCode="0331025003" itemKind="general">
<Description language="zh-TW">預拌混凝土</Description><Description language="en"></Description>
<Unit language="zh-TW">M3</Unit><Quantity>250</Quantity><Price>0</Price><Amount>0</Amount><Remark></Remark>
</PayItem>
</PayItem>
<PayItem itemKey="4" itemNo="二" refItemCode="" itemKind="subtotal">
<Description language="zh-TW">小計</Description><Unit language="zh-TW"></Unit><Quantity>1</Quantity>
</PayItem>
</DetailList></ETenderSheet>"#;
        let v = generate(&req(xml)).unwrap();
        assert_eq!(v["summary"]["total_items"], 2);
        let items = v["items"].as_array().unwrap();
        assert_eq!(items[0]["code"], "0225526021");
        assert_eq!(items[0]["category"], "假設工程／安全防護");
        assert_eq!(items[1]["category"], "混凝土工程");
        assert_eq!(items[1]["estimated_lots"], 3);
    }

    #[test]
    fn catalog_seed_honesty() {
        let c = catalog_json();
        assert!(c["rules"].as_array().unwrap().len() >= 15);
        assert!(c["note_zh"].as_str().unwrap().contains("cannot_judge"));
        assert!(generate(&req("")).is_err());
        assert!(generate(&req("項次,項目及說明\n1,\n")).is_err());
    }
}
