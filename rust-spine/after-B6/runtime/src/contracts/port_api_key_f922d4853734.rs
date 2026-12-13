#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ApiKeyRejection {
    #[serde(rename = "empty")] V_empty,
    #[serde(rename = "illegalCharacters")] V_illegalCharacters,
}
impl T_ApiKeyRejection {
    pub const ALL: &'static [Self] = &[Self::V_empty, Self::V_illegalCharacters];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_empty => "empty",
            Self::V_illegalCharacters => "illegalCharacters",
        }
    }
}
