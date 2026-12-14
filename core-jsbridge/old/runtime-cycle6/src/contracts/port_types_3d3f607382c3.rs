#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginPhase {
    #[serde(rename = "enabled")] V_enabled,
    #[serde(rename = "already-enabled")] V_already_enabled,
    #[serde(rename = "failed")] V_failed,
    #[serde(rename = "unconfirmed")] V_unconfirmed,
}
impl T_PluginPhase {
    pub const ALL: &'static [Self] = &[Self::V_enabled, Self::V_already_enabled, Self::V_failed, Self::V_unconfirmed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_enabled => "enabled",
            Self::V_already_enabled => "already-enabled",
            Self::V_failed => "failed",
            Self::V_unconfirmed => "unconfirmed",
        }
    }
}
