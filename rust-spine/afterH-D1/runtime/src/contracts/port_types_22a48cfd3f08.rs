#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionOrigin {
    #[serde(rename = "subagent")] V_subagent,
    #[serde(rename = "side")] V_side,
}
impl T_SessionOrigin {
    pub const ALL: &'static [Self] = &[Self::V_subagent, Self::V_side];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_subagent => "subagent",
            Self::V_side => "side",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionSeedEventState {
    #[serde(rename = "detached")] V_detached,
    #[serde(rename = "shared-frozen")] V_shared_frozen,
}
impl T_SessionSeedEventState {
    pub const ALL: &'static [Self] = &[Self::V_detached, Self::V_shared_frozen];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_detached => "detached",
            Self::V_shared_frozen => "shared-frozen",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RequestHeaderReason {
    #[serde(rename = "initial")] V_initial,
    #[serde(rename = "resume")] V_resume,
    #[serde(rename = "change")] V_change,
    #[serde(rename = "series")] V_series,
}
impl T_RequestHeaderReason {
    pub const ALL: &'static [Self] = &[Self::V_initial, Self::V_resume, Self::V_change, Self::V_series];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_initial => "initial",
            Self::V_resume => "resume",
            Self::V_change => "change",
            Self::V_series => "series",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SurfaceEventType {
    #[serde(rename = "system/message")] V_system_message,
    #[serde(rename = "developer/message")] V_developer_message,
    #[serde(rename = "user/message")] V_user_message,
    #[serde(rename = "assistant/message")] V_assistant_message,
    #[serde(rename = "tool/result")] V_tool_result,
}
impl T_SurfaceEventType {
    pub const ALL: &'static [Self] = &[Self::V_system_message, Self::V_developer_message, Self::V_user_message, Self::V_assistant_message, Self::V_tool_result];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_system_message => "system/message",
            Self::V_developer_message => "developer/message",
            Self::V_user_message => "user/message",
            Self::V_assistant_message => "assistant/message",
            Self::V_tool_result => "tool/result",
        }
    }
}
