#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SandboxEscalationErrorCode {
    #[serde(rename = "SANDBOX_ESCALATION_INVALID_ARGUMENT")] V_SANDBOX_ESCALATION_INVALID_ARGUMENT,
    #[serde(rename = "SANDBOX_ESCALATION_UNAVAILABLE")] V_SANDBOX_ESCALATION_UNAVAILABLE,
    #[serde(rename = "SANDBOX_ESCALATION_REJECTED")] V_SANDBOX_ESCALATION_REJECTED,
    #[serde(rename = "SANDBOX_ESCALATION_CANCELLED")] V_SANDBOX_ESCALATION_CANCELLED,
}
impl T_SandboxEscalationErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SANDBOX_ESCALATION_INVALID_ARGUMENT, Self::V_SANDBOX_ESCALATION_UNAVAILABLE, Self::V_SANDBOX_ESCALATION_REJECTED, Self::V_SANDBOX_ESCALATION_CANCELLED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SANDBOX_ESCALATION_INVALID_ARGUMENT => "SANDBOX_ESCALATION_INVALID_ARGUMENT",
            Self::V_SANDBOX_ESCALATION_UNAVAILABLE => "SANDBOX_ESCALATION_UNAVAILABLE",
            Self::V_SANDBOX_ESCALATION_REJECTED => "SANDBOX_ESCALATION_REJECTED",
            Self::V_SANDBOX_ESCALATION_CANCELLED => "SANDBOX_ESCALATION_CANCELLED",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_EscalationOutcome {
    #[serde(rename = "allowed-once")] V_allowed_once,
    #[serde(rename = "rejected")] V_rejected,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "unavailable")] V_unavailable,
}
impl T_EscalationOutcome {
    pub const ALL: &'static [Self] = &[Self::V_allowed_once, Self::V_rejected, Self::V_cancelled, Self::V_unavailable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_allowed_once => "allowed-once",
            Self::V_rejected => "rejected",
            Self::V_cancelled => "cancelled",
            Self::V_unavailable => "unavailable",
        }
    }
}
