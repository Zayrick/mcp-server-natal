//! Zero-based 甲子, 甲 and 子 indices throughout the chart engines.
use tyme4rs::tyme::solar::SolarTime;

pub const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

pub fn pillars(time: &SolarTime) -> [usize; 4] {
    let hour = time.get_sixty_cycle_hour();
    [
        hour.get_year(),
        hour.get_month(),
        hour.get_day(),
        hour.get_sixty_cycle(),
    ]
    .map(|gz| gz.get_index())
}
pub fn gz(idx: usize) -> String {
    format!("{}{}", STEMS[idx % 10], BRANCHES[idx % 12])
}
