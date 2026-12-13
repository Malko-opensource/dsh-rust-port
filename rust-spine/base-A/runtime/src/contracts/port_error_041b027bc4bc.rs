#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RalphErrorCode {
    #[serde(rename = "RALPH_PROVIDER_UNAVAILABLE")] V_RALPH_PROVIDER_UNAVAILABLE,
    #[serde(rename = "RALPH_PROVIDER_UNSUPPORTED")] V_RALPH_PROVIDER_UNSUPPORTED,
    #[serde(rename = "RALPH_WORKFLOW_FAILED")] V_RALPH_WORKFLOW_FAILED,
    #[serde(rename = "RALPH_INVALID_RESULT")] V_RALPH_INVALID_RESULT,
    #[serde(rename = "RALPH_ROUND_FAILED")] V_RALPH_ROUND_FAILED,
}
impl T_RalphErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_RALPH_PROVIDER_UNAVAILABLE, Self::V_RALPH_PROVIDER_UNSUPPORTED, Self::V_RALPH_WORKFLOW_FAILED, Self::V_RALPH_INVALID_RESULT, Self::V_RALPH_ROUND_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_RALPH_PROVIDER_UNAVAILABLE => "RALPH_PROVIDER_UNAVAILABLE",
            Self::V_RALPH_PROVIDER_UNSUPPORTED => "RALPH_PROVIDER_UNSUPPORTED",
            Self::V_RALPH_WORKFLOW_FAILED => "RALPH_WORKFLOW_FAILED",
            Self::V_RALPH_INVALID_RESULT => "RALPH_INVALID_RESULT",
            Self::V_RALPH_ROUND_FAILED => "RALPH_ROUND_FAILED",
        }
    }
}
