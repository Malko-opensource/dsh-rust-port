#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WorktreeErrorCode {
    #[serde(rename = "WORKTREE_INVALID_ARGUMENT")] V_WORKTREE_INVALID_ARGUMENT,
    #[serde(rename = "WORKTREE_ALREADY_EXISTS")] V_WORKTREE_ALREADY_EXISTS,
    #[serde(rename = "WORKTREE_LOCKED")] V_WORKTREE_LOCKED,
    #[serde(rename = "WORKTREE_NOT_FOUND")] V_WORKTREE_NOT_FOUND,
    #[serde(rename = "WORKTREE_NOT_ENTERED")] V_WORKTREE_NOT_ENTERED,
    #[serde(rename = "WORKTREE_COMMAND_FAILED")] V_WORKTREE_COMMAND_FAILED,
    #[serde(rename = "WORKTREE_OUTPUT_TOO_LARGE")] V_WORKTREE_OUTPUT_TOO_LARGE,
    #[serde(rename = "WORKTREE_TIMEOUT")] V_WORKTREE_TIMEOUT,
    #[serde(rename = "WORKTREE_UNAVAILABLE")] V_WORKTREE_UNAVAILABLE,
}
impl T_WorktreeErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_WORKTREE_INVALID_ARGUMENT, Self::V_WORKTREE_ALREADY_EXISTS, Self::V_WORKTREE_LOCKED, Self::V_WORKTREE_NOT_FOUND, Self::V_WORKTREE_NOT_ENTERED, Self::V_WORKTREE_COMMAND_FAILED, Self::V_WORKTREE_OUTPUT_TOO_LARGE, Self::V_WORKTREE_TIMEOUT, Self::V_WORKTREE_UNAVAILABLE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_WORKTREE_INVALID_ARGUMENT => "WORKTREE_INVALID_ARGUMENT",
            Self::V_WORKTREE_ALREADY_EXISTS => "WORKTREE_ALREADY_EXISTS",
            Self::V_WORKTREE_LOCKED => "WORKTREE_LOCKED",
            Self::V_WORKTREE_NOT_FOUND => "WORKTREE_NOT_FOUND",
            Self::V_WORKTREE_NOT_ENTERED => "WORKTREE_NOT_ENTERED",
            Self::V_WORKTREE_COMMAND_FAILED => "WORKTREE_COMMAND_FAILED",
            Self::V_WORKTREE_OUTPUT_TOO_LARGE => "WORKTREE_OUTPUT_TOO_LARGE",
            Self::V_WORKTREE_TIMEOUT => "WORKTREE_TIMEOUT",
            Self::V_WORKTREE_UNAVAILABLE => "WORKTREE_UNAVAILABLE",
        }
    }
}
