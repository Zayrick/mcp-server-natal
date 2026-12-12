//! Geocentric tropical ecliptic coordinates of date, in degrees.
//! Inputs are UTC Julian days. Only orbital arguments use terrestrial time.
mod vsop;

use tyme4rs::tyme::{jd::J2000, util::ShouXingUtil as Sky};

pub const PLANETS: [&str; 12] = [
    "Sun",
    "Moon",
    "Mercury",
    "Venus",
    "Mars",
    "Jupiter",
    "Saturn",
    "Uranus",
    "Neptune",
    "Pluto",
    "NorthNode",
    "SouthNode",
];
pub const DEFAULT_TRANSITS: [&str; 6] = [
    "Jupiter",
    "Saturn",
    "Uranus",
    "Neptune",
    "Pluto",
    "NorthNode",
];
pub const NAMES: [&str; 12] = [
    "太阳",
    "月亮",
    "水星",
    "金星",
    "火星",
    "木星",
    "土星",
    "天王星",
    "海王星",
    "冥王星",
    "北交点",
    "南交点",
];
pub const SIGNS: [&str; 12] = [
    "白羊", "金牛", "双子", "巨蟹", "狮子", "处女", "天秤", "天蝎", "射手", "摩羯", "水瓶", "双鱼",
];

pub fn norm(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}
pub fn delta(a: f64, b: f64) -> f64 {
    norm(a - b + 180.0) - 180.0
}
pub fn sign(lon: f64) -> usize {
    (norm(lon) / 30.0) as usize % 12
}
pub fn zodiac(lon: f64) -> String {
    // Match the reference's completed arcminutes, keeping 29°59' in its sign.
    let minutes = (norm(lon) * 60.0).floor() as usize % 21600;
    format!(
        "{} {:02}°{:02}'",
        SIGNS[minutes / 1800],
        minutes / 60 % 30,
        minutes % 60
    )
}

fn centuries(utc: f64) -> f64 {
    let days = utc - J2000;
    (days + Sky::dtt(days)) / 36525.0
}

pub fn sun_apparent_longitude(utc: f64) -> f64 {
    norm(Sky::sa_lon(centuries(utc), -1).to_degrees())
}
pub fn moon_longitude(utc: f64) -> f64 {
    let t = centuries(utc);
    norm((Sky::mlon(t, -1) + Sky::nutation_lon2(t)).to_degrees())
}

pub fn lahiri(utc: f64) -> f64 {
    let t = centuries(utc);
    23.853056 + t * (1.3969713 + 0.0003088 * t)
}

fn node(t: f64) -> f64 {
    norm(125.0445479 + t * (-1934.1362891 + t * (0.0020754 + t / 467441.0)))
}

// Leading latitude terms of Meeus table 47.B, amplitudes in microdegrees.
pub fn moon_latitude(utc: f64) -> f64 {
    let t = centuries(utc);
    let d = (297.8501921 + t * (445267.1114034 - 0.0018819 * t)).to_radians();
    let m = (357.5291092 + t * (35999.0502909 - 0.0001536 * t)).to_radians();
    let p = (134.9633964 + t * (477198.8675055 + 0.0087414 * t)).to_radians();
    let f = (93.272095 + t * (483202.0175233 - 0.0036539 * t)).to_radians();
    let e = 1.0 - t * (0.002516 + 0.0000074 * t);
    let terms = [
        (5128122.0, f),
        (280602.0, p + f),
        (277693.0, p - f),
        (173237.0, 2.0 * d - f),
        (55413.0, 2.0 * d - p + f),
        (46271.0, 2.0 * d - p - f),
        (32573.0, 2.0 * d + f),
        (17198.0, 2.0 * p + f),
        (9266.0, 2.0 * d + p - f),
        (8822.0, 2.0 * p - f),
        (8216.0 * e, 2.0 * d - m - f),
        (4324.0, 2.0 * d - 2.0 * p - f),
        (4200.0, 2.0 * d + p + f),
        (-3359.0 * e, 2.0 * d + m - f),
        (2463.0 * e, 2.0 * d - m - p + f),
        (2211.0 * e, 2.0 * d - m + f),
        (2065.0 * e, 2.0 * d - m - p - f),
        (-1870.0 * e, m - p - f),
        (1828.0, 4.0 * d - p - f),
        (-1794.0 * e, m + f),
    ];
    terms.iter().map(|(a, x)| a * x.sin()).sum::<f64>() * 1e-6
}

fn orbit(body: usize, t: f64) -> [f64; 3] {
    // VSOP87D takes Julian millennia. Evaluate each polynomial by Horner's rule.
    let tau = t / 10.0;
    vsop::ORBITS[body].map(|series| {
        series.iter().rev().fold(0.0, |value, terms| {
            value * tau
                + terms
                    .iter()
                    .map(|&(a, b, c)| a * (b + c * tau).cos())
                    .sum::<f64>()
        })
    })
}

