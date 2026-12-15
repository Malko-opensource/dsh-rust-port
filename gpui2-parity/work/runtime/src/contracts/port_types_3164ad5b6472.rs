#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FeishuOperationKind {
    #[serde(rename = "check")] V_check,
    #[serde(rename = "link-app")] V_link_app,
    #[serde(rename = "sign-in")] V_sign_in,
    #[serde(rename = "sign-out")] V_sign_out,
}
impl T_FeishuOperationKind {
    pub const ALL: &'static [Self] = &[Self::V_check, Self::V_link_app, Self::V_sign_in, Self::V_sign_out];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_check => "check",
            Self::V_link_app => "link-app",
            Self::V_sign_in => "sign-in",
            Self::V_sign_out => "sign-out",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FeishuPhase {
    #[serde(rename = "downloading")] V_downloading,
    #[serde(rename = "configuring")] V_configuring,
    #[serde(rename = "authorizing")] V_authorizing,
    #[serde(rename = "verifying")] V_verifying,
    #[serde(rename = "signing-out")] V_signing_out,
}
impl T_FeishuPhase {
    pub const ALL: &'static [Self] = &[Self::V_downloading, Self::V_configuring, Self::V_authorizing, Self::V_verifying, Self::V_signing_out];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_downloading => "downloading",
            Self::V_configuring => "configuring",
            Self::V_authorizing => "authorizing",
            Self::V_verifying => "verifying",
            Self::V_signing_out => "signing-out",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FeishuCommand {
    #[serde(rename = "config-init")] V_config_init,
    #[serde(rename = "auth-status")] V_auth_status,
    #[serde(rename = "auth-login")] V_auth_login,
    #[serde(rename = "auth-logout")] V_auth_logout,
}
impl T_FeishuCommand {
    pub const ALL: &'static [Self] = &[Self::V_config_init, Self::V_auth_status, Self::V_auth_login, Self::V_auth_logout];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_config_init => "config-init",
            Self::V_auth_status => "auth-status",
            Self::V_auth_login => "auth-login",
            Self::V_auth_logout => "auth-logout",
        }
    }
}
