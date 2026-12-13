//! `NativeError` of `src/native-client.ts`: a stable machine-readable code and
//! a message rendered as `<code>: <message>`.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeError {
    pub code: String,
    /// Full message as the original's `error.message`: `"<code>: <detail>"`,
    /// plus any appended diagnostics.
    pub message: String,
}

impl NativeError {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.to_owned(),
            message: format!("{code}: {message}"),
        }
    }
}

impl fmt::Display for NativeError {
    /// `String(error)` of a `HarnessError` named `NativeError`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NativeError: {}", self.message)
    }
}

impl std::error::Error for NativeError {}
