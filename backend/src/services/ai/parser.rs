use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn strip_code_fences(raw: &str) -> String {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix("```json") {
        return strip_trailing_fence(rest);
    }
    if let Some(rest) = s.strip_prefix("```") {
        return strip_trailing_fence(rest);
    }
    s.to_string()
}

fn strip_trailing_fence(s: &str) -> String {
    let s = s.trim();
    if let Some(idx) = s.rfind("```") {
        s[..idx].trim().to_string()
    } else {
        s.to_string()
    }
}

pub fn parse_json_value(raw: &str) -> Result<Value, ParseError> {
    let cleaned = strip_code_fences(raw);
    let v: Value = serde_json::from_str(&cleaned)?;
    Ok(v)
}
