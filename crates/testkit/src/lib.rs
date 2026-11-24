//! Shared release compatibility and application regression checks.

pub mod ui_audit;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Decode a released payload and compare the resulting serialized JSON with the
/// fixture. Object member ordering and whitespace are immaterial.
pub fn unchanged_json<T: DeserializeOwned + Serialize>(fixture: &str) -> Result<(), String> {
    let expected: Value =
        serde_json::from_str(fixture).map_err(|error| format!("invalid fixture: {error}"))?;
    let decoded: T =
        serde_json::from_str(fixture).map_err(|error| format!("decode failed: {error}"))?;
    let actual =
        serde_json::to_value(decoded).map_err(|error| format!("encode failed: {error}"))?;
    if actual == expected {
        return Ok(());
    }
    Err(format!(
        "wire shape changed\nexpected: {expected}\nactual:   {actual}"
    ))
}
