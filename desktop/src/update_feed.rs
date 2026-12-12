use crate::{
    update_download::Artifact,
    update_eligibility,
    update_schedule::{Poller, Request},
};
use ported_runtime::{
    desktop_settings::{ChannelSettings, StartupSettings},
    desktop_update::{self, Operation, Phase, UpdateState},
    native_path_expressions::desktop::packaged_update_path,
};
use reqwest::{Client, Url};
use serde_json::Value;
use std::{
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use yaml_rust2::{Yaml, YamlLoader};

#[path = "update_feed_contract.rs"]
mod source;

const EVENT: &str = "desktop:update-presentation";
const MAX_METADATA: usize = 1024 * 1024;

#[derive(Clone, Copy)]
struct Snapshot {
    channel: &'static str,
    channel_source: &'static str,
    config_version: &'static str,
}
impl From<ChannelSettings> for Snapshot {
    fn from(value: ChannelSettings) -> Self {
        Self {
            channel: value.channel,
            channel_source: if value.unlocked {
                "explicit"
            } else {
                "default"
            },
            config_version: value.config_version,
        }
    }
}

pub(super) struct Offer {
    pub(super) version: String,
    artifact: Result<Artifact, String>,
}

struct Checked {
    snapshot: ChannelSettings,
    state: UpdateState,
    offer: Option<Arc<Offer>>,
    prepared: Option<tempfile::NamedTempFile>,
}

/// Channel switches and installation exclude each other (update-coordinator.ts
/// `switching` / `installOperation`): both are decided under one lock.
#[derive(Default)]
struct Gate {
    switching: usize,
    /// Install attempts in flight; each attempt owns one count.
    installing: usize,
}

/// Bumped when a channel switch retires the previous target; in-flight checks
/// and downloads of that target stop at once (update-coordinator.ts `cancellation`).
struct Retired(tokio::sync::watch::Sender<u64>);
impl Default for Retired {
    fn default() -> Self {
        Self(tokio::sync::watch::channel(0).0)
    }
}

#[derive(Default)]
pub(crate) struct Checker {
    poll: Poller,
    settled: Mutex<Option<Checked>>,
    download: tokio::sync::Mutex<()>,
    gate: Mutex<Gate>,
    retired: Retired,
}

impl Checker {
    fn switching(&self) -> bool {
        self.gate.lock().unwrap().switching > 0
    }
    fn generation(&self) -> u64 {
        *self.retired.0.borrow()
    }
    fn retired_since(&self, generation: u64) -> impl std::future::Future<Output = ()> + Send + 'static {
        let mut changes = self.retired.0.subscribe();
        async move {
            let _ = changes.wait_for(|value| *value != generation).await;
        }
    }
}

impl Checker {
    /// Admit one install attempt; refused while any channel choice is pending.
    fn begin_install(&self) -> Result<Installing<'_>, String> {
        let mut gate = self.gate.lock().unwrap();
        if gate.switching > 0 {
            return Err("desktop update: channel selection is not ready".into());
        }
        gate.installing += 1;
        Ok(Installing(self))
    }

    /// Count one channel choice; refused while any install attempt is in flight.
    fn begin_switch(&self, installing_phase: bool) -> Result<(), &'static str> {
        let mut gate = self.gate.lock().unwrap();
        if gate.installing > 0 || installing_phase {
            return Err("apply");
        }
        gate.switching += 1;
        Ok(())
    }

    fn end_switch(&self) {
        self.gate.lock().unwrap().switching -= 1;
    }
}

struct Installing<'a>(&'a Checker);
impl Drop for Installing<'_> {
    fn drop(&mut self) {
        self.0.gate.lock().unwrap().installing -= 1;
    }
}

/// One admitted channel choice; counted from admission until it settles.
pub(crate) struct SwitchTicket(AppHandle);
impl Drop for SwitchTicket {
    fn drop(&mut self) {
        self.0.state::<Checker>().end_switch();
    }
}

