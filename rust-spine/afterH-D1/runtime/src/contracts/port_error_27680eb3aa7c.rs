#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PlanModeErrorCode {
    #[serde(rename = "PLAN_NOT_ACTIVE")] V_PLAN_NOT_ACTIVE,
    #[serde(rename = "PLAN_REVIEW_INTERRUPTED")] V_PLAN_REVIEW_INTERRUPTED,
    #[serde(rename = "PLAN_REVISION_REQUESTED")] V_PLAN_REVISION_REQUESTED,
    #[serde(rename = "PLAN_STATE_UNAVAILABLE")] V_PLAN_STATE_UNAVAILABLE,
}
impl T_PlanModeErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_PLAN_NOT_ACTIVE, Self::V_PLAN_REVIEW_INTERRUPTED, Self::V_PLAN_REVISION_REQUESTED, Self::V_PLAN_STATE_UNAVAILABLE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_PLAN_NOT_ACTIVE => "PLAN_NOT_ACTIVE",
            Self::V_PLAN_REVIEW_INTERRUPTED => "PLAN_REVIEW_INTERRUPTED",
            Self::V_PLAN_REVISION_REQUESTED => "PLAN_REVISION_REQUESTED",
            Self::V_PLAN_STATE_UNAVAILABLE => "PLAN_STATE_UNAVAILABLE",
        }
    }
}
