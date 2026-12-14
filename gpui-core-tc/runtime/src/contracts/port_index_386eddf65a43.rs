#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DshHomeCategory {
    #[serde(rename = "config")] V_config,
    #[serde(rename = "data")] V_data,
    #[serde(rename = "state")] V_state,
    #[serde(rename = "cache")] V_cache,
    #[serde(rename = "backup")] V_backup,
}
impl T_DshHomeCategory {
    pub const ALL: &'static [Self] = &[Self::V_config, Self::V_data, Self::V_state, Self::V_cache, Self::V_backup];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_config => "config",
            Self::V_data => "data",
            Self::V_state => "state",
            Self::V_cache => "cache",
            Self::V_backup => "backup",
        }
    }
}
