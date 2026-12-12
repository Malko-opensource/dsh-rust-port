//! The shell has one backend controller. A ready attempt owns its profile,
//! native services, and any blocking I/O still running on behalf of a WebView.
use ported_runtime::{
    desktop_backend::{
        BackendFailure, BackendHost, BackendResult, BackendState, Controller, FailureCallback,
        HostFuture, Operation,
    },
    desktop_profile::{DesktopProfile, PreparedDesktopProfile},
    directory_picker,
    desktop_tasks::{AgentRoster, DesktopTasks, JobRoster, SessionActivities},
    launch_environment::HostEnvironment,
    live_agents::LiveAgents,
    local_jobs::{JobOwners, LocalJobs},
    schedule_activity::{ScheduleActivity, ScheduleDriver, ScheduleTargets},
    session_files::SessionReader,
    sqlite_sessions::LiveSqliteSessions,
    update_admission::{Admission, RequestLease},
    workspaces::{self, WorkspaceFile},
};
use std::{
    ops::Deref,
    path::PathBuf,
    sync::{Arc, Mutex, Weak},
};
use tauri::{AppHandle, Manager};

pub(crate) struct Paths {
    pub home: PathBuf,
    pub data: PathBuf,
    pub user_home: PathBuf,
    pub resources: PathBuf,
    pub migrate_legacy: bool,
}

pub(crate) struct Host {
    pub directory_picker: directory_picker::BackendKind,
    pub directory_picker_home: PathBuf,
    pub quit_inspection: Arc<DesktopTasks>,
    pub welcome: Result<Arc<ported_runtime::desktop_welcome::WelcomeHost>, String>,
    pub instance: Arc<()>,
    pub environment: HostEnvironment,
    pub theme_bootstrap: Option<serde_json::Value>,
    pub module_bootstrap: serde_json::Value,
    pub injections: Vec<ported_runtime::index_injections::IndexInjection>,
    /// The running `experimental-inspector` hub, held until the Host stops. Its Client
    /// bootstrap is served by `experimental_inspector_bootstrap`, not injected.
    pub inspector: Option<ported_runtime::experimental::inspector::InspectorHandle>,
    pub streams: Arc<ported_runtime::host_stream::HostStreams>,
    pub projection_registry:
        Result<Option<ported_runtime::projection_cache::ProjectionRegistry>, String>,
    pub workspace_file: Result<WorkspaceFile, String>,
    pub session_store: Result<std::sync::Arc<dyn SessionReader>, String>,
    pub live_sessions: Option<Arc<LiveSqliteSessions>>,
    pub live_agents: Result<Option<Arc<LiveAgents>>, String>,
    pub deepseek_api_key: Result<Option<Arc<ported_runtime::deepseek_messages::DeepSeekApiKeyProvider>>, String>,
    pub local_jobs: Result<Option<Arc<LocalJobs>>, String>,
    pub schedule_activity: Result<Option<Arc<ScheduleActivity>>, String>,
    pub schedule_driver: Option<ScheduleDriver>,
    pub session_title_max_bytes: Option<usize>,
    pub has_session_service: Result<bool, String>,
    pub workspace_sessions: Result<std::sync::Arc<dyn SessionReader>, String>,
    pub documents_policy: Result<ported_runtime::documents::DocumentsPolicy, String>,
    pub uploads: crate::native_upload::Uploads,
    pub attachments: Result<ported_runtime::attachment_store::LocalAttachments, String>,
    pub workspace_services: Result<(), String>,
    pub file_drag_host: Result<ported_runtime::drag_resource::DragHost, String>,
    pub document_files:
        Result<std::sync::Arc<ported_runtime::workspace_files::OfficeWorkspaceFiles>, String>,
    pub office_preview: Result<ported_runtime::office_preview::OfficePreview, String>,
}

impl Host {
    pub(crate) fn schedule_targets(&self) -> ScheduleTargets {
        ScheduleTargets::new(
            self.workspace_file.as_ref().ok().cloned(),
            self.workspace_sessions.clone(),
            self.live_agents.as_ref().ok().and_then(Option::as_ref).cloned(),
            self.session_store.is_ok(),
        ).with_session_writers(self.live_sessions.clone())
            .with_title_max_bytes(self.session_title_max_bytes)
    }
}

