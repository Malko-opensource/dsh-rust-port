#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DeepSeekAuthErrorCode {
    #[serde(rename = "DUPLICATE_CONNECTION")] V_DUPLICATE_CONNECTION,
    #[serde(rename = "INVALID_CREDENTIAL")] V_INVALID_CREDENTIAL,
    #[serde(rename = "UNRESOLVED_CONNECTION")] V_UNRESOLVED_CONNECTION,
}
impl T_DeepSeekAuthErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_DUPLICATE_CONNECTION, Self::V_INVALID_CREDENTIAL, Self::V_UNRESOLVED_CONNECTION];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_DUPLICATE_CONNECTION => "DUPLICATE_CONNECTION",
            Self::V_INVALID_CREDENTIAL => "INVALID_CREDENTIAL",
            Self::V_UNRESOLVED_CONNECTION => "UNRESOLVED_CONNECTION",
        }
    }
}
