//! The one Remote failure type shared by owners, the gateway and consumers
//! (packages/typert/protocol `RemoteError`): a stable `code`, a human
//! `message` and the code's structured `details`. Discriminate by `code`.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteError {
    pub code: String,
    pub message: String,
    /// The code's typed payload (`RemoteErrorDetailsMap[code]`); `null` when
    /// the code declares none.
    #[serde(default)]
    pub details: Value,
}

impl RemoteError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, details: Value) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details,
        }
    }
}

impl std::fmt::Display for RemoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RemoteError {}
