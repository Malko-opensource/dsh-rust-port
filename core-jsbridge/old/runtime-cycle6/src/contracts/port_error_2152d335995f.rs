#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginManagerErrorCode {
    #[serde(rename = "PLUGIN_MANAGER_PROFILE_READ_FAILED")] V_PLUGIN_MANAGER_PROFILE_READ_FAILED,
    #[serde(rename = "PLUGIN_MANAGER_UNAVAILABLE")] V_PLUGIN_MANAGER_UNAVAILABLE,
}
impl T_PluginManagerErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_PLUGIN_MANAGER_PROFILE_READ_FAILED, Self::V_PLUGIN_MANAGER_UNAVAILABLE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_PLUGIN_MANAGER_PROFILE_READ_FAILED => "PLUGIN_MANAGER_PROFILE_READ_FAILED",
            Self::V_PLUGIN_MANAGER_UNAVAILABLE => "PLUGIN_MANAGER_UNAVAILABLE",
        }
    }
}
