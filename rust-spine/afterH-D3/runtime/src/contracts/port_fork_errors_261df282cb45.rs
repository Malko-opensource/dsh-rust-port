#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LiveshareForkDeniedCode {
    #[serde(rename = "FORK_LIMITS_UNINSTALLED")] V_FORK_LIMITS_UNINSTALLED,
    #[serde(rename = "FORK_CHILD_UNKNOWN")] V_FORK_CHILD_UNKNOWN,
    #[serde(rename = "FORK_CHILD_MISMATCH")] V_FORK_CHILD_MISMATCH,
    #[serde(rename = "FORK_TOOL_NOT_PERMITTED")] V_FORK_TOOL_NOT_PERMITTED,
    #[serde(rename = "FORK_PATHS_UNKNOWN")] V_FORK_PATHS_UNKNOWN,
}
impl T_LiveshareForkDeniedCode {
    pub const ALL: &'static [Self] = &[Self::V_FORK_LIMITS_UNINSTALLED, Self::V_FORK_CHILD_UNKNOWN, Self::V_FORK_CHILD_MISMATCH, Self::V_FORK_TOOL_NOT_PERMITTED, Self::V_FORK_PATHS_UNKNOWN];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_FORK_LIMITS_UNINSTALLED => "FORK_LIMITS_UNINSTALLED",
            Self::V_FORK_CHILD_UNKNOWN => "FORK_CHILD_UNKNOWN",
            Self::V_FORK_CHILD_MISMATCH => "FORK_CHILD_MISMATCH",
            Self::V_FORK_TOOL_NOT_PERMITTED => "FORK_TOOL_NOT_PERMITTED",
            Self::V_FORK_PATHS_UNKNOWN => "FORK_PATHS_UNKNOWN",
        }
    }
}
