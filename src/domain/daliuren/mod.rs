mod lessons;

use super::shared::{
    Args, Arguments, datetime,
    ephemeris::sun_apparent_longitude,
    ganzhi::{
        BRANCH_ELEMENT, BRANCHES, DIRECTION, ELEMENTS, STEMS, branch, dun, empty, gz, horse, kin,
        overcomes, pillars, relation, xun,
    },
    markdown::{report, table},
};
use lessons::Lessons;

const GENERAL: [&str; 12] = [
    "贵人", "腾蛇", "朱雀", "六合", "勾陈", "青龙", "天空", "白虎", "太常", "玄武", "太阴", "天后",
];
const GENERAL_HOME: [usize; 12] = [1, 5, 6, 3, 4, 2, 10, 8, 7, 0, 9, 11];
const MONTH_GENERAL: [&str; 12] = [
    "神后", "大吉", "功曹", "太冲", "天罡", "太乙", "胜光", "小吉", "传送", "从魁", "河魁", "登明",
];
const DAY: [usize; 10] = [7, 8, 9, 11, 1, 0, 1, 2, 3, 5];
const NIGHT: [usize; 10] = [1, 0, 11, 9, 7, 8, 7, 6, 5, 3];

struct Plate {
    day: usize,
    shift: usize,
    noble: usize,
    forward: bool,
}

impl Plate {
    fn new(day: usize, general: usize, hour: usize, daylight: bool) -> Self {
        let shift = (general + 12 - hour) % 12;
        let noble = if daylight { DAY } else { NIGHT }[day % 10];
        let forward = !matches!((noble + 12 - shift) % 12, 5..=10);
        Self {
            day,
            shift,
            noble,
            forward,
        }
    }
    fn above(&self, base: usize) -> usize {
        (base + self.shift) % 12
    }
    fn below(&self, top: usize) -> usize {
        (top + 12 - self.shift) % 12
    }
    fn general(&self, top: usize) -> usize {
        if self.forward {
            (top + 12 - self.noble) % 12
        } else {
            (self.noble + 12 - top) % 12
        }
    }
    fn spirit(&self, top: usize) -> String {
        format!("{}({})", BRANCHES[top], GENERAL[self.general(top)])
    }
    fn row(&self, label: String, top: usize) -> Vec<String> {
        vec![
            label,
            BRANCHES[self.below(top)].into(),
            BRANCHES[top].into(),
            GENERAL[self.general(top)].into(),
            dun(self.day, top).into(),
            kin(self.day % 10 / 2, BRANCH_ELEMENT[top]).into(),
            DIRECTION[top].into(),
        ]
    }
}

fn selection(args: &Args, field: &str, number: &str) -> Result<Option<usize>, String> {
    match (args.text(field), args.integer(number)) {
        (Some(_), Some(_)) => Err(format!("{field} 与 {number} 冲突，只能提供其中一个")),
        (Some(s), None) => branch(s).map(Some),
        (None, n) => Ok(n.map(|v| (v - 1) % 12)),
    }
}

fn setup(args: &Args, hour: Option<usize>) -> Result<(Plate, usize, String), String> {
    let t = datetime::ephemeris_time(args.required("datetime")?)?;
    let [_, month, day, clock] = pillars(&t);
    let hour = hour.unwrap_or(clock % 12);
    let sun = sun_apparent_longitude(t.get_julian_day().get_day() - 8.0 / 24.0);
    let general = (22 - (sun / 30.0).floor() as usize) % 12;
    let daylight = match args.text("guiRenRule").unwrap_or("day_night") {
        "day" => true,
        "night" => false,
        "day_night" => (3..=8).contains(&hour),
        _ => return Err("未知贵人规则".into()),
    };
    let p = Plate::new(day, general, hour, daylight);
    let summary = format!(
        "{}日，月建 {}，太阳视黄经 {sun:.4}°，月将 {}({})，占时 {}，{}贵 {}(落{}{})",
        gz(day),
        BRANCHES[month % 12],
        BRANCHES[general],
        MONTH_GENERAL[general],
        BRANCHES[hour],
        if daylight { "昼" } else { "夜" },
        BRANCHES[p.noble],
        BRANCHES[p.below(p.noble)],
        if p.forward { "顺行" } else { "逆行" }
    );
    Ok((p, month % 12, summary))
}

fn annual_spirits(args: &Args, p: &Plate) -> Result<Option<String>, String> {
    let mut facts = Vec::new();
    if let Some(g) = args.text("birthYearGz") {
        let birth = (0..60)
            .find(|&idx| gz(idx) == g)
            .ok_or("birthYearGz 须为有效六十甲子干支")?;
        facts.push(format!(
            "本命 {g}，{}上 {}",
            BRANCHES[birth % 12],
            p.spirit(p.above(birth % 12))
        ));
    }
    match (args.text("gender"), args.integer("virtualAge")) {
        (Some(g), Some(age)) => {
            let year = if matches!(g, "男" | "male") {
                (2 + age - 1) % 60
            } else {
                (8 + 60 - (age - 1) % 60) % 60
            };
            facts.push(format!(
                "行年 {}（虚岁{age}），{}上 {}",
                gz(year),
                BRANCHES[year % 12],
                p.spirit(p.above(year % 12))
            ));
        }
        (None, None) => {}
        _ => return Err("gender 与 virtualAge 需同时提供".into()),
    }
    Ok((!facts.is_empty()).then(|| facts.join("。")))
}

