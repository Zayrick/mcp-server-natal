//! Public regression vectors. Exercise the same validation and rendering
//! path used by the Worker, including failed calls.
use rs_mcp_lunar::mcp::protocol;
use serde_json::{Value, json};

const NOW: &str = "2026-12-12 11:10";
const BIRTH: &str = "2003-01-06 01:30";

fn invoke(tool: &str, args: Value) -> Value {
    let response = protocol::handle(json!({
        "jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":tool,"arguments":args}
    }))
    .expect("response");
    let result = &response["result"];
    assert!(result.get("structuredContent").is_none(), "{tool}");
    assert_eq!(result["content"][0]["type"], "text", "{response}");
    result.clone()
}
fn chart(tool: &str, args: Value) -> String {
    let result = invoke(tool, args);
    assert!(result.get("isError").is_none(), "{tool}: {result}");
    let body = result["content"][0]["text"].as_str().expect("text");
    assert!(body.lines().any(|l| l.starts_with("| --- |")));
    assert!(body.lines().last().is_some_and(|s| s.starts_with("边界: ")));
    body.into()
}
fn contains(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "missing {part} in {text}")
    }
}
fn row<'a>(text: &'a str, parts: &[&str]) -> &'a str {
    text.lines()
        .find(|l| l.starts_with("| ") && parts.iter().all(|s| l.contains(s)))
        .unwrap_or_else(|| panic!("missing a row containing {parts:?} in {text}"))
}

#[test]
fn qimen_snow_lower_yuan() {
    let body = chart(
        "qimen_chart",
        json!({"datetime":NOW,"yearStem":"壬","dayMasterStem":"己"}),
    );
    contains(
        &body,
        &[
            "大雪下元",
            "阴遁1局",
            "庚申日",
            "壬午时",
            "值符 天英",
            "值使 景门",
            "空亡 申酉",
            "马星 申(坤二)",
            "| 开门 | 巽四(戊加丁)",
            "| 生门 | 坤二(丙加乙)",
            "| 年命壬 | 震三",
            "| 本命日干己 | 乾六",
            "| 中五 |",
            "天芮/天禽",
        ],
    );
    row(&body, &["| 坤二 | 西南", "旬空", "驿马"]);
}

#[test]
fn qimen_late_zi_and_all_six_hidden_jia_hours() {
    // Both timestamps supplied in §4 must return safely. With the repository's
    // 23:00 turnover these are 庚子 and 戊子, so also test actual 甲 hours.
    for (datetime, hour) in [
        ("2017-02-03 23:35", "庚子时"),
        ("2026-12-12 23:30", "戊子时"),
    ] {
        let body = chart("qimen_chart", json!({"datetime":datetime}));
        contains(&body, &[hour, "| 中五 |", "| 时干"]);
    }
    for (datetime, hour, stem, palace) in [
        ("2026-12-10 23:30", "甲子", "戊", "坎一"),
        ("2026-12-11 20:30", "甲戌", "己", "离九"),
        ("2026-12-12 16:30", "甲申", "庚", "艮八"),
        ("2026-12-13 12:30", "甲午", "辛", "兑七"),
        ("2026-12-14 08:30", "甲辰", "壬", "乾六"),
        ("2026-12-15 04:30", "甲寅", "癸", "坤二"),
    ] {
        let body = chart("qimen_chart", json!({"datetime":datetime,"yearStem":"甲"}));
        contains(&body, &[&format!("{hour}时"), &format!("{hour}遁{stem}")]);
        row(&body, &["时干甲", palace, stem, "值符"]);
        row(&body, &["年命甲", palace, stem]);
    }
}

#[test]
fn daliuren_eight_special_day_with_control_still_uses_zeike() {
    let body = chart(
        "daliuren_chart",
        json!({"datetime":NOW,"numberSum":19,"birthYearGz":"壬午","gender":"男","virtualAge":25}),
    );
    contains(
        &body,
        &[
            "庚申日",
            "月将 寅(功曹)",
            "占时 午",
            "昼贵 丑(落巳逆行)",
            "贼克·重审课",
            "子(腾蛇/空) → 申(青龙) → 辰(玄武/丙)",
            "本命 壬午，午上 寅(天后)",
            "行年 庚寅（虚岁25），寅上 戌(六合)",
            "| 中传 | 子 | 申 | 青龙 | 庚 |",
            "旬空 子丑",
            "驿马 寅",
            "天马 寅",
            "丁马 巳",
            "日禄 申",
            "日德 申",
        ],
    );
    assert!(!body.contains("八专课"));
}

