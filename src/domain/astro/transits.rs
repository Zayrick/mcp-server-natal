use super::ASPECTS;
use crate::domain::shared::{
    Args, Arguments,
    datetime::{Birth, date, jan1, midnight, timestamp},
    ephemeris::{DEFAULT_TRANSITS, Epoch, NAMES, PLANETS, delta, eclipses, retrograde, zodiac},
    markdown::{report, table},
};
use tyme4rs::tyme::solar::{SolarMonth, SolarTime};

fn window(args: &Args) -> Result<(f64, f64), String> {
    if let Some(year) = args.integer("year") {
        args.reject(&["startDate", "endDate"])?;
        return Ok((jan1(year)?, jan1(year + 1)?));
    }
    let start = midnight(args.required("startDate")?)?;
    let end = midnight(args.required("endDate")?)?;
    let (y, m, d) = (start.get_year() + 5, start.get_month(), start.get_day());
    let last_day = SolarMonth::new(y, m)?.get_day_count();
    let anniversary = SolarTime::new(y, m, d.min(last_day), 0, 0, 0)?
        .get_julian_day()
        .get_day();
    let (lo, hi) = (
        start.get_julian_day().get_day(),
        end.get_julian_day().get_day() + 1.0,
    );
    if hi <= lo || hi > anniversary {
        return Err("日期区间须为正序，含首尾最多五年".into());
    }
    Ok((lo, hi))
}

