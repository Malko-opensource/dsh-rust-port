//! Port of `src/error.ts`: Timeline failures with a stable tool-result code.

use serde_json::Value;

use super::zod::{argument_detail, Check};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineErrorCode {
    InvalidArgument,
    Persistence,
    PluginConflict,
}

impl TimelineErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidArgument => "TIMELINE_INVALID_ARGUMENT",
            Self::Persistence => "TIMELINE_PERSISTENCE",
            Self::PluginConflict => "TIMELINE_PLUGIN_CONFLICT",
        }
    }
}

/// `TimelineError` (a `HarnessError` named `TimelineError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineError {
    pub message: String,
    pub code: TimelineErrorCode,
}

impl TimelineError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: TimelineErrorCode::InvalidArgument,
        }
    }
    pub fn with_code(message: impl Into<String>, code: TimelineErrorCode) -> Self {
        Self {
            message: message.into(),
            code,
        }
    }
}

impl std::fmt::Display for TimelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TimelineError {}

/// `parseArgument(schema, value, field)`: the parsed value, or
/// `Invalid Timeline argument. <field.path>: <message>` for the first issue.
pub fn parse_argument<T>(
    read: impl FnOnce(&mut Check, Option<&Value>) -> Option<T>,
    value: Option<&Value>,
    field: &str,
) -> Result<T, TimelineError> {
    let mut c = Check::new();
    let out = read(&mut c, value);
    match out {
        Some(out) if c.ok() => Ok(out),
        _ => Err(TimelineError::new(format!(
            "Invalid Timeline argument.{}",
            argument_detail(field, &c.issues)
        ))),
    }
}
