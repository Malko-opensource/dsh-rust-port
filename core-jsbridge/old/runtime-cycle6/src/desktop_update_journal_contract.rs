// Generated from the pinned desktop update journal.
pub const DIRECTORY_ENV: &str = "DSH_DESKTOP_UPDATE_JOURNAL_DIR";
pub(super) const SCHEMA_VERSION: u64 = 1;
pub(super) const UNCLASSIFIED: &str = "UNCLASSIFIED";
pub(super) const CODES: &[&str] = &[
    "ETIMEDOUT",
    "ENOSPC",
    "ERR_INTERNET_DISCONNECTED",
    "ERR_CONNECTION_RESET",
    "ERR_CONNECTION_CLOSED",
    "ERR_NAME_NOT_RESOLVED",
    "ERR_UPDATER_INVALID_SIGNATURE",
    "ERR_UPDATER_CHECKSUM_MISMATCH",
];
#[derive(Clone, Copy)]
pub enum Action {
    Started,
    WorkspaceReady,
    WorkspaceFailed,
    CheckRequested,
    DownloadRequested,
    InstallConfirmed,
    QuitRequested,
    PolicyLoginOpened,
    PolicyLoginReturned,
    PolicyLoginCancelled,
    PolicyLoginFailed,
}
impl Action {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::WorkspaceReady => "workspace-ready",
            Self::WorkspaceFailed => "workspace-failed",
            Self::CheckRequested => "check-requested",
            Self::DownloadRequested => "download-requested",
            Self::InstallConfirmed => "install-confirmed",
            Self::QuitRequested => "quit-requested",
            Self::PolicyLoginOpened => "policy-login-opened",
            Self::PolicyLoginReturned => "policy-login-returned",
            Self::PolicyLoginCancelled => "policy-login-cancelled",
            Self::PolicyLoginFailed => "policy-login-failed",
        }
    }
}
