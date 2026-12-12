//! Civil input and Julian days. No implicit system timezone or clock.
use tyme4rs::tyme::{
    jd::JulianDay,
    solar::{SolarMonth, SolarTime},
};

use super::{Args, Arguments};

pub const YEAR_DAYS: f64 = 365.2425;

pub fn parse(input: &str) -> Result<SolarTime, String> {
    const BAD: &str = "时间格式应为 YYYY-MM-DD HH:MM";
    if input.len() != 16
        || !input
            .as_bytes()
            .iter()
            .zip(b"0000-00-00 00:00")
            .all(|(&b, &pattern)| {
                if pattern == b'0' {
                    b.is_ascii_digit()
                } else {
                    b == pattern
                }
            })
    {
        return Err(BAD.into());
    }
    let part = |i: usize, j: usize| input[i..j].parse::<usize>().map_err(|_| BAD.to_owned());
    let y = part(0, 4)?;
    // Lunar and term calculations may access the adjacent year.
    if !(2..=9998).contains(&y) {
        return Err("历法年份范围为 0002–9998".into());
    }
    let m = part(5, 7)?;
    // SolarDay::validate may construct the parent month infallibly.
    SolarMonth::new(y as isize, m)?;
    SolarTime::new(y as isize, m, part(8, 10)?, part(11, 13)?, part(14, 16)?, 0)
}

pub fn ephemeris_time(input: &str) -> Result<SolarTime, String> {
    let t = parse(input)?;
    if !(1900..=2100).contains(&t.get_year()) {
        return Err("星历年份范围为 1900–2100".into());
    }
    Ok(t)
}

pub fn civil(args: &Args) -> Result<SolarTime, String> {
    parse(args.required("datetime")?)
}

pub fn midnight(date: &str) -> Result<SolarTime, String> {
    ephemeris_time(&format!("{date} 00:00")).map_err(|e| format!("日期应为 YYYY-MM-DD，{e}"))
}

pub fn jan1(y: usize) -> Result<f64, String> {
    SolarMonth::new(y as isize, 1)?;
    Ok(SolarTime::new(y as isize, 1, 1, 0, 0, 0)?
        .get_julian_day()
        .get_day())
}

/// All result dates derive from bounded inputs and at most a few 120-year cycles.
pub fn date(jd: f64) -> String {
    let t = JulianDay::from_julian_day(jd).get_solar_time();
    format!(
        "{:04}-{:02}-{:02}",
        t.get_year(),
        t.get_month(),
        t.get_day()
    )
}
pub fn timestamp(jd: f64) -> String {
    let t = JulianDay::from_julian_day(jd).get_solar_time();
    format!(
        "{} {:02}:{:02}:{:02}",
        date(jd),
        t.get_hour(),
        t.get_minute(),
        t.get_second()
    )
}

pub struct Birth {
    pub local: SolarTime,
    pub utc: f64,
    pub offset: f64,
}
impl Birth {
    pub fn new(args: &Args, key: &str) -> Result<Self, String> {
        let local = ephemeris_time(args.required(key)?)?;
        let offset = args.number("tzOffsetHours").unwrap_or(8.0);
        let utc = local.get_julian_day().get_day() - offset / 24.0;
        Ok(Self { local, utc, offset })
    }
    pub fn year(&self) -> usize {
        self.local.get_year() as usize
    }
    pub fn local_jd(&self) -> f64 {
        self.local.get_julian_day().get_day()
    }
}
