#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SourceErrorCode {
    #[serde(rename = "SOURCE_CLOSED")] V_SOURCE_CLOSED,
    #[serde(rename = "SOURCE_DISPOSAL_FAILED")] V_SOURCE_DISPOSAL_FAILED,
    #[serde(rename = "SOURCE_INPUT_TOO_LARGE")] V_SOURCE_INPUT_TOO_LARGE,
    #[serde(rename = "SOURCE_TASK_RECEIVER_UNAVAILABLE")] V_SOURCE_TASK_RECEIVER_UNAVAILABLE,
    #[serde(rename = "SOURCE_TASK_UNAVAILABLE")] V_SOURCE_TASK_UNAVAILABLE,
    #[serde(rename = "SOURCE_TASK_BUSY")] V_SOURCE_TASK_BUSY,
    #[serde(rename = "SOURCE_TASK_INACTIVE")] V_SOURCE_TASK_INACTIVE,
}
impl T_SourceErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SOURCE_CLOSED, Self::V_SOURCE_DISPOSAL_FAILED, Self::V_SOURCE_INPUT_TOO_LARGE, Self::V_SOURCE_TASK_RECEIVER_UNAVAILABLE, Self::V_SOURCE_TASK_UNAVAILABLE, Self::V_SOURCE_TASK_BUSY, Self::V_SOURCE_TASK_INACTIVE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SOURCE_CLOSED => "SOURCE_CLOSED",
            Self::V_SOURCE_DISPOSAL_FAILED => "SOURCE_DISPOSAL_FAILED",
            Self::V_SOURCE_INPUT_TOO_LARGE => "SOURCE_INPUT_TOO_LARGE",
            Self::V_SOURCE_TASK_RECEIVER_UNAVAILABLE => "SOURCE_TASK_RECEIVER_UNAVAILABLE",
            Self::V_SOURCE_TASK_UNAVAILABLE => "SOURCE_TASK_UNAVAILABLE",
            Self::V_SOURCE_TASK_BUSY => "SOURCE_TASK_BUSY",
            Self::V_SOURCE_TASK_INACTIVE => "SOURCE_TASK_INACTIVE",
        }
    }
}