fn transmissions(date: &str, hour: &str, method: &str, expected: &str) {
    let body = chart(
        "daliuren_chart",
        json!({"datetime":format!("{date} 11:10"),"zhanShi":hour}),
    );
    assert!(
        body.contains(&format!("## {method}，三传 {expected}\n")),
        "{body}"
    );
    for (label, branch) in ["初传", "中传", "末传"]
        .into_iter()
        .zip(expected.split(" → "))
    {
        let r = row(&body, &[label]);
        assert_eq!(r.split(" | ").nth(2), Some(branch));
    }
}

#[test]
fn zeike() {
    transmissions("2026-12-01", "子", "贼克·元首课", "丑 → 卯 → 巳");
    transmissions("2026-12-01", "丑", "贼克·重审课", "亥 → 子 → 丑");
}
#[test]
fn biyong() {
    transmissions("2026-12-02", "未", "比用·知一课", "戌 → 巳 → 子")
}
#[test]
fn shehai() {
    transmissions("2026-12-01", "午", "涉害课", "卯 → 亥 → 未")
}
#[test]
fn yaoke() {
    transmissions("2026-12-01", "辰", "遥克·蒿矢课", "卯 → 丑 → 亥");
    transmissions("2026-12-02", "亥", "遥克·弹射课", "寅 → 巳 → 申");
}
#[test]
fn maoxing() {
    transmissions("2026-12-22", "子", "昴星·阳日", "戌 → 未 → 酉");
    transmissions("2026-12-01", "卯", "昴星·阴日", "戌 → 午 → 申");
}
#[test]
fn bieze() {
    transmissions("2026-12-08", "丑", "别责课", "亥 → 午 → 午");
    transmissions("2027-01-18", "卯", "别责课", "丑 → 巳 → 巳");
}
#[test]
fn bazhuan() {
    transmissions("2026-12-06", "巳", "八专课", "丑 → 亥 → 亥");
    transmissions("2026-12-11", "丑", "八专课", "未 → 申 → 申");
}
#[test]
fn fuyin_self_punishment_switches_to_the_other_lesson() {
    transmissions("2026-12-01", "寅", "伏吟课", "酉 → 未 → 丑");
    transmissions("2026-12-04", "寅", "伏吟课", "亥 → 子 → 卯");

    // All six 乙 days start at 辰 by direct control, despite being yin.
    for (date, hour, expected) in [
        ("2026-12-07", "寅", "辰 → 卯 → 子"), // 乙卯
        ("2026-12-17", "寅", "辰 → 丑 → 戌"), // 乙丑
        ("2026-12-27", "丑", "辰 → 亥 → 巳"), // 乙亥
        ("2027-01-06", "丑", "辰 → 酉 → 卯"), // 乙酉
        ("2027-01-16", "丑", "辰 → 未 → 丑"), // 乙未
        ("2027-01-26", "子", "辰 → 巳 → 申"), // 乙巳
    ] {
        transmissions(date, hour, "伏吟课", expected);
    }
}

#[test]
fn fuyin_mutual_punishment_ends_opposite_the_middle() {
    for (date, hour) in [
        ("2026-12-19", "寅"), // 丁卯
        ("2026-12-31", "丑"), // 己卯
        ("2027-01-12", "丑"), // 辛卯
    ] {
        transmissions(date, hour, "伏吟课", "卯 → 子 → 午");
    }
}
#[test]
fn fanyin() {
    transmissions("2026-12-01", "申", "反吟·有克", "卯 → 酉 → 卯");
    transmissions("2026-12-11", "申", "反吟·无依格", "巳 → 丑 → 丑");
}

