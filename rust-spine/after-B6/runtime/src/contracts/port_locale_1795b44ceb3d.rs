#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionCommandsLocale {
    #[serde(rename = "zh")] V_zh,
    #[serde(rename = "en")] V_en,
}
impl T_SessionCommandsLocale {
    pub const ALL: &'static [Self] = &[Self::V_zh, Self::V_en];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_zh => "zh",
            Self::V_en => "en",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BuiltinCommandName {
    #[serde(rename = "stop")] V_stop,
    #[serde(rename = "clear")] V_clear,
    #[serde(rename = "new")] V_new,
    #[serde(rename = "status")] V_status,
    #[serde(rename = "help")] V_help,
}
impl T_BuiltinCommandName {
    pub const ALL: &'static [Self] = &[Self::V_stop, Self::V_clear, Self::V_new, Self::V_status, Self::V_help];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_stop => "stop",
            Self::V_clear => "clear",
            Self::V_new => "new",
            Self::V_status => "status",
            Self::V_help => "help",
        }
    }
}