pub fn chart(args: &Args) -> Result<String, String> {
    let (p, month, summary) = setup(args, selection(args, "zhanShi", "numberSum")?)?;
    let lessons = Lessons::new(&p);
    let (method, transfers) = lessons.transmissions();
    let labels = ["一课·干阳", "二课·干阴", "三课·支阳", "四课·支阴"];
    let four = lessons
        .four
        .iter()
        .enumerate()
        .map(|(i, l)| {
            vec![
                labels[i].into(),
                l.lower.into(),
                p.spirit(l.upper),
                l.control().into(),
            ]
        })
        .collect();
    let day = p.day;
    let lu = [2, 3, 5, 6, 5, 6, 8, 9, 11, 0][day % 10];
    let de = [2, 8, 5, 11, 5][day % 5];
    let details = format!(
        "{}旬，旬空 {}，驿马 {}，天马 {}，丁马 {}，日禄 {}，日德 {}",
        gz(day / 10 * 10),
        empty(day).map(|b| BRANCHES[b]).join(""),
        BRANCHES[horse(day)],
        BRANCHES[(month * 2 + 2) % 12],
        BRANCHES[(xun(day) + 3) % 12],
        BRANCHES[lu],
        BRANCHES[de]
    );
    let mut headers = ["层次", "地盘", "天盘", "天将", "旬遁干", "六亲", "方位"];
    let chain = transfers
        .map(|u| {
            // In the summary the day branch already implies the day stem.
            // The detailed rows always include all three stems.
            if u == day % 12 {
                p.spirit(u)
            } else {
                format!("{}({}/{})", BRANCHES[u], GENERAL[p.general(u)], dun(day, u))
            }
        })
        .join(" → ");
    let rows = transfers
        .iter()
        .enumerate()
        .map(|(i, &u)| p.row(["初传", "中传", "末传"][i].into(), u))
        .collect();
    let transmission_table = table(&headers, rows);
    headers[0] = "地盘方位";
    headers[6] = "天盘方位";
    let plate = (0..12)
        .map(|b| p.row(DIRECTION[b].into(), p.above(b)))
        .collect();
    Ok(report(
        "大六壬排盘",
        vec![
            Some(summary),
            Some(details),
            Some(table(&["四课", "下", "上神", "克应"], four)),
            Some(format!(
                "## {method}，三传 {}\n\n{chain}",
                transfers.map(|u| BRANCHES[u]).join(" → ")
            )),
            Some(transmission_table),
            annual_spirits(args, &p)?,
            Some("## 天地盘与十二天将".into()),
            Some(table(&headers, plate)),
        ],
        "按东八区太阳视黄经取中气月将，活时只替换占时。只列课传、神煞与年命依据。",
    ))
}

pub fn jinkoujue(args: &Args) -> Result<String, String> {
    let base = selection(args, "difen", "number")?.ok_or("需要 difen 或 number")?;
    let (p, _, summary) = setup(args, None)?;
    let stem = (p.day % 10 * 2 + base) % 10;
    let top = p.above(base);
    let general = p.general(top);
    let home = GENERAL_HOME[general];
    let labels = ["人元", "贵神", "将神", "地分"];
    let elements = [
        stem / 2,
        BRANCH_ELEMENT[home],
        BRANCH_ELEMENT[top],
        BRANCH_ELEMENT[base],
    ];
    let rows = vec![
        vec![
            labels[0].into(),
            STEMS[stem].into(),
            ELEMENTS[elements[0]].into(),
            "日干五鼠遁".into(),
        ],
        vec![
            labels[1].into(),
            GENERAL[general].into(),
            ELEMENTS[elements[1]].into(),
            format!("本家 {}·{}", BRANCHES[home], DIRECTION[home]),
        ],
        vec![
            labels[2].into(),
            BRANCHES[top].into(),
            ELEMENTS[elements[2]].into(),
            format!(
                "{}·{}，旬遁干 {}",
                MONTH_GENERAL[top],
                DIRECTION[top],
                dun(p.day, top)
            ),
        ],
        vec![
            labels[3].into(),
            BRANCHES[base].into(),
            ELEMENTS[elements[3]].into(),
            DIRECTION[base].into(),
        ],
    ];
    let mut pairs = Vec::new();
    for i in 0..4 {
        for j in i + 1..4 {
            pairs.push(vec![
                labels[i].into(),
                labels[j].into(),
                relation(elements[i], elements[j]),
            ]);
        }
    }
    Ok(report(
        "金口诀排盘",
        vec![
            Some(summary),
            Some(table(&["四位", "所值", "五行", "依据与方位"], rows)),
            Some(table(&["甲方", "乙方", "五行关系"], pairs)),
        ],
        "按正时布天盘，报数只取地分。四位生克仅供核对。",
    ))
}
