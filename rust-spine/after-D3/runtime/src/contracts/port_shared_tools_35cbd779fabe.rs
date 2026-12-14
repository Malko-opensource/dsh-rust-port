#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SharedToolTier {
    #[serde(rename = "view")] V_view,
    #[serde(rename = "write")] V_write,
}
impl T_SharedToolTier {
    pub const ALL: &'static [Self] = &[Self::V_view, Self::V_write];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_view => "view",
            Self::V_write => "write",
        }
    }
}
