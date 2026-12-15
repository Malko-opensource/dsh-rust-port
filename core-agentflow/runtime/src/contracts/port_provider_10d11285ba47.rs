#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopChannelSource {
    #[serde(rename = "default")] V_default,
    #[serde(rename = "explicit")] V_explicit,
}
impl T_DesktopChannelSource {
    pub const ALL: &'static [Self] = &[Self::V_default, Self::V_explicit];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_default => "default",
            Self::V_explicit => "explicit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopFeedPlatform {
    #[serde(rename = "desktop-mac")] V_desktop_mac,
    #[serde(rename = "desktop-win")] V_desktop_win,
}
impl T_DesktopFeedPlatform {
    pub const ALL: &'static [Self] = &[Self::V_desktop_mac, Self::V_desktop_win];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_desktop_mac => "desktop-mac",
            Self::V_desktop_win => "desktop-win",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopFeedArch {
    #[serde(rename = "arm64")] V_arm64,
    #[serde(rename = "x64")] V_x64,
}
impl T_DesktopFeedArch {
    pub const ALL: &'static [Self] = &[Self::V_arm64, Self::V_x64];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_arm64 => "arm64",
            Self::V_x64 => "x64",
        }
    }
}