/// Admit a choice as the original `switchChannel` does synchronously: reject
/// during installation, and count it so installs, checks and downloads refuse
/// to start until every pending choice settles. Without an update feed on this
/// platform no choice could be applied, so none is admitted.
pub(crate) fn admit_switch(app: &AppHandle) -> Result<SwitchTicket, &'static str> {
    let checker = app.state::<Checker>();
    if !checker.poll.active() {
        return Err("apply");
    }
    checker.begin_switch(is_installing(app))?;
    Ok(SwitchTicket(app.clone()))
}

/// Run one admitted choice: persist it, retire the old target (cancelling its
/// check and download), then, holding the transfer lock that checks, downloads
/// and installs also take, await a check of the newly selected feed.
pub(crate) async fn switch_channel<F>(
    app: &AppHandle,
    ticket: SwitchTicket,
    persist: F,
) -> Result<&'static str, &'static str>
where
    F: std::future::Future<Output = Result<&'static str, &'static str>>,
{
    let _ticket = ticket;
    let checker = app.state::<Checker>();
    let kind = persist.await?;
    if kind != "applied" {
        return Ok(kind);
    }
    checker.retired.0.send_modify(|generation| *generation += 1);
    let transfer = checker.download.lock().await;
    // The old offer and any prepared installer belong to the previous channel.
    checker.settled.lock().unwrap().take();
    publish(app);
    if let Err(error) = check_owned(app, &transfer).await {
        eprintln!("desktop update journal: {error}");
    }
    Ok(kind)
}

pub(crate) fn is_installing(app: &AppHandle) -> bool {
    app.try_state::<Checker>().is_some_and(|checker| {
        checker.settled.lock().unwrap().as_ref()
            .is_some_and(|row| matches!(row.state.phase, Phase::Installing))
    })
}

pub(crate) fn presentation(app: &AppHandle) -> Value {
    let settings = app.state::<StartupSettings>();
    let error = settings.channel_error();
    if error.is_some() {
        return desktop_update::presentation(&UpdateState::startup(true), error);
    }
    let checked = app.state::<Checker>();
    let state = checked.settled.lock().unwrap();
    let snapshot = settings.selected_channel();
    let current = state.as_ref().filter(|checked| Some(checked.snapshot) == snapshot);
    let fallback = UpdateState::startup(false);
    let mut value = desktop_update::presentation(current.map(|checked| &checked.state).unwrap_or(&fallback), None);
    if current.is_some_and(|checked| checked.prepared.is_some()) {
        value["canInstall"] = true.into();
    }
    value
}

pub(crate) fn publish(app: &AppHandle) {
    let update = presentation(app);
    let _ = app.emit_to("main", EVENT, &update);
    crate::mandatory_update_window::publish(app, &update);
}

pub(super) fn yaml(text: &str) -> Result<Yaml, &str> {
    let docs = YamlLoader::load_from_str(text).map_err(|_| "Invalid update metadata YAML")?;
    match docs.as_slice() {
        [doc] if doc.as_hash().is_some() => Ok(doc.clone()),
        _ => Err("Expected one update metadata mapping"),
    }
}

pub(super) fn permitted_url(url: &Url) -> bool {
    let local = url.host_str().is_some_and(|host| {
        host == "localhost"
            || host
                .trim_matches(['[', ']'])
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
    });
    (url.scheme() == "https" || (url.scheme() == "http" && local))
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
}

fn feed_url(config: &Yaml, channel: &str, os: &str) -> Result<Url, String> {
    if config["provider"].as_str() != Some("generic") || !matches!(channel, "stable" | "nightly") {
        return Err("Unsupported desktop feed configuration".into());
    }
    let url = config["url"].as_str().ok_or("Missing desktop feed URL")?;
    let mut base = Url::parse(url).map_err(|_| "Invalid desktop feed URL")?;
    if !permitted_url(&base) {
        return Err("Desktop feed requires HTTPS or local HTTP".into());
    }
    let query = base.query().map(str::to_owned);
    {
        let mut path = base
            .path_segments_mut()
            .map_err(|_| "Invalid desktop feed path")?;
        path.pop_if_empty();
        let suffix = if os == "macos" { "-mac" } else { "" };
        path.push(&format!("{channel}{suffix}.yml"));
    }
    base.set_fragment(None);
    base.set_query(query.as_deref());
    Ok(base)
}

