//! Eight Mansions life trigram (八宅命卦) and the purple-white flying stars
//! (紫白九星). Years change at 立春, the start of the 寅 month.
use super::shared::{
    Args, Arguments, datetime,
    ganzhi::{BRANCHES, gz, pillars},
    hexagram::TRIGRAM,
    markdown::{report, table},
};

/// Trigram index (bit 0 = bottom line, see `hexagram`) for Luo Shu 1–9.
/// The center 5 has no trigram and is borrowed per gender.
const LUOSHU_TRIGRAM: [Option<usize>; 10] = [
    None,
    Some(2),
    Some(0),
    Some(1),
    Some(6),
    None,
    Some(7),
    Some(3),
    Some(4),
    Some(5),
];
/// Later-heaven direction of each trigram index.
const DIRECTION: [&str; 8] = ["西南", "东", "北", "西", "东北", "南", "东南", "西北"];
/// Luo Shu palace of each trigram index.
const PALACE: [usize; 8] = [2, 3, 1, 7, 8, 9, 4, 6];
const STARS: [&str; 10] = [
    "",
    "一白贪狼水",
    "二黑巨门土",
    "三碧禄存木",
    "四绿文曲木",
    "五黄廉贞土",
    "六白武曲金",
    "七赤破军金",
    "八白左辅土",
    "九紫右弼火",
];
/// Wandering-year sequence (大游年): flip the top, middle, bottom, middle,
/// top, middle, bottom and middle line in turn from the life trigram.
const WANDER: [(usize, &str, bool); 8] = [
    (2, "生气", true),
    (1, "五鬼", false),
    (0, "延年", true),
    (1, "六煞", false),
    (2, "祸害", false),
    (1, "天医", true),
    (0, "绝命", false),
    (1, "伏位", true),
];

/// Year star of a 立春 year: 1864 (上元甲子) is 一白, then counting down.
fn year_star(year: i64) -> usize {
    (9 - (year - 1864).rem_euclid(9) as usize) % 9 + 1
}

/// Male life number is the year star; female is 15 minus it, wrapped to 1–9.
fn life_number(year: i64, male: bool) -> usize {
    let star = year_star(year);
    if male { star } else { (15 - star - 1) % 9 + 1 }
}

fn life_trigram(number: usize, male: bool) -> usize {
    LUOSHU_TRIGRAM[number].unwrap_or(if male { 0 } else { 4 })
}

/// Star occupying Luo Shu palace `palace` when `center` sits in the middle.
/// Stars fly forward along 中→乾→兑→艮→离→坎→坤→震→巽.
fn flying(center: usize, palace: usize) -> usize {
    (center - 1 + (palace + 4) % 9) % 9 + 1
}

/// The 立春 year containing a civil instant.
fn lichun_year(civil_year: i64, year_cycle: usize) -> i64 {
    if (civil_year - 4).rem_euclid(60) as usize == year_cycle {
        civil_year
    } else {
        civil_year - 1
    }
}

fn period(year: i64) -> String {
    let n = ((year - 1864).div_euclid(20)).rem_euclid(9) as usize + 1;
    let yuan = ["上元", "中元", "下元"][(n - 1) / 3];
    let start = 1864 + (year - 1864).div_euclid(20) * 20;
    format!(
        "{yuan}{}运（{start}–{}）",
        ["一", "二", "三", "四", "五", "六", "七", "八", "九"][n - 1],
        start + 19
    )
}

fn grid(center: usize, mark: impl Fn(usize) -> String) -> String {
    // South at the top, as on a traditional luopan chart.
    let rows = [[4, 9, 2], [3, 5, 7], [8, 1, 6]]
        .iter()
        .map(|row| {
            row.iter()
                .map(|&palace| {
                    let star = flying(center, palace);
                    let direction = match palace {
                        5 => "中宫",
                        p => DIRECTION[PALACE.iter().position(|&x| x == p).unwrap_or(0)],
                    };
                    format!("{direction} {}{}", STARS[star], mark(star))
                })
                .collect()
        })
        .collect();
    table(&["东侧", "中线", "西侧"], rows)
}