/// `experimental-inspector` Host face for the packaged desktop (host/plugin.ts `apply`).
/// The shell has no WebServer principal model, so `/inspector/devtools*` answers 503 and the
/// owner reaches the target through its loopback `devtools://` URL, as `--inspect` did.
struct DesktopInspector {
    config: serde_json::Value,
    assets: PathBuf,
}

impl ported_runtime::experimental::inspector::InspectorHost for DesktopInspector {
    fn config(&self) -> serde_json::Value {
        self.config.clone()
    }
    fn devtools_assets_dir(&self) -> Option<PathBuf> {
        Some(self.assets.clone()).filter(|dir| dir.is_dir())
    }
    fn admission(
        &self,
    ) -> Option<Arc<dyn ported_runtime::experimental::inspector::InspectorAdmission>> {
        None
    }
}

/// The workspace document's origin when the hub's loopback rule does not already admit it:
/// Windows serves the app from `http(s)://tauri.localhost`. Elsewhere the document is
/// `tauri://localhost` (hostname `localhost`, admitted; also not a canonical origin that
/// `clientOrigins` would accept) or a dev server on localhost, so nothing is added.
pub(crate) fn workspace_page_origin(app: &AppHandle) -> Option<String> {
    crate::shell_window::local_scheme(app).map(|scheme| format!("{scheme}://tauri.localhost"))
}

/// The profile row's configuration with the workspace document admitted as a Client origin
/// (`clientOrigins`, as a WebServer host listed its own page origin). A non-object row is
/// left as it is so the original schema rejects it.
fn desktop_inspector_config(config: serde_json::Value, page_origin: Option<&str>) -> serde_json::Value {
    let Some(origin) = page_origin else { return config };
    let mut config = match config {
        serde_json::Value::Null => serde_json::Value::Object(Default::default()),
        other => other,
    };
    if let Some(map) = config.as_object_mut() {
        let origins = map
            .entry("clientOrigins")
            .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        if let Some(list) = origins.as_array_mut() {
            if !list.iter().any(|item| item.as_str() == Some(origin)) {
                list.push(serde_json::Value::String(origin.to_owned()));
            }
        }
    }
    config
}

/// Start the inspector when the profile enables it. The Client asks for its bootstrap with
/// `experimental_inspector_bootstrap`, which settles only after this Host is ready (the
/// original registered its bootstrap route before starting the Worker). A startup failure
/// leaves the Host running without the inspector, as the original rejected only its own
/// fiber; the bootstrap then answers `null` (the route's 503).
fn mount_inspector(
    profile: &DesktopProfile,
    paths: &Paths,
    page_origin: Option<&str>,
) -> Option<ported_runtime::experimental::inspector::InspectorHandle> {
    let config = match profile.inspector_config() {
        Ok(config) => config?,
        Err(error) => {
            eprintln!("experimental-inspector: {error}");
            return None;
        }
    };
    let host = DesktopInspector {
        config: desktop_inspector_config(config, page_origin),
        assets: paths.resources.join("experimental-inspector").join("devtools"),
    };
    match ported_runtime::experimental::inspector::start_inspector(&host) {
        Ok(handle) => Some(handle),
        Err(error) => {
            eprintln!("experimental-inspector: {error}");
            None
        }
    }
}

