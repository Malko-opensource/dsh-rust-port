#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_VfsEncoding {
    #[serde(rename = "utf8")] V_utf8,
    #[serde(rename = "utf-8")] V_utf_8,
}
impl T_VfsEncoding {
    pub const ALL: &'static [Self] = &[Self::V_utf8, Self::V_utf_8];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_utf8 => "utf8",
            Self::V_utf_8 => "utf-8",
        }
    }
}
