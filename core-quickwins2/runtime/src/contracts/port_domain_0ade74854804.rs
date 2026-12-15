#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_GoalOperation {
    #[serde(rename = "create")] V_create,
    #[serde(rename = "edit")] V_edit,
    #[serde(rename = "pause")] V_pause,
    #[serde(rename = "resume")] V_resume,
    #[serde(rename = "complete")] V_complete,
    #[serde(rename = "block")] V_block,
    #[serde(rename = "clear")] V_clear,
}
impl T_GoalOperation {
    pub const ALL: &'static [Self] = &[Self::V_create, Self::V_edit, Self::V_pause, Self::V_resume, Self::V_complete, Self::V_block, Self::V_clear];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_create => "create",
            Self::V_edit => "edit",
            Self::V_pause => "pause",
            Self::V_resume => "resume",
            Self::V_complete => "complete",
            Self::V_block => "block",
            Self::V_clear => "clear",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_GoalErrorCode {
    #[serde(rename = "GOAL_AGENT_NOT_LIVE")] V_GOAL_AGENT_NOT_LIVE,
    #[serde(rename = "GOAL_NOT_FOUND")] V_GOAL_NOT_FOUND,
    #[serde(rename = "GOAL_ALREADY_EXISTS")] V_GOAL_ALREADY_EXISTS,
    #[serde(rename = "GOAL_STALE_REVISION")] V_GOAL_STALE_REVISION,
    #[serde(rename = "GOAL_INVALID_OBJECTIVE")] V_GOAL_INVALID_OBJECTIVE,
    #[serde(rename = "GOAL_INVALID_MAX_ROUNDS")] V_GOAL_INVALID_MAX_ROUNDS,
    #[serde(rename = "GOAL_INVALID_BLOCK_REASON")] V_GOAL_INVALID_BLOCK_REASON,
    #[serde(rename = "GOAL_INVALID_EDIT")] V_GOAL_INVALID_EDIT,
    #[serde(rename = "GOAL_INVALID_TRANSITION")] V_GOAL_INVALID_TRANSITION,
    #[serde(rename = "GOAL_STATE_CORRUPT")] V_GOAL_STATE_CORRUPT,
}
impl T_GoalErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_GOAL_AGENT_NOT_LIVE, Self::V_GOAL_NOT_FOUND, Self::V_GOAL_ALREADY_EXISTS, Self::V_GOAL_STALE_REVISION, Self::V_GOAL_INVALID_OBJECTIVE, Self::V_GOAL_INVALID_MAX_ROUNDS, Self::V_GOAL_INVALID_BLOCK_REASON, Self::V_GOAL_INVALID_EDIT, Self::V_GOAL_INVALID_TRANSITION, Self::V_GOAL_STATE_CORRUPT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_GOAL_AGENT_NOT_LIVE => "GOAL_AGENT_NOT_LIVE",
            Self::V_GOAL_NOT_FOUND => "GOAL_NOT_FOUND",
            Self::V_GOAL_ALREADY_EXISTS => "GOAL_ALREADY_EXISTS",
            Self::V_GOAL_STALE_REVISION => "GOAL_STALE_REVISION",
            Self::V_GOAL_INVALID_OBJECTIVE => "GOAL_INVALID_OBJECTIVE",
            Self::V_GOAL_INVALID_MAX_ROUNDS => "GOAL_INVALID_MAX_ROUNDS",
            Self::V_GOAL_INVALID_BLOCK_REASON => "GOAL_INVALID_BLOCK_REASON",
            Self::V_GOAL_INVALID_EDIT => "GOAL_INVALID_EDIT",
            Self::V_GOAL_INVALID_TRANSITION => "GOAL_INVALID_TRANSITION",
            Self::V_GOAL_STATE_CORRUPT => "GOAL_STATE_CORRUPT",
        }
    }
}
