#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_InspectErrorCode {
    #[serde(rename = "INSPECT_PROVIDER_NOT_FOUND")] V_INSPECT_PROVIDER_NOT_FOUND,
    #[serde(rename = "INSPECT_METHOD_NOT_FOUND")] V_INSPECT_METHOD_NOT_FOUND,
    #[serde(rename = "INSPECT_TARGET_NOT_FOUND")] V_INSPECT_TARGET_NOT_FOUND,
    #[serde(rename = "INSPECT_INVALID_INPUT")] V_INSPECT_INVALID_INPUT,
    #[serde(rename = "INSPECT_INVALID_OUTPUT")] V_INSPECT_INVALID_OUTPUT,
    #[serde(rename = "INSPECT_CLIENT_UNAVAILABLE")] V_INSPECT_CLIENT_UNAVAILABLE,
    #[serde(rename = "INSPECT_TIMEOUT")] V_INSPECT_TIMEOUT,
    #[serde(rename = "INSPECT_FAILED")] V_INSPECT_FAILED,
}
impl T_InspectErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_INSPECT_PROVIDER_NOT_FOUND, Self::V_INSPECT_METHOD_NOT_FOUND, Self::V_INSPECT_TARGET_NOT_FOUND, Self::V_INSPECT_INVALID_INPUT, Self::V_INSPECT_INVALID_OUTPUT, Self::V_INSPECT_CLIENT_UNAVAILABLE, Self::V_INSPECT_TIMEOUT, Self::V_INSPECT_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_INSPECT_PROVIDER_NOT_FOUND => "INSPECT_PROVIDER_NOT_FOUND",
            Self::V_INSPECT_METHOD_NOT_FOUND => "INSPECT_METHOD_NOT_FOUND",
            Self::V_INSPECT_TARGET_NOT_FOUND => "INSPECT_TARGET_NOT_FOUND",
            Self::V_INSPECT_INVALID_INPUT => "INSPECT_INVALID_INPUT",
            Self::V_INSPECT_INVALID_OUTPUT => "INSPECT_INVALID_OUTPUT",
            Self::V_INSPECT_CLIENT_UNAVAILABLE => "INSPECT_CLIENT_UNAVAILABLE",
            Self::V_INSPECT_TIMEOUT => "INSPECT_TIMEOUT",
            Self::V_INSPECT_FAILED => "INSPECT_FAILED",
        }
    }
}
