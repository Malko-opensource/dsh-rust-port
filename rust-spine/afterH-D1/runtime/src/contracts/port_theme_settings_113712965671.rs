#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ThemePreference {
    #[serde(rename = "light")] V_light,
    #[serde(rename = "dark")] V_dark,
    #[serde(rename = "system")] V_system,
}
impl T_ThemePreference {
    pub const ALL: &'static [Self] = &[Self::V_light, Self::V_dark, Self::V_system];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_light => "light",
            Self::V_dark => "dark",
            Self::V_system => "system",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FontRole {
    #[serde(rename = "text")] V_text,
    #[serde(rename = "code")] V_code,
    #[serde(rename = "terminal")] V_terminal,
}
impl T_FontRole {
    pub const ALL: &'static [Self] = &[Self::V_text, Self::V_code, Self::V_terminal];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_text => "text",
            Self::V_code => "code",
            Self::V_terminal => "terminal",
        }
    }
}