#[test]
fn jinkoujue_number_and_explicit_branch_agree() {
    for (n, branch, human, noble, spirit) in [
        (3, "寅", "戊", "六合", "戌"),
        (16, "卯", "己", "朱雀", "亥"),
    ] {
        let body = chart("jinkoujue_chart", json!({"datetime":NOW,"number":n}));
        for (label, fact) in [
            ("地分", branch),
            ("人元", human),
            ("贵神", noble),
            ("将神", spirit),
        ] {
            row(&body, &[&format!("| {label} | {fact} |")]);
        }
        assert_eq!(
            body,
            chart("jinkoujue_chart", json!({"datetime":NOW,"difen":branch}))
        );
    }
}

#[test]
fn meihua_number_time_and_explicit_moving_line() {
    let numbers = chart(
        "meihua_divine",
        json!({"mode":"number","num1":3,"num2":16,"hourBranch":"午"}),
    );
    contains(
        &numbers,
        &[
            "| 本卦 | 火地晋",
            "| 互卦 | 水山蹇",
            "动爻 2（六二）",
            "| 变卦 | 火水未济",
            "火生土",
        ],
    );
    let time = chart(
        "meihua_divine",
        json!({"mode":"time","datetime":"2026-12-09 20:38"}),
    );
    contains(
        &time,
        &[
            "| 本卦 | 火水未济",
            "| 互卦 | 水火既济",
            "动爻 6（上九）",
            "| 变卦 | 雷水解",
        ],
    );
    for args in [
        json!({"mode":"number","num1":3,"num2":16,"datetime":NOW,"includeHour":false}),
        json!({"mode":"number","num1":3,"num2":16,"num3":7,"hourBranch":"午"}),
    ] {
        assert!(chart("meihua_divine", args).contains("动爻 1（初六）"));
    }
}

#[test]
fn heluo_natal_decades_year_and_twelve_months() {
    let body = chart(
        "heluo_chart",
        json!({"datetime":BIRTH,"gender":"男","targetYear":2023}),
    );
    contains(
        &body,
        &[
            "天数 25 → 9离",
            "地数 40 → 1坎",
            "先天 火水未济，元堂九四，后天 水山蹇",
            "2023 年 · 大运爻 上九，流年卦 水火既济",
            "| 先天 | 初六 | 25–30 | 2027–2032 |",
            "| 1月 | 动第5爻 |",
            "| 2月 | 应第2爻 |",
        ],
    );
    for i in 1..=12 {
        row(&body, &[&format!("| {i}月 |")]);
    }
    let body = chart(
        "heluo_chart",
        json!({"datetime":"2017-05-01 10:30","gender":"女"}),
    );
    assert!(body.contains("先天 地山谦，元堂六五"));
}

#[test]
fn heluo_auto_yuan_changes_at_lichun_but_ages_use_the_civil_year() {
    for (datetime, pillar, yuan) in [
        ("1983-12-31 23:59", "癸亥", "中元"),
        ("1984-01-15 14:00", "癸亥", "中元"),
        ("1984-02-04 23:18", "癸亥", "中元"),
        ("1984-02-04 23:19", "甲子", "下元"),
    ] {
        let body = chart(
            "heluo_chart",
            json!({"datetime":datetime,"gender":"男","yuan":"auto"}),
        );
        contains(&body, &[&format!("四柱 {pillar}"), &format!("，{yuan}。")]);
    }

    // Heaven number 30 reduces to 5, so the yuan changes the actual chart.
    let auto = chart(
        "heluo_chart",
        json!({"datetime":"1984-01-15 14:00","gender":"男","targetYear":1984}),
    );
    contains(
        &auto,
        &[
            "天数 30 → 2坤",
            "先天 风地观",
            "| 先天 | 六二 | 1–6 | 1984–1989 |",
        ],
    );
    let manual = chart(
        "heluo_chart",
        json!({"datetime":"1984-01-15 14:00","gender":"男","yuan":"下元"}),
    );
    contains(&manual, &["天数 30 → 9离", "先天 风火家人"]);
}

