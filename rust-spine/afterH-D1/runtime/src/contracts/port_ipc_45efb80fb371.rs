#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopUpdatePreparationFailureKind {
    #[serde(rename = "stop-failed")] V_stop_failed,
    #[serde(rename = "tasks-changed")] V_tasks_changed,
    #[serde(rename = "tasks-unavailable")] V_tasks_unavailable,
    #[serde(rename = "fullscreen-timeout")] V_fullscreen_timeout,
}
impl T_DesktopUpdatePreparationFailureKind {
    pub const ALL: &'static [Self] = &[Self::V_stop_failed, Self::V_tasks_changed, Self::V_tasks_unavailable, Self::V_fullscreen_timeout];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_stop_failed => "stop-failed",
            Self::V_tasks_changed => "tasks-changed",
            Self::V_tasks_unavailable => "tasks-unavailable",
            Self::V_fullscreen_timeout => "fullscreen-timeout",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopUpdateFailureKind {
    #[serde(rename = "configuration")] V_configuration,
    #[serde(rename = "check")] V_check,
    #[serde(rename = "check-network")] V_check_network,
    #[serde(rename = "download")] V_download,
    #[serde(rename = "download-network")] V_download_network,
    #[serde(rename = "download-space")] V_download_space,
    #[serde(rename = "download-permission")] V_download_permission,
    #[serde(rename = "download-busy")] V_download_busy,
    #[serde(rename = "install")] V_install,
    #[serde(rename = "install-network")] V_install_network,
    #[serde(rename = "stop-failed")] V_stop_failed,
    #[serde(rename = "tasks-changed")] V_tasks_changed,
    #[serde(rename = "tasks-unavailable")] V_tasks_unavailable,
    #[serde(rename = "fullscreen-timeout")] V_fullscreen_timeout,
}
impl T_DesktopUpdateFailureKind {
    pub const ALL: &'static [Self] = &[Self::V_configuration, Self::V_check, Self::V_check_network, Self::V_download, Self::V_download_network, Self::V_download_space, Self::V_download_permission, Self::V_download_busy, Self::V_install, Self::V_install_network, Self::V_stop_failed, Self::V_tasks_changed, Self::V_tasks_unavailable, Self::V_fullscreen_timeout];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_configuration => "configuration",
            Self::V_check => "check",
            Self::V_check_network => "check-network",
            Self::V_download => "download",
            Self::V_download_network => "download-network",
            Self::V_download_space => "download-space",
            Self::V_download_permission => "download-permission",
            Self::V_download_busy => "download-busy",
            Self::V_install => "install",
            Self::V_install_network => "install-network",
            Self::V_stop_failed => "stop-failed",
            Self::V_tasks_changed => "tasks-changed",
            Self::V_tasks_unavailable => "tasks-unavailable",
            Self::V_fullscreen_timeout => "fullscreen-timeout",
        }
    }
}
