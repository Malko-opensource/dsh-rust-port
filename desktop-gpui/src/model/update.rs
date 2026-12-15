//! Desktop updates as the shell shows them (original apps/desktop/src:
//! ipc.ts `DesktopUpdateState`, update-presentation.ts, main.ts
//! `openUpdatePrompt`, renderer/mandatory-update.js `render`). Toolkit-free.
//!
//! - [`UpdateState`] is the updater's observable state; [`presentation`] and
//!   [`error_summary`] are what the status indicator and failure dialogs show.
//! - [`after_check`] is the ordinary prompt's decision once a check settled.
//! - [`MandatoryView`] → [`MandatoryScreen`] is the blocking screen's text,
//!   one to one with the original page's `render(view)`.
use ported_runtime::desktop_locale::DesktopMessages;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    Available,
    Downloading,
    Verifying,
    Installing,
    Ready,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Operation {
    Check,
    Download,
    Install,
    Configuration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PreparationFailure {
    StopFailed,
    TasksChanged,
    TasksUnavailable,
    FullscreenTimeout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadFailure {
    Space,
    Permission,
    Busy,
}

/// `DesktopUpdateState`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateState {
    pub phase: Phase,
    pub version: Option<String>,
    pub message: Option<String>,
    pub technical_details: Option<String>,
    pub percent: Option<f64>,
    pub failed_operation: Option<Operation>,
    pub preparation_failure: Option<PreparationFailure>,
    pub download_failure: Option<DownloadFailure>,
}

impl UpdateState {
    pub fn checking() -> Self {
        Self { phase: Phase::Checking, ..Default::default() }
    }
    pub fn available(version: impl Into<String>) -> Self {
        Self { phase: Phase::Available, version: Some(version.into()), ..Default::default() }
    }
    pub fn failed(operation: Operation, message: impl Into<String>) -> Self {
        Self { phase: Phase::Error, failed_operation: Some(operation), message: Some(message.into()), ..Default::default() }
    }
}

/// `DesktopUpdateFailureKind` (kebab-case).
pub fn failure_kind(state: &UpdateState) -> String {
    match (state.failed_operation, state.preparation_failure, state.download_failure) {
        (Some(Operation::Configuration), ..) => return "configuration".into(),
        (Some(Operation::Install), Some(preparation), _) => return kebab(&preparation),
        (Some(Operation::Download), _, Some(download)) => return format!("download-{}", kebab(&download)),
        _ => {}
    }
    let operation = kebab(&state.failed_operation.unwrap_or(Operation::Install));
    if network_failure(state.message.as_deref().unwrap_or("")) { format!("{operation}-network") } else { operation }
}

fn kebab(value: &impl Serialize) -> String {
    serde_json::to_value(value).ok().and_then(|value| value.as_str().map(str::to_owned)).unwrap_or_default()
}

/// `/\b(?:ERR_CONNECTION_CLOSED|ERR_CONNECTION_RESET|ERR_INTERNET_DISCONNECTED|ERR_NAME_NOT_RESOLVED|ETIMEDOUT)\b/u`.
fn network_failure(message: &str) -> bool {
    const CODES: [&str; 5] = ["ERR_CONNECTION_CLOSED", "ERR_CONNECTION_RESET", "ERR_INTERNET_DISCONNECTED", "ERR_NAME_NOT_RESOLVED", "ETIMEDOUT"];
    let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    CODES.iter().any(|code| {
        message.match_indices(code).any(|(at, _)| !word(message[..at].chars().last()) && !word(message[at + code.len()..].chars().next()))
    })
}

/// `desktopUpdateErrorSummary`.
pub fn error_summary(state: &UpdateState, m: &DesktopMessages) -> &'static str {
    match failure_kind(state).as_str() {
        "configuration" => m.updateConfigurationFailed,
        "check" => m.updateCheckFailed,
        "check-network" => m.updateCheckNetworkFailed,
        "download" => m.updateDownloadFailed,
        "download-space" => m.updateDownloadSpaceFailed,
        "download-permission" => m.updateDownloadPermissionFailed,
        "download-busy" => m.updateDownloadBusyFailed,
        "download-network" => m.updateDownloadNetworkFailed,
        "install-network" => m.updateInstallNetworkFailed,
        "stop-failed" => m.updateStopFailed,
        "tasks-changed" => m.updateTasksChanged,
        "tasks-unavailable" => m.updateTasksUnavailable,
        "fullscreen-timeout" => m.updateFullscreenTimeout,
        _ => m.updateInstallFailed,
    }
}

