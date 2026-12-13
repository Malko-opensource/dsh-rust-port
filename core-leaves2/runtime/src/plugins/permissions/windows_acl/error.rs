//! Failures of the Windows ACL backend: the `Win32Error` of
//! packages/subprocess/win32-process (exact API name and code), plain
//! failures, and the `AggregateError` cleanup reports.
use std::fmt;

/// Code of every Win32 failure (`WIN32_ERROR`).
pub const WIN32_ERROR: &str = "WIN32_ERROR";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AclError {
    /// `Win32Error`: `${api} failed (Win32 ${code})${detail ? `: ${detail}` : ''}`.
    Win32 {
        api: String,
        code: u32,
        detail: Option<String>,
    },
    /// A plain `Error`.
    Message(String),
    /// An `AggregateError`: the message plus every collected failure.
    Aggregate { message: String, errors: Vec<AclError> },
}

impl AclError {
    pub fn win32(api: &str, code: u32, detail: impl Into<Option<String>>) -> Self {
        Self::Win32 {
            api: api.into(),
            code,
            detail: detail.into(),
        }
    }

    pub fn message(text: impl Into<String>) -> Self {
        Self::Message(text.into())
    }

    /// The error's `name`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Win32 { .. } => "Win32Error",
            Self::Message(_) => "Error",
            Self::Aggregate { .. } => "AggregateError",
        }
    }
}

impl fmt::Display for AclError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Win32 { api, code, detail } => {
                write!(f, "{api} failed (Win32 {code})")?;
                if let Some(detail) = detail {
                    write!(f, ": {detail}")?;
                }
                Ok(())
            }
            Self::Message(text) => f.write_str(text),
            Self::Aggregate { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for AclError {}

pub type AclResult<T> = Result<T, AclError>;
