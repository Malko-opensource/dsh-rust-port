// Generated from the desktop updater, IPC types and presentation functions.
use crate::desktop_locale::DesktopMessages;
use std::sync::LazyLock;
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Idle,
    Checking,
    Available,
    Downloading,
    Verifying,
    Installing,
    Ready,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Operation {
    Check,
    Download,
    Install,
    Configuration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Preparation {
    StopFailed,
    TasksChanged,
    TasksUnavailable,
    FullscreenTimeout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadFailure {
    Space,
    Permission,
    Busy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FailureKind {
    Configuration,
    Check,
    CheckNetwork,
    Download,
    DownloadNetwork,
    DownloadSpace,
    DownloadPermission,
    DownloadBusy,
    Install,
    InstallNetwork,
    StopFailed,
    TasksChanged,
    TasksUnavailable,
    FullscreenTimeout,
}
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all="camelCase")]
pub struct UpdateState {
    pub phase: Phase,
    pub version: Option<String>,
    pub percent: Option<f64>,
    pub message: Option<String>,
    pub failed_operation: Option<Operation>,
    pub preparation_failure: Option<Preparation>,
    pub download_failure: Option<DownloadFailure>,
}
impl UpdateState {
    pub fn startup(configuration_problem: bool) -> Self {
        Self { phase: if configuration_problem { Phase::Error } else { Phase::Idle }, failed_operation: configuration_problem.then_some(Operation::Configuration), version: None, percent: None, message: None, preparation_failure: None, download_failure: None }
    }
}
static NETWORK: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?-u:\b)(?:ERR_CONNECTION_CLOSED|ERR_CONNECTION_RESET|ERR_INTERNET_DISCONNECTED|ERR_NAME_NOT_RESOLVED|ETIMEDOUT)(?-u:\b)").expect("source network codes"));
pub fn failure_kind(state: &UpdateState) -> FailureKind {
    if state.failed_operation == Some(Operation::Configuration) { return FailureKind::Configuration; }
    if let (Some(Operation::Install), Some(cause)) = (state.failed_operation, state.preparation_failure) {
        return match cause {
            Preparation::StopFailed => FailureKind::StopFailed,
            Preparation::TasksChanged => FailureKind::TasksChanged,
            Preparation::TasksUnavailable => FailureKind::TasksUnavailable,
            Preparation::FullscreenTimeout => FailureKind::FullscreenTimeout,
        };
    }
    if let (Some(Operation::Download), Some(cause)) = (state.failed_operation, state.download_failure) {
        return match cause {
            DownloadFailure::Space => FailureKind::DownloadSpace,
            DownloadFailure::Permission => FailureKind::DownloadPermission,
            DownloadFailure::Busy => FailureKind::DownloadBusy,
        };
    }
    let network = NETWORK.is_match(state.message.as_deref().unwrap_or_default());
    match (state.failed_operation.unwrap_or(Operation::Install), network) {
        (Operation::Check, false) => FailureKind::Check,
        (Operation::Check, true) => FailureKind::CheckNetwork,
        (Operation::Download, false) => FailureKind::Download,
        (Operation::Download, true) => FailureKind::DownloadNetwork,
        (Operation::Install, false) => FailureKind::Install,
        (Operation::Install, true) => FailureKind::InstallNetwork,
        (Operation::Configuration, _) => FailureKind::Configuration,
    }
}
pub fn error_summary(state: &UpdateState, messages: &DesktopMessages) -> &'static str {
    match failure_kind(state) {
        FailureKind::Configuration => messages.updateConfigurationFailed,
        FailureKind::Check => messages.updateCheckFailed,
        FailureKind::CheckNetwork => messages.updateCheckNetworkFailed,
        FailureKind::Download => messages.updateDownloadFailed,
        FailureKind::DownloadSpace => messages.updateDownloadSpaceFailed,
        FailureKind::DownloadPermission => messages.updateDownloadPermissionFailed,
        FailureKind::DownloadBusy => messages.updateDownloadBusyFailed,
        FailureKind::DownloadNetwork => messages.updateDownloadNetworkFailed,
        FailureKind::Install => messages.updateInstallFailed,
        FailureKind::InstallNetwork => messages.updateInstallNetworkFailed,
        FailureKind::StopFailed => messages.updateStopFailed,
        FailureKind::TasksChanged => messages.updateTasksChanged,
        FailureKind::TasksUnavailable => messages.updateTasksUnavailable,
        FailureKind::FullscreenTimeout => messages.updateFullscreenTimeout,
    }
}
pub fn presentation(state: &UpdateState, configuration_error: Option<&str>) -> serde_json::Value {
    let mut value = serde_json::json!({"phase":state.phase});
    if let Some(version) = &state.version { value["version"] = version.as_str().into(); }
    if let Some(percent) = state.percent { value["percent"] = percent.floor().into(); }
    if state.phase == Phase::Error { value["failure"] = serde_json::json!(failure_kind(state)); }
    if let Some(error) = configuration_error { value["configurationError"] = error.into(); }
    value
}
