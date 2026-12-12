//! A yang line is a set bit, with 初爻 in bit 0 and 上爻 in bit 5.
use super::{Args, Arguments, datetime, ganzhi};
use tyme4rs::tyme::solar::SolarTime;

pub const TRIGRAM: [&str; 8] = ["坤", "震", "坎", "兑", "艮", "离", "巽", "乾"];
pub const ELEMENT: [usize; 8] = [2, 0, 4, 3, 2, 1, 0, 3];
pub const DIRECTION: [&str; 8] = ["西南", "东", "北", "西", "东北", "南", "东南", "西北"];
pub const EARLY: [usize; 8] = [7, 3, 5, 1, 6, 2, 4, 0];
pub const LINE: [&str; 6] = ["初", "二", "三", "四", "五", "上"];

// Rows are upper trigrams, columns are lower trigrams.
#[rustfmt::skip]
const NAMES:[[&str;8];8]=[
    ["坤为地","地雷复","地水师","地泽临","地山谦","地火明夷","地风升","地天泰"],
    ["雷地豫","震为雷","雷水解","雷泽归妹","雷山小过","雷火丰","雷风恒","雷天大壮"],
    ["水地比","水雷屯","坎为水","水泽节","水山蹇","水火既济","水风井","水天需"],
    ["泽地萃","泽雷随","泽水困","兑为泽","泽山咸","泽火革","泽风大过","泽天夬"],
    ["山地剥","山雷颐","山水蒙","山泽损","艮为山","山火贲","山风蛊","山天大畜"],
    ["火地晋","火雷噬嗑","火水未济","火泽睽","火山旅","离为火","火风鼎","火天大有"],
    ["风地观","风雷益","风水涣","风泽中孚","风山渐","风火家人","巽为风","风天小畜"],
    ["天地否","天雷无妄","天水讼","天泽履","天山遁","天火同人","天风姤","乾为天"],
];

pub fn name(hex: usize) -> &'static str {
    NAMES[hex >> 3][hex & 7]
}
pub fn line_name(hex: usize, line: usize) -> String {
    let n = if hex & (1 << line) == 0 { "六" } else { "九" };
    if line == 0 || line == 5 {
        format!("{}{n}", LINE[line])
    } else {
        format!("{n}{}", LINE[line])
    }
}

pub struct Cast {
    pub hex: usize,
    pub moving: usize,
    pub evidence: String,
}

fn hour_number(time: &SolarTime) -> usize {
    time.get_hour().div_ceil(2) % 12 + 1
}

pub fn cast(args: &Args, civil: Option<&SolarTime>) -> Result<Cast, String> {
    let mode = args.required("mode")?;
    let parsed = if civil.is_none() {
        args.text("datetime").map(datetime::parse).transpose()?
    } else {
        None
    };
    let time = civil.or(parsed.as_ref());
    let (a, b, c, evidence) = match mode {
        "time" => {
            args.reject(&["num1", "num2", "num3", "hourBranch"])?;
            let t = time.ok_or("time 模式需要 datetime")?;
            let lunar = t.get_solar_day().get_lunar_day();
            let month = lunar.get_lunar_month();
            let y = month.get_lunar_year().get_sixty_cycle().get_index() % 12 + 1;
            let (m, d, h) = (month.get_month(), lunar.get_day(), hour_number(t));
            let sum = y + m + d;
            (
                sum,
                sum + h,
                sum + h,
                format!("{lunar}，年支数 {y}，月 {m}，日 {d}，时支数 {h}"),
            )
        }
        "number" => {
            let a = args.integer("num1").ok_or("number 模式需要 num1")?;
            let b = args.integer("num2").ok_or("number 模式需要 num2")?;
            let hour = args
                .text("hourBranch")
                .map(ganzhi::branch)
                .transpose()?
                .map(|x| x + 1)
                .or_else(|| time.map(hour_number))
                .unwrap_or(0);
            let extra = if args.flag("includeHour").unwrap_or(true) {
                hour
            } else {
                0
            };
            let c = args.integer("num3").unwrap_or(a + b + extra);
            (a, b, c, format!("上卦数 {a}，下卦数 {b}，动爻数 {c}"))
        }
        _ => return Err("起卦模式应为 time 或 number".into()),
    };
    Ok(Cast {
        hex: EARLY[(a - 1) % 8] << 3 | EARLY[(b - 1) % 8],
        moving: (c - 1) % 6,
        evidence,
    })
}
