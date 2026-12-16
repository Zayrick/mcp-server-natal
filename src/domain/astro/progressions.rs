//! Secondary progressions and solar-arc directions.
//!
//! A secondary progression maps each year of life to one day after birth.
//! Solar-arc directions advance every natal point by the progressed Sun's
//! distance from the natal Sun.
use super::{ASPECTS, coordinates};
use crate::domain::shared::{
    Args, Arguments,
    datetime::{Birth, YEAR_DAYS, date, jan1, midnight, timestamp},
    ephemeris::{Angles, Epoch, NAMES, delta, norm, zodiac},
    markdown::{report, table},
};

/// Sun through Pluto; the mean nodes are omitted as moving points.
const BODIES: usize = 10;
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
/// Sampling step in real days for the event search. Each sign change of a
/// residual between samples is then refined by bisection.
const STEP: f64 = 5.0;
const BISECTIONS: usize = 24;

fn progressed_utc(birth: &Birth, utc: f64) -> f64 {
    birth.utc + (utc - birth.utc) / YEAR_DAYS
}

struct Target {
    name: &'static str,
    lon: f64,
}

struct Snapshot {
    progressed: [f64; 12],
    arc: f64,
    /// Solar-arc ASC and MC: the MC moves along the ecliptic and the ASC is
    /// recomputed from the directed MC's right ascension.
    directed: Option<[f64; 2]>,
}

fn snapshot(birth: &Birth, natal_sun: f64, angles: Option<&Angles>, utc: f64) -> Snapshot {
    let progressed = Epoch::new(progressed_utc(birth, utc)).all();
    let arc = norm(progressed[0] - natal_sun);
    Snapshot {
        directed: angles.map(|a| {
            let axes = a.directed(arc);
            [axes[1], axes[0]]
        }),
        arc,
        progressed,
    }
}

/// Moving point `index` of a technique: progressed body, or a natal point
/// directed by the solar arc. Natal targets list Sun through Pluto, then
/// ASC and MC, so indices past the bodies select the directed angles.
fn moving(snapshot: &Snapshot, natal: &[Target], technique: usize, index: usize) -> f64 {
    match (technique, snapshot.directed) {
        (0, _) => snapshot.progressed[index],
        (_, Some(angles)) if index >= BODIES => angles[index - BODIES],
        _ => norm(natal[index].lon + snapshot.arc),
    }
}

const TECHNIQUES: [&str; 2] = ["次限", "太阳弧"];

/// One aspect to test: labels for the row and a signed residual in degrees
/// that crosses zero when the aspect is exact.
struct Probe<'a> {
    technique: &'static str,
    mover: String,
    aspect: String,
    target: String,
    residual: Box<dyn Fn(&Snapshot) -> f64 + 'a>,
    /// Progressed body whose stations bound monotone search intervals.
    /// Solar arc, the directed angles and the arc itself never turn back.
    body: Option<usize>,
}

fn signs(angle: f64) -> &'static [f64] {
    if angle == 0.0 || angle == 180.0 {
        &[1.0]
    } else {
        &[1.0, -1.0]
    }
}

fn probes<'a>(natal: &'a [Target], movers: [usize; 2]) -> Vec<Probe<'a>> {
    let mut list = Vec::new();
    for (technique, &count) in movers.iter().enumerate() {
        for mover in 0..count {
            for (target_index, target) in natal.iter().enumerate() {
                // A progressed Jupiter through Pluto barely leaves its natal
                // degree. A solar-arc point other than the recomputed ASC
                // stands exactly one arc from its origin; those coincide for
                // every point and are reported once as an arc milestone.
                if mover == target_index
                    && ((technique == 0 && mover >= 5) || (technique == 1 && mover != BODIES))
                {
                    continue;
                }
                // The solar-arc Sun is the progressed Sun by definition.
                if technique == 1 && mover == 0 {
                    continue;
                }
                for (angle, label) in ASPECTS {
                    for &sign in signs(angle) {
                        list.push(Probe {
                            technique: TECHNIQUES[technique],
                            mover: if technique == 0 {
                                NAMES[mover]
                            } else {
                                natal[mover].name
                            }
                            .to_owned(),
                            aspect: format!("{label} {angle}°"),
                            target: format!("本命{}", target.name),
                            body: (technique == 0).then_some(mover),
                            residual: Box::new(move |s: &Snapshot| {
                                delta(
                                    moving(s, natal, technique, mover) - target.lon,
                                    sign * angle,
                                )
                            }),
                        });
                    }
                }
            }
        }
    }
    for (angle, label) in ASPECTS.into_iter().filter(|&(angle, _)| angle > 0.0) {
        list.push(Probe {
            technique: "太阳弧",
            mover: "全部推进点（ASC 除外）".into(),
            aspect: format!("{label} {angle}°"),
            target: "各自本命位置".into(),
            body: None,
            residual: Box::new(move |s: &Snapshot| delta(s.arc, angle)),
        });
    }
    list
}