/// `DesktopUpdatePresentation` (the status indicator's content).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Presentation {
    pub phase: Phase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
}

pub fn presentation(state: &UpdateState) -> Presentation {
    Presentation {
        phase: state.phase,
        version: state.version.clone(),
        percent: state.percent.map(|percent| percent.floor().max(0.0) as u32),
        failure: (state.phase == Phase::Error).then(|| failure_kind(state)),
    }
}

/// `formatDesktopMessage`: `{key}` → value; unknown keys stay as written.
pub fn format_message(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find(['{', '}']) {
            Some(close) if after.as_bytes()[close] == b'}' && close > 0 => {
                let key = &after[..close];
                match values.iter().find(|(name, _)| *name == key) {
                    Some((_, value)) => out.push_str(value),
                    None => out.push_str(&rest[open..open + close + 2]),
                }
                rest = &after[close + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The indicator's one line (the original renders it in the Web UI from
/// the presentation; this is the shell's own wording of the same states).
pub fn indicator(state: &UpdateState, m: &DesktopMessages) -> Option<String> {
    let version = state.version.as_deref().unwrap_or("");
    match state.phase {
        Phase::Idle | Phase::Checking => None,
        Phase::Available => Some(format_message(m.updateAvailable, &[("version", version)])),
        Phase::Downloading => Some(format_message(m.updateDownloading, &[("percent", &presentation(state).percent.unwrap_or(0).to_string())])),
        Phase::Verifying => Some(m.updateVerifying.into()),
        Phase::Installing => Some(m.updateInstalling.into()),
        Phase::Ready => Some(format_message(m.updateDownloadedTitle, &[("version", version)])),
        Phase::Error => Some(error_summary(state, m).into()),
    }
}

/// One message box (`ordinaryMessageBox` options).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub error: bool,
    pub title: String,
    pub message: String,
    pub detail: String,
    pub buttons: Vec<String>,
}

impl Dialog {
    fn new(error: bool, title: &str, message: impl Into<String>, detail: impl Into<String>, buttons: &[&str]) -> Self {
        Self { error, title: title.into(), message: message.into(), detail: detail.into(), buttons: buttons.iter().map(|b| (*b).into()).collect() }
    }
}

/// What `openUpdatePrompt` does before any check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A mandatory update blocks: focus its screen.
    FocusMandatory,
    /// A download is under way: say so.
    Show(Dialog),
    /// Check now (showing `checking` meanwhile), then [`after_check`].
    Check { checking: Dialog },
    /// Go straight to [`after_check`] with the current state.
    Decide,
}

pub fn opening(state: &UpdateState, manual: bool, mandatory: bool, m: &DesktopMessages) -> Opening {
    if !mandatory && matches!(state.phase, Phase::Downloading | Phase::Verifying) {
        let downloading = state.phase == Phase::Downloading;
        return Opening::Show(Dialog::new(
            false,
            m.updateCheckTitle,
            if downloading { m.updateDownloadInProgress } else { m.updateVerifying },
            if downloading { m.updateDownloadDetail } else { "" },
            &[m.updateClose],
        ));
    }
    if mandatory {
        return Opening::FocusMandatory;
    }
    if manual || state.phase == Phase::Idle || (state.phase == Phase::Error && state.failed_operation == Some(Operation::Check)) {
        return Opening::Check { checking: Dialog::new(false, m.updateCheckTitle, m.updateChecking, "", &[m.later]) };
    }
    Opening::Decide
}

/// What the prompt does once the state is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AfterCheck {
    Nothing,
    FocusMandatory,
    /// A failure or "up to date" box.
    Show(Dialog),
    /// Ask first (manual), then download `version` on the first button.
    Offer { dialog: Dialog, version: String },
    /// Download `version` now.
    Download(String),
    /// Confirm and install `version` (the ready confirmation).
    Install { dialog: Dialog, version: String },
}

/// `failureDialog`: the error box `showUpdateFailure` opens.
pub fn failure_dialog(state: &UpdateState, m: &DesktopMessages) -> Dialog {
    Dialog::new(true, m.updateFailedTitle, error_summary(state, m), "", &[m.updateAcknowledge])
}

pub fn after_check(state: &UpdateState, manual: bool, mandatory: bool, app_version: &str, windows: bool, m: &DesktopMessages) -> AfterCheck {
    if mandatory {
        return AfterCheck::FocusMandatory;
    }
    match (state.phase, state.failed_operation) {
        (Phase::Error, Some(Operation::Check)) => AfterCheck::Show(failure_dialog(state, m)),
        (Phase::Idle, _) => AfterCheck::Show(Dialog::new(
            false,
            m.updateCheckTitle,
            m.updateCurrent,
            format_message(m.updateCurrentDetail, &[("version", app_version)]),
            &[m.updateAcknowledge],
        )),
        (Phase::Ready, _) | (Phase::Error, Some(Operation::Install)) => match &state.version {
            Some(version) => AfterCheck::Install {
                dialog: Dialog::new(
                    false,
                    m.updateTitle,
                    format_message(m.updateDownloadedTitle, &[("version", version)]),
                    if windows { m.updateDownloadedDetailWindows } else { m.updateDownloadedDetail },
                    &[m.installAndRestart, m.later],
                ),
                version: version.clone(),
            },
            None => AfterCheck::Nothing,
        },
        (Phase::Available, _) | (Phase::Error, Some(Operation::Download)) => match &state.version {
            Some(version) if manual => AfterCheck::Offer {
                dialog: Dialog::new(
                    false,
                    m.updateCheckTitle,
                    format_message(m.updateAvailable, &[("version", version)]),
                    m.updateDetail,
                    &[m.updateDownload],
                ),
                version: version.clone(),
            },
            Some(version) => AfterCheck::Download(version.clone()),
            None => AfterCheck::Nothing,
        },
        _ => AfterCheck::Nothing,
    }
}

/// The mandatory policy's state (`DesktopPolicyState`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PolicyState {
    pub blocking: bool,
    pub checking: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<PolicyError>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PolicyError {
    Unavailable,
    AuthenticationRequired,
}

/// A pending installation confirmation on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    pub version: String,
    pub active: bool,
    pub revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restart {
    StoppingTasks,
    Preparing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
    Requested,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyOutcome {
    Copied,
    Failed,
}

/// `MandatoryUpdateView` (what the main process sends the screen).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MandatoryView {
    pub policy: PolicyState,
    pub update: UpdateState,
    pub error: Option<String>,
    pub confirmation: Option<Confirmation>,
    pub deferred: bool,
    pub restart: Option<Restart>,
    pub navigation: Option<(Navigation, Option<CopyOutcome>)>,
}

/// A screen action (`MandatoryUpdateAction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Refresh,
    Download,
    Install,
    Later,
    Page,
    Copy,
}

