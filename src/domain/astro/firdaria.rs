use super::coordinates;
use crate::domain::shared::{
    Args, Arguments,
    datetime::{Birth, YEAR_DAYS, date, jan1},
    ephemeris::{Angles, NAMES, SIGNS, sign, sun_apparent_longitude},
    markdown::{report, table},
};

// Chaldean order starting at the Sun. The night sequence starts with
// the Moon, then advances through Saturn, Jupiter and Mars.
const ORDER: [usize; 7] = [0, 3, 2, 1, 6, 5, 4];
const YEARS: [usize; 7] = [10, 8, 13, 9, 11, 12, 7];
const RULERS: [usize; 12] = [4, 3, 2, 1, 0, 2, 3, 4, 5, 6, 6, 5];

fn profection(age: usize, angles: Option<&Angles>) -> String {
    let h = age % 12;
    let lord = angles
        .map(|a| {
            let s = (sign(a.axes[1]) + h) % 12;
            format!("，{}，年主星 {}", SIGNS[s], NAMES[RULERS[s]])
        })
        .unwrap_or_default();
    format!("{age}周岁，年主第 {} 宫{lord}", h + 1)
}

pub fn firdaria(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "birthDatetime")?;
    let angles = coordinates(args)?
        .map(|(lat, lon)| Angles::new(birth.utc, lat, lon, sun_apparent_longitude(birth.utc)));
    let (day, basis) = match (args.flag("isDayBirth"), angles.as_ref()) {
        (Some(v), _) => (v, "按 isDayBirth 指定"),
        (_, Some(a)) => (a.day, "按出生地太阳中心地平高度"),
        _ => (
            (6..18).contains(&birth.local.get_hour()),
            "缺少经纬度，假设当地 06:00 至 18:00 前为昼生",
        ),
    };
    let year = args.integer("targetYear").unwrap_or(birth.year());
    let age = year
        .checked_sub(birth.year())
        .ok_or("targetYear 不可早于出生年")?;
    let (start, end) = (jan1(year)?, jan1(year + 1)?);
    let first = if day { 0 } else { 3 };
    let mut rows = Vec::new();
    let mut cycle = age / 75;
    let cycle_start = |n: usize| birth.local_jd() + n as f64 * 75.0 * YEAR_DAYS;
    // A Gregorian year can intersect two 75-year cycles.
    if cycle > 0 && cycle_start(cycle) > start {
        cycle -= 1
    }
    while cycle_start(cycle) < end {
        let mut cursor = cycle_start(cycle);
        for k in 0..9 {
            let i = (first + k) % 7;
            let (body, years, parts) = match k {
                7 => (10, 3, 1),
                8 => (11, 2, 1),
                _ => (ORDER[i], YEARS[i], 7),
            };
            let length = years as f64 * YEAR_DAYS;
            for j in 0..parts {
                let from = cursor + length * j as f64 / parts as f64;
                let to = cursor + length * (j + 1) as f64 / parts as f64;
                let sub = if parts == 1 {
                    "无分限"
                } else {
                    NAMES[ORDER[(i + j) % 7]]
                };
                let label = if from < end && to > start {
                    format!("**{year}**")
                } else {
                    String::new()
                };
                rows.push(vec![
                    NAMES[body].into(),
                    sub.into(),
                    date(from),
                    date(to),
                    label,
                ])
            }
            cursor += length;
        }
        cycle += 1;
    }
    let annual = if args.contains_key("targetYear") {
        format!("{year} 年生日后{}", profection(age, angles.as_ref()))
    } else {
        let rows = (0..12)
            .map(|n| {
                vec![
                    (birth.year() + n).to_string(),
                    profection(n, angles.as_ref()),
                ]
            })
            .collect();
        table(&["生日所在年", "年主宫位（每十二年重复）"], rows)
    };
    Ok(report(
        "法达星限与年主星限",
        vec![
            Some(format!(
                "{}生，{basis}。法达每 75 年一轮，每年 {YEAR_DAYS} 天。",
                if day { "昼" } else { "夜" }
            )),
            Some(annual),
            Some(table(
                &["大限", "小限", "当地起日", "交接日", "相交年份"],
                rows,
            )),
        ],
        "星限按出生地固定 UTC 偏移列出，交接日为下一限起日。年主按生日后的周岁推算。",
    ))
}
