#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BuiltinCommandName {
    #[serde(rename = "goal")] V_goal,
    #[serde(rename = "plan")] V_plan,
    #[serde(rename = "feedback")] V_feedback,
    #[serde(rename = "compact")] V_compact,
    #[serde(rename = "permission")] V_permission,
    #[serde(rename = "export")] V_export,
}
impl T_BuiltinCommandName {
    pub const ALL: &'static [Self] = &[Self::V_goal, Self::V_plan, Self::V_feedback, Self::V_compact, Self::V_permission, Self::V_export];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_goal => "goal",
            Self::V_plan => "plan",
            Self::V_feedback => "feedback",
            Self::V_compact => "compact",
            Self::V_permission => "permission",
            Self::V_export => "export",
        }
    }
}