fn mount(
    profile: DesktopProfile,
    paths: &Paths,
    page_origin: Option<&str>,
) -> Result<Host, BackendFailure> {
    let home = &paths.home;
    let module_bootstrap = profile.module_bootstrap().map_err(BackendFailure::error)?;
    let injections = profile
        .index_injections(&module_bootstrap)
        .map_err(BackendFailure::error)?;
    let inspector = mount_inspector(&profile, paths, page_origin);
    let (gateway, events) = profile
        .gateway_stream_services()
        .map_err(BackendFailure::error)?;
    let user_home = ported_runtime::wire::WireText(
        workspaces::path_units(&paths.user_home).map_err(BackendFailure::error)?,
    );
    let tool_result_limit = profile.tool_result_limit().map_err(BackendFailure::error)?;
    let workspace_file = profile.workspace_file(home);
    let session_store = profile.session_store(home);
    let live_sessions = session_store
        .as_ref()
        .ok()
        .map(|store| Arc::new(LiveSqliteSessions::new(store.clone()).with_tool_results(tool_result_limit)));
    let streams = Arc::new(ported_runtime::host_stream::HostStreams::new(user_home, gateway, events)
        .with_tool_results(tool_result_limit.and(live_sessions.clone())));
    let live_agents = profile.has_agent_service()
        .map(|enabled| enabled.then(|| Arc::new(LiveAgents::new(live_sessions.clone()))));
    let active_agents = live_agents.as_ref().ok().and_then(Option::as_ref);
    let local_jobs = profile.local_jobs_config().map(|config| {
        config.map(|config| {
            let owners = active_agents.cloned().map(|agents| agents as Arc<dyn JobOwners>);
            Arc::new(LocalJobs::new(owners, config))
        })
    });
    let schedule_activity = profile.schedule_activity(home).map(|activity| activity.map(Arc::new));
    let session_title_max_bytes = profile.session_title_max_bytes().unwrap_or_else(|error| {
        eprintln!("Session title configuration unavailable: {error}");
        None
    });
    let mut quit_inspection = DesktopTasks::new(
        active_agents.cloned().map(|agents| agents as Arc<dyn AgentRoster>),
        local_jobs.as_ref().ok().and_then(Option::as_ref).cloned().map(|jobs| jobs as Arc<dyn JobRoster>),
        !matches!(&schedule_activity, Ok(None)),
    );
    quit_inspection.activity = schedule_activity.as_ref().ok().and_then(Option::as_ref).cloned()
        .map(|source| source as Arc<dyn SessionActivities>);
    let quit_inspection = Arc::new(quit_inspection);
    let documents_policy = profile.documents_policy();
    let workspace_services = (|| {
        profile.workspace_services()?;
        documents_policy.as_ref().map_err(Clone::clone)?;
        let file = workspace_file.as_ref().map_err(Clone::clone)?;
        if paths.migrate_legacy {
            workspaces::migrate_port_workspace(&paths.data.join("workspace.sqlite3"), file)?;
        }
        let headers = session_store.as_ref().map_err(Clone::clone)?.headers()?;
        workspaces::initialize_from_history(file, &headers)
    })();
    let file_drag_host = profile.file_drag_host(home, &paths.user_home, session_store.clone());
    let document_files = file_drag_host
        .clone()
        .and_then(|host| profile.document_files(host, &paths.resources));
    let office_preview =
        profile.office_preview(home, &paths.resources, document_files.clone().ok());
    let theme_bootstrap = profile.theme_bootstrap().unwrap_or_else(|error| {
        eprintln!("desktop appearance: {error}");
        None
    });
    let welcome = profile.mount_welcome(home).map(Arc::new);
    let deepseek_api_key = profile.deepseek_api_key_provider(home, &paths.user_home, welcome.as_ref().ok().map(Arc::as_ref))
        .map(|provider| provider.map(Arc::new));
    Ok(Host {
        // The packaged desktop transport serves only its local Tauri WebView.
        directory_picker: directory_picker::sample(
            std::net::Ipv4Addr::LOCALHOST.into(),
            false,
            &profile.launch_environment.snapshot,
        ),
        directory_picker_home: paths.user_home.clone(),
        quit_inspection,
        welcome,
        theme_bootstrap,
        instance: Arc::new(()),
        module_bootstrap,
        injections,
        inspector,
        streams,
        projection_registry: profile.projection_registry(),
        uploads: crate::native_upload::Uploads::open(),
        attachments: profile.attachment_store(home, &paths.user_home),
        file_drag_host,
        document_files,
        office_preview,
        workspace_file: workspace_file.map(workspaces::WorkspaceFeed::observe),
        workspace_services,
        has_session_service: profile.has_session_service(),
        workspace_sessions: session_store.clone(),
        documents_policy,
        session_store: profile.session_controller().and(session_store),
        live_sessions,
        live_agents,
        deepseek_api_key,
        local_jobs,
        schedule_activity,
        schedule_driver: None,
        session_title_max_bytes,
        environment: profile.launch_environment,
    })
}

