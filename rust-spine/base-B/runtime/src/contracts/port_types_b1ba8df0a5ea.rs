#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ApprovalOutcome {
    #[serde(rename = "allowed-once")] V_allowed_once,
    #[serde(rename = "rejected")] V_rejected,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "unavailable")] V_unavailable,
}
impl T_ApprovalOutcome {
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
