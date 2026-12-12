use super::{coordinates, positions};
use crate::domain::shared::{
    Args, Arguments,
    datetime::{Birth, YEAR_DAYS, timestamp},
    ephemeris::{AXES, Angles, Epoch, NAMES, delta, solar_return, sun_apparent_longitude, zodiac},
    markdown::{report, table},
};

type City<'a> = (&'a str, f64, f64);

#[rustfmt::skip]
const CITIES:[City;18]=[
    ("旧金山",37.77,-122.42),("西雅图",47.61,-122.33),("纽约",40.71,-74.01),
    ("多伦多",43.65,-79.38),("温哥华",49.28,-123.12),("伦敦",51.51,-0.13),
    ("都柏林",53.35,-6.26),("阿姆斯特丹",52.37,4.90),("柏林",52.52,13.40),
    ("慕尼黑",48.14,11.58),("苏黎世",47.37,8.54),("斯德哥尔摩",59.33,18.07),
    ("迪拜",25.20,55.27),("新加坡",1.35,103.82),("东京",35.68,139.69),
    ("悉尼",-33.87,151.21),("墨尔本",-37.81,144.96),("奥克兰",-36.85,174.76)
];

fn cities(args: &Args) -> Result<Vec<City<'_>>, String> {
    let Some(list) = args.get("cities") else {
        return Ok(CITIES.to_vec());
    };
    list.as_array()
        .ok_or("cities 应为数组")?
        .iter()
        .map(|value| {
            let obj = value.as_object().ok_or("城市应为对象")?;
            let name = obj.required("name")?.trim();
            if name.is_empty() {
                return Err("城市 name 不可为空".into());
            }
            let (lat, lon) = coordinates(obj)?.ok_or("城市缺少经纬度")?;
            Ok((name, lat, lon))
        })
        .collect()
}

fn city_row((name, lat, lon): City, utc: f64, lons: &[f64; 12], orb: f64) -> Vec<String> {
    let angles = Angles::new(utc, lat, lon, lons[0]);
    let mut hits = Vec::new();
    let mut houses = [Vec::new(), Vec::new()];
    for (&body, &longitude) in NAMES.iter().zip(lons) {
        for (axis, angle) in AXES.iter().zip(angles.axes) {
            let error = delta(longitude, angle).abs();
            if error <= orb {
                hits.push(format!("{body}合{axis} {error:.3}°"))
            }
        }
        let house = angles.house(longitude);
        if matches!(house, 9 | 10) {
            houses[house - 9].push(body)
        }
    }
    vec![
        // City names are the only free-form input inserted in a result.
        // Preserve a literal backslash before the table's own pipe escape.
        name.replace('\\', "\\\\")
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;"),
        format!("{lat:.2}, {lon:.2}"),
        zodiac(angles.axes[0]),
        zodiac(angles.axes[1]),
        hits.join("、"),
        houses[0].join("、"),
        houses[1].join("、"),
    ]
}

pub fn relocation(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "birthDatetime")?;
    let orb = args.number("angleOrb").unwrap_or(6.5);
    let year = args.integer("solarReturnYear");
    let sun = sun_apparent_longitude(birth.utc);
    let (utc, label) = if let Some(y) = year {
        let seed = birth.utc + (y as f64 - birth.year() as f64) * YEAR_DAYS;
        let utc = solar_return(sun, seed)?;
        let error = delta(sun_apparent_longitude(utc), sun).abs();
        (utc, format!("SR{y} 太阳返照，太阳黄经残差 {error:.8}°"))
    } else {
        (birth.utc, "本命盘".into())
    };
    let lons = Epoch::new(utc).all();
    let rows = cities(args)?
        .into_iter()
        .map(|city| city_row(city, utc, &lons, orb))
        .collect();
    Ok(report(
        "太阳返照与ACG地理重定位",
        vec![
            Some(format!(
                "{label}，UTC {}，轴线容许度 {orb}°",
                timestamp(utc)
            )),
            year.map(|_| positions(utc, &lons, None)),
            Some(table(
                &[
                    "城市",
                    "纬度, 经度",
                    "MC",
                    "ASC",
                    "轴线合相与误差",
                    "第9宫",
                    "第10宫",
                ],
                rows,
            )),
        ],
        "所有城市使用同一 UTC 时刻。仅列轴线与整宫位置，不作城市评分或移居建议。",
    ))
}
