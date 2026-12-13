#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TencentMeetingOperationKind {
    #[serde(rename = "check")] V_check,
    #[serde(rename = "sign-in")] V_sign_in,
    #[serde(rename = "sign-out")] V_sign_out,
}
impl T_TencentMeetingOperationKind {
    pub const ALL: &'static [Self] = &[Self::V_check, Self::V_sign_in, Self::V_sign_out];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_check => "check",
            Self::V_sign_in => "sign-in",
            Self::V_sign_out => "sign-out",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TencentMeetingPhase {
    #[serde(rename = "downloading")] V_downloading,
    #[serde(rename = "authorizing")] V_authorizing,
    #[serde(rename = "signing-out")] V_signing_out,
}
impl T_TencentMeetingPhase {
    pub const ALL: &'static [Self] = &[Self::V_downloading, Self::V_authorizing, Self::V_signing_out];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_downloading => "downloading",
            Self::V_authorizing => "authorizing",
            Self::V_signing_out => "signing-out",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TencentMeetingCommand {
    #[serde(rename = "auth-status")] V_auth_status,
    #[serde(rename = "auth-login")] V_auth_login,
    #[serde(rename = "auth-logout")] V_auth_logout,
}
impl T_TencentMeetingCommand {
    pub const ALL: &'static [Self] = &[Self::V_auth_status, Self::V_auth_login, Self::V_auth_logout];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_auth_status => "auth-status",
            Self::V_auth_login => "auth-login",
            Self::V_auth_logout => "auth-logout",
        }
    }
}
