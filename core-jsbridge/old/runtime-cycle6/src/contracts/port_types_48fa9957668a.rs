#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SignInErrorCode {
    #[serde(rename = "no-response")] V_no_response,
    #[serde(rename = "network")] V_network,
    #[serde(rename = "protocol")] V_protocol,
    #[serde(rename = "expired")] V_expired,
    #[serde(rename = "storage")] V_storage,
}
impl T_SignInErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_no_response, Self::V_network, Self::V_protocol, Self::V_expired, Self::V_storage];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_no_response => "no-response",
            Self::V_network => "network",
            Self::V_protocol => "protocol",
            Self::V_expired => "expired",
            Self::V_storage => "storage",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AccountNotificationEvent {
    #[serde(rename = "displayed")] V_displayed,
    #[serde(rename = "cta_clicked")] V_cta_clicked,
    #[serde(rename = "dismissed")] V_dismissed,
}
impl T_AccountNotificationEvent {
    pub const ALL: &'static [Self] = &[Self::V_displayed, Self::V_cta_clicked, Self::V_dismissed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_displayed => "displayed",
            Self::V_cta_clicked => "cta_clicked",
            Self::V_dismissed => "dismissed",
        }
    }
}