/// The screen as text (every element of mandatory-update.html).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MandatoryScreen {
    pub visible: bool,
    pub title: String,
    pub detail: String,
    pub version: String,
    pub status: String,
    /// `Some(percent)` while the progress bar shows.
    pub progress: Option<f64>,
    pub error: Option<String>,
    pub technical_details: Option<String>,
    /// The primary button (label, action); `None` when hidden.
    pub primary: Option<(String, Action)>,
    pub primary_disabled: bool,
    pub later: Option<String>,
    pub refresh: Option<String>,
    pub refresh_disabled: bool,
    pub page: Option<String>,
    /// The "page didn't open?" block: message, copy button, copy message, manual address.
    pub fallback: Option<Fallback>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallback {
    pub message: String,
    pub copy: String,
    pub copy_message: String,
    /// The address to copy by hand (after a failed copy).
    pub address: Option<(String, String)>,
}

/// `render(view)` of renderer/mandatory-update.js; `busy` is the page's own
/// "an action is running" flag, `local_error` its failed-action line.
pub fn mandatory_screen(view: &MandatoryView, busy: bool, local_error: Option<&str>, m: &DesktopMessages) -> MandatoryScreen {
    let MandatoryView { policy, update, confirmation, navigation, .. } = view;
    if !policy.blocking {
        return MandatoryScreen::default();
    }
    let confirming = confirmation.is_some();
    let failed = update.phase == Phase::Error;
    let configuration_error = failed && update.failed_operation == Some(Operation::Configuration);
    let ready = update.phase == Phase::Ready || (failed && update.failed_operation == Some(Operation::Install));
    let downloadable = update.phase == Phase::Available || (failed && update.failed_operation == Some(Operation::Download));
    let authentication_required = policy.error == Some(PolicyError::AuthenticationRequired);
    let fallback = failed || update.phase == Phase::Idle || view.error.is_some();
    let mut title = policy.title.clone().unwrap_or_else(|| m.mandatoryTitle.into());
    let mut detail = policy.detail.clone().unwrap_or_else(|| m.mandatoryDetail.into());
    let mut primary: Option<(String, Action)> = None;
    let mut status = String::new();
    if downloadable {
        primary = Some(((if failed { m.updateRetry } else { m.updateDownload }).into(), Action::Download));
    }
    if ready {
        primary = Some(((if view.deferred { m.mandatoryContinue } else { m.updateRetry }).into(), Action::Install));
    }
    if view.deferred {
        title = m.mandatoryReady.into();
        detail = m.mandatoryDeferred.into();
    }
    if update.phase == Phase::Downloading {
        status = format_message(m.updateDownloading, &[("percent", &(update.percent.unwrap_or(0.0).floor() as i64).to_string())]);
    }
    if update.phase == Phase::Verifying {
        status = m.updateVerifying.into();
    }
    if update.phase == Phase::Installing {
        status = m.mandatoryInspecting.into();
    }
    if update.phase == Phase::Checking || (policy.checking && matches!(update.phase, Phase::Idle | Phase::Error)) {
        status = m.updateChecking.into();
    }
    if let Some(confirmation) = confirmation {
        title = (if confirmation.active { m.updateActiveTasks } else { m.mandatoryReady }).into();
        detail = (if confirmation.active { m.updateActiveTasksDetail } else { m.mandatoryReadyDetail }).into();
        primary = Some(((if confirmation.active { m.updateStopTasks } else { m.installAndRestart }).into(), Action::Install));
        status.clear();
    }
    if let Some(restart) = view.restart {
        title = m.updateInstalling.into();
        detail = (if restart == Restart::StoppingTasks { m.mandatoryStopping } else { m.mandatoryRestarting }).into();
        status.clear();
        primary = None;
    }
    let error: Option<String> = local_error.map(str::to_owned).or_else(|| view.error.clone()).or_else(|| {
        if configuration_error {
            Some(m.updateConfigurationRead.into())
        } else if authentication_required {
            Some(m.policyLoginRequired.into())
        } else if failed {
            Some(
                match update.failed_operation {
                    Some(Operation::Download) => m.mandatoryDownloadFailed,
                    Some(Operation::Install) => match update.preparation_failure {
                        Some(PreparationFailure::StopFailed) => m.updateStopFailed,
                        Some(PreparationFailure::TasksChanged) => m.updateTasksChanged,
                        Some(PreparationFailure::TasksUnavailable) => m.updateTasksUnavailable,
                        Some(PreparationFailure::FullscreenTimeout) => m.updateFullscreenTimeout,
                        None => m.mandatoryInstallFailed,
                    },
                    _ => m.mandatoryUnavailable,
                }
                .into(),
            )
        } else if update.phase == Phase::Idle && !policy.checking {
            Some(m.mandatoryNoRelease.into())
        } else {
            None
        }
    });
    let technical = if failed && !configuration_error {
        update.technical_details.clone().or_else(|| update.message.clone()).unwrap_or_default()
    } else {
        String::new()
    };
    let refresh_hidden = confirming || view.restart.is_some() || (!authentication_required && (primary.is_some() || !fallback));
    let page_hidden = !fallback || confirming || policy.page.is_none();
    let fallback_shown = navigation.is_some() && fallback && !confirming && policy.page.is_some();
    MandatoryScreen {
        visible: true,
        title,
        detail,
        version: update.version.as_ref().map(|version| format_message(m.mandatoryVersion, &[("version", version)])).unwrap_or_default(),
        status,
        progress: (update.phase == Phase::Downloading).then(|| update.percent.unwrap_or(0.0)),
        error: error.filter(|_| !confirming),
        technical_details: (!technical.is_empty() && !confirming).then_some(technical),
        primary_disabled: busy && !confirming,
        primary,
        later: confirmation.as_ref().filter(|confirmation| confirmation.active).map(|_| m.updateLater.into()),
        refresh: (!refresh_hidden).then(|| {
            (if configuration_error {
                m.updateConfigurationDetails
            } else if authentication_required {
                m.policyLogin
            } else {
                m.mandatoryRefresh
            })
            .into()
        }),
        refresh_disabled: busy || policy.checking,
        page: (!page_hidden).then(|| (if navigation.is_some() { m.mandatoryReopen } else { m.mandatoryPage }).into()),
        fallback: fallback_shown.then(|| {
            let (page, copy) = navigation.expect("shown only with a navigation");
            Fallback {
                message: (if page == Navigation::Failed { m.mandatoryPageFailed } else { m.mandatoryOpenHelp }).into(),
                copy: (if copy == Some(CopyOutcome::Copied) { m.mandatoryCopied } else { m.mandatoryCopy }).into(),
                copy_message: (if copy == Some(CopyOutcome::Failed) { m.mandatoryCopyFailed } else { "" }).into(),
                address: (copy == Some(CopyOutcome::Failed))
                    .then(|| (m.mandatoryAddress.to_owned(), policy.page.clone().unwrap_or_default())),
            }
        }),
    }
}

