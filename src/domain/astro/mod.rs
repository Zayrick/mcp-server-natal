mod firdaria;
mod relocation;
mod transits;

use super::shared::{
    Args, Arguments,
    datetime::{Birth, timestamp},
    ephemeris::{AXES, Angles, Epoch, NAMES, delta, zodiac},
    markdown::{report, table},
};
pub(super) use firdaria::firdaria;
pub(super) use relocation::relocation;
pub(super) use transits::transits;

const ASPECTS: [(f64, &str); 5] = [
    (0.0, "合"),
    (60.0, "六合"),
    (90.0, "刑"),
    (120.0, "拱"),
    (180.0, "冲"),
];

fn coordinates(args: &Args) -> Result<Option<(f64, f64)>, String> {
    match (args.number("lat"), args.number("lon")) {
        (Some(lat), Some(lon))
            if (-66.5..=66.5).contains(&lat) && (-180.0..=180.0).contains(&lon) =>
        {
            Ok(Some((lat, lon)))
        }
        (None, None) => Ok(None),
        _ => Err("请成对提供有效的 lat 与 lon".into()),
    }
}

fn positions(utc: f64, lons: &[f64; 12], angles: Option<&Angles>) -> String {
    let (before, after) = (Epoch::new(utc - 0.5), Epoch::new(utc + 0.5));
    let rows = lons
        .iter()
        .enumerate()
        .map(|(i, &lon)| {
            let retro = delta(after.longitude(i), before.longitude(i)) < 0.0;
            let house = angles
                .map(|a| format!("第{}宫", a.house(lon)))
                .unwrap_or_default();
            vec![
                NAMES[i].into(),
                format!("{lon:.5}°"),
                zodiac(lon),
                if retro { "逆行" } else { "顺行" }.into(),
                house,
            ]
        })
        .collect();
    table(&["星体", "热带黄经", "星座度数", "运行", "整宫"], rows)
}

pub fn natal(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "datetime")?;
    let lons = Epoch::new(birth.utc).all();
    let angles = coordinates(args)?.map(|(lat, lon)| Angles::new(birth.utc, lat, lon, lons[0]));
    let orb = args.number("orb").unwrap_or(6.0);
    let mut aspects = Vec::new();
    for (i, lon) in lons.iter().enumerate() {
        for j in i + 1..lons.len() {
            let distance = delta(*lon, lons[j]).abs();
            for (angle, label) in ASPECTS {
                let error = (distance - angle).abs();
                if error <= orb {
                    aspects.push(vec![
                        NAMES[i].into(),
                        format!("{label} {angle}°"),
                        NAMES[j].into(),
                        format!("{error:.3}°"),
                    ])
                }
            }
        }
    }
    let axes = angles.as_ref().map(|a| {
        let text = AXES
            .iter()
            .zip(a.axes)
            .map(|(name, lon)| format!("{name} {}", zodiac(lon)))
            .collect::<Vec<_>>()
            .join("，");
        format!(
            "{text}，{}盘（isDayChart = {}）",
            if a.day { "昼" } else { "夜" },
            a.day
        )
    });
    Ok(report(
        "西洋占星本命盘",
        vec![
            Some(format!(
                "UTC {}，当地偏移 {:+} 小时，主要相位容许度 {orb}°",
                timestamp(birth.utc),
                birth.offset
            )),
            axes,
            Some(positions(birth.utc, &lons, angles.as_ref())),
            Some(table(&["星体", "相位", "星体", "误差"], aspects)),
        ],
        "使用地心热带黄经与平均交点。四轴与整宫须有经纬度，相位仅为角距记录。",
    ))
}
