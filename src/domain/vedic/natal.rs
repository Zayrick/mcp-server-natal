//! Sidereal (Lahiri) birth chart: Rashi (D1) with whole-sign houses and the
//! Navamsa (D9).
use super::{EN, NAKSHATRAS, ZH};
use crate::domain::shared::{
    Args, Arguments,
    datetime::{Birth, timestamp},
    ephemeris::{Angles, Epoch, delta, lahiri, norm},
    markdown::{report, table},
};

const RASHI: [&str; 12] = [
    "Mesha/白羊",
    "Vrishabha/金牛",
    "Mithuna/双子",
    "Karka/巨蟹",
    "Simha/狮子",
    "Kanya/处女",
    "Tula/天秤",
    "Vrischika/天蝎",
    "Dhanu/射手",
    "Makara/摩羯",
    "Kumbha/水瓶",
    "Meena/双鱼",
];

/// Navagraha in the traditional order, with their tropical ephemeris index.
const GRAHA: [(&str, usize); 9] = [
    ("Surya/太阳", 0),
    ("Chandra/月亮", 1),
    ("Mangala/火星", 4),
    ("Budha/水星", 2),
    ("Guru/木星", 5),
    ("Shukra/金星", 3),
    ("Shani/土星", 6),
    ("Rahu/罗睺", 10),
    ("Ketu/计都", 11),
];
/// Sign lords as graha indices: Mars, Venus, Mercury, Moon, Sun, Mercury,
/// Venus, Mars, Jupiter, Saturn, Saturn, Jupiter.
const LORD: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];
/// Exaltation sign and degree of the seven planets (BPHS 3.49–50).
const EXALTATION: [(usize, f64); 7] = [
    (0, 10.0),
    (1, 3.0),
    (9, 28.0),
    (5, 15.0),
    (3, 5.0),
    (11, 27.0),
    (6, 20.0),
];
/// Moolatrikona sign and degree range (BPHS 3.51–54).
const MOOLATRIKONA: [(usize, f64, f64); 7] = [
    (4, 0.0, 20.0),
    (1, 3.0, 30.0),
    (0, 0.0, 12.0),
    (5, 15.0, 20.0),
    (8, 0.0, 10.0),
    (6, 0.0, 15.0),
    (10, 0.0, 20.0),
];

fn sign(lon: f64) -> usize {
    (norm(lon) / 30.0) as usize % 12
}

fn degrees(lon: f64) -> String {
    let minutes = (norm(lon) * 60.0).floor() as usize % 21600;
    format!("{:02}°{:02}'", minutes / 60 % 30, minutes % 60)
}

/// Navamsa sign: each sign holds nine 3°20' parts counted continuously
/// from Aries, so fire signs start at Aries, earth at Capricorn, air at
/// Libra and water at Cancer.
fn navamsa(lon: f64) -> usize {
    (norm(lon) / (30.0 / 9.0)) as usize % 12
}

fn dignity(graha: usize, lon: f64) -> &'static str {
    let Some(&(exalted, _)) = EXALTATION.get(graha) else {
        return "-";
    };
    let (s, d) = (sign(lon), norm(lon) % 30.0);
    let (mt_sign, from, to) = MOOLATRIKONA[graha];
    // The Moon and Mercury share their exaltation and moolatrikona sign:
    // exaltation holds only before the moolatrikona degrees (Taurus 0–3°,
    // Virgo 0–15°), and Mercury's own-sign degrees follow it (Virgo 20–30°).
    let in_mt = s == mt_sign && (from..to).contains(&d);
    if s == exalted && !(s == mt_sign && d >= from) {
        "入旺"
    } else if s == (exalted + 6) % 12 {
        "落陷"
    } else if in_mt {
        "三分旺"
    } else if LORD[s] == graha {
        "入庙"
    } else {
        "-"
    }
}

fn nakshatra(lon: f64) -> (usize, usize) {
    let position = norm(lon) / (40.0 / 3.0);
    let mansion = position.floor() as usize % 27;
    (mansion, (position.fract() * 4.0).floor() as usize + 1)
}

