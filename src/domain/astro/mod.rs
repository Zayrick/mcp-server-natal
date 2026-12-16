mod firdaria;
mod natal;
mod progressions;
mod relocation;
mod transits;

use super::shared::{
    Args, Arguments,
    ephemeris::{Angles, Epoch, NAMES, delta, zodiac},
    markdown::table,
};
pub(super) use firdaria::firdaria;
pub(super) use natal::natal;
pub(super) use progressions::progressions;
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

/// Domicile signs, Sun through Pluto (Aries = 0). Uranus, Neptune and Pluto
/// use their modern rulerships.
const DOMICILE: [&[usize]; 10] = [
    &[4],
    &[3],
    &[2, 5],
    &[1, 6],
    &[0, 7],
    &[8, 11],
    &[9, 10],
    &[10],
    &[11],
    &[7],
];
/// Exaltation signs of the seven traditional planets.
const EXALTATION: [usize; 7] = [0, 1, 5, 11, 9, 3, 6];
/// Traditional sign rulers as body indices, followed by the modern co-ruler where one exists.
const RULERS: [(usize, Option<usize>); 12] = [
    (4, None),
    (3, None),
    (2, None),
    (1, None),
    (0, None),
    (2, None),
    (3, None),
    (4, Some(9)),
    (5, None),
    (6, None),
    (6, Some(7)),
    (5, Some(8)),
];

/// Essential dignity of a body (Sun = 0 … Pluto = 9) in a sign.
fn dignity(body: usize, sign: usize) -> &'static str {
    if DOMICILE[body].contains(&sign) {
        "入庙"
    } else if EXALTATION.get(body) == Some(&sign) {
        "擢升"
    } else if DOMICILE[body].contains(&((sign + 6) % 12)) {
        "失势"
    } else if EXALTATION.get(body) == Some(&((sign + 6) % 12)) {
        "落陷"
    } else {
        "-"
    }
}

fn ruler(sign: usize) -> String {
    match RULERS[sign] {
        (classic, Some(modern)) => format!("{}/{}", NAMES[classic], NAMES[modern]),
        (classic, None) => NAMES[classic].to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dignities_and_rulers() {
        assert_eq!(dignity(0, 4), "入庙");
        assert_eq!(dignity(0, 0), "擢升");
        assert_eq!(dignity(0, 10), "失势");
        assert_eq!(dignity(0, 6), "落陷");
        assert_eq!(dignity(4, 9), "擢升");
        assert_eq!(dignity(9, 7), "入庙");
        assert_eq!(dignity(9, 1), "失势");
        assert_eq!(dignity(7, 6), "-");
        assert_eq!(ruler(0), "火星");
        assert_eq!(ruler(7), "火星/冥王星");
        assert_eq!(ruler(11), "木星/海王星");
    }
}
