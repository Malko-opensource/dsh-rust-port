#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OwnerIdentityState {
    #[serde(rename = "verified")] V_verified,
    #[serde(rename = "expired")] V_expired,
    #[serde(rename = "unverified")] V_unverified,
    #[serde(rename = "relay-unsupported")] V_relay_unsupported,
}
impl T_OwnerIdentityState {
    pub const ALL: &'static [Self] = &[Self::V_verified, Self::V_expired, Self::V_unverified, Self::V_relay_unsupported];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_verified => "verified",
            Self::V_expired => "expired",
            Self::V_unverified => "unverified",
            Self::V_relay_unsupported => "relay-unsupported",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ViewerPluginAccess {
    #[serde(rename = "all")] V_all,
    #[serde(rename = "none")] V_none,
    #[serde(rename = "custom")] V_custom,
}
impl T_ViewerPluginAccess {
    pub const ALL: &'static [Self] = &[Self::V_all, Self::V_none, Self::V_custom];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_all => "all",
            Self::V_none => "none",
            Self::V_custom => "custom",
        }
    }
}
