#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_Language {
    #[serde(rename = "ui")] V_ui,
    #[serde(rename = "chat")] V_chat,
    #[serde(rename = "en")] V_en,
    #[serde(rename = "zh-CN")] V_zh_CN,
    #[serde(rename = "ja")] V_ja,
    #[serde(rename = "es")] V_es,
    #[serde(rename = "fr")] V_fr,
    #[serde(rename = "de")] V_de,
    #[serde(rename = "ru")] V_ru,
    #[serde(rename = "pt")] V_pt,
}
impl T_Language {
    pub const ALL: &'static [Self] = &[Self::V_ui, Self::V_chat, Self::V_en, Self::V_zh_CN, Self::V_ja, Self::V_es, Self::V_fr, Self::V_de, Self::V_ru, Self::V_pt];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_ui => "ui",
            Self::V_chat => "chat",
            Self::V_en => "en",
            Self::V_zh_CN => "zh-CN",
            Self::V_ja => "ja",
            Self::V_es => "es",
            Self::V_fr => "fr",
            Self::V_de => "de",
            Self::V_ru => "ru",
            Self::V_pt => "pt",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OutputLanguage {
    #[serde(rename = "en")] V_en,
    #[serde(rename = "zh-CN")] V_zh_CN,
    #[serde(rename = "ja")] V_ja,
    #[serde(rename = "es")] V_es,
    #[serde(rename = "fr")] V_fr,
    #[serde(rename = "de")] V_de,
    #[serde(rename = "ru")] V_ru,
    #[serde(rename = "pt")] V_pt,
}
impl T_OutputLanguage {
    pub const ALL: &'static [Self] = &[Self::V_en, Self::V_zh_CN, Self::V_ja, Self::V_es, Self::V_fr, Self::V_de, Self::V_ru, Self::V_pt];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_en => "en",
            Self::V_zh_CN => "zh-CN",
            Self::V_ja => "ja",
            Self::V_es => "es",
            Self::V_fr => "fr",
            Self::V_de => "de",
            Self::V_ru => "ru",
            Self::V_pt => "pt",
        }
    }
}
