#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AcpContentFailureKind {
    #[serde(rename = "invalid")] V_invalid,
    #[serde(rename = "internal")] V_internal,
}
impl T_AcpContentFailureKind {
    pub const ALL: &'static [Self] = &[Self::V_invalid, Self::V_internal];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_invalid => "invalid",
            Self::V_internal => "internal",
        }
    }
}