impl MandatoryScreen {
    /// The visible button labels in the page's order (update, refresh, page, later).
    pub fn buttons(&self) -> Vec<String> {
        let mut buttons = Vec::new();
        buttons.extend(self.primary.as_ref().map(|(label, _)| label.clone()));
        buttons.extend(self.refresh.clone());
        buttons.extend(self.page.clone());
        buttons.extend(self.later.clone());
        buttons
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ported_runtime::desktop_locale;

    fn en() -> &'static DesktopMessages {
        desktop_locale::resolve("en").messages
    }

    fn blocking() -> PolicyState {
        PolicyState { blocking: true, ..Default::default() }
    }

    #[test]
    fn failure_kinds_follow_the_presentation() {
        let failed = |operation, message: &str| UpdateState::failed(operation, message);
        assert_eq!(failure_kind(&failed(Operation::Configuration, "ETIMEDOUT")), "configuration");
        assert_eq!(failure_kind(&failed(Operation::Check, "x")), "check");
        assert_eq!(failure_kind(&failed(Operation::Check, "net::ERR_NAME_NOT_RESOLVED at x")), "check-network");
        assert_eq!(failure_kind(&failed(Operation::Check, "XETIMEDOUT")), "check");
        assert_eq!(failure_kind(&failed(Operation::Download, "ETIMEDOUT")), "download-network");
        let mut space = failed(Operation::Download, "ETIMEDOUT");
        space.download_failure = Some(DownloadFailure::Space);
        assert_eq!(failure_kind(&space), "download-space");
        let mut tasks = failed(Operation::Install, "");
        tasks.preparation_failure = Some(PreparationFailure::TasksChanged);
        assert_eq!(failure_kind(&tasks), "tasks-changed");
        assert_eq!(error_summary(&tasks, en()), en().updateTasksChanged);
        let unknown = UpdateState { phase: Phase::Error, ..Default::default() };
        assert_eq!(failure_kind(&unknown), "install");
        assert_eq!(error_summary(&failed(Operation::Check, "ETIMEDOUT"), en()), en().updateCheckNetworkFailed);
    }

