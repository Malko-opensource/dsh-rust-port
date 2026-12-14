#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MandatoryUpdateAction {
    #[serde(rename = "refresh")] V_refresh,
    #[serde(rename = "download")] V_download,
    #[serde(rename = "install")] V_install,
    #[serde(rename = "later")] V_later,
    #[serde(rename = "page")] V_page,
    #[serde(rename = "copy")] V_copy,
}
impl T_MandatoryUpdateAction {
    pub const ALL: &'static [Self] = &[Self::V_refresh, Self::V_download, Self::V_install, Self::V_later, Self::V_page, Self::V_copy];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_refresh => "refresh",
            Self::V_download => "download",
            Self::V_install => "install",
            Self::V_later => "later",
            Self::V_page => "page",
            Self::V_copy => "copy",
        }
    }
}
