#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WindowsHost {
    #[serde(rename = "windows")] V_windows,
    #[serde(rename = "wsl")] V_wsl,
}
impl T_WindowsHost {
    pub const ALL: &'static [Self] = &[Self::V_windows, Self::V_wsl];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_windows => "windows",
            Self::V_wsl => "wsl",
        }
    }
}
