use super::shared::{
    Args, Arguments, datetime,
    ganzhi::{gz, pillars},
    hexagram::{TRIGRAM, line_name, name},
    markdown::{report, table},
};

fn totals(cycles: [usize; 4]) -> (usize, usize) {
    const STEM: [usize; 10] = [6, 2, 8, 7, 1, 9, 3, 4, 6, 2];
    const BRANCH: [(usize, usize); 12] = [
        (1, 6),
        (5, 10),
        (3, 8),
        (3, 8),
        (5, 10),
        (7, 2),
        (7, 2),
        (5, 10),
        (9, 4),
        (9, 4),
        (5, 10),
        (1, 6),
    ];
    let (mut heaven, mut earth) = (0, 0);
    for c in cycles {
        let n = STEM[c % 10];
        let (odd, even) = BRANCH[c % 12];
        heaven += odd;
        earth += even;
        if n % 2 == 1 { heaven += n } else { earth += n }
    }
    (heaven, earth)
}

fn reduce(value: usize, limit: usize, five: usize) -> usize {
    let reduced = if value > limit { value - limit } else { value };
    let digit = if reduced.is_multiple_of(10) {
        reduced / 10
    } else {
        reduced % 10
    };
    if digit == 5 { five } else { digit }
}

fn yuan_tang(hex: usize, hour: usize, male: bool, winter_half: bool) -> usize {
    let yang = hour < 6;
    if hex == 0 || hex == 63 {
        // 重数三爻。乾女冬至后、坤男夏至后反向安元堂。
        let index = hour / 6 * 3 + hour % 3;
        let reverse = if hex == 63 {
            !male && winter_half
        } else {
            male && !winter_half
        };
        return if reverse { 5 - index } else { index };
    }
    let (same, other): (Vec<_>, Vec<_>) = (0..6).partition(|i| (hex & (1 << i) != 0) == yang);
    let pos = hour % 6;
    if pos < 2 * same.len() {
        same[pos % same.len()]
    } else {
        other[pos - 2 * same.len()]
    }
}

fn annual(hex: usize, line: usize, elapsed: usize, year: usize) -> String {
    let mut current = hex;
    for step in 0..=elapsed {
        current ^= 1 << ((line + step) % 6);
    }
    let active = (line + elapsed) % 6;
    let months = (0..12)
        .map(|m| {
            let odd = (active + m / 2) % 6;
            let odd_hex = current ^ (1 << odd);
            let (movement, bits) = if m % 2 == 0 {
                (format!("动第{}爻", odd + 1), odd_hex)
            } else {
                let ying = (odd + 3) % 6;
                (format!("应第{}爻", ying + 1), odd_hex ^ (1 << ying))
            };
            vec![format!("{}月", m + 1), movement, name(bits).into()]
        })
        .collect();
    format!(
        "## {year} 年 · 大运爻 {}，流年卦 {}，值年爻 {}\n\n{}",
        line_name(hex, line),
        name(current),
        active + 1,
        table(&["流月", "动应", "流月卦"], months)
    )
}

pub fn chart(args: &Args) -> Result<String, String> {
    let time = datetime::civil(args)?;
    let year = time.get_year() as usize;
    let term = time.get_term();
    let cycles = pillars(&time);
    let male = matches!(args.required("gender")?, "男" | "male");
    let normal = cycles[0].is_multiple_of(2) == male;
    let yuan = match args.text("yuan").unwrap_or("auto") {
        "auto" => {
            // tyme4rs numbers terms from 冬至 (0) in the term year that
            // contains the following 立春 (3). Age ranges stay civil.
            let pillar_year = term.get_year() - isize::from(term.get_index() < 3);
            ["上元", "中元", "下元"][(pillar_year - 1864).div_euclid(60).rem_euclid(3) as usize]
        }
        v => v,
    };
    let five = match yuan {
        "上元" => {
            if male {
                8
            } else {
                2
            }
        }
        "中元" => {
            if normal {
                8
            } else {
                2
            }
        }
        "下元" => {
            if male {
                9
            } else {
                7
            }
        }
        _ => return Err("未知三元".into()),
    };
    let (h, e) = totals(cycles);
    let (h_num, e_num) = (reduce(h, 25, five), reduce(e, 30, five));
    let luoshu = [0, 2, 0, 1, 6, 0, 7, 3, 4, 5];
    let (top, bottom) = if normal {
        (h_num, e_num)
    } else {
        (e_num, h_num)
    };
    let first = luoshu[top] << 3 | luoshu[bottom];
    let anchor = yuan_tang(first, cycles[3] % 12, male, term.get_index() < 12);
    let flipped = first ^ (1 << anchor);
    let later = (flipped & 7) << 3 | (flipped >> 3);
    let target = args.integer("targetYear");
    let mut rows = Vec::new();
    let mut cursor = year;
    let mut detail = None;
    for (stage, hex, start) in [("先天", first, anchor), ("后天", later, (anchor + 3) % 6)] {
        for step in 0..6 {
            let line = (start + step) % 6;
            let len = if hex & (1 << line) != 0 { 9 } else { 6 };
            let end = cursor + len;
            if let Some(y) = target.filter(|y| (cursor..end).contains(y)) {
                detail = Some(annual(hex, line, y - cursor, y));
            }
            rows.push(vec![
                stage.into(),
                line_name(hex, line),
                format!("{}–{}", cursor - year + 1, end - year),
                format!("{cursor}–{}", end - 1),
            ]);
            cursor = end;
        }
    }
    if target.is_some() && detail.is_none() {
        return Err(format!(
            "targetYear 应在先后天大运 {year}–{} 内",
            cursor - 1
        ));
    }
    Ok(report(
        "河洛理数排盘",
        vec![
            Some(format!(
                "四柱 {}，{yuan}。天数 {h} → {h_num}{}，地数 {e} → {e_num}{}",
                cycles.map(gz).join(" "),
                TRIGRAM[luoshu[h_num]],
                TRIGRAM[luoshu[e_num]]
            )),
            Some(format!(
                "先天 {}，元堂{}，后天 {}",
                name(first),
                line_name(first, anchor),
                name(later)
            )),
            Some(table(&["阶段", "大运爻", "虚岁", "公历年"], rows)),
            detail,
        ],
        "自动定三元以立春换年。出生公历年起虚岁一岁，阳爻九年、阴爻六年。流月按值年爻顺推奇月，偶月再翻应爻。",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_hour_and_polarity_has_a_line() {
        for hex in 0..64 {
            for h in 0..12 {
                for male in [true, false] {
                    for winter in [true, false] {
                        assert!(yuan_tang(hex, h, male, winter) < 6);
                    }
                }
            }
        }
        assert_eq!(yuan_tang(63, 0, false, true), 5);
        assert_eq!(yuan_tang(0, 0, true, false), 5);
    }
}
