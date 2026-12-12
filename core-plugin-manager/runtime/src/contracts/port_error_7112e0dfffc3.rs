#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TerminalErrorCode {
    #[serde(rename = "CLEANUP_FAILED")] V_CLEANUP_FAILED,
    #[serde(rename = "DUPLICATE_BACKEND")] V_DUPLICATE_BACKEND,
    #[serde(rename = "DUPLICATE_NAME")] V_DUPLICATE_NAME,
    #[serde(rename = "FOREIGN_SESSION")] V_FOREIGN_SESSION,
    #[serde(rename = "INIT_REJECTED")] V_INIT_REJECTED,
    #[serde(rename = "NO_BACKEND")] V_NO_BACKEND,
    #[serde(rename = "NO_SANDBOX")] V_NO_SANDBOX,
    #[serde(rename = "NO_SESSION")] V_NO_SESSION,
    #[serde(rename = "OWNER_NOT_LIVE")] V_OWNER_NOT_LIVE,
    #[serde(rename = "SEND_ACTIVE")] V_SEND_ACTIVE,
    #[serde(rename = "SERVICE_DISPOSING")] V_SERVICE_DISPOSING,
    #[serde(rename = "SESSION_CLOSING")] V_SESSION_CLOSING,
    #[serde(rename = "SESSION_EXITED")] V_SESSION_EXITED,
    #[serde(rename = "STARTUP_EXITED")] V_STARTUP_EXITED,
    #[serde(rename = "STARTUP_TIMEOUT")] V_STARTUP_TIMEOUT,
}
impl T_TerminalErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_CLEANUP_FAILED, Self::V_DUPLICATE_BACKEND, Self::V_DUPLICATE_NAME, Self::V_FOREIGN_SESSION, Self::V_INIT_REJECTED, Self::V_NO_BACKEND, Self::V_NO_SANDBOX, Self::V_NO_SESSION, Self::V_OWNER_NOT_LIVE, Self::V_SEND_ACTIVE, Self::V_SERVICE_DISPOSING, Self::V_SESSION_CLOSING, Self::V_SESSION_EXITED, Self::V_STARTUP_EXITED, Self::V_STARTUP_TIMEOUT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_CLEANUP_FAILED => "CLEANUP_FAILED",
            Self::V_DUPLICATE_BACKEND => "DUPLICATE_BACKEND",
            Self::V_DUPLICATE_NAME => "DUPLICATE_NAME",
            Self::V_FOREIGN_SESSION => "FOREIGN_SESSION",
            Self::V_INIT_REJECTED => "INIT_REJECTED",
            Self::V_NO_BACKEND => "NO_BACKEND",
            Self::V_NO_SANDBOX => "NO_SANDBOX",
            Self::V_NO_SESSION => "NO_SESSION",
            Self::V_OWNER_NOT_LIVE => "OWNER_NOT_LIVE",
            Self::V_SEND_ACTIVE => "SEND_ACTIVE",
            Self::V_SERVICE_DISPOSING => "SERVICE_DISPOSING",
            Self::V_SESSION_CLOSING => "SESSION_CLOSING",
            Self::V_SESSION_EXITED => "SESSION_EXITED",
            Self::V_STARTUP_EXITED => "STARTUP_EXITED",
            Self::V_STARTUP_TIMEOUT => "STARTUP_TIMEOUT",
        }
    }
}
