//! Public regression vectors. Exercise the same validation and rendering
//! path used by the Worker, including failed calls.
use mcp_server_natal::mcp::protocol;
use serde_json::{Value, json};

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
        rejected("heluo_chart", json!({"datetime":datetime,"gender":"男"}));
        rejected("astro_natal", json!({"datetime":datetime}));
    }
    for datetime in ["1900-01-01 00:00", "2000-02-29 23:59", "2100-12-31 23:59"] {
        chart("heluo_chart", json!({"datetime":datetime,"gender":"男"}));
    }
}

#[test]
fn cross_field_conflicts_missing_values_and_impossible_cycles() {
    let cases = [
        (
            "heluo_chart",
            json!({"datetime":BIRTH,"gender":"male","targetYear":2002}),
            "targetYear",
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
fn calendar_and_ephemeris_ranges_are_independent() {
    for datetime in ["0002-01-01 00:00", "9998-12-31 23:59"] {
        chart("heluo_chart", json!({"datetime":datetime,"gender":"男"}));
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

const SAMPLE: &str = "1990-05-15 14:30";

#[test]
fn bazi_period_rules_follow_the_period_pillar() {
    let body = chart(
        "bazi_timeline",
        json!({"datetime":SAMPLE,"gender":"男","startYear":2025,"count":3}),
    );
    // The natal day pillar 庚辰 is 魁罡 and 十恶大败; periods must not inherit it.
    row(
        &body,
        &[
            "| 2025 |",
            "禄神、词馆、驿马、学堂、丧门、孤辰、空亡 |",
            "劫煞、亡神、十恶大败 |",
        ],
    );
    assert!(!row(&body, &["| 2026 |", "福星贵人"]).contains("魁罡"));
    row(&body, &["| 2026 |", "福星贵人、灾煞、将星、阴差阳错 |"]);
    // Stem clashes and a period branch repeating a natal self-punishing branch.
    row(&body, &["| 2025 | 乙巳 |", "月柱辛巳:辛乙相冲"]);
    row(&body, &["| 2026 | 丙午 |", "年柱庚午:午午自刑"]);
    row(&body, &["| 2026 | 丙午 |", "胎元壬申:壬丙相冲"]);
    row(&body, &["| 2027 | 丁未 |", "时柱癸未:癸丁相冲"]);
    // bazi_structure ends with its next-step hint rather than a boundary.
    let natal = invoke(
        "bazi_structure",
        json!({"datetime":"1984-03-10 12:00","gender":"女"}),
    );
    let natal = natal["content"][0]["text"].as_str().expect("text");
    row(natal, &["| 天干相冲 | 月柱丁卯 与 日柱癸卯: 丁癸相冲 |"]);
}

#[test]
fn ziwei_layer_transformations_and_topic_columns_agree() {
    let base = json!({"birthDatetime":SAMPLE,"gender":"男","targetDatetime":"2026-12-16 10:00"});
    let mut yearly = base.clone();
    yearly["scope"] = json!("yearly");
    let scope = chart("ziwei_scope_detail", yearly);
    row(&scope, &["| 禄 | 天同 | 疾厄(辛巳) | 兄弟 |"]);
    row(&scope, &["| 忌 | 廉贞 | 官禄(戊寅) | 财帛 |"]);
    let mut topic = base;
    topic["topic"] = json!("career");
    let topic = chart("ziwei_topic_context", topic);
    // Each row reports stars and transformations of the same yearly palace.
    row(&topic, &["| 迁移 | 庚辰 |", "| 福德(戊子) | - | - |"]);
    row(&topic, &["| 财帛 | 壬午 |", "| 官禄(戊寅) | - | 忌 |"]);
    row(
        &topic,
        &["| 福德 | 戊子 |", "| 夫妻(甲申) | 流昌、流马 | - |"],
    );
}

#[test]
fn natal_dignities_balance_lots_and_placidus() {
    let body = chart(
        "astro_natal",
        json!({"datetime":SAMPLE,"lat":31.23,"lon":121.47,"houseSystem":"placidus","includeMinorAspects":true}),
    );
    row(&body, &["| 月亮 |", "摩羯 24°20'", "| 失势 | 土星 |"]);
    row(&body, &["| 木星 |", "| 擢升 | 月亮 |"]);
    row(&body, &["| 冥王星 |", "| 入庙 | 火星/冥王星 |"]);
    row(&body, &["| 土象 | 6 |"]);
    row(&body, &["| 第10宫 | 巨蟹 01°33' | 月亮 |"]);
    row(&body, &["| 太阳 | 半刑 45° | 木星 |", "入相"]);
    row(&body, &["| 冥王星 | 半刑 45° | ASC |", "| - |"]);
    contains(
        &body,
        &[
            "月相 亏凸月",
            "命主星（上升守护）金星",
            "福点 双子 01°37'",
            "分宫 Placidus",
        ],
    );
    assert!(!body.contains("| 北交点 | 冲 180° | 南交点 |"));
    let plain = chart("astro_natal", json!({"datetime":SAMPLE}));
    assert!(!plain.contains("半刑"));
    let msg = rejected(
        "astro_natal",
        json!({"datetime":SAMPLE,"houseSystem":"placidus"}),
    );
    assert!(msg.contains("placidus"), "{msg}");
}

#[test]
fn progressions_snapshot_and_exact_dates() {
    let body = chart(
        "astro_progressions",
        json!({"birthDatetime":SAMPLE,"targetDate":"2026-12-16","lat":31.23,"lon":121.47}),
    );
    contains(
        &body,
        &[
            "年龄 36.59 岁",
            "UTC 1990-06-20",
            "太阳弧 35.07",
            "次限月相 残月",
            "太阳弧四轴：MC 狮子",
        ],
    );
    row(
        &body,
        &[
            "| 太阳 | 金牛 24°10' | 双子 29°14' |",
            "已换座",
            "双子 29°14'",
        ],
    );
    row(&body, &["| 2026-06-06 | 次限 | 月亮 | 合 0° | 本命太阳 |"]);
    row(
        &body,
        &["| 2026-05-17 | 太阳弧 | 水星 | 六合 60° | 本命金星 |"],
    );
    // Progressed outer planets never aspect their own natal degree.
    assert!(!body.contains("| 次限 | 冥王星 | 合 0° | 本命冥王星 |"));
    let msg = rejected(
        "astro_progressions",
        json!({"birthDatetime":SAMPLE,"targetDate":"1990-01-01"}),
    );
    assert!(msg.contains("targetDate"), "{msg}");
}

#[test]
fn vedic_natal_rashi_navamsa_and_karaka() {
    let body = chart(
        "vedic_natal",
        json!({"birthDatetime":SAMPLE,"lat":31.23,"lon":121.47}),
    );
    contains(
        &body,
        &[
            "上升 Kanya/处女 07°44'",
            "UttaraAshadha/斗宿 Pada 2",
            "灵魂星（Atmakaraka）Mangala/火星",
        ],
    );
    row(
        &body,
        &[
            "| Shukra/金星 |",
            "Revati/奎宿 1",
            "| 入旺 | 7 | Dhanu/射手 |",
        ],
    );
    row(&body, &["| Shani/土星 |", "| 逆行 | 入庙 | 5 |"]);
    row(
        &body,
        &["| Surya/太阳 |", "Krittika/昴宿 2", "| 9 | Makara/摩羯 |"],
    );
    row(
        &body,
        &["| 第5宫 | Makara/摩羯 | Shani/土星 | Chandra/月亮、Shani/土星、Rahu/罗睺 |"],
    );
    // The dasha lord follows the same birth mansion.
    let dasha = chart("vedic_dasha", json!({"birthDatetime":SAMPLE}));
    contains(&dasha, &["UttaraAshadha/斗宿，Pada 2", "首运 太阳"]);
}

#[test]
fn bazhai_life_trigram_and_flying_stars() {
    let body = chart(
        "bazhai_mingua",
        json!({"birthDatetime":SAMPLE,"gender":"女","targetYear":2026}),
    );
    contains(
        &body,
        &[
            "女命 本命星 五黄廉贞土，命卦 艮卦（东北），属西四命",
            "下元七运（1984–2003）",
        ],
    );
    row(&body, &["| 生气 | 吉 | 西南 |"]);
    row(&body, &["| 绝命 | 凶 | 东南 |"]);
    contains(
        &body,
        &[
            "中宫 一白贪狼水；本命星飞临南",
            "南 五黄廉贞土（本命星）",
            "西北 二黑巨门土",
        ],
    );
    row(&body, &["| 寅月 | 八白左辅土 |"]);
    row(&body, &["| 丑月 | 六白武曲金 |"]);
    // Born before 立春 1990: the year is still 己巳 1989, male 坤.
    let early = chart(
        "bazhai_mingua",
        json!({"birthDatetime":"1990-01-20 14:30","gender":"男"}),
    );
    contains(
        &early,
        &[
            "立春年 1989（己巳年）",
            "男命 本命星 二黑巨门土，命卦 坤卦（西南）",
        ],
    );
    let male = chart(
        "bazhai_mingua",
        json!({"birthDatetime":SAMPLE,"gender":"male"}),
    );
    contains(&male, &["命卦 坎卦（北），属东四命"]);
    row(&male, &["| 天医 | 吉 | 东 |"]);
}

// Cases reported in an independent review against Swiss Ephemeris 2.10.

#[test]
fn applying_and_separating_across_an_exact_conjunction() {
    // New moon of 2024-04-08 is exact near 18:22 UTC.
    for (time, error, motion) in [
        ("18:10", "0.105°", "入相"),
        ("18:20", "0.008°", "入相"),
        ("18:25", "0.040°", "出相"),
    ] {
        let body = chart(
            "astro_natal",
            json!({"datetime":format!("2024-04-08 {time}"),"tzOffsetHours":0}),
        );
        row(&body, &["| 太阳 | 合 0° | 月亮 |", error, motion]);
    }
}

#[test]
fn sidereal_moon_on_a_nakshatra_boundary() {
    // Swiss Lahiri gives 146.66419°, just before 146°40' (Uttara Phalguni).
    let body = chart(
        "vedic_natal",
        json!({"birthDatetime":"1990-06-01 04:47","tzOffsetHours":0}),
    );
    let moon = row(&body, &["| Chandra/月亮 |"]);
    let lon = moon.split(" | ").nth(1).expect("longitude");
    let lon = lon.trim_end_matches('°').parse::<f64>().expect("number");
    assert!((lon - 146.66419).abs() < 0.0002, "{moon}");
    contains(
        moon,
        &["PurvaPhalguni/张宿 4", "Venus/金星", "Vrischika/天蝎"],
    );
}

#[test]
fn solar_arc_angles_and_progression_boundaries() {
    let body = chart(
        "astro_progressions",
        json!({"birthDatetime":"1990-06-01 12:00","targetDate":"2020-06-01","lat":31.23,"lon":121.47,"orb":3}),
    );
    // The summary and the aspect rows use the same directed ASC (天秤 10°18').
    contains(&body, &["ASC 天秤 10°18'"]);
    row(&body, &["| 太阳弧 | ASC | 拱 120° | 本命太阳 | 0.110° |"]);
    let year = chart(
        "astro_progressions",
        json!({"birthDatetime":"1990-06-01 12:00","targetDate":"2026-06-01","lat":31.23,"lon":121.47}),
    );
    for event in [
        "| 2026-01-29 | 次限 | 月亮 | 刑 90° | 本命火星 |",
        "| 2026-03-11 | 次限 | 月亮 | 拱 120° | 本命金星 |",
        "| 2026-04-16 | 太阳弧 | 冥王星 | 刑 90° | 本命月亮 |",
        "| 2026-05-10 | 次限 | 水星 | 六合 60° | 本命月亮 |",
        "| 2026-09-27 | 次限 | 月亮 | 合 0° | 本命天王星 |",
        "| 2026-10-28 | 太阳弧 | 月亮 | 刑 90° | 本命土星 |",
    ] {
        row(&year, &[event]);
    }
    // The birth day itself is a valid target, even for an evening birth.
    let birthday = chart(
        "astro_progressions",
        json!({"birthDatetime":"1990-06-01 18:00","targetDate":"1990-06-01"}),
    );
    contains(&birthday, &["年龄 0.00 岁"]);
    let msg = rejected(
        "astro_progressions",
        json!({"birthDatetime":"1990-06-01 18:00","targetDate":"1990-05-31"}),
    );
    assert!(msg.contains("targetDate"), "{msg}");
}

#[test]
fn bazi_structure_lists_stem_clashes() {
    let result = invoke(
        "bazi_structure",
        json!({"datetime":"2024-08-04 08:30","gender":"男"}),
    );
    let body = result["content"][0]["text"].as_str().expect("text");
    row(body, &["年柱甲辰 与 日柱庚子: 甲庚相冲"]);
    row(body, &["年柱甲辰 与 时柱庚辰: 甲庚相冲"]);
}

// Cases from the second independent review.

#[test]
fn solar_arc_milestones_fast_angles_and_year_edges() {
    let base = |target: &str, extra: Value| {
        let mut args =
            json!({"birthDatetime":"2000-01-01 12:00","tzOffsetHours":0,"targetDate":target});
        for (k, v) in extra.as_object().expect("object") {
            args[k] = v.clone();
        }
        chart("astro_progressions", args)
    };
    // A 60° arc: every directed point sextiles its own origin, listed once.
    let milestone = base("2059-03-01", json!({}));
    row(
        &milestone,
        &["| 2059-03-01 | 太阳弧 | 全部推进点（ASC 除外） | 六合 60° | 各自本命位置 |"],
    );
    // At 66.5°N the directed ASC moves several degrees between samples.
    let polar = base("2026-02-14", json!({"lat":66.5,"lon":-39.059}));
    row(
        &polar,
        &["| 2026-02-14 | 太阳弧 | ASC | 刑 90° | 本命太阳 |"],
    );
    // An exact aspect 0.22 s before local New Year stays in its own year.
    let edge = json!({"lat":0,"lon":115.04353283});
    let year = base("2026-06-01", edge.clone());
    row(&year, &["| 2026-12-31 | 次限 | 太阳 | 刑 90° | 本命MC |"]);
    // The solar-arc Sun is the progressed Sun and is not listed twice.
    assert!(!year.contains("| 太阳弧 | 太阳 |"));
    let next = base("2027-06-01", edge);
    assert!(!next.contains("| 2027-01-01 | 次限 | 太阳 | 刑 90° | 本命MC |"));
}

#[test]
fn vedic_retrograde_uses_sidereal_motion() {
    // Saturn near its 2024 station: tropically still direct, sidereally retrograde.
    let body = chart(
        "vedic_natal",
        json!({"birthDatetime":"2024-06-29 18:55","tzOffsetHours":0}),
    );
    row(&body, &["| Shani/土星 |", "| 逆行 |"]);
}

// Cases from the third independent review.

#[test]
fn stations_split_progression_searches_and_retrograde_flags() {
    // Mercury stations retrograde just after this birth: the progressed
    // Mercury leaves its natal degree and comes back on 2024-04-04.
    let body = chart(
        "astro_progressions",
        json!({"birthDatetime":"2024-04-01 22:10","tzOffsetHours":0,"targetDate":"2024-04-01"}),
    );
    row(&body, &["| 2024-04-04 | 次限 | 水星 | 合 0° | 本命水星 |"]);
    contains(&body, &["UTC 2024-04-01 22:10:00"]);
    // The directed ASC equals the natal ASC exactly at birth.
    let birth = chart(
        "astro_progressions",
        json!({"birthDatetime":"2000-01-01 12:00","tzOffsetHours":0,"targetDate":"2000-01-01","lat":31,"lon":-75}),
    );
    row(&birth, &["| 2000-01-01 | 太阳弧 | ASC | 合 0° | 本命ASC |"]);
    // Mercury is already retrograde at 22:15, which a one-day difference misses.
    let at = json!({"datetime":"2024-04-01 22:15","tzOffsetHours":0});
    row(&chart("astro_natal", at), &["| 水星 | 27.2", "| 逆行 |"]);
    let vedic = chart(
        "vedic_natal",
        json!({"birthDatetime":"2024-04-01 22:15","tzOffsetHours":0}),
    );
    row(&vedic, &["| Budha/水星 |", "| 逆行 |"]);
}