// Pluto lies outside VSOP87. Schlyter §14, six harmonics of Pluto's
// mean longitude plus the Saturn-Pluto term, epoch 2000 January 0.
fn pluto(t: f64) -> [f64; 3] {
    let d = t * 36525.0 + 1.5;
    let p = (238.95 + 0.003968789 * d).to_radians();
    let sp = (50.03 + 0.033459652 * d).to_radians() - p;
    let mut l = 238.9508 + 0.00400703 * d + 0.020 * sp.sin() - 0.010 * sp.cos();
    let mut b = -3.9082 + 0.011 * sp.cos();
    let mut r = 40.72;
    let terms = [
        [-19.799, 19.848, -5.453, -14.975, 6.68, 6.90],
        [0.897, -4.956, 3.527, 1.673, -1.18, -0.03],
        [0.610, 1.211, -1.051, 0.328, 0.15, -0.14],
        [-0.341, -0.190, 0.179, -0.292, 0.0, 0.0],
        [0.128, -0.034, 0.019, 0.100, 0.0, 0.0],
        [-0.038, 0.031, -0.031, -0.026, 0.0, 0.0],
    ];
    for (i, [la, lb, ba, bb, ra, rb]) in terms.into_iter().enumerate() {
        let (sin, cos) = ((i + 1) as f64 * p).sin_cos();
        l += la * sin + lb * cos;
        b += ba * sin + bb * cos;
        r += ra * sin + rb * cos;
    }
    [l.to_radians(), b.to_radians(), r]
}

fn xyz([l, b, r]: [f64; 3]) -> [f64; 3] {
    let projected = r * b.cos();
    [projected * l.cos(), projected * l.sin(), r * b.sin()]
}

/// Share the Earth vector, time conversion and nutation between all bodies
/// at a given instant. No mutable process-wide ephemeris cache is required.
pub struct Epoch {
    utc: f64,
    t: f64,
    earth: [f64; 3],
    earth_lon: f64,
    nutation: f64,
}

impl Epoch {
    pub fn new(utc: f64) -> Self {
        let t = centuries(utc);
        let earth = orbit(0, t);
        Self {
            utc,
            t,
            earth: xyz(earth),
            earth_lon: earth[0],
            nutation: Sky::nutation_lon2(t),
        }
    }
    pub fn longitude(&self, body: usize) -> f64 {
        match body {
            0 => sun_apparent_longitude(self.utc),
            1 => moon_longitude(self.utc),
            10 => node(self.t),
            11 => norm(node(self.t) + 180.0),
            _ => {
                let geocentric = |t| {
                    let position = if body == 9 {
                        pluto(t)
                    } else {
                        orbit(body - 1, t)
                    };
                    let [x, y, z] = xyz(position);
                    [x - self.earth[0], y - self.earth[1], z - self.earth[2]]
                };
                let [x, y, z] = geocentric(self.t);
                let light_days = 0.0057755183 * (x * x + y * y + z * z).sqrt();
                let [x, y, z] = geocentric(self.t - light_days / 36525.0);
                let lon = y.atan2(x);
                let lat_cos = ((x * x + y * y) / (x * x + y * y + z * z)).sqrt();
                let aberration = 0.005693 * (self.earth_lon - lon).cos() / lat_cos;
                norm((lon + self.nutation).to_degrees() + aberration)
            }
        }
    }
    pub fn all(&self) -> [f64; 12] {
        std::array::from_fn(|i| self.longitude(i))
    }
}

pub fn retrograde(utc: f64, body: usize) -> bool {
    delta(
        Epoch::new(utc + 0.5).longitude(body),
        Epoch::new(utc - 0.5).longitude(body),
    ) < 0.0
}

pub fn gmst(utc: f64) -> f64 {
    let d = utc - J2000;
    let t = d / 36525.0;
    norm(280.46061837 + 360.98564736629 * d + t * t * (0.000387933 - t / 38710000.0))
}

pub const AXES: [&str; 4] = ["MC", "ASC", "IC", "DSC"];
pub struct Angles {
    pub axes: [f64; 4],
    pub day: bool,
}

impl Angles {
    pub fn new(utc: f64, lat: f64, lon: f64, sun: f64) -> Self {
        let (s, c) = (gmst(utc) + lon).to_radians().sin_cos();
        let (se, ce) = (23.439291 - 0.0130042 * centuries(utc))
            .to_radians()
            .sin_cos();
        let phi = lat.to_radians();
        let mc = norm(s.atan2(c * ce).to_degrees());
        let asc = norm(c.atan2(-s * ce - phi.tan() * se).to_degrees());
        // Equatorial unit vector of the Sun dotted with the local zenith.
        let (sl, cl) = sun.to_radians().sin_cos();
        let day = phi.cos() * (c * cl + s * sl * ce) + phi.sin() * sl * se >= 0.0;
        Self {
            axes: [mc, asc, norm(mc + 180.0), norm(asc + 180.0)],
            day,
        }
    }
    pub fn house(&self, lon: f64) -> usize {
        (sign(lon) + 12 - sign(self.axes[1])) % 12 + 1
    }
}