pub fn chart(args: &Args) -> Result<String, String> {
    let time = datetime::parse(args.required("birthDatetime")?)?;
    let male = matches!(args.required("gender")?, "男" | "male");
    let year_cycle = pillars(&time)[0];
    let year = lichun_year(time.get_year() as i64, year_cycle);
    let number = life_number(year, male);
    let trigram = life_trigram(number, male);
    let east = matches!(PALACE[trigram], 1 | 3 | 4 | 9);

    let mut current = trigram;
    let mut directions = WANDER
        .iter()
        .map(|&(line, name, good)| {
            current ^= 1 << line;
            (name, good, current)
        })
        .collect::<Vec<_>>();
    // List the four auspicious directions first, each half in sequence order.
    directions.sort_by_key(|&(_, good, _)| !good);
    let rows = directions
        .iter()
        .map(|&(name, good, t)| {
            vec![
                name.into(),
                if good { "吉" } else { "凶" }.into(),
                DIRECTION[t].into(),
                format!("{}（{}宫）", TRIGRAM[t], PALACE[t]),
            ]
        })
        .collect();
    let houses = (0..8)
        .filter(|&t| matches!(PALACE[t], 1 | 3 | 4 | 9) == east)
        .map(|t| format!("{}宅（坐{}）", TRIGRAM[t], DIRECTION[t]))
        .collect::<Vec<_>>()
        .join("、");

    let sections = vec![
        Some(format!(
            "出生 {}，立春年 {year}（{}年），{}，年星 {}",
            args.required("birthDatetime")?,
            gz(year_cycle),
            period(year),
            STARS[year_star(year)]
        )),
        Some(format!(
            "{}命 本命星 {}，命卦 {}卦（{}），属{}四命；同组宅卦 {houses}",
            if male { "男" } else { "女" },
            STARS[number],
            TRIGRAM[trigram],
            DIRECTION[trigram],
            if east { "东" } else { "西" },
        )),
        Some(table(&["游年", "吉凶", "方位", "卦（洛书宫）"], rows)),
    ];
    let annual = args.integer("targetYear").map(|target| {
        let target = target as i64;
        let center = year_star(target);
        let where_life = (1..=9)
            .find(|&p| flying(center, p) == number)
            .map(|p| {
                if p == 5 {
                    "中宫".to_owned()
                } else {
                    DIRECTION[PALACE.iter().position(|&x| x == p).unwrap_or(0)].to_owned()
                }
            })
            .unwrap_or_default();
        // 寅 month star: 子午卯酉 years 八白, 辰戌丑未 五黄, 寅申巳亥 二黑,
        // then one less each month.
        let branch = (target - 4).rem_euclid(12) as usize;
        let first = [8, 5, 2][branch % 3];
        let months = (0..12)
            .map(|m| {
                vec![
                    format!("{}月", BRANCHES[(m + 2) % 12]),
                    STARS[(first + 8 - m % 9) % 9 + 1].into(),
                ]
            })
            .collect();
        [
            format!(
                "{target} 年（立春起）{}年，{}，中宫 {}；本命星飞临{where_life}",
                gz((target - 4).rem_euclid(60) as usize),
                period(target),
                STARS[center]
            ),
            grid(center, |star| {
                if star == number {
                    "（本命星）".into()
                } else {
                    String::new()
                }
            }),
            table(&["月建", "月中宫星"], months),
        ]
        .join("\n\n")
    });

    Ok(report(
        "八宅命卦与紫白九星",
        sections.into_iter().chain([annual]).collect(),
        "命卦与年星均以立春换年，男命取年星，女命取十五减年星；五数男寄坤、女寄艮。游年方位按大游年歌诀逐爻变卦推得。流年九星按洛书顺飞，月星依年支三组起寅月逆排，只列年月层，不作宅运吉凶断语。",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_stars_and_life_numbers() {
        // 1864 一白, 2024 三碧, 2026 一白, 2027 九紫.
        for (year, star) in [
            (1864, 1),
            (1865, 9),
            (2024, 3),
            (2025, 2),
            (2026, 1),
            (2027, 9),
        ] {
            assert_eq!(year_star(year), star, "{year}");
        }
        // 1990: male 坎1, female 艮8 (5 → 艮).
        assert_eq!(life_number(1990, true), 1);
        assert_eq!(life_number(1990, false), 5);
        assert_eq!(TRIGRAM[life_trigram(5, false)], "艮");
        assert_eq!(TRIGRAM[life_trigram(5, true)], "坤");
        // 1985: male 6 乾, female 9 离.
        assert_eq!(life_number(1985, true), 6);
        assert_eq!(life_number(1985, false), 9);
    }

    #[test]
    fn wandering_star_directions_for_kan() {
        let mut t = 2;
        let got = WANDER
            .iter()
            .map(|&(line, name, _)| {
                t ^= 1 << line;
                (name, DIRECTION[t])
            })
            .collect::<Vec<_>>();
        assert_eq!(
            got,
            [
                ("生气", "东南"),
                ("五鬼", "东北"),
                ("延年", "南"),
                ("六煞", "西北"),
                ("祸害", "西"),
                ("天医", "东"),
                ("绝命", "西南"),
                ("伏位", "北"),
            ]
        );
    }

    #[test]
    fn flying_order_follows_luoshu() {
        // Center 5 reproduces the Luo Shu itself.
        for palace in 1..=9 {
            assert_eq!(flying(5, palace), palace);
        }
        // Center 1: 乾2 兑3 艮4 离5 坎6 坤7 震8 巽9.
        assert_eq!(
            [6, 7, 8, 9, 1, 2, 3, 4].map(|p| flying(1, p)),
            [2, 3, 4, 5, 6, 7, 8, 9]
        );
    }
}
