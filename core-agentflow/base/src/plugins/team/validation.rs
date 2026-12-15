//! Input normalization shared by Team task commands
//! (packages/team/agent-team/src/validation.ts).
use super::error::TeamError;
use crate::plugins::agentflow::{js_len, js_trim, json_string};

/// `requiredText(value, field, maxLength)`: trimmed non-empty text of at
/// most `max_length` UTF-16 code units.
pub fn required_text(value: &str, field: &str, max_length: usize) -> Result<String, TeamError> {
    let text = js_trim(value);
    if text.is_empty() {
        return Err(TeamError::new(format!("{field} must be non-empty"), "TEAM_INVALID_ARGUMENT"));
    }
    if js_len(text) > max_length {
        return Err(TeamError::new(format!("{field} exceeds {max_length} characters"), "TEAM_INVALID_ARGUMENT"));
    }
    Ok(text.to_owned())
}

/// `writeScope(value)`: one workspace-relative path prefix, slash-separated,
/// without a leading `./` or trailing slashes. Not a lock.
pub fn write_scope(value: &str) -> Result<String, TeamError> {
    let slashed = value.replace('\\', "/");
    let stripped = slashed.strip_prefix("./").unwrap_or(&slashed);
    let normalized = stripped.trim_end_matches('/');
    let bytes = normalized.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let bad_segment = normalized
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..");
    if normalized.is_empty() || normalized.starts_with('/') || drive || bad_segment {
        return Err(TeamError::new(
            format!("invalid workspace-relative write scope {}", json_string(value)),
            "TEAM_INVALID_WRITE_SCOPE",
        ));
    }
    Ok(normalized.to_owned())
}
