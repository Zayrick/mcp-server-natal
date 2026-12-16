//! A yang line is a set bit, with 初爻 in bit 0 and 上爻 in bit 5.

pub const TRIGRAM: [&str; 8] = ["坤", "震", "坎", "兑", "艮", "离", "巽", "乾"];
pub const LINE: [&str; 6] = ["初", "二", "三", "四", "五", "上"];

// Rows are upper trigrams, columns are lower trigrams.
#[rustfmt::skip]
const NAMES:[[&str;8];8]=[
    ["坤为地","地雷复","地水师","地泽临","地山谦","地火明夷","地风升","地天泰"],
    ["雷地豫","震为雷","雷水解","雷泽归妹","雷山小过","雷火丰","雷风恒","雷天大壮"],
    ["水地比","水雷屯","坎为水","水泽节","水山蹇","水火既济","水风井","水天需"],
    ["泽地萃","泽雷随","泽水困","兑为泽","泽山咸","泽火革","泽风大过","泽天夬"],
    ["山地剥","山雷颐","山水蒙","山泽损","艮为山","山火贲","山风蛊","山天大畜"],
    ["火地晋","火雷噬嗑","火水未济","火泽睽","火山旅","离为火","火风鼎","火天大有"],
    ["风地观","风雷益","风水涣","风泽中孚","风山渐","风火家人","巽为风","风天小畜"],
    ["天地否","天雷无妄","天水讼","天泽履","天山遁","天火同人","天风姤","乾为天"],
];

pub fn name(hex: usize) -> &'static str {
    NAMES[hex >> 3][hex & 7]
}
pub fn line_name(hex: usize, line: usize) -> String {
    let n = if hex & (1 << line) == 0 { "六" } else { "九" };
    if line == 0 || line == 5 {
        format!("{}{n}", LINE[line])
    } else {
        format!("{n}{}", LINE[line])
    }
}
