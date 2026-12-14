#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeRenderBackend {
    #[serde(rename = "ganesh")] V_ganesh,
    #[serde(rename = "graphite")] V_graphite,
}
impl T_OfficeRenderBackend {
    pub const ALL: &'static [Self] = &[Self::V_ganesh, Self::V_graphite];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_ganesh => "ganesh",
            Self::V_graphite => "graphite",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeLoadingStage {
    #[serde(rename = "fonts")] V_fonts,
    #[serde(rename = "engine")] V_engine,
    #[serde(rename = "document")] V_document,
}
impl T_OfficeLoadingStage {
    pub const ALL: &'static [Self] = &[Self::V_fonts, Self::V_engine, Self::V_document];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_fonts => "fonts",
            Self::V_engine => "engine",
            Self::V_document => "document",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeReconnectTrigger {
    #[serde(rename = "automatic")] V_automatic,
    #[serde(rename = "user")] V_user,
}
impl T_OfficeReconnectTrigger {
    pub const ALL: &'static [Self] = &[Self::V_automatic, Self::V_user];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_automatic => "automatic",
            Self::V_user => "user",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeSelectionFormat {
    #[serde(rename = "text/plain;charset=utf-8")] V_text_plain_charset_utf_8,
    #[serde(rename = "text/html")] V_text_html,
}
impl T_OfficeSelectionFormat {
    pub const ALL: &'static [Self] = &[Self::V_text_plain_charset_utf_8, Self::V_text_html];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_text_plain_charset_utf_8 => "text/plain;charset=utf-8",
            Self::V_text_html => "text/html",
        }
    }
}
