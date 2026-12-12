//! Zero-based 甲子, 甲 and 子 indices throughout the chart engines.
use tyme4rs::tyme::solar::SolarTime;

pub const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
pub const DIRECTION: [&str; 12] = [
    "正北",
    "东北偏北",
    "东北偏东",
    "正东",
    "东南偏东",
    "东南偏南",
    "正南",
    "西南偏南",
    "西南偏西",
    "正西",
    "西北偏西",
    "西北偏北",
];
pub const ELEMENTS: [&str; 5] = ["木", "火", "土", "金", "水"];
pub const BRANCH_ELEMENT: [usize; 12] = [4, 2, 0, 0, 2, 1, 1, 2, 3, 3, 2, 4];

pub fn branch(s: &str) -> Result<usize, String> {
    BRANCHES
        .iter()
        .position(|&n| n == s)
        .ok_or_else(|| "地支应为子至亥".into())
}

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
pub fn xun(gz: usize) -> usize {
    gz / 10 * 10 % 12
}
pub fn empty(gz: usize) -> [usize; 2] {
    [(xun(gz) + 10) % 12, (xun(gz) + 11) % 12]
}
pub fn horse(branch: usize) -> usize {
    [2, 11, 8, 5][branch % 4]
}
pub fn dun(day: usize, b: usize) -> &'static str {
    STEMS.get((b + 12 - xun(day)) % 12).copied().unwrap_or("空")
}
pub fn overcomes(a: usize, b: usize) -> bool {
    (a + 2) % 5 == b
}
pub fn kin(a: usize, b: usize) -> &'static str {
    ["兄弟", "子孙", "妻财", "官鬼", "父母"][(b + 5 - a) % 5]
}
pub fn relation(a: usize, b: usize) -> String {
    let (x, y) = (ELEMENTS[a], ELEMENTS[b]);
    match (b + 5 - a) % 5 {
        0 => format!("{x}比和"),
        1 => format!("{x}生{y}"),
        2 => format!("{x}克{y}"),
        3 => format!("{y}克{x}"),
        _ => format!("{y}生{x}"),
    }
}
