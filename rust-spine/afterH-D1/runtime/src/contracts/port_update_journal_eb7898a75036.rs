#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopUpdateJournalAction {
    #[serde(rename = "started")] V_started,
    #[serde(rename = "workspace-ready")] V_workspace_ready,
    #[serde(rename = "workspace-failed")] V_workspace_failed,
    #[serde(rename = "check-requested")] V_check_requested,
    #[serde(rename = "download-requested")] V_download_requested,
    #[serde(rename = "install-confirmed")] V_install_confirmed,
    #[serde(rename = "quit-requested")] V_quit_requested,
    #[serde(rename = "policy-login-opened")] V_policy_login_opened,
    #[serde(rename = "policy-login-returned")] V_policy_login_returned,
    #[serde(rename = "policy-login-cancelled")] V_policy_login_cancelled,
    #[serde(rename = "policy-login-failed")] V_policy_login_failed,
}
impl T_DesktopUpdateJournalAction {
    pub const ALL: &'static [Self] = &[Self::V_started, Self::V_workspace_ready, Self::V_workspace_failed, Self::V_check_requested, Self::V_download_requested, Self::V_install_confirmed, Self::V_quit_requested, Self::V_policy_login_opened, Self::V_policy_login_returned, Self::V_policy_login_cancelled, Self::V_policy_login_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_started => "started",
            Self::V_workspace_ready => "workspace-ready",
            Self::V_workspace_failed => "workspace-failed",
            Self::V_check_requested => "check-requested",
            Self::V_download_requested => "download-requested",
            Self::V_install_confirmed => "install-confirmed",
            Self::V_quit_requested => "quit-requested",
            Self::V_policy_login_opened => "policy-login-opened",
            Self::V_policy_login_returned => "policy-login-returned",
            Self::V_policy_login_cancelled => "policy-login-cancelled",
            Self::V_policy_login_failed => "policy-login-failed",
        }
    }
}
