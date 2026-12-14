#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RemoteConnectionUnavailable {
    #[serde(rename = "unreachable-host")] V_unreachable_host,
    #[serde(rename = "untrusted-host")] V_untrusted_host,
}
impl T_RemoteConnectionUnavailable {
    pub const ALL: &'static [Self] = &[Self::V_unreachable_host, Self::V_untrusted_host];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_unreachable_host => "unreachable-host",
            Self::V_untrusted_host => "untrusted-host",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RemoteLoginState {
    #[serde(rename = "none")] V_none,
    #[serde(rename = "pending")] V_pending,
    #[serde(rename = "used")] V_used,
    #[serde(rename = "expired")] V_expired,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "replaced")] V_replaced,
}
impl T_RemoteLoginState {
    pub const ALL: &'static [Self] = &[Self::V_none, Self::V_pending, Self::V_used, Self::V_expired, Self::V_cancelled, Self::V_replaced];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_none => "none",
            Self::V_pending => "pending",
            Self::V_used => "used",
            Self::V_expired => "expired",
            Self::V_cancelled => "cancelled",
            Self::V_replaced => "replaced",
        }
    }
}