/// Newton iteration on a wrapped angular residual, seeded near the event.
fn solve(mut utc: f64, angle: impl Fn(f64) -> f64) -> Result<f64, String> {
    for _ in 0..10 {
        let error = angle(utc);
        if error.abs() < 1e-8 {
            return Ok(utc);
        }
        let rate = delta(angle(utc + 0.01), error) / 0.01;
        if rate.abs() < 1e-6 {
            break;
        }
        utc -= error / rate;
    }
    Err("星历迭代未收敛".into())
}

pub fn solar_return(sun: f64, seed: f64) -> Result<f64, String> {
    solve(seed, |jd| delta(sun_apparent_longitude(jd), sun))
}

pub struct Eclipse {
    pub utc: f64,
    pub lunar: bool,
    pub lon: f64,
    pub lat: f64,
}

/// Seed each successive syzygy from the mean synodic month. The actual
/// phase and latitude are determined at the converged instant.
pub fn eclipses(start: f64, end: f64) -> Result<Vec<Eclipse>, String> {
    const NEW_MOON: f64 = 2451550.26;
    const HALF_MONTH: f64 = 29.530588853 / 2.0;
    let first = ((start - NEW_MOON) / HALF_MONTH).floor() as i32;
    let last = ((end - NEW_MOON) / HALF_MONTH).ceil() as i32;
    let mut hits = Vec::new();
    for k in first..=last {
        let lunar = k % 2 != 0;
        let phase = if lunar { 180.0 } else { 0.0 };
        let utc = solve(NEW_MOON + f64::from(k) * HALF_MONTH, |jd| {
            delta(moon_longitude(jd), sun_apparent_longitude(jd) + phase)
        })?;
        if !(start..end).contains(&utc) {
            continue;
        }
        let lat = moon_latitude(utc);
        if lat.abs() <= if lunar { 1.05 } else { 1.55 } {
            let lon = if lunar {
                moon_longitude(utc)
            } else {
                sun_apparent_longitude(utc)
            };
            hits.push(Eclipse {
                utc,
                lunar,
                lon,
                lat,
            });
        }
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apparent_positions_across_two_centuries() {
        // Geocentric DE440s samples, reduced to the ecliptic of date with
        // light time, aberration, nutation and the same TT-UT convention.
        // Order: Sun through Pluto, followed by lunar latitude.
        #[rustfmt::skip]
        let samples=[
            (2415021.0,[280.663211,279.616252,259.639273,306.996072,284.252939,241.233542,267.774890,250.166874,85.205061,75.242766],1.744271),
            (2433464.0,[99.073529,301.582064,87.701199,64.766003,188.260157,337.419636,164.416484,95.437346,194.583286,136.651985],-4.366308),
            (2451545.0,[280.368889,223.323726,271.889253,241.565760,327.963272,25.253057,40.395633,314.809154,303.192978,251.454752],5.170743),
            (2469808.0,[281.257985,25.381266,269.600742,281.877215,228.032434,121.632222,297.632163,170.729476,53.594925,337.541552],2.910622),
            (2488434.0,[279.855492,286.711716,297.591065,265.191046,253.652080,226.922764,216.917952,21.731266,169.505831,33.381637],-3.508901),
        ];
        for (jd, expected, lat) in samples {
            let epoch = Epoch::new(jd);
            for (body, reference) in expected.into_iter().enumerate() {
                let error = delta(epoch.longitude(body), reference).abs();
                assert!(
                    error < if body == 9 { 0.03 } else { 0.005 },
                    "{jd} {} {error}",
                    PLANETS[body]
                );
            }
            assert!((moon_latitude(jd) - lat).abs() < 0.03);
        }
        assert!(delta(gmst(J2000), 280.46061837).abs() < 1e-7);
        assert!(delta(node(0.0), 125.04455).abs() < 0.0001);
        assert!((lahiri(J2000) - 23.853056).abs() < 0.001);
    }

    #[test]
    fn wrap_and_event_residuals() {
        assert!((delta(0.01, 359.99) - 0.02).abs() < 1e-9);
        let returned = solar_return(359.9999, 2451624.0).expect("March equinox");
        assert!(delta(sun_apparent_longitude(returned), 359.9999).abs() < 1e-5);
        let events = eclipses(2460310.5, 2460676.5).expect("2024");
        assert!(events.iter().any(|e| e.lunar));
        assert!(events.iter().any(|e| !e.lunar));
        for e in events {
            let phase = if e.lunar { 180.0 } else { 0.0 };
            assert!(
                delta(moon_longitude(e.utc), sun_apparent_longitude(e.utc) + phase).abs() < 1e-6
            );
            assert!(e.lat.abs() <= if e.lunar { 1.05 } else { 1.55 });
        }
    }
}
