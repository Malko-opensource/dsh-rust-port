#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WorkflowStopReason {
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "error")] V_error,
}
impl T_WorkflowStopReason {
    pub const ALL: &'static [Self] = &[Self::V_completed, Self::V_cancelled, Self::V_error];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_completed => "completed",
            Self::V_cancelled => "cancelled",
            Self::V_error => "error",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WorkflowAgentOutcome {
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "failed")] V_failed,
    #[serde(rename = "cancelled")] V_cancelled,
}
impl T_WorkflowAgentOutcome {
    pub const ALL: &'static [Self] = &[Self::V_completed, Self::V_failed, Self::V_cancelled];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_completed => "completed",
            Self::V_failed => "failed",
            Self::V_cancelled => "cancelled",
        }
    }
}
