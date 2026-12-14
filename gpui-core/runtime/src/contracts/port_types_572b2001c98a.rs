#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ShellExpiryPolicy {
    #[serde(rename = "kill")] V_kill,
    #[serde(rename = "none")] V_none,
}
impl T_ShellExpiryPolicy {
    pub const ALL: &'static [Self] = &[Self::V_kill, Self::V_none];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_kill => "kill",
            Self::V_none => "none",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ShellProcessStatus {
    #[serde(rename = "running")] V_running,
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "killed")] V_killed,
}
impl T_ShellProcessStatus {
    pub const ALL: &'static [Self] = &[Self::V_running, Self::V_completed, Self::V_killed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_running => "running",
            Self::V_completed => "completed",
            Self::V_killed => "killed",
        }
    }
}
