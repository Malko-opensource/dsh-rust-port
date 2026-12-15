#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AgentTerminalErrorCode {
    #[serde(rename = "user-control")] V_user_control,
    #[serde(rename = "not-running")] V_not_running,
    #[serde(rename = "unavailable")] V_unavailable,
}
impl T_AgentTerminalErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_user_control, Self::V_not_running, Self::V_unavailable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_user_control => "user-control",
            Self::V_not_running => "not-running",
            Self::V_unavailable => "unavailable",
        }
    }
}
