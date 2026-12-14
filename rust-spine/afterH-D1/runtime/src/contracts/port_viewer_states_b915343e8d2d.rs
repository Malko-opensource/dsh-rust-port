#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ViewerState {
    #[serde(rename = "share-not-found")] V_share_not_found,
    #[serde(rename = "share-stopped")] V_share_stopped,
    #[serde(rename = "share-expired")] V_share_expired,
    #[serde(rename = "owner-offline")] V_owner_offline,
    #[serde(rename = "sign-in-expired")] V_sign_in_expired,
    #[serde(rename = "access-denied")] V_access_denied,
    #[serde(rename = "relay-unreachable")] V_relay_unreachable,
}
impl T_ViewerState {
    pub const ALL: &'static [Self] = &[Self::V_share_not_found, Self::V_share_stopped, Self::V_share_expired, Self::V_owner_offline, Self::V_sign_in_expired, Self::V_access_denied, Self::V_relay_unreachable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_share_not_found => "share-not-found",
            Self::V_share_stopped => "share-stopped",
            Self::V_share_expired => "share-expired",
            Self::V_owner_offline => "owner-offline",
            Self::V_sign_in_expired => "sign-in-expired",
            Self::V_access_denied => "access-denied",
            Self::V_relay_unreachable => "relay-unreachable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ViewerStateReach {
    #[serde(rename = "retryable")] V_retryable,
    #[serde(rename = "terminal")] V_terminal,
}
impl T_ViewerStateReach {
    pub const ALL: &'static [Self] = &[Self::V_retryable, Self::V_terminal];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_retryable => "retryable",
            Self::V_terminal => "terminal",
        }
    }
}
