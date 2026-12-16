mod natal;

use super::shared::{
    Args, Arguments,
    datetime::{Birth, YEAR_DAYS, date, jan1},
    ephemeris::{lahiri, moon_longitude, norm},
    markdown::{report, table},
};
pub(super) use natal::natal;

const NAKSHATRAS: [&str; 27] = [
    "Ashwini/娄宿",
    "Bharani/胃宿",
    "Krittika/昴宿",
    "Rohini/毕宿",
    "Mrigashira/觜宿",
    "Ardra/参宿",
    "Punarvasu/井宿",
    "Pushya/鬼宿",
    "Ashlesha/柳宿",
    "Magha/星宿",
    "PurvaPhalguni/张宿",
    "UttaraPhalguni/翼宿",
    "Hasta/轸宿",
    "Chitra/角宿",
    "Swati/亢宿",
    "Vishakha/氐宿",
    "Anuradha/房宿",
    "Jyeshtha/心宿",
    "Mula/尾宿",
    "PurvaAshadha/箕宿",
    "UttaraAshadha/斗宿",
    "Shravana/女宿",
    "Dhanishta/虚宿",
    "Shatabhisha/危宿",
    "PurvaBhadra/室宿",
    "UttaraBhadra/壁宿",
    "Revati/奎宿",
];
const EN: [&str; 9] = [
    "Ketu", "Venus", "Sun", "Moon", "Mars", "Rahu", "Jupiter", "Saturn", "Mercury",
];
const ZH: [&str; 9] = [
    "计都", "金星", "太阳", "月亮", "火星", "罗睺", "木星", "土星", "水星",
];
const YEARS: [f64; 9] = [7.0, 20.0, 6.0, 10.0, 7.0, 18.0, 16.0, 19.0, 17.0];

#[derive(Clone, Copy)]
struct Period {
    lord: usize,
    start: f64,
    end: f64,
}

impl Period {
    fn overlaps(self, from: f64, to: f64) -> bool {
        self.start < to && self.end > from
    }
    fn children(self) -> impl Iterator<Item = Self> {
        let unit = (self.end - self.start) / 120.0;
        let mut cursor = self.start;
        (0..9).map(move |step| {
            let lord = (self.lord + step) % 9;
            let start = cursor;
            cursor = if step == 8 {
                self.end
            } else {
                cursor + YEARS[lord] * unit
            };
            Self {
                lord,
                start,
                end: cursor,
            }
        })
    }
    fn row(self, label: String) -> Vec<String> {
        vec![label, date(self.start), date(self.end)]
    }
}

pub fn dasha(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "birthDatetime")?;
    let third = args.flag("includePratyantardasha").unwrap_or(false);
    let start = args.integer("startYear");
    let end = args.integer("endYear");
    if start.is_none() && (end.is_some() || third) {
        return Err("展开次运或三级小运需要 startYear".into());
    }
    let from = start.unwrap_or(birth.year());
    let to = end.unwrap_or(from + 5);
    let limit = if third { 3 } else { 20 };
    if to < from || to - from > limit {
        return Err(format!("endYear 应不早于 startYear，跨度最多 {limit} 年"));
    }
    if to < birth.year() {
        return Err("结束年份不可早于出生年".into());
    }
    let moon = moon_longitude(birth.utc);
    let aya = lahiri(birth.utc);
    let sidereal = norm(moon - aya);
    let position = sidereal / (40.0 / 3.0);
    let mansion = position.floor() as usize % 27;
    let lord = mansion % 9;
    let elapsed = position.fract();
    let balance = (1.0 - elapsed) * YEARS[lord];
    let pada = (elapsed * 4.0).floor() as usize + 1;
    // Keep the original start, even when it predates birth. Clipping
    // the first major period would move all its internal boundaries.
    let mut cursor = birth.local_jd() - elapsed * YEARS[lord] * YEAR_DAYS;
    let (lo, hi) = (jan1(from)?.max(birth.local_jd()), jan1(to + 1)?);
    let (mut major, mut sub, mut small) = (Vec::new(), Vec::new(), Vec::new());
    let mut step = 0;
    while step < 9 || cursor < hi {
        let i = (lord + step) % 9;
        let p = Period {
            lord: i,
            start: cursor,
            end: cursor + YEARS[i] * YEAR_DAYS,
        };
        major.push(p.row(format!("{}/{}", EN[i], ZH[i])));
        if start.is_some() && p.overlaps(lo, hi) {
            for a in p.children().filter(|a| a.overlaps(lo, hi)) {
                let label = format!("{}-{}", EN[i], EN[a.lord]);
                sub.push(a.row(label.clone()));
                if third {
                    for b in a.children().filter(|b| b.overlaps(lo, hi)) {
                        small.push(b.row(format!("{label}-{}", EN[b.lord])));
                    }
                }
            }
        }
        step += 1;
        cursor = p.end;
    }
    Ok(report(
        "印度占星大运推演",
        vec![
            Some(format!(
                "热带月亮 {moon:.5}°，Lahiri 岁差 {aya:.5}°，恒星月亮 {sidereal:.5}°，{}，Pada {pada}",
                NAKSHATRAS[mansion]
            )),
            Some(format!(
                "首运 {}，出生时剩余 {:.4}%（{balance:.5} 年）。Vimshottari 每年 {YEAR_DAYS} 天。",
                ZH[lord],
                (1.0 - elapsed) * 100.0
            )),
            Some(table(&["大运 Mahadasha", "起日", "交接日"], major)),
            start.map(|_| table(&["次运 Antardasha", "起日", "交接日"], sub)),
            third.then(|| table(&["三级小运 Pratyantardasha", "起日", "交接日"], small)),
        ],
        "按出生地固定 UTC 偏移显示完整运段，交接日属下一运。只列月宿和运期。",
    ))
}