    #[test]
    fn presentation_floors_the_percent_and_names_failures_only_on_error() {
        let state = UpdateState { phase: Phase::Downloading, version: Some("1.2.0".into()), percent: Some(41.9), ..Default::default() };
        assert_eq!(serde_json::to_value(presentation(&state)).unwrap(), serde_json::json!({"phase": "downloading", "version": "1.2.0", "percent": 41}));
        let failed = UpdateState::failed(Operation::Check, "x");
        assert_eq!(serde_json::to_value(presentation(&failed)).unwrap(), serde_json::json!({"phase": "error", "failure": "check"}));
        assert_eq!(indicator(&state, en()).unwrap(), "Downloading 41%…");
        assert_eq!(indicator(&UpdateState::available("1.2.0"), en()).unwrap(), "New version available: 1.2.0");
        assert_eq!(indicator(&UpdateState::default(), en()), None);
    }

    #[test]
    fn messages_format_like_the_original() {
        assert_eq!(format_message("v{version} {other} {}", &[("version", "1")]), "v1 {other} {}");
        assert_eq!(format_message("{a{b}", &[("b", "B")]), "{aB");
        assert_eq!(format_message("no braces", &[]), "no braces");
    }

    #[test]
    fn the_prompt_checks_offers_and_reports() {
        let m = en();
        let downloading = UpdateState { phase: Phase::Downloading, ..Default::default() };
        assert!(matches!(opening(&downloading, true, false, m), Opening::Show(dialog) if dialog.message == m.updateDownloadInProgress));
        assert_eq!(opening(&downloading, true, true, m), Opening::FocusMandatory);
        assert!(matches!(opening(&UpdateState::default(), false, false, m), Opening::Check { checking } if checking.message == m.updateChecking && checking.buttons == [m.later]));
        assert_eq!(opening(&UpdateState::available("2.0.0"), false, false, m), Opening::Decide);
        assert!(matches!(opening(&UpdateState::available("2.0.0"), true, false, m), Opening::Check { .. }));

        let current = after_check(&UpdateState::default(), true, false, "1.0.0", false, m);
        let AfterCheck::Show(dialog) = current else { panic!("{current:?}") };
        assert_eq!((dialog.message.as_str(), dialog.detail.as_str()), (m.updateCurrent, "Current version: 1.0.0"));
        let offer = after_check(&UpdateState::available("2.0.0"), true, false, "1.0.0", false, m);
        let AfterCheck::Offer { dialog, version } = offer else { panic!("{offer:?}") };
        assert_eq!((dialog.message.as_str(), dialog.buttons.as_slice(), version.as_str()), ("New version available: 2.0.0", &[m.updateDownload.to_owned()][..], "2.0.0"));
        assert_eq!(after_check(&UpdateState::available("2.0.0"), false, false, "1.0.0", false, m), AfterCheck::Download("2.0.0".into()));
        let failed = after_check(&UpdateState::failed(Operation::Check, "ETIMEDOUT"), true, false, "1.0.0", false, m);
        assert!(matches!(failed, AfterCheck::Show(dialog) if dialog.error && dialog.message == m.updateCheckNetworkFailed && dialog.title == m.updateFailedTitle));
        let ready = UpdateState { phase: Phase::Ready, version: Some("2.0.0".into()), ..Default::default() };
        let AfterCheck::Install { dialog, .. } = after_check(&ready, false, false, "1.0.0", true, m) else { panic!() };
        assert_eq!((dialog.message.as_str(), dialog.detail.as_str()), ("Version 2.0.0 is ready to install", m.updateDownloadedDetailWindows));
        assert_eq!(after_check(&ready, false, true, "1.0.0", true, m), AfterCheck::FocusMandatory);
        assert_eq!(after_check(&UpdateState::checking(), true, false, "1.0.0", false, m), AfterCheck::Nothing);
    }

