#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AgentStatus {
    #[serde(rename = "idle")] V_idle,
    #[serde(rename = "running")] V_running,
}
impl T_AgentStatus {
    pub const ALL: &'static [Self] = &[Self::V_idle, Self::V_running];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_idle => "idle",
            Self::V_running => "running",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionStartSource {
    #[serde(rename = "startup")] V_startup,
    #[serde(rename = "resume")] V_resume,
    #[serde(rename = "clear")] V_clear,
    #[serde(rename = "compact")] V_compact,
}
impl T_SessionStartSource {
    pub const ALL: &'static [Self] = &[Self::V_startup, Self::V_resume, Self::V_clear, Self::V_compact];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_startup => "startup",
            Self::V_resume => "resume",
            Self::V_clear => "clear",
            Self::V_compact => "compact",
        }
    }
}
