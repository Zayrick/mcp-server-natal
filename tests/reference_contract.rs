use mcp_server_natal::{contract::server_info_text, mcp::protocol};
use serde_json::{Value, json};

const TOOL_NAMES: [&str; 19] = [
    "bazi_chart",
    "bazi_structure",
    "bazi_timeline",
    "bazi_period_detail",
    "bazi_shensha",
    "ziwei_chart",
    "ziwei_palace_detail",
    "ziwei_horoscope_overview",
    "ziwei_scope_detail",
    "ziwei_topic_context",
    "heluo_chart",
    "bazhai_mingua",
    "astro_natal",
    "astro_transits",
    "astro_progressions",
    "astro_firdaria_profection",
    "astro_relocation",
    "vedic_natal",
    "vedic_dasha",
];

const LEGACY_TOOL_NAMES: [&str; 11] = [
    "convert_to_ganzhi",
    "get_current_ganzhi",
    "get_bazi_chart",
    "get_bazi_shensha",
    "get_bazi_fortune",
    "get_bazi_flow_month",
    "get_bazi_flow_day",
    "get_bazi_flow_hour",
    "get_ziwei_chart",
    "get_ziwei_horoscope",
    "get_ziwei_scope_detail",
];

fn request(method: &str, params: Value) -> Value {
    let payload = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params,
    });
    protocol::handle(payload).expect("JSON-RPC response")
}

fn call_tool(name: &str, arguments: Value) -> Value {
    request("tools/call", json!({"name": name, "arguments": arguments}))["result"].clone()
}

fn markdown(result: &Value) -> &str {
    assert_ne!(result.get("isError"), Some(&Value::Bool(true)));
    assert!(result.get("structuredContent").is_none());
    assert!(result.get("isError").is_none());
    let content = result["content"].as_array().expect("content array");
    assert_eq!(content.len(), 1);
    assert_eq!(content[0]["type"], "text");
    content[0]["text"].as_str().expect("Markdown text")
}

#[test]
fn server_info_matches_reference_fallback() {
    let body = server_info_text();
    assert!(body.contains("Natal Chart MCP Server"));
    assert!(body.contains("MCP endpoint: /natal"));
    for name in TOOL_NAMES {
        assert!(body.contains(&format!("| {name} |")));
    }
    for name in LEGACY_TOOL_NAMES {
        assert!(!body.contains(name));
    }
}

#[test]
fn exposes_exact_tool_surface_and_schema_boundaries() {
    let response = request("tools/list", json!({}));
    let tools = response["result"]["tools"].as_array().expect("tools array");
    let names = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name"))
        .collect::<Vec<_>>();
    assert_eq!(names, TOOL_NAMES);
    for tool in tools {
        let description = tool["description"].as_str().expect("description");
        assert!(description.contains("适用场景:"));
        assert!(description.contains("不要"));
        assert!(description.contains("下一步:"));
        assert!(tool.get("outputSchema").is_none());
        assert_eq!(tool["execution"]["taskSupport"], "forbidden");
    }
}

