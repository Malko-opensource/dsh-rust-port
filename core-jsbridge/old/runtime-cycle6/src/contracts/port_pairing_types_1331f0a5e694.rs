#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PairingDecision {
    #[serde(rename = "allow")] V_allow,
    #[serde(rename = "deny")] V_deny,
}
impl T_PairingDecision {
    pub const ALL: &'static [Self] = &[Self::V_allow, Self::V_deny];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_allow => "allow",
            Self::V_deny => "deny",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PairingDecisionResult {
    #[serde(rename = "approved")] V_approved,
    #[serde(rename = "denied")] V_denied,
    #[serde(rename = "unavailable")] V_unavailable,
}
impl T_PairingDecisionResult {
    pub const ALL: &'static [Self] = &[Self::V_approved, Self::V_denied, Self::V_unavailable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_approved => "approved",
            Self::V_denied => "denied",
            Self::V_unavailable => "unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PairingStatus {
    #[serde(rename = "pending")] V_pending,
    #[serde(rename = "denied")] V_denied,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "expired")] V_expired,
    #[serde(rename = "slow-down")] V_slow_down,
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "unavailable")] V_unavailable,
}
impl T_PairingStatus {
    pub const ALL: &'static [Self] = &[Self::V_pending, Self::V_denied, Self::V_cancelled, Self::V_expired, Self::V_slow_down, Self::V_completed, Self::V_unavailable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pending => "pending",
            Self::V_denied => "denied",
            Self::V_cancelled => "cancelled",
            Self::V_expired => "expired",
            Self::V_slow_down => "slow-down",
            Self::V_completed => "completed",
            Self::V_unavailable => "unavailable",
        }
    }
}
