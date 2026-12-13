#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TerminalWaitReason {
    #[serde(rename = "stdin_read")] V_stdin_read,
    #[serde(rename = "inferred_idle")] V_inferred_idle,
    #[serde(rename = "timeout")] V_timeout,
    #[serde(rename = "session_exit")] V_session_exit,
}
impl T_TerminalWaitReason {
    pub const ALL: &'static [Self] = &[Self::V_stdin_read, Self::V_inferred_idle, Self::V_timeout, Self::V_session_exit];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_stdin_read => "stdin_read",
            Self::V_inferred_idle => "inferred_idle",
            Self::V_timeout => "timeout",
            Self::V_session_exit => "session_exit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TerminalSignal {
    #[serde(rename = "SIGINT")] V_SIGINT,
    #[serde(rename = "SIGTERM")] V_SIGTERM,
    #[serde(rename = "SIGKILL")] V_SIGKILL,
    #[serde(rename = "SIGTSTP")] V_SIGTSTP,
    #[serde(rename = "SIGHUP")] V_SIGHUP,
}
impl T_TerminalSignal {
    pub const ALL: &'static [Self] = &[Self::V_SIGINT, Self::V_SIGTERM, Self::V_SIGKILL, Self::V_SIGTSTP, Self::V_SIGHUP];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SIGINT => "SIGINT",
            Self::V_SIGTERM => "SIGTERM",
            Self::V_SIGKILL => "SIGKILL",
            Self::V_SIGTSTP => "SIGTSTP",
            Self::V_SIGHUP => "SIGHUP",
        }
    }
}
