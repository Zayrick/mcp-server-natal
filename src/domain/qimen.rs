use super::shared::{
    Args, Arguments, datetime,
    ganzhi::{BRANCHES, STEMS, empty, gz, horse, pillars},
    markdown::{report, table},
};
use tyme4rs::tyme::Culture;

// SolarTerm index zero is 冬至. Columns are 上元、中元、下元.
#[rustfmt::skip]
const JU:[[usize;3];24]=[
    [1,7,4],[2,8,5],[3,9,6],[8,5,2],[9,6,3],[1,7,4],
    [3,9,6],[4,1,7],[5,2,8],[4,1,7],[5,2,8],[6,3,9],
    [9,3,6],[8,2,5],[7,1,4],[2,5,8],[1,4,7],[9,3,6],
    [7,1,4],[6,9,3],[5,8,2],[6,9,3],[5,8,2],[4,7,1],
];
const RING: [usize; 8] = [1, 8, 3, 4, 9, 2, 7, 6];
const PALACE: [&str; 10] = [
    "", "坎一", "坤二", "震三", "巽四", "中五", "乾六", "兑七", "艮八", "离九",
];
const POSITION: [&str; 10] = [
    "", "北", "西南", "东", "东南", "中", "西北", "西", "东北", "南",
];
const SEAT: [usize; 12] = [1, 8, 8, 3, 4, 4, 9, 2, 2, 7, 6, 6];
const STAR: [&str; 10] = [
    "", "天蓬", "天芮", "天冲", "天辅", "天禽", "天心", "天柱", "天任", "天英",
];
const DOOR: [&str; 10] = [
    "", "休门", "死门", "伤门", "杜门", "", "开门", "惊门", "生门", "景门",
];
const GOD: [&str; 8] = [
    "值符", "腾蛇", "太阴", "六合", "白虎", "玄武", "九地", "九天",
];
const QI_YI: [usize; 9] = [4, 5, 6, 7, 8, 9, 3, 2, 1];

fn ring_index(p: usize) -> usize {
    // Center 5 resides with 坤 2, at ring index 5.
    [0, 0, 5, 2, 3, 5, 7, 6, 1, 4][p]
}

fn fly(ju: usize, steps: usize, yang: bool) -> usize {
    (ju - 1 + if yang { steps } else { 9 - steps }) % 9 + 1
}

fn statuses(stem: usize, p: usize, marks: &mut Vec<String>) {
    if [0, 0, 0, 0, 3, 2, 8, 9, 4, 4][stem] == p {
        marks.push(format!("{}击刑", STEMS[stem]))
    }
    if [2, 6, 6, 8, 6, 8, 8, 4, 4, 2][stem] == p {
        marks.push(format!("{}入墓", STEMS[stem]))
    }
}

pub fn chart(args: &Args) -> Result<String, String> {
    let time = datetime::civil(args)?;
    let cycles = pillars(&time);
    let [_, _, day, hour] = cycles;
    let term = time.get_term();
    let yuan = day / 5 % 3;
    let ju = JU[term.get_index()][yuan];
    let yang = term.get_index() < 12;
    let mut earth = [0; 10];
    let mut location = [0; 10];
    for (i, stem) in QI_YI.into_iter().enumerate() {
        let p = fly(ju, i, yang);
        earth[p] = stem;
        location[stem] = p;
    }
    // No 甲 is ever placed on the earth plate. All 甲 lookups resolve
    // through the instrument of the current hour's ten-hour group.
    let instrument = QI_YI[hour / 10];
    let origin = location[instrument];
    location[0] = origin;
    let from = ring_index(origin);
    let star_at = ring_index(location[hour % 10]);
    let door_at = ring_index(fly(origin, hour % 10, yang));
    let void = empty(hour);
    let ma = horse(hour % 12);
    let mut index = Vec::new();
    let mut rows = Vec::new();
    let mut stems = vec![("日干", day % 10), ("时干", hour % 10)];
    for (key, label) in [("yearStem", "年命"), ("dayMasterStem", "本命日干")] {
        if let Some(value) = args.text(key) {
            stems.push((
                label,
                STEMS
                    .iter()
                    .position(|&s| s == value)
                    .ok_or("天干应为甲至癸")?,
            ));
        }
    }
    for (i, p) in RING.into_iter().enumerate() {
        let src = RING[(i + from + 8 - star_at) % 8];
        let door = DOOR[RING[(i + from + 8 - door_at) % 8]];
        let god = GOD[if yang {
            (i + 8 - star_at) % 8
        } else {
            (star_at + 8 - i) % 8
        }];
        let star = if src == 2 { "天芮/天禽" } else { STAR[src] };
        let mut marks = Vec::new();
        if void.iter().any(|&b| SEAT[b] == p) {
            marks.push("旬空".into())
        }
        if SEAT[ma] == p {
            marks.push("驿马".into())
        }
        let mut heaven = STEMS[earth[src]].to_owned();
        statuses(earth[src], p, &mut marks);
        if src == 2 {
            heaven.push('/');
            heaven.push_str(STEMS[earth[5]]);
            statuses(earth[5], p, &mut marks);
        }
        if i == star_at {
            statuses(0, p, &mut marks)
        }
        let detail = format!("{}({heaven}加{})", PALACE[p], STEMS[earth[p]]);
        let mut add = |label: String| {
            index.push(vec![
                label,
                detail.clone(),
                star.into(),
                door.into(),
                god.into(),
            ])
        };
        for &(label, s) in &stems {
            if ring_index(location[s]) == ring_index(src) {
                add(format!("{label}{}", STEMS[s]));
            }
        }
        if matches!(door, "开门" | "生门" | "景门") {
            add(door.into())
        }
        rows.push(vec![
            PALACE[p].into(),
            POSITION[p].into(),
            god.into(),
            star.into(),
            door.into(),
            heaven,
            STEMS[earth[p]].into(),
            marks.join("、"),
        ]);
    }
    rows.push(vec![
        "中五".into(),
        "中".into(),
        String::new(),
        "天禽寄坤二".into(),
        String::new(),
        "随天芮".into(),
        STEMS[earth[5]].into(),
        "寄宫".into(),
    ]);
    Ok(report(
        "奇门遁甲排盘",
        vec![
            Some(format!(
                "{}{}，{}遁{ju}局。四柱 {}年 {}月 {}日 {}时",
                term.get_name(),
                ["上元", "中元", "下元"][yuan],
                if yang { "阳" } else { "阴" },
                gz(cycles[0]),
                gz(cycles[1]),
                gz(day),
                gz(hour)
            )),
            Some(format!(
                "旬首 {}遁{}，值符 {}落{}，值使 {}落{}，空亡 {}，马星 {}({})",
                gz(hour / 10 * 10),
                STEMS[instrument],
                STAR[origin],
                PALACE[RING[star_at]],
                DOOR[RING[from]],
                PALACE[RING[door_at]],
                void.map(|b| BRANCHES[b]).join(""),
                BRANCHES[ma],
                PALACE[SEAT[ma]]
            )),
            Some(table(
                &["用神", "落宫(天加地)", "九星", "八门", "八神"],
                index,
            )),
            Some(table(
                &[
                    "九宫",
                    "方位",
                    "八神",
                    "九星",
                    "八门",
                    "天盘干",
                    "地盘干",
                    "状态",
                ],
                rows,
            )),
        ],
        "拆补转盘时家奇门，中五寄坤二，甲按时旬六仪定位。只列落宫与状态。",
    ))
}
