//! Domain entry points. Library-specific types stay behind these modules.

mod astro;
mod bazhai;
pub mod bazi;
mod heluo;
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
        "heluo_chart" => heluo::chart(arguments),
        "bazhai_mingua" => bazhai::chart(arguments),
        "astro_natal" => astro::natal(arguments),
        "astro_transits" => astro::transits(arguments),
        "astro_firdaria_profection" => astro::firdaria(arguments),
        "astro_relocation" => astro::relocation(arguments),
        "astro_progressions" => astro::progressions(arguments),
        "vedic_dasha" => vedic::dasha(arguments),
        "vedic_natal" => vedic::natal(arguments),
        _ => Err(format!("Unknown tool: {tool}")),
    }
}
