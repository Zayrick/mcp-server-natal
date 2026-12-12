//! Draft 7 schemas for the additional chart and ephemeris tools.
use super::{JsonObject, object, string};
use crate::domain::shared::{
    ephemeris::{DEFAULT_TRANSITS, PLANETS},
    ganzhi::{BRANCHES, STEMS},
};
use serde_json::{Value, json};

fn schema(properties: Value, required: &[&str]) -> JsonObject {
    object(json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "type": "object", "properties": properties, "required": required,
        "additionalProperties": false
    }))
}

fn civil() -> Value {
    string("当地民用时间 YYYY-MM-DD HH:MM，0002–9998")
}
fn datetime() -> Value {
    string("当地民用时间 YYYY-MM-DD HH:MM，1900–2100")
}
fn year() -> Value {
    json!({"type":"integer","minimum":1900,"maximum":2100})
}
fn count() -> Value {
    json!({"type":"integer","minimum":1,"maximum":1000000})
}
fn numbered_branch(description: &str) -> Value {
    let mut value = count();
    value["description"] = json!(description);
    value
}
fn gender() -> Value {
    json!({"type":"string","enum":["男","女","male","female"]})
}
fn branch() -> Value {
    json!({"type":"string","enum":BRANCHES})
}
fn rule() -> Value {
    json!({"type":"string","enum":["day_night","day","night"],"default":"day_night","description":"默认卯至申取昼贵，酉至寅取夜贵"})
}
fn offset() -> Value {
    json!({"type":"number","minimum":-12,"maximum":14,"default":8.0,"description":"出生时当地相对 UTC 的小时偏移，含夏令时"})
}
fn lat() -> Value {
    json!({"type":"number","minimum":-66.5,"maximum":66.5,"description":"纬度，北纬为正，须同时传经度"})
}
fn lon() -> Value {
    json!({"type":"number","minimum":-180,"maximum":180,"description":"经度，东经为正，须同时传纬度"})
}

pub(super) fn qimen() -> JsonObject {
    let stem = json!({"type":"string","enum":STEMS});
    schema(
        json!({"datetime":civil(),"yearStem":stem,"dayMasterStem":stem}),
        &["datetime"],
    )
}

pub(super) fn daliuren() -> JsonObject {
    schema(
        json!({
            "datetime":datetime(),"zhanShi":branch(),"numberSum":numbered_branch("按报数取占时，1 为子，12 为亥，循环计数。与 zhanShi 互斥"),"guiRenRule":rule(),
            "birthYearGz": string("本命年干支，如壬午"), "gender":gender(),
            "virtualAge":{"type":"integer","minimum":1,"maximum":120,"description":"与 gender 一同提供以计算行年"}
        }),
        &["datetime"],
    )
}

pub(super) fn jinkoujue() -> JsonObject {
    schema(
        json!({"datetime":datetime(),"difen":branch(),"number":numbered_branch("按报数取地分，1 为子，12 为亥，循环计数。与 difen 二选一"),"guiRenRule":rule()}),
        &["datetime"],
    )
}

pub(super) fn meihua() -> JsonObject {
    schema(
        json!({
            "mode":{"type":"string","enum":["time","number"],"description":"time 需 datetime，number 需 num1、num2，可用 num3 直接定动爻"},
            "datetime":civil(),"num1":count(),"num2":count(),"num3":count(),"hourBranch":branch(),
            "includeHour":{"type":"boolean","default":true,"description":"两数起卦时加上所给的时辰数"}
        }),
        &["mode"],
    )
}

pub(super) fn heluo() -> JsonObject {
    schema(
        json!({
            "datetime":civil(),"gender":gender(),"targetYear":year(),
            "yuan":{"type":"string","enum":["auto","上元","中元","下元"],"default":"auto"}
        }),
        &["datetime", "gender"],
    )
}

pub(super) fn liuyao() -> JsonObject {
    schema(
        json!({
            "datetime":civil(),
            "mode":{"type":"string","enum":["coins","lines","time","number"],"description":"coins 或 lines 需提供 lines，number 需 num1、num2"},
            "lines":{"type":"array","minItems":6,"maxItems":6,"items":{"type":"integer","minimum":6,"maximum":9},
            "description":"初爻至上爻，6 老阴、7 少阳、8 少阴、9 老阳"},
            "num1":count(),"num2":count(),"num3":count()
        }),
        &["datetime", "mode"],
    )
}

pub(super) fn natal() -> JsonObject {
    schema(
        json!({
            "datetime":datetime(),"tzOffsetHours":offset(),"lat":lat(),"lon":lon(),
            "orb":{"type":"number","minimum":0.5,"maximum":10,"default":6.0}
        }),
        &["datetime"],
    )
}

pub(super) fn transits() -> JsonObject {
    schema(
        json!({
            "birthDatetime":datetime(),"tzOffsetHours":offset(),"year":year(),
            "startDate":string("YYYY-MM-DD，与 endDate 成对提供，和 year 互斥"),
            "endDate":string("YYYY-MM-DD，包含该日，最多五年"),
            "transitPlanets":{"type":"array","minItems":1,"maxItems":PLANETS.len(),"uniqueItems":true,
                "items":{"type":"string","enum":PLANETS},"default":DEFAULT_TRANSITS},
            "maxOrb":{"type":"number","minimum":0.05,"maximum":3,"default":0.5},
            "includeEclipses":{"type":"boolean","default":true}
        }),
        &["birthDatetime"],
    )
}

pub(super) fn firdaria() -> JsonObject {
    schema(
        json!({
            "birthDatetime":datetime(),"tzOffsetHours":offset(),"isDayBirth":{"type":"boolean"},
            "lat":lat(),"lon":lon(),"targetYear":year()
        }),
        &["birthDatetime"],
    )
}

pub(super) fn relocation() -> JsonObject {
    schema(
        json!({
            "birthDatetime":datetime(),"tzOffsetHours":offset(),"solarReturnYear":year(),
            "cities":{"type":"array","minItems":1,"maxItems":30,"items":{
                "type":"object","properties":{"name":{"type":"string","minLength":1,"maxLength":80},"lat":lat(),"lon":lon()},
                "required":["name","lat","lon"],"additionalProperties":false
            }},
            "angleOrb":{"type":"number","minimum":1,"maximum":10,"default":6.5}
        }),
        &["birthDatetime"],
    )
}

pub(super) fn vedic() -> JsonObject {
    schema(
        json!({
            "birthDatetime":datetime(),"tzOffsetHours":offset(),"startYear":year(),"endYear":year(),
            "includePratyantardasha":{"type":"boolean","default":false,"description":"展开三级小运时年份跨度最多 3 年，否则最多 20 年"}
        }),
        &["birthDatetime"],
    )
}
