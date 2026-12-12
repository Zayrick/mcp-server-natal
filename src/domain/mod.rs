//! Domain entry points. Library-specific types stay behind these modules.

mod astro;
pub mod bazi;
mod daliuren;
mod heluo;
mod liuyao;
mod meihua;
mod qimen;
pub(crate) mod shared;
mod vedic;
pub mod ziwei;

use serde_json::{Map, Value};

/// Dispatch a public MCP tool to its domain engine.
pub fn execute(tool: &str, arguments: &Map<String, Value>) -> Result<String, String> {
    match tool {
        "bazi_chart" | "bazi_structure" | "bazi_timeline" | "bazi_period_detail"
        | "bazi_shensha" => bazi::execute(tool, arguments),
        "ziwei_chart"
        | "ziwei_palace_detail"
        | "ziwei_horoscope_overview"
        | "ziwei_scope_detail"
        | "ziwei_topic_context" => ziwei::execute(tool, arguments),
        "qimen_chart" => qimen::chart(arguments),
        "daliuren_chart" => daliuren::chart(arguments),
        "jinkoujue_chart" => daliuren::jinkoujue(arguments),
        "meihua_divine" => meihua::divine(arguments),
        "heluo_chart" => heluo::chart(arguments),
        "liuyao_chart" => liuyao::chart(arguments),
        "astro_natal" => astro::natal(arguments),
        "astro_transits" => astro::transits(arguments),
        "astro_firdaria_profection" => astro::firdaria(arguments),
        "astro_relocation" => astro::relocation(arguments),
        "vedic_dasha" => vedic::dasha(arguments),
        _ => Err(format!("Unknown tool: {tool}")),
    }
}
