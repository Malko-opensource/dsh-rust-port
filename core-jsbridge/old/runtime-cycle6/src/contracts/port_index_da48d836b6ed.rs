#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LandlockEnforcement {
    #[serde(rename = "full")] V_full,
    #[serde(rename = "partial")] V_partial,
    #[serde(rename = "unusable")] V_unusable,
}
impl T_LandlockEnforcement {
    pub const ALL: &'static [Self] = &[Self::V_full, Self::V_partial, Self::V_unusable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_full => "full",
            Self::V_partial => "partial",
            Self::V_unusable => "unusable",
        }
    }
}