fn candidate(
    metadata: &str,
    installed: &str,
    release: Option<&semver::Version>,
    device: uuid::Uuid,
) -> Result<Option<String>, String> {
    let doc = yaml(metadata)?;
    let text = doc["version"]
        .as_str()
        .ok_or("Missing desktop update version")?;
    let invalid = || "Invalid desktop update version".to_owned();
    if update_eligibility::version(text)
        .ok_or_else(invalid)?
        .cmp_precedence(&update_eligibility::version(installed).ok_or_else(invalid)?)
        .is_le()
        || !update_eligibility::allows(&doc, release, device)
    {
        return Ok(None);
    }
    if doc["files"].as_vec().is_none_or(|files| files.is_empty()) && doc["path"].as_str().is_none()
    {
        return Err("No desktop update file metadata".into());
    }
    Ok(Some(text.to_owned()))
}

fn device_id(dir: &Path) -> Result<uuid::Uuid, String> {
    let path = dir.join(".updaterId");
    let read = || {
        let uuid = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        uuid::Uuid::parse_str(uuid.trim()).map_err(|error| error.to_string())
    };
    if path.exists() {
        return read();
    }
    let mut staged = tempfile::NamedTempFile::new_in(dir).map_err(|error| error.to_string())?;
    staged
        .write_all(uuid::Uuid::new_v4().to_string().as_bytes())
        .map_err(|error| error.to_string())?;
    match staged.persist_noclobber(&path) {
        Ok(_) => read(),
        Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => read(),
        Err(error) => Err(error.to_string()),
    }
}

fn transport_error(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "ETIMEDOUT".into()
    } else if error.is_connect() {
        "ERR_CONNECTION_CLOSED".into()
    } else {
        "Desktop feed request failed".into()
    }
}

fn metadata_limit(bytes: &[u8]) -> Result<&str, String> {
    if bytes.len() > MAX_METADATA {
        return Err("Desktop metadata exceeds size limit".into());
    }
    std::str::from_utf8(bytes).map_err(|_| "Desktop metadata must be UTF-8".into())
}

async fn request(
    path: &Path,
    data: &Path,
    client_version: &str,
    snapshot: Snapshot,
) -> Result<Option<Offer>, String> {
    let os = std::env::consts::OS;
    let platform = source::platform(os).ok_or("Unsupported desktop feed platform")?;
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return Err("Unsupported desktop feed architecture".into()),
    };
    let raw_config = std::fs::read(path).map_err(|error| error.to_string())?;
    let config = yaml(metadata_limit(&raw_config)?)?;
    let url = feed_url(&config, snapshot.channel, os)?;
    let device = device_id(data)?;
    let timeout = std::env::var(source::IDLE_TIMEOUT)
        .ok()
        .and_then(|text| text.parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(source::DEFAULT_TIMEOUT_MS);
    let origin = url.origin();
    let client = Client::builder()
        .read_timeout(Duration::from_millis(timeout))
        .connect_timeout(Duration::from_millis(timeout))
        .redirect(reqwest::redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() < 10 && attempt.url().origin() == origin {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(transport_error)?;
    let staging_id = device.to_string();
    let mut request = client
        .get(url.clone())
        .header("cache-control", "no-cache")
        .header(update_eligibility::STAGING_HEADER, staging_id.as_str());
    for (name, value) in source::headers(
        &snapshot,
        client_version,
        ported_runtime::package_resources::bundled_desktop_runtime_version()?,
        platform,
        arch,
        &staging_id,
    ) {
        request = request.header(name, value);
    }
    let mut response = request.send().await.map_err(transport_error)?;
    if !response.status().is_success() {
        return Err("Desktop feed request failed".into());
    }
    let mut bytes = Vec::new();
    while let Some(part) = response.chunk().await.map_err(transport_error)? {
        if bytes.len().saturating_add(part.len()) > MAX_METADATA {
            return Err("Desktop metadata exceeds size limit".into());
        }
        bytes.extend_from_slice(&part);
    }
    let release = update_eligibility::windows_release()?;
    let metadata = metadata_limit(&bytes)?;
    let Some(version) = candidate(metadata, client_version, release.as_ref(), device)? else {
        return Ok(None);
    };
    let artifact = Artifact::select(
        &yaml(metadata)?,
        &config,
        &url,
        arch,
        Duration::from_millis(timeout),
    );
    Ok(Some(Offer { version, artifact }))
}

pub(crate) fn initialize(app: &AppHandle) -> Result<(), String> {
    app.state::<Checker>().poll.initialize()?;
    if app.state::<StartupSettings>().channel_error().is_some() {
        crate::update_journal::state(app, &UpdateState::startup(true))?;
    }
    wake(app, None);
    Ok(())
}

pub(crate) fn dispose(app: &AppHandle) {
    if let Some(checker) = app.try_state::<Checker>() {
        checker.poll.dispose();
        checker.settled.lock().unwrap().take();
    }
}

pub(crate) fn wake(app: &AppHandle, timer: Option<tokio::time::Instant>) {
    wake_check(app, false, timer);
}

pub(super) fn wake_for_policy(app: &AppHandle) {
    wake_check(app, true, None);
}

fn wake_check(app: &AppHandle, force: bool, timer: Option<tokio::time::Instant>) {
    let owner = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = check_when_due(&owner, false, force, timer).await {
            eprintln!("desktop update journal: {error}");
        }
    });
}

