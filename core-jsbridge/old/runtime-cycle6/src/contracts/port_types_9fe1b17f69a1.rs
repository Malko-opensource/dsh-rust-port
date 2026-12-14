#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WecomOperationKind {
    #[serde(rename = "check")] V_check,
    #[serde(rename = "connect")] V_connect,
}
impl T_WecomOperationKind {
    pub const ALL: &'static [Self] = &[Self::V_check, Self::V_connect];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_check => "check",
            Self::V_connect => "connect",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WecomPhase {
    #[serde(rename = "downloading")] V_downloading,
    #[serde(rename = "authorizing")] V_authorizing,
}
impl T_WecomPhase {
    pub const ALL: &'static [Self] = &[Self::V_downloading, Self::V_authorizing];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_downloading => "downloading",
            Self::V_authorizing => "authorizing",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WecomCommand {
    #[serde(rename = "auth-init")] V_auth_init,
    #[serde(rename = "auth-status")] V_auth_status,
}
impl T_WecomCommand {
    pub const ALL: &'static [Self] = &[Self::V_auth_init, Self::V_auth_status];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_auth_init => "auth-init",
            Self::V_auth_status => "auth-status",
        }
    }
}
