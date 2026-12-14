#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionForkErrorCode {
    #[serde(rename = "SESSION_NOT_FOUND")] V_SESSION_NOT_FOUND,
    #[serde(rename = "SESSION_NOT_LIVE")] V_SESSION_NOT_LIVE,
    #[serde(rename = "SESSION_ALREADY_EXISTS")] V_SESSION_ALREADY_EXISTS,
    #[serde(rename = "INVALID_BOUNDARY")] V_INVALID_BOUNDARY,
}
impl T_SessionForkErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SESSION_NOT_FOUND, Self::V_SESSION_NOT_LIVE, Self::V_SESSION_ALREADY_EXISTS, Self::V_INVALID_BOUNDARY];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SESSION_NOT_FOUND => "SESSION_NOT_FOUND",
            Self::V_SESSION_NOT_LIVE => "SESSION_NOT_LIVE",
            Self::V_SESSION_ALREADY_EXISTS => "SESSION_ALREADY_EXISTS",
            Self::V_INVALID_BOUNDARY => "INVALID_BOUNDARY",
        }
    }
}