#[test]
fn liuyao_time_advances_the_lunar_date_with_the_day_pillar_at_zi() {
    let cast = |datetime: &str| chart("liuyao_chart", json!({"datetime":datetime,"mode":"time"}));
    let before = cast("2025-01-28 22:59");
    contains(&before, &["甲辰年十二月廿九", "日辰 丁酉"]);
    let midnight = cast("2025-01-29 00:00");
    contains(
        &midnight,
        &["乙巳年正月初一", "日辰 戊戌", "本卦 地天泰", "变卦 地泽临"],
    );
    assert_eq!(cast("2025-01-28 23:00"), midnight);
    assert_eq!(cast("2025-01-28 23:59"), midnight);
    assert_eq!(cast("2026-12-12 23:30"), cast("2026-12-13 00:00"));
    // The casting date advances at 23:00, but 立春 occurs later that hour.
    assert!(cast("1984-02-04 23:18").contains("月建 丑"));
    assert!(cast("1984-02-04 23:19").contains("月建 寅"));
    let meihua = chart(
        "meihua_divine",
        json!({"datetime":"2025-01-28 23:30","mode":"time"}),
    );
    contains(&meihua, &["甲辰年十二月廿九", "水山蹇"]);
    cast("9998-12-31 23:59");
}

#[test]
fn liuyao_tai_and_multiple_changing_lines() {
    let body = chart(
        "liuyao_chart",
        json!({"datetime":NOW,"mode":"lines","lines":[7,7,7,8,8,8]}),
    );
    contains(
        &body,
        &[
            "地天泰，静卦",
            "坤宫三世卦",
            "世在三爻，应在六爻",
            "日辰 庚申",
            "旬空 子丑",
            "| 初九 | 白虎",
            "妻财甲子水",
            "| 九三 | 青龙 | 世 |",
            "| 九二 | 玄武 |",
            "父母乙巳火",
            "| 上六 | 腾蛇 | 应 |",
        ],
    );
    let coins = chart(
        "liuyao_chart",
        json!({"datetime":NOW,"mode":"coins","lines":[9,9,9,6,6,6]}),
    );
    contains(&coins, &["变卦 天地否", "老阴动", "老阳动"]);
    for args in [
        json!({"datetime":"2026-12-09 20:38","mode":"time"}),
        json!({"datetime":NOW,"mode":"number","num1":3,"num2":16}),
    ] {
        let text = chart("liuyao_chart", args);
        assert!(text.contains("变卦"));
    }
}

#[test]
fn natal_reference_degrees_and_timezone() {
    let body = chart("astro_natal", json!({"datetime":BIRTH,"tzOffsetHours":8.0}));
    // §4 gives sign positions to completed arcminutes, as in fmt_zodiac.
    // Saturn is 24°05' (18' from 23°47'); the untruncated DE440s value
    // is independently checked below, without shifting the orbit.
    for (body_name, sign, degrees, minutes, tolerance, reference) in [
        ("太阳", "摩羯", 14, 57, 3, 284.95911),
        ("月亮", "水瓶", 20, 40, 12, 320.67733),
        ("土星", "双子", 23, 47, 18, 84.08594),
        ("北交点", "双子", 6, 46, 6, 66.78323),
    ] {
        let line = row(&body, &[&format!("| {body_name} |"), sign]);
        let fields = line.split(" | ").collect::<Vec<_>>();
        let lon = fields[1]
            .trim_end_matches('°')
            .parse::<f64>()
            .expect("longitude");
        assert!((lon - reference).abs() < 0.005, "{line}");
        let (deg, min) = fields[2]
            .split_once(' ')
            .expect("sign")
            .1
            .trim_end_matches('\'')
            .split_once('°')
            .expect("DMS");
        let actual =
            deg.parse::<i32>().expect("degrees") * 60 + min.parse::<i32>().expect("minutes");
        assert!(
            (actual - degrees * 60 - minutes).abs() <= tolerance,
            "{line}"
        );
    }
    contains(
        &body,
        &["UTC 2003-01-05 17:30:00", "南交点", "逆行", "顺行", "相位"],
    );
    let located = chart(
        "astro_natal",
        json!({"datetime":"2003-01-05 23:00","tzOffsetHours":5.5,"lat":37.77,"lon":-122.42}),
    );
    contains(
        &located,
        &[
            "UTC 2003-01-05 17:30:00",
            "MC 射手",
            "ASC 水瓶",
            "IC 双子",
            "DSC 狮子",
            "isDayChart = true",
            "第1宫",
        ],
    );
    row(&located, &["太阳", "摩羯 14°57'", "第12宫"]);
}

