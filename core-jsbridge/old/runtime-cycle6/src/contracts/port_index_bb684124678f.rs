#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OpenAt {
    #[serde(rename = "startup")] V_startup,
    #[serde(rename = "first-search")] V_first_search,
    #[serde(rename = "never")] V_never,
}
impl T_OpenAt {
    pub const ALL: &'static [Self] = &[Self::V_startup, Self::V_first_search, Self::V_never];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_startup => "startup",
            Self::V_first_search => "first-search",
            Self::V_never => "never",
        }
    }
}