    #[test]
    fn the_mandatory_screen_matches_the_original_recording() {
        // apps/desktop/tests/expected/mandatory-update-zh.json: a downloaded
        // release, the installation confirmation with active tasks.
        let zh = desktop_locale::resolve("zh-CN").messages;
        let view = MandatoryView {
            policy: blocking(),
            update: UpdateState { phase: Phase::Ready, version: Some("1.0.1-nightly.1".into()), ..Default::default() },
            confirmation: Some(Confirmation { version: "1.0.1-nightly.1".into(), active: true, revision: 1 }),
            ..Default::default()
        };
        let screen = mandatory_screen(&view, false, None, zh);
        assert_eq!(screen.title, "仍有进行中的任务");
        assert_eq!(screen.detail, "更新将停止进行中的任务并重启应用，是否继续？");
        assert_eq!(screen.status, "");
        assert_eq!(screen.version, "新版本：1.0.1-nightly.1");
        assert_eq!(screen.buttons(), ["停止任务并更新", "稍后更新"]);
        assert_eq!(screen.error, None);
    }

    #[test]
    fn the_mandatory_screen_follows_render() {
        let m = en();
        // Not blocking: nothing shows.
        assert!(!mandatory_screen(&MandatoryView::default(), false, None, m).visible);
        // Blocking, nothing found yet: the server's copy, "no release", Check again, the official page.
        let mut view = MandatoryView {
            policy: PolicyState { title: Some("Server title".into()), page: Some("https://example.test/download".into()), ..blocking() },
            ..Default::default()
        };
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.title.as_str(), screen.detail.as_str()), ("Server title", m.mandatoryDetail));
        assert_eq!(screen.error.as_deref(), Some(m.mandatoryNoRelease));
        assert_eq!(screen.buttons(), [m.mandatoryRefresh, m.mandatoryPage]);
        assert!(screen.fallback.is_none());
        // Checking: the status line, no error, refresh disabled.
        view.policy.checking = true;
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.status.as_str(), screen.error.clone(), screen.refresh_disabled), (m.updateChecking, None, true));
        view.policy.checking = false;
        // Available: Download, no refresh or page.
        view.update = UpdateState::available("2.0.0");
        let screen = mandatory_screen(&view, true, None, m);
        assert_eq!((screen.buttons(), screen.primary_disabled), (vec![m.updateDownload.to_owned()], true));
        assert_eq!(screen.version, "New version: 2.0.0");
        // Downloading: progress and status.
        view.update = UpdateState { phase: Phase::Downloading, version: Some("2.0.0".into()), percent: Some(12.7), ..Default::default() };
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.status.as_str(), screen.progress), ("Downloading 12%…", Some(12.7)));
        assert!(screen.buttons().is_empty());
        // A failed download: Retry, the failure, technical details, the page.
        view.update = UpdateState { version: Some("2.0.0".into()), technical_details: Some("disk".into()), ..UpdateState::failed(Operation::Download, "x") };
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!(screen.buttons(), [m.updateRetry, m.mandatoryPage]);
        assert_eq!((screen.error.as_deref(), screen.technical_details.as_deref()), (Some(m.mandatoryDownloadFailed), Some("disk")));
        // The page was opened, then the copy failed: the fallback with the address.
        view.navigation = Some((Navigation::Requested, Some(CopyOutcome::Failed)));
        let screen = mandatory_screen(&view, false, Some("local"), m);
        assert_eq!(screen.error.as_deref(), Some("local"));
        assert_eq!(screen.page.as_deref(), Some(m.mandatoryReopen));
        let fallback = screen.fallback.unwrap();
        assert_eq!((fallback.message.as_str(), fallback.copy_message.as_str()), (m.mandatoryOpenHelp, m.mandatoryCopyFailed));
        assert_eq!(fallback.address, Some((m.mandatoryAddress.to_owned(), "https://example.test/download".to_owned())));
        // Deferred after a ready download: continue.
        view = MandatoryView { policy: blocking(), update: UpdateState { phase: Phase::Ready, version: Some("2.0.0".into()), ..Default::default() }, deferred: true, ..Default::default() };
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.title.as_str(), screen.buttons()), (m.mandatoryReady, vec![m.mandatoryContinue.to_owned()]));
        // Restarting: no buttons.
        view.restart = Some(Restart::StoppingTasks);
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.title.as_str(), screen.detail.as_str(), screen.buttons().len()), (m.updateInstalling, m.mandatoryStopping, 0));
        // Authentication required: the login button stands in for refresh.
        let view = MandatoryView { policy: PolicyState { error: Some(PolicyError::AuthenticationRequired), ..blocking() }, ..Default::default() };
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.error.as_deref(), screen.buttons()), (Some(m.policyLoginRequired), vec![m.policyLogin.to_owned()]));
        // A configuration failure: settings copy, no technical details.
        let view = MandatoryView { policy: blocking(), update: UpdateState::failed(Operation::Configuration, "bad"), ..Default::default() };
        let screen = mandatory_screen(&view, false, None, m);
        assert_eq!((screen.error.as_deref(), screen.technical_details.clone(), screen.buttons()), (Some(m.updateConfigurationRead), None, vec![m.updateConfigurationDetails.to_owned()]));
    }
}