#[test]
fn transits_2023_and_2031_with_stations_and_eclipse() {
    let scan = |year| chart("astro_transits", json!({"birthDatetime":BIRTH,"year":year}));
    let y = scan(2023);
    row(&y, &["2023-10", "冥王星合水星", "驻停前哨"]);
    row(&y, &["2023-07", "海王星拱金星", "驻停前哨"]);
    // §4 mixes proximity months with exact hits. The separate 1° boundaries
    // and the actual minima are both required. See docs/COMPATIBILITY.md.
    row(&y, &["2023-03", "天王星拱太阳", "离开"]);
    row(&y, &["2023-01-16", "天王星拱太阳", "逆", "过境"]);
    row(&y, &["2023-01-29", "天王星拱太阳", "顺", "过境"]);
    let y = scan(2031);
    row(&y, &["2031-05", "海王星刑太阳", "过境"]);
    row(&y, &["2031-09", "海王星刑太阳", "逆", "过境"]);
    row(&y, &["2031-10", "海王星刑太阳", "离开"]);
    row(&y, &["2031-07", "天王星合土星", "过境"]);
    row(&y, &["2031-12", "天王星合土星", "进入"]);
    row(&y, &["2031-11", "日食", "天蝎", "合火星"]);
    assert!(!y.contains("2032-"));
    row(&scan(2032), &["2032-01", "天王星合土星", "逆", "过境"]);
}

#[test]
fn single_day_windows_retain_boundary_events_and_respect_filters() {
    let y = chart(
        "astro_transits",
        json!({"birthDatetime":BIRTH,"startDate":"2031-11-15","endDate":"2031-11-15","transitPlanets":["Saturn"]}),
    );
    row(&y, &["2031-11-15", "日食", "天蝎", "合火星"]);
    let event = chart(
        "astro_transits",
        json!({"birthDatetime":BIRTH,"startDate":"2031-05-30","endDate":"2031-05-30","transitPlanets":["Neptune"],"maxOrb":0.05,"includeEclipses":false}),
    );
    row(&event, &["2031-05-30", "海王星刑太阳", "0.0000°"]);
    assert!(!event.contains("当地朔望时刻"));
    let filtered = chart(
        "astro_transits",
        json!({"birthDatetime":BIRTH,"year":2031,"transitPlanets":["NorthNode"],"includeEclipses":false}),
    );
    assert!(!filtered.contains("海王星刑太阳"));
    assert!(!filtered.contains("天蝎 22°18'"));
    assert!(filtered.contains("北交点合火星"));
}

#[test]
fn firdaria_nocturnal_handover_profection_and_assumptions() {
    let body = chart(
        "astro_firdaria_profection",
        json!({"birthDatetime":BIRTH,"isDayBirth":false,"targetYear":2023}),
    );
    contains(
        &body,
        &[
            "夜生",
            "20周岁，年主第 9 宫",
            "| 土星 | 月亮 | 2021-06-10 | 2023-01-05 | **2023** |",
            "| 木星 | 木星 | 2023-01-05 |",
            "| 北交点 | 无分限 |",
            "| 南交点 | 无分限 |",
        ],
    );
    assert_eq!(
        body.lines().filter(|l| l.starts_with("| 木星 |")).count(),
        7
    );
    let inferred = chart(
        "astro_firdaria_profection",
        json!({"birthDatetime":BIRTH,"lat":37.77,"lon":-122.42,"targetYear":2023}),
    );
    contains(
        &inferred,
        &[
            "昼生",
            "太阳中心地平高度",
            "年主第 9 宫，天秤，年主星 金星",
            "| 太阳 | 太阳 | 2003-01-06",
        ],
    );
    let fallback = chart("astro_firdaria_profection", json!({"birthDatetime":BIRTH}));
    contains(&fallback, &["夜生", "假设当地 06:00"]);
}

