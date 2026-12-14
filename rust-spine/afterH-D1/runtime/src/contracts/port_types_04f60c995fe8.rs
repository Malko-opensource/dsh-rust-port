#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TerminalParty {
    #[serde(rename = "user")] V_user,
    #[serde(rename = "agent")] V_agent,
}
impl T_TerminalParty {
    pub const ALL: &'static [Self] = &[Self::V_user, Self::V_agent];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_user => "user",
            Self::V_agent => "agent",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TerminalSandboxMode {
    #[serde(rename = "read-only")] V_read_only,
    #[serde(rename = "workspace-write")] V_workspace_write,
    #[serde(rename = "danger-full-access")] V_danger_full_access,
}
impl T_TerminalSandboxMode {
    pub const ALL: &'static [Self] = &[Self::V_read_only, Self::V_workspace_write, Self::V_danger_full_access];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_read_only => "read-only",
            Self::V_workspace_write => "workspace-write",
            Self::V_danger_full_access => "danger-full-access",
        }
    }
}
