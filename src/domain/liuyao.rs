use super::shared::{
    Args, Arguments, datetime,
    ganzhi::{BRANCH_ELEMENT, BRANCHES, ELEMENTS, STEMS, empty, gz, kin, pillars, relation},
    hexagram::*,
    markdown::{report, table},
};
use tyme4rs::tyme::{Tyme, solar::SolarTime};

const GENERATIONS: [&str; 8] = [
    "本宫", "一世", "二世", "三世", "四世", "五世", "游魂", "归魂",
];
const SPIRITS: [&str; 6] = ["青龙", "朱雀", "勾陈", "腾蛇", "白虎", "玄武"];
// Cumulative changes from a pure hexagram. 游魂 restores line 4,
// 归魂 then restores the entire lower trigram.
const CHANGES: [usize; 8] = [0, 1, 3, 7, 15, 31, 23, 16];

fn palace(hex: usize) -> Result<(usize, usize), String> {
    for (generation, mask) in CHANGES.iter().enumerate() {
        let pure = hex ^ mask;
        if pure >> 3 == pure & 7 {
            return Ok((pure & 7, generation));
        }
    }
    Err("无法确定八宫".into())
}

fn najia(hex: usize, line: usize) -> (usize, usize) {
    let outer = line >= 3;
    let g = if outer { hex >> 3 } else { hex & 7 };
    let stem = if outer {
        [9, 6, 4, 3, 2, 5, 7, 8]
    } else {
        [1, 6, 4, 3, 2, 5, 7, 0]
    }[g];
    let start = [7, 0, 2, 5, 4, 3, 1, 0][g];
    let step = if matches!(g, 1 | 2 | 4 | 7) { 2 } else { 10 };
    (stem, (start + line * step) % 12)
}

fn relative(hex: usize, line: usize, element: usize) -> String {
    let (s, b) = najia(hex, line);
    let e = BRANCH_ELEMENT[b];
    format!(
        "{}{}{}{}",
        kin(element, e),
        STEMS[s],
        BRANCHES[b],
        ELEMENTS[e]
    )
}

fn interaction(origin: usize, target: usize) -> String {
    let state = if (origin + 6) % 12 == target {
        "六冲"
    } else if (origin + target) % 12 == 1 {
        "六合"
    } else if origin == target {
        "临值"
    } else {
        ""
    };
    format!(
        "{}{state}",
        relation(BRANCH_ELEMENT[origin], BRANCH_ELEMENT[target])
    )
}

fn read_cast(args: &Args, time: &SolarTime) -> Result<(usize, usize, String), String> {
    let mode = args.required("mode")?;
    if matches!(mode, "coins" | "lines") {
        args.reject(&["num1", "num2", "num3"])?;
        let lines = args
            .get("lines")
            .and_then(|v| v.as_array())
            .filter(|v| v.len() == 6)
            .ok_or("需要六个自初至上的 lines 值")?;
        let (mut bits, mut changes) = (0, 0);
        for (i, v) in lines.iter().enumerate() {
            let n = v
                .as_f64()
                .filter(|v| v.fract() == 0.0 && (6.0..=9.0).contains(v))
                .ok_or("爻值为 6、7、8 或 9")? as usize;
            bits |= (n % 2) << i;
            if n == 6 || n == 9 {
                changes |= 1 << i;
            }
        }
        Ok((bits, changes, "按初爻至上爻装卦".into()))
    } else {
        args.reject(&["lines"])?;
        // Both 23:xx and 00:xx are 子. Shift only the lunar casting date
        // to match the day pillar, leaving the actual solar term unchanged.
        let cast_time = if mode == "time" && time.get_hour() == 23 {
            time.next(3600)
        } else {
            *time
        };
        let cast = cast(args, Some(&cast_time))?;
        Ok((cast.hex, 1 << cast.moving, cast.evidence))
    }
}

pub fn chart(args: &Args) -> Result<String, String> {
    let time = datetime::civil(args)?;
    let [_, month, day, _] = pillars(&time);
    let (hex, changes, evidence) = read_cast(args, &time)?;
    let (home, gen_idx) = palace(hex)?;
    let element = ELEMENT[home];
    let pure = (home << 3) | home;
    let shi = [5, 0, 1, 2, 3, 4, 3, 2][gen_idx];
    let ying = (shi + 3) % 6;
    let positions = ["初", "二", "三", "四", "五", "六"];
    let start = [0, 0, 1, 1, 2, 3, 4, 4, 5, 5][day % 10];
    let void = empty(day);
    let present = std::array::from_fn::<_, 6, _>(|i| BRANCH_ELEMENT[najia(hex, i).1]);
    let mut rows = Vec::new();
    for i in (0..6).rev() {
        let b = najia(hex, i).1;
        let hidden = if present.contains(&BRANCH_ELEMENT[najia(pure, i).1]) {
            String::new()
        } else {
            relative(pure, i, element)
        };
        let moving = changes & (1 << i) != 0;
        let status = match (hex & (1 << i) != 0, moving) {
            (true, true) => "老阳动",
            (true, false) => "少阳静",
            (false, true) => "老阴动",
            (false, false) => "少阴静",
        };
        rows.push(vec![
            line_name(hex, i),
            SPIRITS[(start + i) % 6].into(),
            if i == shi {
                "世"
            } else if i == ying {
                "应"
            } else {
                ""
            }
            .into(),
            status.into(),
            relative(hex, i, element),
            if moving {
                relative(hex ^ changes, i, element)
            } else {
                String::new()
            },
            hidden,
            interaction(month % 12, b),
            interaction(day % 12, b),
            if void.contains(&b) { "空亡" } else { "" }.into(),
        ]);
    }
    let change = if changes == 0 {
        "静卦".into()
    } else {
        format!("变卦 {}", name(hex ^ changes))
    };
    Ok(report(
        "六爻纳甲装卦",
        vec![
            Some(format!(
                "{evidence}。本卦 {}，{change}。{}宫{}卦（{}），世在{}爻，应在{}爻",
                name(hex),
                TRIGRAM[home],
                GENERATIONS[gen_idx],
                ELEMENTS[element],
                positions[shi],
                positions[ying]
            )),
            Some(format!(
                "月建 {}，日辰 {}，旬空 {}",
                BRANCHES[month % 12],
                gz(day),
                void.map(|b| BRANCHES[b]).join("")
            )),
            Some(table(
                &[
                    "爻位",
                    "六神",
                    "世应",
                    "阴阳",
                    "本爻纳甲",
                    "动爻化出",
                    "伏神",
                    "月建",
                    "日辰",
                    "旬空",
                ],
                rows,
            )),
        ],
        "时间起卦的农历日期与日辰均在 23:00 换日，月建按实际交节时刻。六亲以本卦宫五行为准，伏神取本宫首卦。",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eight_palaces_cover_all_sixty_four_once() {
        let mut seen = [false; 64];
        for home in 0..8 {
            for (generation, mask) in CHANGES.iter().enumerate() {
                let hex = (home * 9) ^ mask;
                assert!(!seen[hex]);
                seen[hex] = true;
                assert_eq!(palace(hex).expect("palace"), (home, generation));
            }
        }
        assert!(seen.into_iter().all(|v| v));
    }
}