#[test]
fn san_francisco_natal_and_solar_return() {
    let cities = json!([{"name":"旧金山","lat":37.77,"lon":-122.42}]);
    let sr = chart(
        "astro_relocation",
        json!({"birthDatetime":BIRTH,"solarReturnYear":2029,"cities":cities}),
    );
    row(&sr, &["旧金山", "太阳合DSC", "北交点合DSC"]);
    contains(
        &sr,
        &[
            "太阳黄经残差 0.0000000",
            "UTC 2029-01-05",
            "第9宫",
            "第10宫",
        ],
    );
    let natal = chart(
        "astro_relocation",
        json!({"birthDatetime":BIRTH,"cities":cities}),
    );
    row(&natal, &["旧金山", "北交点合IC"]);
    let defaults = chart("astro_relocation", json!({"birthDatetime":BIRTH}));
    assert_eq!(defaults.lines().filter(|l| l.starts_with("| ")).count(), 20);
    contains(&defaults, &["旧金山", "都柏林", "奥克兰"]);
    let escaped = chart(
        "astro_relocation",
        json!({"birthDatetime":"2004-09-15 03:00","solarReturnYear":2030,"cities":[{"name":"A|B\nC","lat":1.35,"lon":103.82}]}),
    );
    contains(&escaped, &["UTC 2030-09", "A\\|B<br>C"]);
}

#[test]
fn vimshottari_full_first_period_and_subdivisions() {
    let body = chart(
        "vedic_dasha",
        json!({"birthDatetime":BIRTH,"startYear":2023,"endYear":2036}),
    );
    contains(
        &body,
        &[
            "Dhanishta/虚宿",
            "Pada 2",
            "365.2425",
            "| Rahu/罗睺 | 2008-03",
            "| Jupiter/木星 | 2026-03",
            "| Rahu-Moon | 2023-08",
            "| Jupiter-Venus | 2034-01",
        ],
    );
    let r = row(&body, &["Rahu/罗睺"]);
    assert_eq!(
        r.trim_end_matches(" |").split(" | ").nth(2),
        row(&body, &["Jupiter/木星"]).split(" | ").nth(1)
    );
    let short = chart(
        "vedic_dasha",
        json!({"birthDatetime":BIRTH,"startYear":2023,"endYear":2024,"includePratyantardasha":true}),
    );
    contains(&short, &["三级小运", "| Rahu-Moon-Moon | 2023-08"]);
    assert!(!short.contains("Jupiter-Venus"));
}

fn rejected(name: &str, arguments: Value) -> String {
    let result = invoke(name, arguments.clone());
    assert_eq!(result["isError"], true, "{name} accepted {arguments}");
    let msg = result["content"][0]["text"].as_str().expect("tool error");
    assert!(
        msg.starts_with("MCP error -32602:") || msg.starts_with(&format!("{name} 错误:")),
        "{msg}"
    );
    msg.to_owned()
}

#[test]
fn invalid_civil_dates_and_year_limits_are_tool_errors() {
    for datetime in [
        "",
        "2024-02-30 11:00",
        "2024-00-01 11:00",
        "2024-13-01 12:00",
        "2000-01-00 13:00",
        "2024-01-01 24:00",
        "2020-01-01 00:60",
        "0000-01-01 00:00",
        "9999-12-31 23:59",
        "2024-1-1 12:00",
        "20中-01-01 1:00",
        "2024-+1-01 01:01",
    ] {
        for tool in ["qimen_chart", "daliuren_chart", "astro_natal"] {
            rejected(tool, json!({"datetime":datetime}));
        }
    }
    for datetime in ["1900-01-01 00:00", "2000-02-29 23:59", "2100-12-31 23:59"] {
        chart("qimen_chart", json!({"datetime":datetime}));
        chart("meihua_divine", json!({"mode":"time","datetime":datetime}));
    }
}

