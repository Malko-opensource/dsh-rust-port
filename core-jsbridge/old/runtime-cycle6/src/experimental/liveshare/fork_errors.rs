//! Port of `src/host/fork-errors.ts`: structured refusals of tool use by viewer-driven turns.

/// Every [`LiveshareForkDeniedError`] code.
pub const LIVESHARE_FORK_DENIED_CODES: [&str; 5] = [
    "FORK_LIMITS_UNINSTALLED",
    "FORK_CHILD_UNKNOWN",
    "FORK_CHILD_MISMATCH",
    "FORK_TOOL_NOT_PERMITTED",
    "FORK_PATHS_UNKNOWN",
];

/// Error name recorded on every liveshare grant refusal.
pub const LIVESHARE_FORK_DENIED_ERROR_NAME: &str = "LiveshareForkDeniedError";

/// A tool use the fork's execution limit or the share's grant refused inside a tool body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveshareForkDeniedError {
    pub message: String,
    /// One of [`LIVESHARE_FORK_DENIED_CODES`].
    pub code: &'static str,
}

impl std::fmt::Display for LiveshareForkDeniedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LiveshareForkDeniedError {}

/// A guard refusal: the model-facing reason and the structured identity the tool runtime records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkToolDenial {
    pub reason: String,
    /// `LiveshareForkDeniedError` or `FsError`.
    pub name: &'static str,
    /// A fork-denied code, or `FS_SANDBOX_DENIED`.
    pub code: &'static str,
}

/// Build a guard refusal of the grant.
pub fn fork_tool_denial(reason: &str, code: &'static str) -> ForkToolDenial {
    ForkToolDenial {
        reason: reason.to_owned(),
        name: LIVESHARE_FORK_DENIED_ERROR_NAME,
        code,
    }
}

/// Build a guard refusal of a path outside the granted workspace.
pub fn outside_workspace_denial(reason: &str) -> ForkToolDenial {
    ForkToolDenial {
        reason: reason.to_owned(),
        name: "FsError",
        code: "FS_SANDBOX_DENIED",
    }
}
