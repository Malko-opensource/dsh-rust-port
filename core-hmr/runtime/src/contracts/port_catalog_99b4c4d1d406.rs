#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OpenInAppPlatform {
    #[serde(rename = "darwin")] V_darwin,
    #[serde(rename = "win32")] V_win32,
    #[serde(rename = "linux")] V_linux,
}
impl T_OpenInAppPlatform {
    pub const ALL: &'static [Self] = &[Self::V_darwin, Self::V_win32, Self::V_linux];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_darwin => "darwin",
            Self::V_win32 => "win32",
            Self::V_linux => "linux",
        }
    }
}
