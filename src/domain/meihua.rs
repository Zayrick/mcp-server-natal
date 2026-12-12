use super::shared::{
    Args,
    ganzhi::{ELEMENTS, relation},
    hexagram::*,
    markdown::{report, table},
};

fn trigram(idx: usize) -> String {
    format!(
        "{}({}/{})",
        TRIGRAM[idx], ELEMENTS[ELEMENT[idx]], DIRECTION[idx]
    )
}

pub fn divine(args: &Args) -> Result<String, String> {
    let Cast {
        hex,
        moving,
        evidence,
    } = cast(args, None)?;
    let mutual = (hex >> 1 & 7) | ((hex >> 2 & 7) << 3);
    let changed = hex ^ (1 << moving);
    let rows = [("本卦", hex), ("互卦", mutual), ("变卦", changed)]
        .into_iter()
        .map(|(phase, bits)| {
            let (hi, lo) = (bits >> 3, bits & 7);
            let (body, use_gua) = if moving < 3 { (hi, lo) } else { (lo, hi) };
            vec![
                phase.into(),
                name(bits).into(),
                trigram(body),
                trigram(use_gua),
                relation(ELEMENT[body], ELEMENT[use_gua]),
            ]
        })
        .collect();
    let compass = EARLY
        .iter()
        .enumerate()
        .map(|(i, &g)| format!("{}{}{}", i + 1, TRIGRAM[g], DIRECTION[g]))
        .collect::<Vec<_>>()
        .join("、");
    Ok(report(
        "梅花易数起卦",
        vec![
            Some(format!(
                "{evidence}，动爻 {}（{}）",
                moving + 1,
                line_name(hex, moving)
            )),
            Some(table(&["阶段", "卦名", "体卦", "用卦", "体用生克"], rows)),
            Some(format!("先天数与后天方位　{compass}")),
        ],
        "体用沿用本卦动爻所在的上下卦位置，只列卦象与五行关系。",
    ))
}
