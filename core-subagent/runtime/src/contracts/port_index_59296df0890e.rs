#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionTelemetrySeverity {
    #[serde(rename = "info")] V_info,
    #[serde(rename = "warn")] V_warn,
    #[serde(rename = "error")] V_error,
}
impl T_SessionTelemetrySeverity {
    pub const ALL: &'static [Self] = &[Self::V_info, Self::V_warn, Self::V_error];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_info => "info",
            Self::V_warn => "warn",
            Self::V_error => "error",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionTelemetrySharingStatus {
    #[serde(rename = "full")] V_full,
    #[serde(rename = "feedback-only")] V_feedback_only,
    #[serde(rename = "disabled")] V_disabled,
}
impl T_SessionTelemetrySharingStatus {
    pub const ALL: &'static [Self] = &[Self::V_full, Self::V_feedback_only, Self::V_disabled];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_full => "full",
            Self::V_feedback_only => "feedback-only",
            Self::V_disabled => "disabled",
        }
    }
}
