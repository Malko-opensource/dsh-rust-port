#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionEventSurface {
    #[serde(rename = "current")] V_current,
    #[serde(rename = "shadowed")] V_shadowed,
    #[serde(rename = "log-only")] V_log_only,
}
impl T_SessionEventSurface {
    pub const ALL: &'static [Self] = &[Self::V_current, Self::V_shadowed, Self::V_log_only];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_current => "current",
            Self::V_shadowed => "shadowed",
            Self::V_log_only => "log-only",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionAvailability {
    #[serde(rename = "live")] V_live,
    #[serde(rename = "persisted")] V_persisted,
}
impl T_SessionAvailability {
    pub const ALL: &'static [Self] = &[Self::V_live, Self::V_persisted];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_live => "live",
            Self::V_persisted => "persisted",
        }
    }
}