#[test]
fn cross_field_conflicts_missing_values_and_impossible_cycles() {
    let cases = [
        (
            "daliuren_chart",
            json!({"datetime":NOW,"numberSum":19,"zhanShi":"午"}),
            "冲突",
        ),
        (
            "daliuren_chart",
            json!({"datetime":NOW,"birthYearGz":"甲丑"}),
            "birthYearGz",
        ),
        (
            "daliuren_chart",
            json!({"datetime":NOW,"virtualAge":12}),
            "gender",
        ),
        ("jinkoujue_chart", json!({"datetime":NOW}), "difen"),
        (
            "jinkoujue_chart",
            json!({"datetime":NOW,"number":3,"difen":"寅"}),
            "冲突",
        ),
        ("meihua_divine", json!({"mode":"time"}), "datetime"),
        (
            "meihua_divine",
            json!({"mode":"time","datetime":NOW,"num1":3}),
            "num1",
        ),
        ("meihua_divine", json!({"mode":"number","num1":3}), "num2"),
        (
            "heluo_chart",
            json!({"datetime":BIRTH,"gender":"male","targetYear":2002}),
            "targetYear",
        ),
        (
            "liuyao_chart",
            json!({"datetime":NOW,"mode":"coins"}),
            "lines",
        ),
        (
            "liuyao_chart",
            json!({"datetime":NOW,"mode":"lines","lines":[6,7,8,9,7,8],"num1":3}),
            "num1",
        ),
        ("astro_natal", json!({"datetime":BIRTH,"lat":30.0}), "lon"),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"year":2023,"startDate":"2023-01-01"}),
            "startDate",
        ),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"startDate":"2023-01-01"}),
            "endDate",
        ),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"startDate":"2023-02-29","endDate":"2023-03-01"}),
            "YYYY-MM-DD",
        ),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"startDate":"2024-03-01","endDate":"2024-02-29"}),
            "正序",
        ),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"startDate":"2020-01-01","endDate":"2025-01-01"}),
            "五年",
        ),
        (
            "astro_firdaria_profection",
            json!({"birthDatetime":BIRTH,"targetYear":2000}),
            "targetYear",
        ),
        (
            "astro_relocation",
            json!({"birthDatetime":BIRTH,"cities":[{"name":"  ","lat":12,"lon":1}]}),
            "name",
        ),
        (
            "vedic_dasha",
            json!({"birthDatetime":BIRTH,"endYear":2030}),
            "startYear",
        ),
        (
            "vedic_dasha",
            json!({"birthDatetime":BIRTH,"startYear":2020,"endYear":2018}),
            "endYear",
        ),
        (
            "vedic_dasha",
            json!({"birthDatetime":BIRTH,"startYear":2020,"endYear":2041}),
            "20",
        ),
        (
            "vedic_dasha",
            json!({"birthDatetime":BIRTH,"startYear":2020,"endYear":2024,"includePratyantardasha":true}),
            "3",
        ),
    ];
    for (tool, args, fragment) in cases {
        let msg = rejected(tool, args);
        assert!(msg.contains(fragment), "{msg}");
    }
}

#[test]
fn schema_enum_numeric_and_array_errors_include_paths() {
    let cases = [
        (
            "qimen_chart",
            json!({"datetime":NOW,"yearStem":"子"}),
            "yearStem",
        ),
        (
            "daliuren_chart",
            json!({"datetime":NOW,"zhanShi":"甲"}),
            "zhanShi",
        ),
        (
            "daliuren_chart",
            json!({"datetime":NOW,"numberSum":0}),
            "numberSum",
        ),
        (
            "daliuren_chart",
            json!({"datetime":NOW,"virtualAge":121}),
            "virtualAge",
        ),
        (
            "jinkoujue_chart",
            json!({"datetime":NOW,"number":1,"guiRenRule":"auto"}),
            "guiRenRule",
        ),
        (
            "meihua_divine",
            json!({"mode":"number","num1":1000001,"num2":16}),
            "num1",
        ),
        (
            "heluo_chart",
            json!({"datetime":BIRTH,"gender":"f","yuan":"auto"}),
            "gender",
        ),
        (
            "heluo_chart",
            json!({"datetime":BIRTH,"gender":"男","yuan":"元"}),
            "yuan",
        ),
        (
            "liuyao_chart",
            json!({"datetime":NOW,"mode":"lines","lines":"777888"}),
            "array",
        ),
        (
            "liuyao_chart",
            json!({"datetime":NOW,"mode":"lines","lines":[7,8,9]}),
            "array",
        ),
        (
            "liuyao_chart",
            json!({"datetime":NOW,"mode":"lines","lines":[7,7,8,9,8,10]}),
            "lines",
        ),
        (
            "liuyao_chart",
            json!({"datetime":NOW,"mode":"lines","lines":[7,7.2,8,9,8,6]}),
            "safeint",
        ),
        (
            "astro_natal",
            json!({"datetime":BIRTH,"lat":"NaN","lon":0}),
            "number",
        ),
        (
            "astro_natal",
            json!({"datetime":BIRTH,"lat":null,"lon":0}),
            "lat",
        ),
        (
            "astro_natal",
            json!({"datetime":BIRTH,"lat":66.51,"lon":-180.01}),
            "lon",
        ),
        ("astro_natal", json!({"datetime":BIRTH,"orb":0.1}), "orb"),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"year":2101}),
            "year",
        ),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"year":2031,"transitPlanets":["Earth"]}),
            "transitPlanets",
        ),
        (
            "astro_transits",
            json!({"birthDatetime":BIRTH,"year":2031,"maxOrb":3.01}),
            "maxOrb",
        ),
        (
            "astro_firdaria_profection",
            json!({"birthDatetime":BIRTH,"isDayBirth":1}),
            "isDayBirth",
        ),
        (
            "astro_relocation",
            json!({"birthDatetime":BIRTH,"cities":[{"name":"A","lat":-70,"lon":0}]}),
            "lat",
        ),
        (
            "astro_relocation",
            json!({"birthDatetime":BIRTH,"cities":[{"name":"A","lat":0}]}),
            "lon",
        ),
        (
            "astro_relocation",
            json!({"birthDatetime":BIRTH,"cities":vec![json!({"name":"A","lat":0,"lon":0});31]}),
            "cities",
        ),
        (
            "vedic_dasha",
            json!({"birthDatetime":BIRTH,"tzOffsetHours":-12.01}),
            "tzOffsetHours",
        ),
    ];
    for (name, args, path) in cases {
        let msg = rejected(name, args);
        contains(&msg, &["-32602", path]);
    }
    let msg = rejected(
        "astro_natal",
        json!({"lon":181,"lat":-67,"tzOffsetHours":15}),
    );
    let indices = ["datetime", "tzOffsetHours", "lat", "lon"]
        .map(|key| msg.find(&format!("\"{key}\"")).expect("error path"));
    assert!(indices.windows(2).all(|p| p[0] < p[1]), "{msg}");
}

