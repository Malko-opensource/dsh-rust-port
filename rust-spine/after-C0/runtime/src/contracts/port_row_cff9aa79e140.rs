#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_EventCompression {
    #[serde(rename = "zstd")] V_zstd,
    #[serde(rename = "none")] V_none,
}
impl T_EventCompression {
    pub const ALL: &'static [Self] = &[Self::V_zstd, Self::V_none];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_zstd => "zstd",
            Self::V_none => "none",
        }
    }
}
