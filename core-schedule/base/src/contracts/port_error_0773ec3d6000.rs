#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_StagehandErrorCode {
    #[serde(rename = "STAGEHAND_ACT_FAILED")] V_STAGEHAND_ACT_FAILED,
    #[serde(rename = "STAGEHAND_TAB_NOT_FOUND")] V_STAGEHAND_TAB_NOT_FOUND,
    #[serde(rename = "STAGEHAND_OPERATION_FAILED")] V_STAGEHAND_OPERATION_FAILED,
    #[serde(rename = "STAGEHAND_WORKER_FAILED")] V_STAGEHAND_WORKER_FAILED,
    #[serde(rename = "STAGEHAND_CLEANUP_FAILED")] V_STAGEHAND_CLEANUP_FAILED,
}
impl T_StagehandErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_STAGEHAND_ACT_FAILED, Self::V_STAGEHAND_TAB_NOT_FOUND, Self::V_STAGEHAND_OPERATION_FAILED, Self::V_STAGEHAND_WORKER_FAILED, Self::V_STAGEHAND_CLEANUP_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_STAGEHAND_ACT_FAILED => "STAGEHAND_ACT_FAILED",
            Self::V_STAGEHAND_TAB_NOT_FOUND => "STAGEHAND_TAB_NOT_FOUND",
            Self::V_STAGEHAND_OPERATION_FAILED => "STAGEHAND_OPERATION_FAILED",
            Self::V_STAGEHAND_WORKER_FAILED => "STAGEHAND_WORKER_FAILED",
            Self::V_STAGEHAND_CLEANUP_FAILED => "STAGEHAND_CLEANUP_FAILED",
        }
    }
}
