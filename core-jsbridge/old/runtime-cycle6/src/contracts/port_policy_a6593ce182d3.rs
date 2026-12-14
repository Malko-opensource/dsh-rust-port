#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FetchableKind {
    #[serde(rename = "html")] V_html,
    #[serde(rename = "text")] V_text,
}
impl T_FetchableKind {
    pub const ALL: &'static [Self] = &[Self::V_html, Self::V_text];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_html => "html",
            Self::V_text => "text",
        }
    }
}
