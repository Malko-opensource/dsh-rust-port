#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PlatformLocale {
    #[serde(rename = "en_US")] V_en_US,
    #[serde(rename = "zh_CN")] V_zh_CN,
}
impl T_PlatformLocale {
    pub const ALL: &'static [Self] = &[Self::V_en_US, Self::V_zh_CN];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_en_US => "en_US",
            Self::V_zh_CN => "zh_CN",
        }
    }
}