pub(crate) async fn check(app: &AppHandle, manual: bool) -> Result<(), String> {
    check_when_due(app, manual, manual, None).await
}

async fn check_when_due(
    app: &AppHandle,
    manual: bool,
    force: bool,
    timer: Option<tokio::time::Instant>,
) -> Result<(), String> {
    if cfg!(debug_assertions) || crate::quit::approved(app) {
        return Ok(());
    }
    let checker = app.state::<Checker>();
    let snapshot = app.state::<StartupSettings>().selected_channel();
    if checker.switching()
        || checker.download.try_lock().is_err()
        || checker
            .settled
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|checked| Some(checked.snapshot) == snapshot && checked.prepared.is_some())
    {
        return Ok(());
    }
    match checker.poll.start(manual, force, timer) {
        Request::Start => {}
        Request::Join(mut done) => {
            let _ = done.changed().await;
            return Ok(());
        }
        Request::Skip => return Ok(()),
    }
    run_check(app, None).await
}

/// The switch's own check: an older flight for the previous channel is
/// drained first, then a forced check of the new feed runs to completion.
async fn check_owned(app: &AppHandle, transfer: &tokio::sync::MutexGuard<'_, ()>) -> Result<(), String> {
    if cfg!(debug_assertions) || crate::quit::approved(app) {
        return Ok(());
    }
    loop {
        match app.state::<Checker>().poll.start(true, true, None) {
            Request::Start => return run_check(app, Some(transfer)).await,
            Request::Join(mut done) => {
                let _ = done.changed().await;
            }
            Request::Skip => return Ok(()),
        }
    }
}