/// Cloning a request retains the same admission while its blocking task runs.
/// A cancelled frontend waiter cannot release an executing disk operation.
#[derive(Clone)]
pub(crate) struct HostUse {
    host: Arc<Host>,
    _call: Arc<RequestLease>,
    on_failure: FailureCallback,
}
impl Deref for HostUse {
    type Target = Host;
    fn deref(&self) -> &Host {
        &self.host
    }
}
impl HostUse {
    pub(crate) fn blocking<F, T>(&self, work: F) -> tauri::async_runtime::JoinHandle<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let lease = self.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let lease = lease; // Capture the entire admission, including its drop guard.
            // A request error is returned to its caller. An unwinding native
            // worker can have left Host state inconsistent, even if its caller left.
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
                Ok(value) => value,
                Err(panic) => {
                    let message = panic
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| panic.downcast_ref::<&str>().copied())
                        .unwrap_or("Desktop Host worker panicked");
                    (lease.on_failure)(BackendFailure::host_fatal(BackendFailure::error(message)));
                    std::panic::resume_unwind(panic)
                }
            }
        })
    }
}

struct NativeHost {
    shell: Weak<AppHandle>,
    paths: Arc<Paths>,
    profile: Mutex<Option<PreparedDesktopProfile>>,
    // Serialize a concurrent stop with native startup and its publication.
    lifecycle: tokio::sync::Mutex<bool>,
    services: Mutex<Option<Arc<Host>>>,
    admission: Arc<Admission>,
    on_failure: FailureCallback,
}

impl NativeHost {
    fn new(
        shell: Weak<AppHandle>,
        paths: Arc<Paths>,
        profile: PreparedDesktopProfile,
        on_failure: FailureCallback,
    ) -> Self {
        Self {
            shell,
            paths,
            profile: Mutex::new(Some(profile)),
            lifecycle: tokio::sync::Mutex::new(false),
            services: Mutex::default(),
            admission: Arc::new(Admission::default()),
            on_failure,
        }
    }
    async fn reset_renderer_requests(&self) -> BackendResult {
        let Some(app) = self.shell.upgrade() else {
            return Ok(());
        };
        tauri::async_runtime::spawn_blocking(move || {
            crate::reset_workspace_requests(app.as_ref());
            crate::file_drag::reset(app.as_ref());
        })
        .await
        .map_err(|error| BackendFailure::from_native(&error))
    }

    fn acquire(&self) -> Option<HostUse> {
        let services = self.services.lock().unwrap();
        let host = services.as_ref()?.clone();
        let call = self.admission.enter()?;
        Some(HostUse {
            host,
            _call: Arc::new(call),
            on_failure: self.on_failure.clone(),
        })
    }
}

