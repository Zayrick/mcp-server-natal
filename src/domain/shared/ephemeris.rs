//! Geocentric tropical ecliptic coordinates of date, in degrees.
//! Inputs are UTC Julian days. Only orbital arguments use terrestrial time.
mod pluto;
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

/// True Lahiri ayanamsa in degrees, as used by Swiss Ephemeris: the value
/// 23.245524743° at JD 2435553.5 (1956-03-21) carried by the IAU 2006
/// general precession in longitude, plus the nutation in longitude, so that
/// sidereal = apparent tropical longitude − ayanamsa.
pub fn lahiri(utc: f64) -> f64 {
    const T0: f64 = (2435553.5 - J2000) / 36525.0;
    let precession = |t: f64| {
        t * (5028.796195
            + t * (1.1054348 + t * (0.00007964 + t * (-0.000023857 - t * 0.0000000383))))
    };
    let t = centuries(utc);
    23.245524743 + (precession(t) - precession(T0)) / 3600.0 + Sky::nutation_lon2(t).to_degrees()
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

/// Pluto lies outside VSOP87. Evaluate the DE440 Chebyshev fit in the
/// J2000 ecliptic, then precess to the ecliptic and equinox of date
/// (Meeus, Astronomical Algorithms, eq. 21.5) to match VSOP87D.
fn pluto(t: f64) -> [f64; 3] {
    use pluto::{END, SEGMENTS, START};
    let jd = J2000 + t * 36525.0;
    let span = (END - START) / SEGMENTS.len() as f64;
    let k = (((jd - START) / span).floor().max(0.0) as usize).min(SEGMENTS.len() - 1);
    let x = 2.0 * (jd - START - k as f64 * span) / span - 1.0;
    let [px, py, pz] = SEGMENTS[k].map(|coef| {
        // Clenshaw recurrence for a Chebyshev series.
        let (mut b1, mut b2) = (0.0, 0.0);
        for &c in coef[1..].iter().rev() {
            (b1, b2) = (2.0 * x * b1 - b2 + c, b1);
        }
        x * b1 - b2 + coef[0]
    });
    let r = (px * px + py * py + pz * pz).sqrt();
    let (l0, b0) = (py.atan2(px), (pz / r).asin());
    let arcsec = |v: f64| (v / 3600.0).to_radians();
    let eta = arcsec(t * (47.0029 + t * (-0.03302 + t * 0.000060)));
    let pi = (174.876384_f64).to_radians() + arcsec(t * (-869.8089 + t * 0.03536));
    let p = arcsec(t * (5029.0966 + t * (1.11113 - t * 0.000006)));
    let a = eta.cos() * b0.cos() * (pi - l0).sin() - eta.sin() * b0.sin();
    let b = b0.cos() * (pi - l0).cos();
    let c = eta.cos() * b0.sin() + eta.sin() * b0.cos() * (pi - l0).sin();
    [p + pi - a.atan2(b), c.asin(), r]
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
            // Mean node referred to the true equinox, like the planets.
            10 => norm(node(self.t) + self.nutation.to_degrees()),
            11 => norm(node(self.t) + self.nutation.to_degrees() + 180.0),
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
    /// Right ascension of the MC, obliquity and geographic latitude, in degrees.
    ramc: f64,
    obliquity: f64,
    lat: f64,
}

impl Angles {
    pub fn new(utc: f64, lat: f64, lon: f64, sun: f64) -> Self {
        // Apparent sidereal time and the true obliquity of date.
        let t = centuries(utc);
        let mean_obliquity = 23.439291 - 0.0130042 * t;
        let obliquity = mean_obliquity + nutation_obliquity(t);
        let equation_of_equinoxes =
            Sky::nutation_lon2(t).to_degrees() * mean_obliquity.to_radians().cos();
        let ramc = norm(gmst(utc) + equation_of_equinoxes + lon);
        let (s, c) = ramc.to_radians().sin_cos();
        let (se, ce) = obliquity.to_radians().sin_cos();
        let phi = lat.to_radians();
        // Equatorial unit vector of the Sun dotted with the local zenith.
        let (sl, cl) = sun.to_radians().sin_cos();
        let day = phi.cos() * (c * cl + s * sl * ce) + phi.sin() * sl * se >= 0.0;
        Self::from_ramc(ramc, obliquity, lat, day)
    }

    fn from_ramc(ramc: f64, obliquity: f64, lat: f64, day: bool) -> Self {
        let (s, c) = ramc.to_radians().sin_cos();
        let (se, ce) = obliquity.to_radians().sin_cos();
        let mc = norm(s.atan2(c * ce).to_degrees());
        let asc = norm(c.atan2(-s * ce - lat.to_radians().tan() * se).to_degrees());
        Self {
            axes: [mc, asc, norm(mc + 180.0), norm(asc + 180.0)],
            day,
            ramc,
            obliquity,
            lat,
        }
    }

    /// Directs the MC along the ecliptic by `arc` degrees and recomputes the
    /// other angles for the same latitude, as in solar-arc directions.
    /// Only the axes are returned: day or night belongs to the natal chart.
    pub fn directed(&self, arc: f64) -> [f64; 4] {
        // Avoid a trigonometric round trip at the birth instant itself.
        if arc == 0.0 {
            return self.axes;
        }
        let (s, c) = (self.axes[0] + arc).to_radians().sin_cos();
        let ramc = norm(
            (s * self.obliquity.to_radians().cos())
                .atan2(c)
                .to_degrees(),
        );
        Self::from_ramc(ramc, self.obliquity, self.lat, self.day).axes
    }
    pub fn house(&self, lon: f64) -> usize {
        (sign(lon) + 12 - sign(self.axes[1])) % 12 + 1
    }

    /// Ecliptic longitude of the point whose right ascension is `ra`.
    fn ecliptic_at(&self, ra: f64) -> f64 {
        let (s, c) = ra.to_radians().sin_cos();
        norm(s.atan2(c * self.obliquity.to_radians().cos()).to_degrees())
    }

    /// Diurnal semi-arc of an ecliptic point, in degrees of right ascension.
    fn diurnal_semi_arc(&self, lon: f64) -> f64 {
        let dec = (self.obliquity.to_radians().sin() * lon.to_radians().sin()).asin();
        let x = -self.lat.to_radians().tan() * dec.tan();
        x.clamp(-1.0, 1.0).acos().to_degrees()
    }

    /// Placidus cusps 1–12. Each intermediate cusp trisects the semi-arc of
    /// its own ecliptic point, solved by fixed-point iteration. Latitudes are
    /// already limited to ±66.5°, where every ecliptic point rises and sets.
    pub fn placidus(&self) -> [f64; 12] {
        let mut cusps = [0.0; 12];
        cusps[0] = self.axes[1];
        cusps[9] = self.axes[0];
        // (cusp index, fraction of the semi-arc, above the horizon)
        for (index, fraction, above) in [
            (10, 1.0 / 3.0, true),
            (11, 2.0 / 3.0, true),
            (1, 2.0 / 3.0, false),
            (2, 1.0 / 3.0, false),
        ] {
            let mut lon = self.ecliptic_at(self.ramc + 30.0 * (index as f64 - 9.0));
            for _ in 0..50 {
                let dsa = self.diurnal_semi_arc(lon);
                let ra = if above {
                    self.ramc + fraction * dsa
                } else {
                    self.ramc + 180.0 - fraction * (180.0 - dsa)
                };
                let next = self.ecliptic_at(ra);
                let done = delta(next, lon).abs() < 1e-9;
                lon = next;
                if done {
                    break;
                }
            }
            cusps[index] = lon;
        }
        for index in [1, 2, 10, 11, 0, 9] {
            cusps[(index + 6) % 12] = norm(cusps[index] + 180.0);
        }
        cusps
    }
}

/// Nutation in obliquity in degrees, from the four leading terms of
/// Meeus, Astronomical Algorithms, chapter 22 (about 0.1″).
fn nutation_obliquity(t: f64) -> f64 {
    let omega = (125.04452 - 1934.136261 * t).to_radians();
    let sun = (280.4665 + 36000.7698 * t).to_radians();
    let moon = (218.3165 + 481267.8813 * t).to_radians();
    (9.20 * omega.cos() + 0.57 * (2.0 * sun).cos() + 0.10 * (2.0 * moon).cos()
        - 0.09 * (2.0 * omega).cos())
        / 3600.0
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
                assert!(error < 0.005, "{jd} {} {error}", PLANETS[body]);
            }
            assert!((moon_latitude(jd) - lat).abs() < 0.03);
        }
        assert!(delta(gmst(J2000), 280.46061837).abs() < 1e-7);
        assert!(delta(node(0.0), 125.04455).abs() < 0.0001);
        // Swiss Ephemeris 2.10 true Lahiri ayanamsa (mean plus nutation).
        for (jd, reference) in [
            (2415021.0, 22.4605497 + 17.52 / 3600.0),
            (2448043.0, 23.7231622 + 12.35 / 3600.0),
            (2451545.0, 23.8570924 - 13.93 / 3600.0),
            (2488434.0, 25.2682146 + 8.68 / 3600.0),
        ] {
            assert!((lahiri(jd) - reference).abs() < 0.0002, "{jd}");
        }
    }

    #[test]
    fn pluto_matches_horizons_apparent_longitude() {
        // JPL Horizons observer quantity 31 (geocentric apparent ecliptic
        // longitude of date), UT, PLU060/DE440.
        for (jd, reference) in [
            (2415021.0, 75.2427825),
            (2433464.0, 136.6520244),
            (2448043.0, 225.7421498),
            (2451545.0, 251.4547644),
            (2461390.5, 303.9074083),
            (2469808.0, 337.5415366),
            (2488434.0, 33.3816411),
        ] {
            let error = delta(Epoch::new(jd).longitude(9), reference).abs();
            assert!(error < 0.0005, "{jd} {error}");
        }
    }

    #[test]
    fn placidus_cusps_meet_the_angles() {
        let angles = Angles::new(2448026.770833, 31.23, 121.47, 54.175);
        let cusps = angles.placidus();
        assert!(delta(cusps[0], angles.axes[1]).abs() < 1e-9);
        assert!(delta(cusps[9], angles.axes[0]).abs() < 1e-9);
        // Cusps advance through the zodiac and opposite cusps are 180° apart.
        for i in 0..12 {
            assert!(norm(cusps[(i + 1) % 12] - cusps[i]) < 90.0, "{i}");
            assert!((delta(cusps[(i + 6) % 12], cusps[i]).abs() - 180.0).abs() < 1e-9);
        }
        // At the equator Placidus cusps above the horizon split RA evenly.
        let equator = Angles::new(2451545.0, 0.0, 0.0, 280.0).placidus();
        let ra = |lon: f64| {
            let (s, c) = lon.to_radians().sin_cos();
            norm((s * 23.4393_f64.to_radians().cos()).atan2(c).to_degrees())
        };
        assert!((norm(ra(equator[10]) - ra(equator[9])) - 30.0).abs() < 1e-3);
        let directed = angles.directed(10.0);
        assert!(delta(directed[0], angles.axes[0] + 10.0).abs() < 1e-9);
        assert!(delta(angles.directed(0.0)[1], angles.axes[1]).abs() < 1e-9);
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