#[test]
fn all_ten_tools_return_markdown_only() {
    let cases = [
        (
            "bazi_chart",
            json!({"datetime":"2024-01-15 08:30","gender":"男"}),
            "八字本命基础盘",
        ),
        (
            "bazi_structure",
            json!({"datetime":"2024-01-15 08:30","gender":"男"}),
            "八字命局结构证据",
        ),
        (
            "bazi_timeline",
            json!({"datetime":"2024-01-15 08:30","gender":"男","startYear":2026,"count":2}),
            "八字大运流年时间轴",
        ),
        (
            "bazi_period_detail",
            json!({"datetime":"2024-01-15 08:30","gender":"男","scope":"day","date":"2026-06-12"}),
            "八字单一周期详盘",
        ),
        (
            "bazi_shensha",
            json!({"datetime":"2024-01-15 08:30"}),
            "常用八字神煞辅助表",
        ),
        (
            "ziwei_chart",
            json!({"datetime":"2024-01-15 08:30","gender":"男","profile":"sanhe"}),
            "紫微斗数本命全盘",
        ),
        (
            "ziwei_palace_detail",
            json!({"datetime":"2024-01-15 08:30","gender":"男","palace":"命宫"}),
            "紫微斗数单宫详盘",
        ),
        (
            "ziwei_horoscope_overview",
            json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00","profile":"sanhe"}),
            "紫微运限总览",
        ),
        (
            "ziwei_scope_detail",
            json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00","scope":"yearly","focusPalace":"命宫"}),
            "紫微单层运限详盘",
        ),
        (
            "ziwei_topic_context",
            json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00","topic":"career"}),
            "紫微专题取证",
        ),
    ];

    // FNV-1a fingerprints of the registry entry, full Markdown and the error
    // for {}. Metadata and errors are unchanged from the original ten-tool
    // Worker. Markdown was re-pinned for period shensha judged on the period
    // pillar, stem clashes and period self-punishment (bazi_timeline,
    // bazi_period_detail), layer four-transformation landing palaces
    // (ziwei_scope_detail) and yearly stars read from the yearly palace
    // (ziwei_topic_context). Re-pin only for an intended output change.
    let baseline: [(u64, u64, u64); 10] = [
        (0x60c44a10ca089877, 0xcaf51cd6e6782ed9, 0x3e7df3167debdb25),
        (0x403d8df34ab0205e, 0x3a56f7f51fc593c8, 0x609e35076b4e7264),
        (0x60fc5e36293f5984, 0xb6de2e825f33ee64, 0xaafdce7628af9368),
        (0xbe63d7c487f58b7c, 0xb66fd56a02c6ce49, 0x4b0b205f6aff25f7),
        (0x867b0cdff94812d6, 0x81a5cfab010b0fa9, 0x96074aeb892f9f05),
        (0xb3ea406aae1e8fca, 0xb2ba05f0404b060a, 0x9c73821e53dc5cc5),
        (0xdca3df2a5db92f09, 0xb7e0585bdbf28bd5, 0x569991badd5cb332),
        (0xcf4a6b2dfe6e4ea8, 0x84f4ed4388e7a1a6, 0xd788b5a60a14db07),
        (0x36f7154a58027df3, 0x1b672af115633abf, 0x80d42c0251c31ece),
        (0x187d623157280f99, 0xacc17ff62cf1ece7, 0x761044a601c1fc20),
    ];
    fn fingerprint(s: &str) -> u64 {
        s.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        })
    }
    let listing = request("tools/list", json!({}));
    for (i, (name, arguments, title)) in cases.into_iter().enumerate() {
        let result = call_tool(name, arguments);
        let text = markdown(&result);
        let (registry, output, error) = baseline[i];
        assert_eq!(
            fingerprint(&listing["result"]["tools"][i].to_string()),
            registry,
            "{name} metadata"
        );
        assert_eq!(fingerprint(text), output, "{name} Markdown");
        let bad = call_tool(name, json!({}));
        assert_eq!(bad["isError"], true);
        assert_eq!(
            fingerprint(bad["content"][0]["text"].as_str().expect("error text")),
            error,
            "{name} error"
        );
        assert!(text.contains(title), "{name}");
        assert!(text.lines().any(|line| line.starts_with("| ")), "{name}");
    }
}

#[test]
fn ganzhi_periods_include_reference_gregorian_ranges() {
    let timeline = call_tool(
        "bazi_timeline",
        json!({"datetime":"2024-01-15 08:30","gender":"男","startYear":2026,"count":1}),
    );
    assert!(markdown(&timeline).contains("| 年份 | 公历实际对应范围 | 年龄 |"));

    let month = call_tool(
        "bazi_period_detail",
        json!({"datetime":"2024-01-15 08:30","gender":"男","scope":"month","year":2026,"month":5}),
    );
    assert!(markdown(&month).contains("公历实际对应范围: 2026-06-05"));

    let hour = call_tool(
        "bazi_period_detail",
        json!({"datetime":"2024-01-15 08:30","gender":"男","scope":"hour","date":"2026-06-12","hour":18}),
    );
    assert!(
        markdown(&hour).contains("公历实际对应范围: 2026-06-12 17:00:00 至 2026-06-12 18:59:59")
    );

    let overview = call_tool(
        "ziwei_horoscope_overview",
        json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00"}),
    );
    let overview = markdown(&overview);
    assert!(overview.contains("| 层级 | 干支 | 公历实际对应范围 |"));
    assert!(overview.contains("2026-06-12 17:00:00 至 2026-06-12 18:59:59"));
}

#[test]
fn tool_responsibility_boundaries_are_preserved() {
    let structure = call_tool(
        "bazi_structure",
        json!({"datetime":"2024-01-15 08:30","gender":"男"}),
    );
    let structure = markdown(&structure);
    assert!(structure.contains("不输出最终断命结论"));
    assert!(!structure.contains("公历实际对应范围"));

    let overview = call_tool(
        "ziwei_horoscope_overview",
        json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00"}),
    );
    let overview = markdown(&overview);
    assert!(overview.contains("只做导航"));
    assert!(overview.contains("下一步必须调用 ziwei_scope_detail"));

    let topic = call_tool(
        "ziwei_topic_context",
        json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00","topic":"career"}),
    );
    let topic = markdown(&topic);
    assert!(topic.len() < 6_000);
    for palace in ["官禄", "迁移", "财帛", "福德"] {
        assert!(topic.contains(&format!("| {palace} |")));
    }
    assert!(topic.contains("ziwei_palace_detail(palace=官禄)"));
    assert!(topic.contains("ziwei_scope_detail(scope=yearly, focusPalace=官禄)"));
}

