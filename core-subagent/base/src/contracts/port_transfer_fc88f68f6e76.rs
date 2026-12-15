#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SentSharedTextureSettlement {
    #[serde(rename = "released")] V_released,
    #[serde(rename = "invalidated")] V_invalidated,
}
impl T_SentSharedTextureSettlement {
    pub const ALL: &'static [Self] = &[Self::V_released, Self::V_invalidated];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_released => "released",
            Self::V_invalidated => "invalidated",
        }
    }
}