impl BackendHost for NativeHost {
    fn start(self: Arc<Self>) -> HostFuture {
        Box::pin(async move {
            let stopped = self.lifecycle.lock().await;
            if *stopped {
                return Ok(());
            }
            let profile = self
                .profile
                .lock()
                .unwrap()
                .take()
                .ok_or_else(|| BackendFailure::boot_preparation_failure(
                    "dsh", BackendFailure::error("Missing prepared desktop profile"),
                ))?;
            let paths = self.paths.clone();
            let page_origin = self.shell.upgrade().and_then(|app| workspace_page_origin(&app));
            let mut host = tauri::async_runtime::spawn_blocking(move || {
                let version = crate::client_metadata::desktop_client_version().map_err(|message|
                    BackendFailure::boot_preparation_failure("dsh", BackendFailure::error(message)))?;
                let profile = profile.with_client_version(version).start_for_host()?;
                mount(profile, &paths, page_origin.as_deref())
                    .map_err(|cause| BackendFailure::boot_plugin_failure("dsh", cause))
            })
            .await
            .map_err(|error| BackendFailure::from_native(&error))?
            .map_err(BackendFailure::host_fatal)?;
            if let Ok(Some(activity)) = &host.schedule_activity {
                let streams = host.streams.clone();
                match ScheduleDriver::start(activity.clone(), host.schedule_targets(), move || {
                    if let Err(error) = streams.emit("schedule/changed", &[]) {
                        eprintln!("Schedule change notification failed: {error}");
                    }
                }) {
                    Ok(driver) => host.schedule_driver = Some(driver),
                    Err(error) => eprintln!("Schedule time source could not start: {error}"),
                }
            }
            *self.services.lock().unwrap() = Some(Arc::new(host));
            Ok(())
        })
    }
    fn stop(self: Arc<Self>) -> HostFuture {
        Box::pin(async move {
            let mut stopped = self.lifecycle.lock().await;
            *stopped = true;
            self.admission.stop();
            self.profile.lock().unwrap().take();
            let host = self.services.lock().unwrap().take();
            let Some(host) = host else { return Ok(()) };
            host.quit_inspection.dispose();
            // Stop capture and the hub first; `close` waits up to `stopTimeoutMs`.
            if host.inspector.is_some() {
                let owner = host.clone();
                let stopped = tauri::async_runtime::spawn_blocking(move || {
                    owner.inspector.as_ref().map(|inspector| inspector.close())
                })
                .await;
                if let Ok(Some(Err(error))) = stopped {
                    eprintln!("experimental-inspector: disposal failed: {error}");
                }
            }
            if let Some(driver) = &host.schedule_driver {
                driver.dispose().await;
            }
            host.streams.retire();
            host.uploads.close();
            let cleanup = self.reset_renderer_requests().await;
            if let Ok(WorkspaceFile::Observed(feed)) = &host.workspace_file {
                feed.reset();
            }
            if let Ok(preview) = &host.office_preview {
                preview.dispose().await;
            }
            self.admission.drain().await;
            if let Ok(Some(provider)) = &host.deepseek_api_key {
                provider.close_default_model_updates().await;
            }
            let agent_cleanup = match &host.live_agents {
                Ok(Some(agents)) => agents.close().await.map_err(BackendFailure::error),
                _ => Ok(()),
            };
            if let Ok(Some(jobs)) = &host.local_jobs {
                jobs.dispose().await;
            }
            let schedule_cleanup = match &host.schedule_activity {
                Ok(Some(schedule)) => schedule.close().map_err(BackendFailure::error),
                _ => Ok(()),
            };
            let session_cleanup = match &host.live_sessions {
                Some(sessions) => sessions.close().await.map_err(BackendFailure::error),
                None => Ok(()),
            };
            // Already admitted subscriptions can have raced the first reset.
            if let Ok(WorkspaceFile::Observed(feed)) = &host.workspace_file {
                feed.reset();
            }
            let final_cleanup = self.reset_renderer_requests().await;
            cleanup.and(agent_cleanup).and(schedule_cleanup).and(session_cleanup).and(final_cleanup)
        })
    }
}

pub(crate) struct Backend {
    controller: Controller<NativeHost>,
    paths: Arc<Paths>,
    prepared: Arc<Mutex<Option<PreparedDesktopProfile>>>,
    // Hold the application through final teardown, then release its managed-state back-reference.
    shell: Mutex<Option<Arc<AppHandle>>>,
}

impl Backend {
    pub(crate) fn inspect_update_tasks(&self) -> Result<(Arc<()>, bool), String> {
        let host = self.controller.host().and_then(|backend| backend.acquire())
            .ok_or("Desktop Host is unavailable")?;
        Ok((host.instance.clone(), host.quit_inspection.active_for_update()?))
    }

