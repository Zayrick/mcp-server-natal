pub(crate) mod datetime;
pub(crate) mod ephemeris;
pub(crate) mod ganzhi;
pub(crate) mod hexagram;
pub(crate) mod markdown;

pub(crate) use crate::contract::JsonObject as Args;
use serde_json::Value;

/// The public schema has already checked types and bounds. JSON Schema also
/// treats a number like 3.0 as an integer, which Value::as_u64 alone misses.
pub(crate) trait Arguments {
    fn text(&self, key: &str) -> Option<&str>;
    fn required(&self, key: &str) -> Result<&str, String>;
    fn number(&self, key: &str) -> Option<f64>;
    fn integer(&self, key: &str) -> Option<usize>;
    fn flag(&self, key: &str) -> Option<bool>;
    fn reject(&self, keys: &[&str]) -> Result<(), String>;
}

impl Arguments for Args {
    fn text(&self, key: &str) -> Option<&str> {
        self.get(key)?.as_str()
    }
    fn required(&self, key: &str) -> Result<&str, String> {
        self.text(key).ok_or_else(|| format!("缺少参数 {key}"))
    }
    fn number(&self, key: &str) -> Option<f64> {
        self.get(key)?.as_f64().filter(|v| v.is_finite())
    }
    fn integer(&self, key: &str) -> Option<usize> {
        self.number(key)
            .filter(|n| n.fract() == 0.0 && (1.0..=1_000_000.0).contains(n))
            .map(|v| v as usize)
    }
    fn flag(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(Value::as_bool)
    }
    fn reject(&self, keys: &[&str]) -> Result<(), String> {
        if let Some(key) = keys.iter().find(|key| self.contains_key(**key)) {
            return Err(format!("{key} 与当前模式冲突"));
        }
        Ok(())
    }
}