pub fn natal(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "birthDatetime")?;
    let aya = lahiri(birth.utc);
    let tropical = Epoch::new(birth.utc).all();
    // A two-hour central difference keeps the sign right close to a station.
    let hour = 1.0 / 24.0;
    let (before, after) = (Epoch::new(birth.utc - hour), Epoch::new(birth.utc + hour));
    // Sidereal motion: remove each instant's own ayanamsa, so a planet near
    // a station is judged after precession, as in a sidereal ephemeris.
    let (aya_before, aya_after) = (lahiri(birth.utc - hour), lahiri(birth.utc + hour));
    let sidereal: Vec<f64> = GRAHA
        .iter()
        .map(|&(_, i)| norm(tropical[i] - aya))
        .collect();
    let lagna = match (args.number("lat"), args.number("lon")) {
        (Some(lat), Some(lon)) => Some(norm(
            Angles::new(birth.utc, lat, lon, tropical[0]).axes[1] - aya,
        )),
        (None, None) => None,
        _ => return Err("请成对提供有效的 lat 与 lon".into()),
    };

    let house = |lon: f64| lagna.map(|l| (sign(lon) + 12 - sign(l)) % 12 + 1);
    let mut rows = Vec::new();
    if let Some(l) = lagna {
        let (mansion, pada) = nakshatra(l);
        rows.push(vec![
            "Lagna/上升".into(),
            format!("{l:.5}°"),
            RASHI[sign(l)].into(),
            degrees(l),
            format!("{} {pada}", NAKSHATRAS[mansion]),
            format!("{}/{}", EN[mansion % 9], ZH[mansion % 9]),
            "-".into(),
            "-".into(),
            "1".into(),
            RASHI[navamsa(l)].into(),
        ]);
    }
    for (g, &(name, index)) in GRAHA.iter().enumerate() {
        let lon = sidereal[g];
        let (mansion, pada) = nakshatra(lon);
        let retro = index > 1
            && delta(
                after.longitude(index) - aya_after,
                before.longitude(index) - aya_before,
            ) < 0.0;
        rows.push(vec![
            name.into(),
            format!("{lon:.5}°"),
            RASHI[sign(lon)].into(),
            degrees(lon),
            format!("{} {pada}", NAKSHATRAS[mansion]),
            format!("{}/{}", EN[mansion % 9], ZH[mansion % 9]),
            if retro { "逆行" } else { "顺行" }.into(),
            dignity(g, lon).into(),
            house(lon).map_or_else(|| "-".into(), |h| h.to_string()),
            RASHI[navamsa(lon)].into(),
        ]);
    }

    // Jaimini chara atmakaraka among the seven planets: highest degree in sign.
    let atmakaraka = (0..7)
        .max_by(|&a, &b| (sidereal[a] % 30.0).total_cmp(&(sidereal[b] % 30.0)))
        .unwrap_or(0);
    let (moon_mansion, moon_pada) = nakshatra(sidereal[1]);
    let mut summary = vec![
        format!(
            "UTC {}，Lahiri 岁差 {aya:.5}°，当地偏移 {:+} 小时",
            timestamp(birth.utc),
            birth.offset
        ),
        format!(
            "月亮星座（Rashi）{}，出生月宿（Janma Nakshatra）{} Pada {moon_pada}，灵魂星（Atmakaraka）{}",
            RASHI[sign(sidereal[1])],
            NAKSHATRAS[moon_mansion],
            GRAHA[atmakaraka].0
        ),
    ];

    let houses = lagna.map(|l| {
        let first = sign(l);
        summary.push(format!(
            "上升 {} {}，上升主星 {} 落第{}宫",
            RASHI[first],
            degrees(l),
            GRAHA[LORD[first]].0,
            house(sidereal[LORD[first]]).unwrap_or(1)
        ));
        table(
            &["宫", "星座", "宫主星", "宫内星曜"],
            (0..12)
                .map(|h| {
                    let s = (first + h) % 12;
                    let occupants = GRAHA
                        .iter()
                        .zip(&sidereal)
                        .filter(|(_, lon)| sign(**lon) == s)
                        .map(|((name, _), _)| *name)
                        .collect::<Vec<_>>();
                    vec![
                        format!("第{}宫", h + 1),
                        RASHI[s].into(),
                        GRAHA[LORD[s]].0.into(),
                        if occupants.is_empty() {
                            "-".into()
                        } else {
                            occupants.join("、")
                        },
                    ]
                })
                .collect(),
        )
    });

    Ok(report(
        "印度占星本命盘",
        vec![
            Some(summary.join("\n\n")),
            Some(table(
                &[
                    "星曜",
                    "恒星黄经",
                    "星座",
                    "度数",
                    "月宿 Pada",
                    "月宿主星",
                    "运行",
                    "尊贵",
                    "宫",
                    "D9 九分盘",
                ],
                rows,
            )),
            houses,
        ],
        "恒星黄道取 Lahiri 岁差，罗睺、计都为平均交点。宫位为以上升星座起第1宫的整宫制，须有经纬度。尊贵按 BPHS 的入旺、落陷、三分旺与入庙，罗睺、计都不论。灵魂星按七星的星座内度数最高者。",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navamsa_and_dignity_boundaries() {
        // 0° Aries starts at Aries; 0° Taurus starts at Capricorn;
        // 0° Gemini at Libra; 0° Cancer at Cancer.
        assert_eq!(navamsa(0.0), 0);
        assert_eq!(navamsa(30.0), 9);
        assert_eq!(navamsa(60.0), 6);
        assert_eq!(navamsa(90.0), 3);
        assert_eq!(navamsa(29.99), 8);
        assert_eq!(dignity(3, 150.0 + 10.0), "入旺");
        assert_eq!(dignity(3, 150.0 + 17.0), "三分旺");
        assert_eq!(dignity(3, 150.0 + 25.0), "入庙");
        assert_eq!(dignity(1, 30.0 + 2.0), "入旺");
        assert_eq!(dignity(1, 30.0 + 10.0), "三分旺");
        assert_eq!(dignity(0, 180.0 + 5.0), "落陷");
        assert_eq!(dignity(6, 300.0 + 25.0), "入庙");
        assert_eq!(dignity(7, 30.0), "-");
        assert_eq!(nakshatra(0.0), (0, 1));
        assert_eq!(nakshatra(359.99), (26, 4));
    }
}
