#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LlmModelBadgeTone {
    #[serde(rename = "neutral")] V_neutral,
    #[serde(rename = "info")] V_info,
    #[serde(rename = "success")] V_success,
    #[serde(rename = "warning")] V_warning,
}
impl T_LlmModelBadgeTone {
    pub const ALL: &'static [Self] = &[Self::V_neutral, Self::V_info, Self::V_success, Self::V_warning];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_neutral => "neutral",
            Self::V_info => "info",
            Self::V_success => "success",
            Self::V_warning => "warning",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SystemPromptUpdate {
    #[serde(rename = "in-history")] V_in_history,
}
impl T_SystemPromptUpdate {
    pub const ALL: &'static [Self] = &[Self::V_in_history];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_in_history => "in-history",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ToolUpdate {
    #[serde(rename = "in-history")] V_in_history,
    #[serde(rename = "addition-only")] V_addition_only,
}
impl T_ToolUpdate {
    pub const ALL: &'static [Self] = &[Self::V_in_history, Self::V_addition_only];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_in_history => "in-history",
            Self::V_addition_only => "addition-only",
        }
    }
}