#[test]
fn invalid_arguments_are_text_tool_errors() {
    let cases = [
        ("bazi_chart", json!({"datetime":"not-a-date","gender":"男"})),
        (
            "bazi_chart",
            json!({"datetime":"2024-01-15 08:30","gender":"unknown"}),
        ),
        (
            "bazi_period_detail",
            json!({"datetime":"2024-01-15 08:30","gender":"男","scope":"week","date":"2026-06-12"}),
        ),
        (
            "ziwei_topic_context",
            json!({"birthDatetime":"2024-01-15 08:30","gender":"男","targetDatetime":"2026-06-12 18:00","topic":"education"}),
        ),
        (
            "ziwei_chart",
            json!({"datetime":"2024-01-15 08:30","gender":"男","profile":"legacy"}),
        ),
        (
            "ziwei_chart",
            json!({"datetime":"2024-01-15 08:30","gender":"男","calendar":"gregorian"}),
        ),
    ];

    for (name, arguments) in cases {
        let result = call_tool(name, arguments);
        assert_eq!(result["isError"], true, "{name}");
        assert!(
            !result["content"][0]["text"]
                .as_str()
                .expect("error text")
                .is_empty()
        );
    }
}

#[test]
fn appended_tools_publish_schemas_and_bounded_markdown() {
    let listing = request("tools/list", json!({}));
    let cases = [
        (
            "heluo_chart",
            "河洛理数排盘",
            json!({"datetime":"2003-01-06 01:30","gender":"男"}),
            "datetime gender targetYear yuan",
        ),
        (
            "bazhai_mingua",
            "八宅命卦与紫白九星",
            json!({"birthDatetime":"2003-01-06 01:30","gender":"女","targetYear":2026}),
            "birthDatetime gender targetYear",
        ),
        (
            "astro_natal",
            "西洋占星本命盘",
            json!({"datetime":"2003-01-06 01:30","lat":31.23,"lon":121.47,"houseSystem":"placidus","includeMinorAspects":true}),
            "datetime tzOffsetHours lat lon orb houseSystem includeMinorAspects",
        ),
        (
            "astro_transits",
            "占星精确行运与日月食",
            json!({"birthDatetime":"2003-01-06 01:30","year":2023}),
            "birthDatetime tzOffsetHours year startDate endDate transitPlanets maxOrb includeEclipses",
        ),
        (
            "astro_progressions",
            "次限推运与太阳弧",
            json!({"birthDatetime":"2003-01-06 01:30","targetDate":"2026-12-16","lat":31.23,"lon":121.47}),
            "birthDatetime tzOffsetHours targetDate lat lon orb",
        ),
        (
            "astro_firdaria_profection",
            "法达星限与年主星限",
            json!({"birthDatetime":"2003-01-06 01:30"}),
            "birthDatetime tzOffsetHours isDayBirth lat lon targetYear",
        ),
        (
            "astro_relocation",
            "太阳返照与ACG地理重定位",
            json!({"birthDatetime":"2003-01-06 01:30"}),
            "birthDatetime tzOffsetHours solarReturnYear cities angleOrb",
        ),
        (
            "vedic_natal",
            "印度占星本命盘",
            json!({"birthDatetime":"2003-01-06 01:30","lat":31.23,"lon":121.47}),
            "birthDatetime tzOffsetHours lat lon",
        ),
        (
            "vedic_dasha",
            "印度占星大运推演",
            json!({"birthDatetime":"2003-01-06 01:30"}),
            "birthDatetime tzOffsetHours startYear endYear includePratyantardasha",
        ),
    ];
    for (i, (name, title, input, fields)) in cases.into_iter().enumerate() {
        let entry = &listing["result"]["tools"][10 + i];
        assert_eq!(entry["name"], name);
        assert_eq!(entry["title"], title);
        let props = entry["inputSchema"]["properties"]
            .as_object()
            .expect("schema properties");
        assert_eq!(props.len(), fields.split_whitespace().count());
        for key in fields.split_whitespace() {
            assert!(props.contains_key(key), "{name} {key}")
        }
        let result = call_tool(name, input);
        let body = markdown(&result);
        assert!(body.starts_with(&format!("# {title}")), "{name}");
        assert!(body.lines().any(|l| l.starts_with("| --- |")), "{name}");
        assert!(
            body.lines().last().is_some_and(|l| l.starts_with("边界: ")),
            "{name}"
        );
        assert!(body.len() <= 12 * 1024, "{name}: {} bytes", body.len());
        let invalid = call_tool(name, json!({}));
        assert_eq!(invalid["isError"], true, "{name}");
        assert!(
            invalid["content"][0]["text"]
                .as_str()
                .is_some_and(|s| s.contains("-32602"))
        );
    }
}