    pub(crate) async fn lock_update(
        &self, expected: &Arc<()>,
    ) -> Result<(ported_runtime::update_admission::UpdateLease, bool), String> {
        let owner = self.controller.host().ok_or("Desktop Host is unavailable")?;
        let host = owner.services.lock().unwrap().as_ref().cloned()
            .filter(|host| Arc::ptr_eq(&host.instance, expected))
            .ok_or("Desktop Host changed")?;
        let lock = owner.admission.begin_update()?;
        lock.drain().await?;
        let active = host.quit_inspection.active_for_update()?;
        Ok((lock, active))
    }

    pub(crate) async fn stop_for_update(&self) -> BackendResult {
        self.controller.stop().await
    }

    pub(crate) fn new(app: &AppHandle, paths: Paths) -> Self {
        let paths = Arc::new(paths);
        let shell = Arc::new(app.clone());
        let notify = Arc::downgrade(&shell);
        let owner = Arc::downgrade(&shell);
        let prepared = Arc::new(Mutex::new(None));
        let selection = prepared.clone();
        let locations = paths.clone();
        let controller = Controller::new(
            tauri::async_runtime::handle().inner().clone(),
            move |on_failure| {
                let profile =
                    selection.lock().unwrap().take().ok_or_else(|| {
                        BackendFailure::error("Missing desktop profile selection")
                    })?;
                Ok(Arc::new(NativeHost::new(
                    owner.clone(),
                    locations.clone(),
                    profile,
                    on_failure,
                )))
            },
            move |state| {
                let Some(app) = notify.upgrade() else { return };
                if matches!(&state, BackendState::Starting) {
                    crate::renderer_startup::starting(&app);
                }
                match state {
                    BackendState::Error { message, failure } => {
                        let message = String::from_utf16_lossy(&message.0);
                        crate::renderer_startup::failed(&app, &message);
                        #[cfg(windows)]
                        crate::startup_recovery::report_diagnostic(
                            &app,
                            ported_runtime::desktop_recovery::CrashSource::Host,
                            message,
                            String::from_utf16_lossy(&failure.inspect_for_report().0),
                            failure
                                .host_diagnostic()
                                .map(|text| String::from_utf16_lossy(&text.0)),
                        );
                        #[cfg(not(windows))]
                        {
                            let _ = failure;
                            eprintln!("Desktop Host failed: {message}");
                            app.exit(1);
                        }
                    }
                    #[cfg(windows)]
                    state => crate::startup_recovery::backend_ready(
                        &app,
                        matches!(state, BackendState::Ready),
                    ),
                    #[cfg(not(windows))]
                    _ => (),
                }
            },
        );
        Self {
            controller,
            paths,
            prepared,
            shell: Mutex::new(Some(shell)),
        }
    }

    pub(crate) fn profile_directory(&self) -> PathBuf {
        ported_runtime::desktop_ownership::DesktopPaths::from_home(&self.paths.home).profile
    }

    pub(crate) fn start(&self) -> Operation {
        let paths = self.paths.clone();
        let selection = self.prepared.clone();
        self.controller.start(move || async move {
            let prepared = tauri::async_runtime::spawn_blocking(move || {
                PreparedDesktopProfile::prepare(&paths.home)
            })
            .await
            .map_err(|error| BackendFailure::from_native(&error))?
            .map_err(BackendFailure::error)?;
            *selection.lock().unwrap() = Some(prepared);
            Ok(())
        })
    }

    pub(crate) async fn close(&self) -> BackendResult {
        let result = self.controller.close().await;
        self.prepared.lock().unwrap().take();
        self.shell.lock().unwrap().take();
        result
    }
}

pub(crate) fn access(owner: &impl Manager<tauri::Wry>) -> Result<HostUse, String> {
    let backend = owner
        .try_state::<Backend>()
        .ok_or("Desktop Host is unavailable")?;
    backend
        .controller
        .host()
        .and_then(|host| host.acquire())
        .ok_or_else(|| "Desktop Host is unavailable".into())
}

pub(crate) async fn close(app: &AppHandle) -> BackendResult {
    if let Some(backend) = app.try_state::<Backend>() {
        backend.close().await
    } else {
        Ok(())
    }
}

#[cfg(test)]
#[path = "backend_lifecycle_tests.rs"]
mod tests;
