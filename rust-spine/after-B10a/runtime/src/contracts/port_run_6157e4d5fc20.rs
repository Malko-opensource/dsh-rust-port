#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OarFailureCode {
    #[serde(rename = "OAR_INVALID_TASK")] V_OAR_INVALID_TASK,
    #[serde(rename = "OAR_RUNTIME_UNAVAILABLE")] V_OAR_RUNTIME_UNAVAILABLE,
    #[serde(rename = "OAR_START_FAILED")] V_OAR_START_FAILED,
    #[serde(rename = "OAR_TURN_FAILED")] V_OAR_TURN_FAILED,
    #[serde(rename = "OAR_ABORT_FAILED")] V_OAR_ABORT_FAILED,
    #[serde(rename = "OAR_DISPOSE_FAILED")] V_OAR_DISPOSE_FAILED,
}
impl T_OarFailureCode {
    pub const ALL: &'static [Self] = &[Self::V_OAR_INVALID_TASK, Self::V_OAR_RUNTIME_UNAVAILABLE, Self::V_OAR_START_FAILED, Self::V_OAR_TURN_FAILED, Self::V_OAR_ABORT_FAILED, Self::V_OAR_DISPOSE_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_OAR_INVALID_TASK => "OAR_INVALID_TASK",
            Self::V_OAR_RUNTIME_UNAVAILABLE => "OAR_RUNTIME_UNAVAILABLE",
            Self::V_OAR_START_FAILED => "OAR_START_FAILED",
            Self::V_OAR_TURN_FAILED => "OAR_TURN_FAILED",
            Self::V_OAR_ABORT_FAILED => "OAR_ABORT_FAILED",
            Self::V_OAR_DISPOSE_FAILED => "OAR_DISPOSE_FAILED",
        }
    }
}