async fn run_check(app: &AppHandle, held: Option<&tokio::sync::MutexGuard<'_, ()>>) -> Result<(), String> {
    let checker = app.state::<Checker>();
    let retired = checker.retired_since(checker.generation());
    let settings = app.state::<StartupSettings>();
    let snapshot = settings.selected_channel();
    let checked = match (
        snapshot,
        app.path().resource_dir(),
        app.path().app_data_dir(),
    ) {
        (Some(channel), Ok(resources), Ok(data)) => {
            if let Some(path) = packaged_update_path(&resources)
                .ok()
                .filter(|path| path.is_file())
            {
                let version = app.package_info().version.to_string();
                tokio::select! {
                    result = request(&path, &data, &version, channel.into()) => Some(result),
                    // A switch retired this channel; its result is discarded.
                    _ = retired => None,
                }
            } else {
                None
            }
        }
        _ => None,
    };
    let failed = checked.as_ref().is_some_and(Result::is_err);
    let mut changed = false;
    let mut journal = Ok(());
    checker.poll.complete(app, failed, |manual| {
        if crate::quit::approved(app) || settings.selected_channel() != snapshot {
            return;
        }
        let (Some(snapshot), Some(result)) = (snapshot, checked) else {
            return;
        };
        let _transfer = match held {
            Some(_) => None,
            None => match checker.download.try_lock() {
                Ok(transfer) => Some(transfer),
                Err(_) => return,
            },
        };
        let mut state = UpdateState::startup(false);
        let offer = match result {
            Ok(Some(offer)) => {
                state.phase = Phase::Available;
                state.version = Some(offer.version.clone());
                Some(Arc::new(offer))
            }
            Ok(None) => None,
            Err(message) if manual => {
                state.phase = Phase::Error;
                state.failed_operation = Some(Operation::Check);
                state.message = Some(message);
                None
            }
            Err(_) => return,
        };
        journal = crate::update_journal::state(app, &state);
        if journal.is_ok() {
            *checker.settled.lock().unwrap() = Some(Checked {
                snapshot,
                state,
                offer,
                prepared: None,
            });
            changed = true;
        }
    });
    if changed {
        publish(app);
    }
    journal
}

pub(super) async fn install(view: tauri::Webview, mandatory: bool, version: Option<String>) -> Result<bool, String> {
    tauri::async_runtime::spawn(install_owned(view, mandatory, version))
        .await.map_err(|error| error.to_string())?
}

