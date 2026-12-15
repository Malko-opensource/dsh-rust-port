#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CodeRunErrorCode {
    #[serde(rename = "CODE_RUN_FAILED")] V_CODE_RUN_FAILED,
    #[serde(rename = "CODE_RUN_UNAVAILABLE")] V_CODE_RUN_UNAVAILABLE,
}
impl T_CodeRunErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_CODE_RUN_FAILED, Self::V_CODE_RUN_UNAVAILABLE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_CODE_RUN_FAILED => "CODE_RUN_FAILED",
            Self::V_CODE_RUN_UNAVAILABLE => "CODE_RUN_UNAVAILABLE",
        }
    }
}