#[test]
fn term_minute_switches_month_general_and_leap_month_number() {
    for (time, ju, month) in [
        (
            "2026-02-04 04:01",
            "大寒上元，阳遁3局。四柱 乙巳年 己丑月",
            "子(神后)",
        ),
        (
            "2026-02-04 04:03",
            "立春上元，阳遁8局。四柱 丙午年 庚寅月",
            "子(神后)",
        ),
        ("2026-06-21 16:20", "芒种上元，阳遁6局", "申(传送)"),
        ("2026-06-21 16:30", "夏至上元，阴遁9局", "未(小吉)"),
        ("2026-12-22 04:50", "大雪中元，阴遁7局", "寅(功曹)"),
        ("2026-12-22 04:51", "冬至中元，阳遁7局", "丑(大吉)"),
    ] {
        let qimen = chart("qimen_chart", json!({"datetime":time}));
        assert!(qimen.contains(ju), "{time} {qimen}");
        let liuren = chart("daliuren_chart", json!({"datetime":time}));
        assert!(liuren.contains(&format!("月将 {month}")), "{time} {liuren}");
    }
    let leap = chart(
        "meihua_divine",
        json!({"datetime":"2025-08-10 12:00","mode":"time"}),
    );
    contains(&leap, &["闰六月十七", "月 6，日 17", "动爻 6"]);
    let before_spring = chart(
        "meihua_divine",
        json!({"mode":"time","datetime":"2025-01-30 12:00"}),
    );
    contains(&before_spring, &["乙巳年", "年支数 6"]);
}

#[test]
fn calendar_and_ephemeris_ranges_are_independent() {
    for datetime in ["0002-01-01 00:00", "9998-12-31 23:59"] {
        chart("qimen_chart", json!({"datetime":datetime}));
        chart("heluo_chart", json!({"datetime":datetime,"gender":"男"}));
        chart("meihua_divine", json!({"datetime":datetime,"mode":"time"}));
        rejected("astro_natal", json!({"datetime":datetime}));
    }
    for (y, yuan) in [
        (1863, "下元"),
        (1864, "上元"),
        (1924, "中元"),
        (1984, "下元"),
        (2044, "上元"),
    ] {
        let h = chart(
            "heluo_chart",
            json!({"datetime":format!("{y}-06-01 00:15"),"gender":"female"}),
        );
        assert!(h.contains(yuan));
    }
}