async fn install_owned(view: tauri::Webview, mandatory: bool, version: Option<String>) -> Result<bool, String> {
    use ported_runtime::desktop_update::Preparation;
    let app = view.app_handle();
    let checker = app.state::<Checker>();
    // Decided before waiting: a pending choice rejects installation at once.
    let _installing = checker.begin_install()?;
    let _exclusive = checker.download.lock().await;
    let selected = app.state::<StartupSettings>().selected_channel();
    let offer = checker.settled.lock().unwrap().as_ref()
        .filter(|row| Some(row.snapshot) == selected && row.prepared.is_some())
        .and_then(|row| row.offer.clone());
    let Some(offer) = offer else { return Ok(false) };
    if version.as_ref().is_some_and(|version| version != &offer.version) {
        return Err("The prepared update version has changed".into());
    }
    let owner = app.state::<crate::backend::Backend>();
    let (instance, active) = match owner.inspect_update_tasks().await {
        Ok(tasks) => tasks,
        Err(error) => {
            install_state(app, &offer, Some((Preparation::TasksUnavailable, error)), None)?;
            return Ok(true);
        }
    };
    let copy = view.clone();
    let confirmed_version = offer.version.clone();
    if !tauri::async_runtime::spawn_blocking(move || {
        crate::update_configuration::confirm_install(&copy, mandatory, &confirmed_version, active)
    }).await.map_err(|error| error.to_string())?? {
        return Ok(true);
    }
    if !crate::update_configuration::install_owner(&view, mandatory) {
        return Ok(true);
    }
    #[cfg(windows)]
    let commands = app.state::<crate::command_management::CommandManager>();
    #[cfg(windows)]
    let _command_reservation = commands.reserve_update().await;
    if !crate::update_configuration::install_owner(&view, mandatory) {
        return Ok(true);
    }
    let shutdown = crate::quit::reserve_install(app)?;
    let (lock, now_active) = match owner.lock_update(&instance).await {
        Ok(locked) => locked,
        Err(error) => {
            install_state(app, &offer, Some((Preparation::TasksUnavailable, error)), None)?;
            return Ok(true);
        }
    };
    if now_active && !active {
        install_state(app, &offer, Some((Preparation::TasksChanged, "Desktop tasks started during confirmation".into())), None)?;
        return Ok(true);
    }
    if !crate::update_configuration::install_owner(&view, mandatory) {
        return Ok(true);
    }
    let artifact = offer.artifact.as_ref().map_err(Clone::clone)?.clone();
    let prepared = {
        let mut checked = checker.settled.lock().unwrap();
        checked.as_mut().filter(|row| Some(row.snapshot) == selected
            && row.offer.as_ref().is_some_and(|item| Arc::ptr_eq(item, &offer)))
            .and_then(|row| row.prepared.take()).ok_or("The prepared installer is no longer available")?
    };
    if let Err(error) = install_state(app, &offer, None, None) {
        let _ = finish_install_state(app, &offer, Some(error.clone()), Some(prepared));
        return Err(error);
    }
    let pinned = tauri::async_runtime::spawn_blocking(move || artifact.pin(prepared))
        .await.map_err(|error| error.to_string()).and_then(|result| result);
    let mut installer = match pinned {
        Ok(installer) => installer,
        Err(error) => {
            set_download_state(app, &offer, Phase::Error, None, Some(error), None)?;
            return Ok(true);
        }
    };
    if !crate::update_configuration::install_owner(&view, mandatory)
        || app.state::<StartupSettings>().selected_channel() != selected
    {
        finish_install_state(app, &offer, None, installer.restore())?;
        return Ok(true);
    }
    if let Err(error) = app.state::<crate::browser_guests::BrowserGuests>().close_workspace_for_update(app).await {
        install_state(app, &offer, Some((Preparation::StopFailed, error)), installer.restore())?;
        return Ok(true);
    }
    let reports = app.clone();
    let report_stop = tauri::async_runtime::spawn_blocking(move || {
        reports.state::<crate::operation_report_job::Supervisor>().stop();
    });
    let (stopped, reports) = tokio::join!(owner.stop_for_update(), report_stop);
    drop(lock);
    if let Err(error) = stopped {
        app.state::<crate::operation_report_job::Supervisor>().resume();
        install_state(app, &offer, Some((Preparation::StopFailed, error.message_string())), installer.restore())?;
        return Ok(true);
    }
    if crate::quit::approved(app) {
        return Ok(true);
    }
    let launch = match reports {
        Err(error) => Err(error.to_string()),
        Ok(()) if app.state::<StartupSettings>().selected_channel() != selected
            => Err("The update channel changed during installation preparation".into()),
        Ok(()) => {
            let drained = crate::quit::drain_operation_journal(app).await;
            if crate::quit::approved(app) { return Ok(true); }
            if app.state::<StartupSettings>().selected_channel() != selected {
                Err("The update channel changed during installation preparation".into())
            } else {
                drained.map_err(|error| error.message_string()).and_then(|()|
                    crate::update_journal::action(app, ported_runtime::desktop_update_journal::Action::InstallConfirmed))
            }
        },
    };
    let (launched, prepared) = match launch {
        Err(error) => (Err(error), installer.restore()),
        Ok(()) => tauri::async_runtime::spawn_blocking(move || {
            let launched = installer.launch();
            let prepared = if launched.is_err() { installer.restore() } else { None };
            (launched, prepared)
        }).await.unwrap_or_else(|error| (Err(error.to_string()), None)),
    };
    if let Err(error) = launched {
        drop(shutdown);
        app.state::<crate::operation_report_job::Supervisor>().resume();
        if let Err(recover) = crate::renderer_startup::restore_after_install_failure(app) {
            crate::renderer_startup::selection_failed(app, recover);
        }
        finish_install_state(app, &offer, Some(error), prepared)?;
        return Ok(true);
    }
    shutdown.approve();
    if let Err(error) = crate::quit::stop(app).await {
        eprintln!("Desktop updater cleanup: {}", error.message_string());
    }
    app.exit(0);
    Ok(true)
}

fn finish_install_state(
    app: &AppHandle, offer: &Arc<Offer>, error: Option<String>, prepared: Option<tempfile::NamedTempFile>,
) -> Result<(), String> {
    if prepared.is_none() {
        set_download_state(app, offer, Phase::Error, None, Some(error.unwrap_or_else(|| "Prepared update unavailable".into())), None)?;
    } else {
        let mut state = UpdateState::startup(false);
        state.phase = if error.is_some() { Phase::Error } else { Phase::Ready };
        state.version = Some(offer.version.clone());
        state.failed_operation = error.as_ref().map(|_| Operation::Install);
        state.message = error;
        publish_install_state(app, offer, state, prepared)?;
    }
    Ok(())
}

