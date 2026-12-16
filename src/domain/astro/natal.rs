//! Natal chart: positions, dignities, balance, lots and aspects.
use super::{ASPECTS, coordinates, dignity, ruler};
use crate::domain::shared::{
    Args, Arguments,
    datetime::{Birth, timestamp},
    ephemeris::{AXES, Angles, Epoch, NAMES, delta, norm, sign, zodiac},
    markdown::{report, table},
};

const MINOR_ASPECTS: [(f64, &str); 4] = [
    (30.0, "半六合"),
    (45.0, "半刑"),
    (135.0, "补八分"),
    (150.0, "梅花"),
];
const MINOR_ORB: f64 = 2.0;
/// Residual below which an aspect is reported as exact, in degrees.
const EXACT: f64 = 0.0005;
const ELEMENTS: [&str; 4] = ["火", "土", "风", "水"];
const MODES: [&str; 3] = ["基本", "固定", "变动"];
const PHASES: [&str; 8] = [
    "新月",
    "蛾眉月",
    "上弦月",
    "盈凸月",
    "满月",
    "亏凸月",
    "下弦月",
    "残月",
];
/// Sun through Pluto. The lunar nodes are points, not planets, and are left
/// out of dignities and the element and mode balance.
const PLANET_COUNT: usize = 10;

enum Houses {
    WholeSign,
    Placidus([f64; 12]),
}

impl Houses {
    fn label(&self) -> &'static str {
        match self {
            Self::WholeSign => "整宫制",
            Self::Placidus(_) => "Placidus",
        }
    }
    fn house(&self, angles: &Angles, lon: f64) -> usize {
        match self {
            Self::WholeSign => angles.house(lon),
            Self::Placidus(cusps) => {
                (0..12)
                    .find(|&i| {
                        let span = norm(cusps[(i + 1) % 12] - cusps[i]);
                        norm(lon - cusps[i]) < span
                    })
                    .unwrap_or(0)
                    + 1
            }
        }
    }
}

struct Point {
    name: &'static str,
    lon: f64,
    /// Instantaneous longitude rate in degrees per day; none for the axes.
    speed: Option<f64>,
}

fn aspect_rows(points: &[Point], orb: f64, minor: bool) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for (i, a) in points.iter().enumerate() {
        for b in &points[i + 1..] {
            let is_axis = |p: &Point| p.speed.is_none();
            // The nodes are always opposite and two axes are fixed relative
            // to each other; neither pair carries information.
            if (a.name == "北交点" && b.name == "南交点") || (is_axis(a) && is_axis(b)) {
                continue;
            }
            let signed = delta(a.lon, b.lon);
            let distance = signed.abs();
            let majors = ASPECTS.iter().map(|&(angle, label)| (angle, label, orb));
            let minors = MINOR_ASPECTS
                .iter()
                .filter(|_| minor)
                .map(|&(angle, label)| (angle, label, MINOR_ORB));
            for (angle, label, limit) in majors.chain(minors) {
                let error = (distance - angle).abs();
                if error > limit {
                    continue;
                }
                let motion = match (a.speed, b.speed) {
                    (Some(va), Some(vb)) => motion(distance - angle, signed, va - vb),
                    _ => "-",
                };
                rows.push(vec![
                    a.name.into(),
                    format!("{label} {angle}°"),
                    b.name.into(),
                    format!("{error:.3}°"),
                    motion.into(),
                ]);
            }
        }
    }
    rows
}

/// Applying when the signed aspect residual shrinks under the current
/// relative motion. `signed` is the wrapped separation a − b; the rate of
/// the unsigned separation is its sign times the relative speed.
fn motion(residual: f64, signed: f64, relative_speed: f64) -> &'static str {
    if residual.abs() < EXACT {
        return "精确";
    }
    let rate = signed.signum() * relative_speed;
    if residual * rate < 0.0 {
        "入相"
    } else {
        "出相"
    }
}

fn balance(lons: &[f64]) -> String {
    let mut elements: [Vec<&str>; 4] = Default::default();
    let mut modes: [Vec<&str>; 3] = Default::default();
    for (i, &lon) in lons.iter().take(PLANET_COUNT).enumerate() {
        elements[sign(lon) % 4].push(NAMES[i]);
        modes[sign(lon) % 3].push(NAMES[i]);
    }
    let rows = ELEMENTS
        .iter()
        .zip(&elements)
        .map(|(name, bodies)| {
            vec![
                format!("{name}象"),
                bodies.len().to_string(),
                bodies.join("、"),
            ]
        })
        .chain(MODES.iter().zip(&modes).map(|(name, bodies)| {
            vec![
                format!("{name}宫"),
                bodies.len().to_string(),
                bodies.join("、"),
            ]
        }))
        .collect();
    table(&["分类", "数量", "星体（太阳至冥王星）"], rows)
}

fn phase(sun: f64, moon: f64) -> String {
    let elongation = norm(moon - sun);
    format!(
        "月相 {}（日月角距 {elongation:.2}°，{}）",
        PHASES[(elongation / 45.0) as usize % 8],
        if elongation < 180.0 { "盈" } else { "亏" }
    )
}

