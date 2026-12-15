#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CuaDriverErrorCode {
    #[serde(rename = "CUA_DRIVER_FAILED")] V_CUA_DRIVER_FAILED,
    #[serde(rename = "CUA_DRIVER_INVALID_RESULT")] V_CUA_DRIVER_INVALID_RESULT,
}
impl T_CuaDriverErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_CUA_DRIVER_FAILED, Self::V_CUA_DRIVER_INVALID_RESULT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_CUA_DRIVER_FAILED => "CUA_DRIVER_FAILED",
            Self::V_CUA_DRIVER_INVALID_RESULT => "CUA_DRIVER_INVALID_RESULT",
        }
    }
}