fn install_state(
    app: &AppHandle, offer: &Arc<Offer>, failure: Option<(desktop_update::Preparation, String)>,
    prepared: Option<tempfile::NamedTempFile>,
) -> Result<(), String> {
    let mut state = UpdateState::startup(false);
    state.version = Some(offer.version.clone());
    state.phase = Phase::Installing;
    if let Some((kind, message)) = failure {
        state.phase = Phase::Error;
        state.failed_operation = Some(Operation::Install);
        state.preparation_failure = Some(kind);
        state.message = Some(message);
    }
    publish_install_state(app, offer, state, prepared)
}

fn publish_install_state(
    app: &AppHandle, offer: &Arc<Offer>, state: UpdateState, prepared: Option<tempfile::NamedTempFile>,
) -> Result<(), String> {
    let selected = app.state::<StartupSettings>().selected_channel();
    let checker = app.state::<Checker>();
    let mut settled = checker.settled.lock().unwrap();
    if let Some(checked) = settled.as_mut().filter(|row| Some(row.snapshot) == selected
        && row.offer.as_ref().is_some_and(|item| Arc::ptr_eq(item, offer))) {
        let result = crate::update_journal::state(app, &state);
        checked.state = state;
        if let Some(prepared) = prepared { checked.prepared = Some(prepared); }
        drop(settled);
        publish(app);
        result?;
    }
    Ok(())
}

pub(super) fn confirmed_offer(app: &AppHandle) -> Option<Arc<Offer>> {
    let settings = app.state::<StartupSettings>();
    let snapshot = settings.selected_channel()?;
    app.state::<Checker>()
        .settled
        .lock()
        .unwrap()
        .as_ref()
        .filter(|checked| {
            checked.snapshot == snapshot
                && (checked.state.phase == Phase::Available
                    || checked.state.failed_operation == Some(Operation::Download))
        })
        .and_then(|checked| checked.offer.clone())
}

fn set_download_state(
    app: &AppHandle,
    offer: &Arc<Offer>,
    phase: Phase,
    percent: Option<f64>,
    failure: Option<String>,
    prepared: Option<tempfile::NamedTempFile>,
) -> Result<bool, String> {
    if crate::quit::approved(app) {
        return Ok(false);
    }
    let selected = app.state::<StartupSettings>().selected_channel();
    let checker = app.state::<Checker>();
    let mut settled = checker.settled.lock().unwrap();
    let Some(current) = settled.as_mut().filter(|checked| {
        Some(checked.snapshot) == selected
            && checked
                .offer
                .as_ref()
                .is_some_and(|candidate| Arc::ptr_eq(candidate, offer))
    }) else {
        return Ok(false);
    };
    let mut state = UpdateState::startup(false);
    state.phase = phase;
    state.version = Some(offer.version.clone());
    state.percent = percent;
    if let Some(error) = failure {
        state.failed_operation = Some(Operation::Download);
        state.message = Some(error);
    }
    crate::update_journal::state(app, &state)?;
    current.state = state;
    current.prepared = prepared;
    drop(settled);
    publish(app);
    Ok(true)
}