pub fn natal(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "datetime")?;
    let lons = Epoch::new(birth.utc).all();
    let hour = 1.0 / 24.0;
    let (early, late) = (
        Epoch::new(birth.utc - hour).all(),
        Epoch::new(birth.utc + hour).all(),
    );
    let angles = coordinates(args)?.map(|(lat, lon)| Angles::new(birth.utc, lat, lon, lons[0]));
    let houses = match args.text("houseSystem").unwrap_or("whole_sign") {
        "placidus" => {
            let angles = angles
                .as_ref()
                .ok_or("houseSystem=placidus 需要 lat 与 lon")?;
            Houses::Placidus(angles.placidus())
        }
        _ => Houses::WholeSign,
    };
    let orb = args.number("orb").unwrap_or(6.0);
    let minor = args.flag("includeMinorAspects").unwrap_or(false);

    let rows = lons
        .iter()
        .enumerate()
        .map(|(i, &lon)| {
            let retro = delta(late[i], early[i]) < 0.0;
            vec![
                NAMES[i].into(),
                format!("{lon:.5}°"),
                zodiac(lon),
                if retro { "逆行" } else { "顺行" }.into(),
                if i < PLANET_COUNT {
                    dignity(i, sign(lon))
                } else {
                    "-"
                }
                .into(),
                ruler(sign(lon)),
                angles
                    .as_ref()
                    .map(|a| format!("第{}宫", houses.house(a, lon)))
                    .unwrap_or_default(),
            ]
        })
        .collect();

    let mut points: Vec<Point> = (0..lons.len())
        .map(|i| Point {
            name: NAMES[i],
            lon: lons[i],
            speed: Some(delta(late[i], early[i]) / (2.0 * hour)),
        })
        .collect();
    let mut summary = vec![phase(lons[0], lons[1])];
    let mut cusps = None;
    if let Some(a) = &angles {
        points.push(Point {
            name: "ASC",
            lon: a.axes[1],
            speed: None,
        });
        points.push(Point {
            name: "MC",
            lon: a.axes[0],
            speed: None,
        });
        let axes = AXES
            .iter()
            .zip(a.axes)
            .map(|(name, lon)| format!("{name} {}", zodiac(lon)))
            .collect::<Vec<_>>()
            .join("，");
        summary.insert(
            0,
            format!(
                "{axes}，{}盘（isDayChart = {}）",
                if a.day { "昼" } else { "夜" },
                a.day
            ),
        );
        let fortune = if a.day {
            a.axes[1] + lons[1] - lons[0]
        } else {
            a.axes[1] + lons[0] - lons[1]
        };
        summary.push(format!(
            "命主星（上升守护）{}，福点 {} 第{}宫，分宫 {}",
            ruler(sign(a.axes[1])),
            zodiac(fortune),
            houses.house(a, norm(fortune)),
            houses.label()
        ));
        if let Houses::Placidus(c) = &houses {
            cusps = Some(table(
                &["宫头", "星座度数", "宫头守护"],
                c.iter()
                    .enumerate()
                    .map(|(i, &lon)| vec![format!("第{}宫", i + 1), zodiac(lon), ruler(sign(lon))])
                    .collect(),
            ));
        }
    }

    Ok(report(
        "西洋占星本命盘",
        vec![
            Some(format!(
                "UTC {}，当地偏移 {:+} 小时，主要相位容许度 {orb}°{}",
                timestamp(birth.utc),
                birth.offset,
                if minor {
                    format!("，次要相位容许度 {MINOR_ORB}°")
                } else {
                    String::new()
                }
            )),
            Some(summary.join("\n\n")),
            Some(table(
                &[
                    "星体",
                    "热带黄经",
                    "星座度数",
                    "运行",
                    "必然尊贵",
                    "星座守护",
                    "宫位",
                ],
                rows,
            )),
            cusps,
            Some(balance(&lons)),
            Some(table(
                &["星体", "相位", "星体", "误差", "入出相"],
                aspect_rows(&points, orb, minor),
            )),
        ],
        "使用地心热带黄经与平均交点。四轴、宫位与福点须有经纬度。必然尊贵按传统七星的入庙、擢升、失势、落陷，外行星只列现代守护的入庙与失势。相位仅为角距记录，入出相按出生时刻前后一小时求得的相对角速度判断，误差小于 0.0005° 记为精确，与四轴的相位不标入出相。",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applying_follows_the_relative_motion() {
        // Moon (faster) 0.1° behind the Sun: a closing conjunction.
        assert_eq!(motion(0.1, -0.1, 12.0), "入相");
        // Moon 0.04° past the Sun and pulling away.
        assert_eq!(motion(0.04, 0.04, 12.0), "出相");
        // Square: separation 89.5° and widening applies toward 90°.
        assert_eq!(motion(-0.5, 89.5, 1.0), "入相");
        assert_eq!(motion(-0.5, -89.5, 1.0), "出相");
        // Opposition approached from 179.8°.
        assert_eq!(motion(-0.2, 179.8, 0.5), "入相");
        assert_eq!(motion(0.0001, 3.0, 1.0), "精确");
    }

    #[test]
    fn lunar_phase_names() {
        assert_eq!(phase(0.0, 10.0), "月相 新月（日月角距 10.00°，盈）");
        assert_eq!(phase(100.0, 290.0), "月相 满月（日月角距 190.00°，亏）");
    }
}