fn selection(args: &Args) -> Result<Vec<usize>, String> {
    let names = if let Some(values) = args.get("transitPlanets") {
        values
            .as_array()
            .ok_or("transitPlanets 应为数组")?
            .iter()
            .filter_map(|v| v.as_str())
            .collect()
    } else {
        DEFAULT_TRANSITS.to_vec()
    };
    names
        .iter()
        .map(|name| {
            PLANETS
                .iter()
                .position(|p| p == name)
                .ok_or_else(|| "不支持的行运星体".into())
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Sample {
    utc: f64,
    lon: f64,
}

impl Sample {
    fn at(utc: f64, body: usize) -> Self {
        Self {
            utc,
            lon: Epoch::new(utc).longitude(body),
        }
    }
}

struct Hit {
    time: Sample,
    body: usize,
    target: usize,
    aspect: &'static str,
    error: f64,
    kind: &'static str,
}

// Interpolate in unwrapped longitude. Both endpoints are on the same
// monotone arc, even when the arc passes through 0 Aries.
fn crossing(body: usize, mut left: Sample, mut right: Sample, goal: f64) -> Sample {
    for _ in 0..8 {
        let width = delta(right.lon, left.lon);
        if width.abs() < 1e-10 {
            break;
        }
        let part = (delta(goal, left.lon) / width).clamp(0.0, 1.0);
        let time = left.utc + part * (right.utc - left.utc);
        let next = Sample::at(time, body);
        let error = delta(next.lon, goal);
        if error.abs() < 1e-8 {
            return next;
        }
        if error * width < 0.0 {
            left = next
        } else {
            right = next
        }
    }
    if delta(left.lon, goal).abs() < delta(right.lon, goal).abs() {
        left
    } else {
        right
    }
}

fn station(body: usize, mid: Sample, before: f64, after: f64) -> Sample {
    let mut t = mid.utc - (before + after) / (2.0 * (after - before));
    for _ in 0..3 {
        let lon = Sample::at(t, body).lon;
        let a = delta(lon, Sample::at(t - 0.25, body).lon);
        let b = delta(Sample::at(t + 0.25, body).lon, lon);
        if (b - a).abs() < 1e-10 {
            break;
        }
        t -= 0.125 * (a + b) / (b - a);
    }
    Sample::at(t, body)
}

// This supplementary table tracks the same 1° corridor used for
// outer-planet station alerts. Its edges are not exact aspects.
struct Edge {
    utc: f64,
    body: usize,
    target: usize,
    aspect: &'static str,
    entering: bool,
}

struct Scan {
    start: f64,
    end: f64,
    orb: f64,
    natal: [f64; 12],
    hits: Vec<Hit>,
    edges: Vec<Edge>,
}

impl Scan {
    fn record_station(&mut self, body: usize, point: Sample, turns_up: bool) {
        if !(self.start..self.end).contains(&point.utc) {
            return;
        }
        for (target, &lon) in self.natal[..11].iter().enumerate() {
            let diff = delta(point.lon, lon);
            for (angle, aspect) in ASPECTS {
                let distance = diff.abs() - angle;
                let error = distance.abs();
                let minimum = (diff.signum() * distance >= 0.0) == turns_up;
                let alert = (6..=9).contains(&body) && error <= 1.0;
                if alert || (minimum && error <= self.orb) {
                    self.hits.push(Hit {
                        time: point,
                        body,
                        target,
                        aspect,
                        error,
                        kind: if alert { "驻停前哨" } else { "近相位" },
                    })
                }
            }
        }
    }

    fn arc(&mut self, body: usize, a: Sample, b: Sample) {
        let motion = delta(b.lon, a.lon);
        if motion.abs() < 1e-12 || a.utc >= self.end || b.utc <= self.start {
            return;
        }
        for (target, &lon) in self.natal[..11].iter().enumerate() {
            let separation = delta(a.lon, lon);
            for (angle, aspect) in ASPECTS {
                let distance = (separation.abs() - angle).abs();
                let slow = (6..=9).contains(&body);
                if distance > motion.abs() + 1e-9
                    && (!slow || (distance - 1.0).abs() > motion.abs() + 1e-9)
                {
                    continue;
                }
                let goal = lon + angle.copysign(separation);
                if slow {
                    let start_error = delta(a.lon, goal);
                    let entering = delta(b.lon, goal).abs() < 1.0;
                    if entering != (start_error.abs() < 1.0) {
                        let point = crossing(body, a, b, goal + 1.0_f64.copysign(start_error));
                        if (self.start..self.end).contains(&point.utc) {
                            self.edges.push(Edge {
                                utc: point.utc,
                                body,
                                target,
                                aspect,
                                entering,
                            });
                        }
                    }
                }
                let offset = delta(goal, a.lon);
                // Half-open arcs count an exact endpoint just once.
                let fraction = offset / motion;
                if !(0.0..1.0).contains(&fraction) {
                    continue;
                }
                let time = crossing(body, a, b, goal);
                let error = delta(time.lon, goal).abs();
                if (self.start..self.end).contains(&time.utc) && error <= self.orb {
                    self.hits.push(Hit {
                        time,
                        body,
                        target,
                        aspect,
                        error,
                        kind: "过境",
                    })
                }
            }
        }
    }

    fn run(&mut self, bodies: &[usize]) {
        // Guard samples on each side retain minima at the interval edges.
        let days = (self.end - self.start).round() as usize;
        let mut tracks = vec![Vec::with_capacity(days + 3); bodies.len()];
        for day in 0..=days + 2 {
            let utc = self.start + day as f64 - 1.0;
            let epoch = Epoch::new(utc);
            for (track, &body) in tracks.iter_mut().zip(bodies) {
                track.push(Sample {
                    utc,
                    lon: epoch.longitude(body),
                });
            }
        }
        for (mut track, &body) in tracks.into_iter().zip(bodies) {
            // Split at changes of direction so even two crossings within a
            // single day are observable, and a near miss remains a near miss.
            let mut turns = Vec::new();
            for triple in track.windows(3) {
                let a = delta(triple[1].lon, triple[0].lon);
                let b = delta(triple[2].lon, triple[1].lon);
                if a.is_sign_negative() != b.is_sign_negative() {
                    let point = station(body, triple[1], a, b);
                    self.record_station(body, point, b > 0.0);
                    turns.push(point);
                }
            }
            track.extend(turns);
            track.sort_by(|a, b| a.utc.total_cmp(&b.utc));
            for pair in track.windows(2) {
                self.arc(body, pair[0], pair[1])
            }
        }
        self.edges.sort_by(|a, b| a.utc.total_cmp(&b.utc));
        self.hits.sort_by(|a, b| a.time.utc.total_cmp(&b.time.utc));
    }

    fn edge_table(&self, zone: f64) -> Option<String> {
        if self.edges.is_empty() {
            return None;
        }
        let rows = self
            .edges
            .iter()
            .map(|edge| {
                let aspect = format!("{}{}{}", NAMES[edge.body], edge.aspect, NAMES[edge.target]);
                let direction = if edge.entering { "进入" } else { "离开" };
                vec![date(edge.utc + zone), aspect, direction.into()]
            })
            .collect();
        Some(table(
            &["当地日期", "慢行星相位", "1° 范围进出（非精确过境）"],
            rows,
        ))
    }

    fn eclipse_table(&self, zone: f64) -> Result<String, String> {
        let mut rows = Vec::new();
        for e in eclipses(self.start, self.end)? {
            let mut aspects = Vec::new();
            for (i, &lon) in self.natal[..11].iter().enumerate() {
                for (angle, label) in ASPECTS {
                    let error = (delta(e.lon, lon).abs() - angle).abs();
                    if angle != 60.0 && error <= 3.0 {
                        aspects.push(format!("{label}{} {error:.2}°", NAMES[i]))
                    }
                }
            }
            rows.push(vec![
                timestamp(e.utc + zone),
                if e.lunar { "月食" } else { "日食" }.into(),
                zodiac(e.lon),
                format!("{:.4}°", e.lat),
                aspects.join("、"),
            ]);
        }
        Ok(table(
            &["当地朔望时刻", "食相", "黄经", "月黄纬", "本命命中（3°）"],
            rows,
        ))
    }
}

pub fn transits(args: &Args) -> Result<String, String> {
    let birth = Birth::new(args, "birthDatetime")?;
    let zone = birth.offset / 24.0;
    let (lo, hi) = window(args)?;
    let orb = args.number("maxOrb").unwrap_or(0.5);
    let mut scan = Scan {
        start: lo - zone,
        end: hi - zone,
        orb,
        natal: Epoch::new(birth.utc).all(),
        hits: Vec::new(),
        edges: Vec::new(),
    };
    scan.run(&selection(args)?);
    let eclipses = args
        .flag("includeEclipses")
        .unwrap_or(true)
        .then(|| scan.eclipse_table(zone))
        .transpose()?;
    const LIMIT: usize = 144;
    let rows = scan
        .hits
        .iter()
        .take(LIMIT)
        .map(|h| {
            let motion = if retrograde(h.time.utc, h.body) {
                "逆"
            } else {
                "顺"
            };
            vec![
                timestamp(h.time.utc + zone),
                format!("{}{}{}", NAMES[h.body], h.aspect, NAMES[h.target]),
                format!("{:.4}°", h.error),
                format!("{} {motion}", zodiac(h.time.lon)),
                h.kind.into(),
            ]
        })
        .collect();
    let count = scan.hits.len();
    Ok(report(
        "占星精确行运与日月食",
        vec![
            Some(format!(
                "{} 至 {}，UTC{:+}，相位容许度 {orb}°，共 {count} 条行运记录",
                date(lo),
                date(hi - 1.0),
                birth.offset
            )),
            (count > LIMIT).then(|| {
                format!("按时间列出前 {LIMIT} 条，请缩短区间或按行星筛选以查看其余记录。")
            }),
            Some(table(
                &["当地时刻", "行运相位", "误差", "位置", "类别"],
                rows,
            )),
            eclipses,
            scan.edge_table(zone),
        ],
        "逐日扫描并细化相位时刻，土星至冥王星驻停前哨取 1°。食相按朔望月黄纬筛选，不代表当地可见。",
    ))
}