pub(super) async fn download(app: &AppHandle, offer: Arc<Offer>) -> Result<(), String> {
    let checker = app.state::<Checker>();
    let _transfer = checker.download.lock().await;
    let retired = checker.retired_since(checker.generation());
    if checker.switching()
        || confirmed_offer(app).is_none_or(|candidate| !Arc::ptr_eq(&offer, &candidate))
        || crate::quit::approved(app)
    {
        return Ok(());
    }
    crate::update_journal::action(
        app,
        ported_runtime::desktop_update_journal::Action::DownloadRequested,
    )?;
    if !set_download_state(app, &offer, Phase::Downloading, Some(0.0), None, None)? {
        return Ok(());
    }
    let directory = app
        .path()
        .app_cache_dir()
        .map(|path| path.join("verified-updates"))
        .map_err(|error| error.to_string());
    let response = match (offer.artifact.as_ref(), directory) {
        (Ok(artifact), Ok(directory)) => tokio::select! {
            // A switch retired this target: the dropped fetch removes its temporary file.
            _ = retired => return Ok(()),
            fetched = artifact
                .fetch(
                    &directory,
                    |percent| {
                        let phase = if percent.is_some() {
                            Phase::Downloading
                        } else {
                            Phase::Verifying
                        };
                        if set_download_state(app, &offer, phase, percent, None, None)? {
                            Ok(())
                        } else {
                            Err("Update download stopped".into())
                        }
                    },
                    || crate::quit::approved(app),
                ) => fetched,
        },
        (Err(error), _) => Err(error.clone()),
        (_, Err(error)) => Err(error),
    };
    match response {
        Ok(prepared) => {
            set_download_state(app, &offer, Phase::Ready, None, None, Some(prepared)).map(|_| ())
        }
        Err(error) => {
            set_download_state(app, &offer, Phase::Error, None, Some(error), None).map(|_| ())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_installs_each_hold_the_switch_gate_until_both_finish() {
        let checker = Checker::default();
        let first = checker.begin_install().unwrap();
        let second = checker.begin_install().unwrap();
        assert_eq!(checker.begin_switch(false), Err("apply"));
        drop(first);
        // The second install still owns admission: no choice may persist yet.
        assert_eq!(checker.begin_switch(false), Err("apply"));
        drop(second);
        assert_eq!(checker.begin_switch(false), Ok(()));
        // A pending choice refuses a new install at once, and only until it settles.
        assert!(checker.begin_install().is_err());
        checker.end_switch();
        assert!(checker.begin_install().is_ok());
        assert_eq!(checker.begin_switch(true), Err("apply"));
    }

    #[test]
    fn desktop_feed_urls_preserve_the_base_path_and_query() {
        let config =
            yaml("provider: generic\nurl: https://example.invalid/updates?ring=1").unwrap();

        assert_eq!(
            feed_url(&config, "stable", "windows").unwrap().as_str(),
            "https://example.invalid/updates/stable.yml?ring=1"
        );
        assert_eq!(
            feed_url(&config, "nightly", "macos").unwrap().as_str(),
            "https://example.invalid/updates/nightly-mac.yml?ring=1"
        );
        assert!(feed_url(&config, "custom", "windows").is_err());
        assert!(
            feed_url(
                &yaml("provider: generic\nurl: http://example.invalid").unwrap(),
                "stable",
                "windows"
            )
            .is_err()
        );
    }

    #[test]
    fn desktop_feed_shows_only_a_newer_release_with_file_metadata() {
        let releases = [
            ("version: 2.0.0\npath: app.exe", Some("2.0.0")),
            ("version: 1.2.3+build\npath: app.exe", None),
            ("version: 1.2.3-rc.1\npath: app.exe", None),
        ];
        for (metadata, expected) in releases {
            assert_eq!(
                candidate(metadata, "1.2.3", None, uuid::Uuid::nil())
                    .unwrap()
                    .as_deref(),
                expected
            );
        }
        assert!(candidate("version: 2.0.0", "1.2.3", None, uuid::Uuid::nil()).is_err());
        let gated = "version: 2.0.0\npath: app.exe\nstagingPercentage: 20\nminimumSystemVersion: 10.0.22000";
        let low_os = semver::Version::new(10, 0, 19045);
        let supported_os = semver::Version::new(10, 0, 22631);
        assert_eq!(
            candidate(gated, "1.2.3", Some(&low_os), uuid::Uuid::nil()).unwrap(),
            None
        );
        assert_eq!(
            candidate(
                gated,
                "1.2.3",
                Some(&supported_os),
                uuid::Uuid::from_u128(u128::MAX)
            )
            .unwrap(),
            None
        );
        assert_eq!(
            candidate(gated, "1.2.3", Some(&supported_os), uuid::Uuid::nil())
                .unwrap()
                .as_deref(),
            Some("2.0.0")
        );
    }
}