/// Local calendar date of a UTC instant, truncated rather than rounded.
fn local_date(utc: f64, offset_hours: f64) -> String {
    // An integer Julian day is local noon of that civil date.
    date((utc + offset_hours / 24.0 + 0.5).floor())
}

/// Progressed longitude rate of `body` at real instant `utc`, from a
/// two-hour central difference in progressed time.
fn progressed_speed(birth: &Birth, body: usize, utc: f64) -> f64 {
    let (p, h) = (progressed_utc(birth, utc), 1.0 / 24.0);
    delta(
        Epoch::new(p + h).longitude(body),
        Epoch::new(p - h).longitude(body),
    )
}

/// Stations of a progressed body within the sample grid, by bisection on
/// the sign of its speed.
fn stations(birth: &Birth, body: usize, grid: &[f64]) -> Vec<f64> {
    let speeds = grid
        .iter()
        .map(|&t| progressed_speed(birth, body, t))
        .collect::<Vec<_>>();
    let mut found = Vec::new();
    for i in 1..grid.len() {
        if (speeds[i - 1] < 0.0) == (speeds[i] < 0.0) {
            continue;
        }
        let (mut a, mut b, sa) = (grid[i - 1], grid[i], speeds[i - 1] < 0.0);
        for _ in 0..BISECTIONS {
            let mid = 0.5 * (a + b);
            if (progressed_speed(birth, body, mid) < 0.0) == sa {
                a = mid;
            } else {
                b = mid;
            }
        }
        found.push(0.5 * (a + b));
    }
    found
}

/// Roots of a residual that is monotone between consecutive grid points.
fn roots(
    f: &dyn Fn(&Snapshot) -> f64,
    grid: &[(f64, Snapshot)],
    sample: &impl Fn(f64) -> Snapshot,
) -> Vec<f64> {
    let mut found = Vec::new();
    for pair in grid.windows(2) {
        let ((t0, s0), (t1, s1)) = (&pair[0], &pair[1]);
        let (mut t0, mut t1) = (*t0, *t1);
        let (r0, r1) = (f(s0), f(s1));
        // A jump of more than 90° is the ±180° wrap, not a crossing.
        // Zero counts at the left end only, so each window is [t0, t1).
        let crosses = r0 == 0.0 || (r1 != 0.0 && (r0 < 0.0) != (r1 < 0.0));
        if !crosses || (r1 - r0).abs() > 90.0 {
            continue;
        }
        let mut low = r0;
        for _ in 0..BISECTIONS {
            if low == 0.0 {
                break;
            }
            let mid = 0.5 * (t0 + t1);
            let r = f(&sample(mid));
            if (r < 0.0) == (low < 0.0) && r != 0.0 {
                (t0, low) = (mid, r);
            } else {
                t1 = mid;
            }
        }
        found.push(if low == 0.0 { t0 } else { 0.5 * (t0 + t1) });
    }
    found
}

