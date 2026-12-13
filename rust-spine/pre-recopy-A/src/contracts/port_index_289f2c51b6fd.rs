#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PtcRuntimeErrorCode {
    #[serde(rename = "PTC_RUNTIME_UNAVAILABLE")] V_PTC_RUNTIME_UNAVAILABLE,
    #[serde(rename = "PTC_RUNTIME_CONFLICT")] V_PTC_RUNTIME_CONFLICT,
    #[serde(rename = "PTC_RUNTIME_INVALID_ARGUMENT")] V_PTC_RUNTIME_INVALID_ARGUMENT,
}
impl T_PtcRuntimeErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_PTC_RUNTIME_UNAVAILABLE, Self::V_PTC_RUNTIME_CONFLICT, Self::V_PTC_RUNTIME_INVALID_ARGUMENT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_PTC_RUNTIME_UNAVAILABLE => "PTC_RUNTIME_UNAVAILABLE",
            Self::V_PTC_RUNTIME_CONFLICT => "PTC_RUNTIME_CONFLICT",
            Self::V_PTC_RUNTIME_INVALID_ARGUMENT => "PTC_RUNTIME_INVALID_ARGUMENT",
        }
    }
}