fn events(
    birth: &Birth,
    probes: &[Probe],
    sample: impl Fn(f64) -> Snapshot,
    start: f64,
    end: f64,
) -> Vec<(f64, Vec<String>)> {
    let steps = ((end - start) / STEP).ceil() as usize;
    let times = (0..=steps)
        .map(|i| (start + i as f64 * STEP).min(end))
        .collect::<Vec<_>>();
    let base = times.iter().map(|&t| (t, sample(t))).collect::<Vec<_>>();
    // Mercury through Pluto can station; split their grids there so each
    // window holds at most one root.
    let grids = (0..BODIES)
        .map(|body| {
            let extra = if body >= 2 {
                stations(birth, body, &times)
            } else {
                Vec::new()
            };
            if extra.is_empty() {
                return None;
            }
            let mut grid = times.iter().chain(&extra).copied().collect::<Vec<_>>();
            grid.sort_by(f64::total_cmp);
            Some(grid.into_iter().map(|t| (t, sample(t))).collect::<Vec<_>>())
        })
        .collect::<Vec<_>>();
    let mut found = Vec::new();
    for probe in probes {
        let grid = probe
            .body
            .and_then(|b| grids[b].as_deref())
            .unwrap_or(&base);
        for utc in roots(&*probe.residual, grid, &sample) {
            if (start..end).contains(&utc) {
                found.push((
                    utc,
                    vec![
                        local_date(utc, birth.offset),
                        probe.technique.into(),
                        probe.mover.clone(),
                        probe.aspect.clone(),
                        probe.target.clone(),
                    ],
                ));
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

fn aspects_now(snapshot: &Snapshot, probes: &[Probe], orb: f64) -> Vec<Vec<String>> {
    probes
        .iter()
        .filter_map(|probe| {
            let error = (probe.residual)(snapshot).abs();
            (error <= orb).then(|| {
                vec![
                    probe.technique.into(),
                    probe.mover.clone(),
                    probe.aspect.clone(),
                    probe.target.clone(),
                    format!("{error:.3}°"),
                ]
            })
        })
        .collect()
}

pub fn progressions(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "birthDatetime")?;
    let target_local = midnight(args.required("targetDate")?)?;
    let target_midnight = target_local.get_julian_day().get_day();
    if target_midnight + 1.0 <= birth.local_jd() {
        return Err("targetDate 不可早于出生日".into());
    }
    // Local noon of the target date, or the birth instant on the birth day.
    let target = (target_midnight + 0.5 - birth.offset / 24.0).max(birth.utc);
    let year = target_local.get_year() as usize;
    let orb = args.number("orb").unwrap_or(1.0);
    let natal_lons = Epoch::new(birth.utc).all();
    let angles =
        coordinates(args)?.map(|(lat, lon)| Angles::new(birth.utc, lat, lon, natal_lons[0]));
    let mut natal: Vec<Target> = (0..BODIES)
        .map(|i| Target {
            name: NAMES[i],
            lon: natal_lons[i],
        })
        .collect();
    if let Some(a) = &angles {
        natal.push(Target {
            name: "ASC",
            lon: a.axes[1],
        });
        natal.push(Target {
            name: "MC",
            lon: a.axes[0],
        });
    }
    // Progressed bodies are Sun through Pluto; solar-arc directs every
    // natal point including the angles.
    let movers = [BODIES, natal.len()];

    let now = snapshot(&birth, natal_lons[0], angles.as_ref(), target);
    let p_utc = progressed_utc(&birth, target);
    let hour = 1.0 / 24.0;
    let (before, after) = (Epoch::new(p_utc - hour), Epoch::new(p_utc + hour));
    let rows = (0..BODIES)
        .map(|i| {
            let progressed = now.progressed[i];
            let retro = delta(after.longitude(i), before.longitude(i)) < 0.0;
            let changed = (natal_lons[i] / 30.0) as usize != (progressed / 30.0) as usize;
            vec![
                NAMES[i].into(),
                zodiac(natal_lons[i]),
                zodiac(progressed),
                if retro { "逆行" } else { "顺行" }.into(),
                if changed { "已换座" } else { "-" }.into(),
                zodiac(norm(natal_lons[i] + now.arc)),
            ]
        })
        .collect();
    let elongation = norm(now.progressed[1] - now.progressed[0]);
    let mut summary = vec![
        format!(
            "目标日 {}，年龄 {:.2} 岁，对应次限推运时刻 UTC {}",
            args.required("targetDate")?,
            (target - birth.utc) / YEAR_DAYS,
            timestamp(p_utc),
        ),
        format!(
            "太阳弧 {:.4}°；次限月相 {}（日月角距 {elongation:.2}°）",
            now.arc,
            PHASES[(elongation / 45.0) as usize % 8]
        ),
    ];
    if let (Some(a), Some([asc, mc])) = (&angles, now.directed) {
        summary.push(format!(
            "太阳弧四轴：MC {}，ASC {}；次限月亮落本命整宫第{}宫",
            zodiac(mc),
            zodiac(asc),
            a.house(now.progressed[1])
        ));
    }

    // Civil year bounds in local time, converted once to UTC.
    let zone = birth.offset / 24.0;
    let start = (jan1(year)? - zone).max(birth.utc);
    let end = jan1(year + 1)? - zone;
    let probes = probes(&natal, movers);
    let sample = |utc| snapshot(&birth, natal_lons[0], angles.as_ref(), utc);
    let event_rows = events(&birth, &probes, sample, start, end)
        .into_iter()
        .map(|(_, row)| row)
        .collect::<Vec<_>>();

    Ok(report(
        "次限推运与太阳弧",
        vec![
            Some(summary.join("\n\n")),
            Some(table(
                &[
                    "星体",
                    "本命位置",
                    "次限位置",
                    "次限运行",
                    "次限换座",
                    "太阳弧位置",
                ],
                rows,
            )),
            Some(format!(
                "目标日推运相位（取当地正午与出生时刻中较晚者；容许度 {orb}°）"
            )),
            Some(table(
                &["技法", "推运点", "相位", "本命点", "误差"],
                aspects_now(&now, &probes, orb),
            )),
            Some(format!("{year} 年内精确成相")),
            Some(table(
                &["当地日期", "技法", "推运点", "相位", "本命点"],
                event_rows,
            )),
        ],
        "次限推运按出生后一天对应一年，每年 365.2425 天；太阳弧取次限太阳与本命太阳之差，推进全部本命点。四轴须有经纬度，太阳弧 MC 沿黄道推进，ASC 由推进后的中天赤经与出生地纬度求出。太阳弧达到 60°、90°、120°、180° 时，除 ASC 外的推进点同时与各自本命位置成相，合并为一行；太阳弧太阳即次限太阳，只按次限列出。只列主要相位。",
    ))
}
