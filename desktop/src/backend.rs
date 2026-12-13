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
use crate::host_thread::{HostJobError, HostOnly, HostThread};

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
    pub quit_inspection: HostOnly<Arc<DesktopTasks>>,
    pub welcome: Result<Arc<ported_runtime::desktop_welcome::WelcomeHost>, String>,
    pub instance: Arc<()>,
    pub environment: HostEnvironment,
    pub theme_bootstrap: Option<serde_json::Value>,
    pub module_bootstrap: serde_json::Value,
    pub injections: Vec<ported_runtime::index_injections::IndexInjection>,
    pub streams: HostOnly<Arc<ported_runtime::host_stream::HostStreams>>,
    pub projection_registry:
        HostOnly<Result<Option<ported_runtime::projection_cache::ProjectionRegistry>, String>>,
    pub workspace_file: HostOnly<Result<WorkspaceFile, String>>,
    pub session_store: HostOnly<Result<std::sync::Arc<dyn SessionReader>, String>>,
    pub live_sessions: HostOnly<Option<Arc<LiveSqliteSessions>>>,
    pub live_agents: HostOnly<Result<Option<Arc<LiveAgents>>, String>>,
    pub deepseek_api_key: HostOnly<Result<Option<Arc<ported_runtime::deepseek_messages::DeepSeekApiKeyProvider>>, String>>,
    pub local_jobs: HostOnly<Result<Option<Arc<LocalJobs>>, String>>,
    pub schedule_activity: HostOnly<Result<Option<Arc<ScheduleActivity>>, String>>,
    pub schedule_driver: HostOnly<Option<ScheduleDriver>>,
    pub session_title_max_bytes: Option<usize>,
    /// Session list, history, follow, control and command endpoints; `None`
    /// when the profile mounts no Session controller, so none is exported.
    pub session_host: HostOnly<Option<ported_runtime::plugins::session_host::SessionHost>>,
    /// Session lifecycle and event signals; closed when the Host stops.
    pub session_signals: Arc<ported_runtime::session_events::SessionSignals>,
    /// The `api-session/*` forwarder; awaited on stop so facts published
    /// before the unload are emitted before the streams retire.
    pub session_events_task: std::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    pub has_session_service: Result<bool, String>,
    pub workspace_sessions: HostOnly<Result<std::sync::Arc<dyn SessionReader>, String>>,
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
            (*self.workspace_sessions).clone(),
            self.live_agents.as_ref().ok().and_then(Option::as_ref).cloned(),
            self.session_store.is_ok(),
        ).with_session_writers((*self.live_sessions).clone())
            .with_title_max_bytes(self.session_title_max_bytes)
    }
}

/// The Session host over this mount's stores; built only when the profile
/// mounts the Session controller and its store opened.
fn session_host(
    store: Arc<dyn SessionReader>,
    live: Option<Arc<LiveSqliteSessions>>,
    agents: Option<Arc<LiveAgents>>,
    projections: Option<ported_runtime::projection_cache::ProjectionRegistry>,
    signals: Arc<ported_runtime::session_events::SessionSignals>,
    title_max_bytes: Option<usize>,
    attachments: Option<ported_runtime::attachment_store::LocalAttachments>,
    search: Option<Arc<dyn ported_runtime::plugins::session_host::search::SessionSearchProvider>>,
    thread: Arc<HostThread>,
) -> ported_runtime::plugins::session_host::SessionHost {
    use ported_runtime::plugins::session_host::SessionHost;
    let mut host = SessionHost::new(store.clone());
    host.live = live;
    host.projections = projections;
    host.signals = Some(signals);
    host.title_max_bytes = title_max_bytes;
    host.attachments = attachments;
    host.search = search;
    if let Some(agents) = &agents {
        // `follow({activate: true})` resumes the observed cold Session in the
        // background (the original's `promote(observation)`): it uses the
        // header the follow observed, never a second lookup, and a failed
        // resume is `api-session/error`.
        // The resume touches the Agent registry and the live writers, so it
        // runs as a local task on the host thread, like every Host request.
        let (agents, signals) = (agents.clone(), host.signals.clone());
        host.activator = Some(Arc::new(move |header: &ported_runtime::session_files::Header| {
            let (agents, signals, header) = (agents.clone(), signals.clone(), header.clone());
            let posted = thread.post(move || {
                tokio::task::spawn_local(async move {
                    if let Err(error) = agents.activate_owner_session(&header).await {
                        let failure = ported_runtime::plugins::session_host::commands::activation_failure(&header.id, &error);
                        if let Some(signals) = &signals {
                            signals.publish(ported_runtime::session_events::SessionSignal::Error {
                                id: header.id.clone(),
                                message: String::from_utf16_lossy(&failure.message.0),
                            });
                        }
                    }
                });
            });
            if let Err(error) = posted {
                eprintln!("Session activation could not start: {error}");
            }
        }));
    }
    host.agents = agents;
    host
}

/// `sessionQuery.searchSessions`: the SQLite search engine when the profile mounts
/// it. A config or open failure leaves search unmounted, as a failed plugin would.
fn session_search(
    profile: &DesktopProfile,
    home: &std::path::Path,
    store: Arc<dyn SessionReader>,
    live: Option<Arc<LiveSqliteSessions>>,
) -> Option<Arc<dyn ported_runtime::plugins::session_host::search::SessionSearchProvider>> {
    use ported_runtime::plugins::session_host::session_query::{Config, SqliteSearch};
    let config = match profile.session_search_config(home) {
        Ok(config) => config?,
        Err(error) => {
            eprintln!("Session search is unavailable: {error}");
            return None;
        }
    };
    match Config::resolve(&config).and_then(|config| SqliteSearch::new(config, store, live)) {
        Ok(engine) => Some(Arc::new(engine)),
        Err(error) => {
            eprintln!("Session search is unavailable: {}", error.message);
            None
        }
    }
}

fn mount(profile: DesktopProfile, paths: &Paths, thread: Arc<HostThread>) -> Result<Host, BackendFailure> {
    let home = &paths.home;
    let module_bootstrap = profile.module_bootstrap().map_err(BackendFailure::error)?;
    let injections = profile
        .index_injections(&module_bootstrap)
        .map_err(BackendFailure::error)?;
    let (gateway, events) = profile
        .gateway_stream_services()
        .map_err(BackendFailure::error)?;
    let user_home = ported_runtime::wire::WireText(
        workspaces::path_units(&paths.user_home).map_err(BackendFailure::error)?,
    );
    let tool_result_limit = profile.tool_result_limit().map_err(BackendFailure::error)?;
    let workspace_file = profile.workspace_file(home);
    let session_store = profile.session_store(home);
    let session_signals = Arc::new(ported_runtime::session_events::SessionSignals::default());
    let live_sessions = session_store
        .as_ref()
        .ok()
        .map(|store| Arc::new(LiveSqliteSessions::new(store.clone())
            .with_tool_results(tool_result_limit)
            .with_signals(Some(session_signals.clone()))));
    let live_agents = profile.has_agent_service()
        .map(|enabled| enabled.then(|| Arc::new(LiveAgents::new(live_sessions.clone()))));
    let active_agents = live_agents.as_ref().ok().and_then(Option::as_ref);
    let projection_registry = profile.projection_registry();
    let session_title_max_bytes = profile.session_title_max_bytes().unwrap_or_else(|error| {
        eprintln!("Session title configuration unavailable: {error}");
        None
    });
    let attachments = profile.attachment_store(home, &paths.user_home);
    // The whole Session controller capability is exported only when the
    // profile mounts it: no routes, unary methods or remote events otherwise.
    let session_host = match profile.session_controller().and(session_store.clone()) {
        Ok(store) => Some(session_host(
            store.clone(),
            live_sessions.clone(),
            active_agents.cloned(),
            projection_registry.as_ref().ok().cloned().flatten(),
            session_signals.clone(),
            session_title_max_bytes,
            attachments.as_ref().ok().cloned(),
            session_search(&profile, home, store, live_sessions.clone()),
            thread,
        )),
        Err(error) => {
            eprintln!("Session controller is unavailable: {error}");
            None
        }
    };
    let streams = {
        use ported_runtime::plugins::session_host::routes;
        let mut streams = ported_runtime::host_stream::HostStreams::new(user_home, gateway, events)
            .with_tool_results(tool_result_limit.and(live_sessions.clone()));
        if let Some(session_host) = &session_host {
            streams = streams
                .with_route(routes::FOLLOW, routes::follow_route(session_host.clone()))
                .with_route(routes::CONTROL, routes::control_route(session_host.clone()))
                .with_route(routes::OBSERVE_PROJECTIONS, routes::observe_projections_route(session_host.clone()))
                .with_route(routes::REMOTE_ACCESS_FOLLOW, routes::remote_access_route(Some(session_signals.clone())));
        }
        Arc::new(streams)
    };
    let local_jobs = profile.local_jobs_config().map(|config| {
        config.map(|config| {
            let owners = active_agents.cloned().map(|agents| agents as Arc<dyn JobOwners>);
            Arc::new(LocalJobs::new(owners, config))
        })
    });
    let schedule_activity = profile.schedule_activity(home).map(|activity| activity.map(Arc::new));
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
        quit_inspection: HostOnly::new("Host.quit_inspection", quit_inspection),
        welcome,
        theme_bootstrap,
        instance: Arc::new(()),
        module_bootstrap,
        injections,
        streams: HostOnly::new("Host.streams", streams),
        projection_registry: HostOnly::new("Host.projection_registry", projection_registry),
        uploads: crate::native_upload::Uploads::open(),
        attachments,
        file_drag_host,
        document_files,
        office_preview,
        workspace_file: HostOnly::new("Host.workspace_file", workspace_file.map(workspaces::WorkspaceFeed::observe)),
        workspace_services,
        has_session_service: profile.has_session_service(),
        workspace_sessions: HostOnly::new("Host.workspace_sessions", session_store.clone()),
        documents_policy,
        session_store: HostOnly::new("Host.session_store", profile.session_controller().and(session_store)),
        live_sessions: HostOnly::new("Host.live_sessions", live_sessions),
        live_agents: HostOnly::new("Host.live_agents", live_agents),
        deepseek_api_key: HostOnly::new("Host.deepseek_api_key", deepseek_api_key),
        local_jobs: HostOnly::new("Host.local_jobs", local_jobs),
        schedule_activity: HostOnly::new("Host.schedule_activity", schedule_activity),
        schedule_driver: HostOnly::new("Host.schedule_driver", None),
        session_title_max_bytes,
        session_host: HostOnly::new("Host.session_host", session_host),
        session_signals,
        session_events_task: std::sync::Mutex::new(None),
        environment: profile.launch_environment,
    })
}

/// Start the schedule time source on the host thread. Its notifications come
/// from the driver's own thread, so they are posted back to the host thread.
/// Start the `api-session/*` forwarder on the host thread (its emits touch
/// the Host's streams); teardown awaits it so facts published before the
/// unload are emitted before the streams retire.
fn start_session_events(host: &Host) {
    let Some(session_host) = host.session_host.as_ref() else { return };
    let streams = (*host.streams).clone();
    let emit: ported_runtime::plugins::session_host::events::Emit =
        Arc::new(move |event, args| streams.emit(event, args));
    if let Some(task) = session_host.remote_event_task(emit) {
        *host.session_events_task.lock().unwrap() = Some(tokio::task::spawn_local(task));
    }
}

fn start_schedule_driver(host: &mut Host, thread: Arc<HostThread>) {
    let Ok(Some(activity)) = &*host.schedule_activity else { return };
    let streams = host.streams.clone();
    let notify = move || {
        if let Err(error) = streams.emit("schedule/changed", &[]) {
            eprintln!("Schedule change notification failed: {error}");
        }
    };
    let driver = ScheduleDriver::start(activity.clone(), host.schedule_targets(), move || {
        if crate::host_thread::policy::is_host_thread() {
            notify();
        } else if let Err(error) = thread.post({
            let notify = notify.clone();
            move || notify()
        }) {
            eprintln!("Schedule change notification failed: {error}");
        }
    });
    match driver {
        Ok(driver) => *host.schedule_driver.get_mut() = Some(driver),
        Err(error) => eprintln!("Schedule time source could not start: {error}"),
    }
}

/// Cloning a request retains the same admission while its blocking task runs.
/// A cancelled frontend waiter cannot release an executing disk operation.
#[derive(Clone)]
pub(crate) struct HostUse {
    host: Arc<Host>,
    _call: Arc<RequestLease>,
    on_failure: FailureCallback,
    thread: Arc<HostThread>,
}
impl Deref for HostUse {
    type Target = Host;
    fn deref(&self) -> &Host {
        &self.host
    }
}
impl HostUse {
    /// Run `work` on the host thread, in arrival order with every other Host
    /// request, keeping this admission until it returns. Like
    /// [`HostUse::blocking`], an uncaught panic revokes the ready attempt and
    /// fails the request.
    pub(crate) fn run<F, T>(&self, work: F) -> impl std::future::Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce(&HostUse) -> T + Send + 'static,
        T: Send + 'static,
    {
        let lease = self.clone();
        self.thread.run(move || {
            let lease = lease; // Capture the entire admission, including its drop guard.
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&lease))) {
                Ok(value) => value,
                Err(panic) => {
                    let message = crate::host_thread::panic_message(panic.as_ref());
                    (lease.on_failure)(BackendFailure::host_fatal(BackendFailure::error(message)));
                    std::panic::resume_unwind(panic)
                }
            }
        })
    }

    /// Run an async Host request as a local task on the host thread. The task
    /// keeps this admission until it finishes, even if the caller stops
    /// awaiting (as the `tauri::async_runtime::spawn` it replaces did).
    pub(crate) fn spawn<F, Fut, T>(&self, work: F) -> impl std::future::Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce(HostUse) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = T> + 'static,
        T: Send + 'static,
    {
        let lease = self.clone();
        self.thread.spawn(move || work(lease))
    }

    /// Queue `work` on the host thread without waiting for it.
    pub(crate) fn post(&self, work: impl FnOnce(&HostUse) + Send + 'static) {
        let lease = self.clone();
        let _ = self.thread.post(move || work(&lease));
    }

    /// Give up the admission but keep this Host generation, for a caller that
    /// must not hold shutdown back (an idle stream pull, a quit dialog).
    pub(crate) fn detach(self) -> HostRef {
        HostRef {
            host: self.host.clone(),
            thread: self.thread.clone(),
        }
    }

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

/// Run `work` on the UI thread through `post` (`run_on_main_thread`) and
/// return its result. The caller's Host admission is released first: at
/// `RunEvent::Exit` the UI thread waits for teardown, and teardown drains
/// every admission, so an admission held across this round trip would never be
/// released. `work` re-admits itself on the UI thread when it needs the Host.
pub(crate) async fn ui_round_trip<T: Send + 'static>(
    admission: Option<HostUse>,
    post: impl FnOnce(Box<dyn FnOnce() + Send>) -> Result<(), String>,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    drop(admission);
    let (answer, reply) = tokio::sync::oneshot::channel();
    post(Box::new(move || {
        let _ = answer.send(work());
    }))?;
    reply.await.map_err(|error| error.to_string())?
}

/// A published Host generation without an admission.
#[derive(Clone)]
pub(crate) struct HostRef {
    host: Arc<Host>,
    thread: Arc<HostThread>,
}

impl HostRef {
    /// Run an async job against this Host generation on the host thread.
    pub(crate) fn spawn<F, Fut, T>(&self, work: F) -> impl std::future::Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce(Arc<Host>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = T> + 'static,
        T: Send + 'static,
    {
        let host = self.host.clone();
        self.thread.spawn(move || work(host))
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
    // Mounts, serves and disposes the Host (one per application).
    thread: Arc<HostThread>,
    // Teardown steps and whether each ran on the host thread (tests only).
    #[cfg(test)]
    trace: Mutex<Vec<(&'static str, bool)>>,
}

impl NativeHost {
    fn new(
        shell: Weak<AppHandle>,
        paths: Arc<Paths>,
        profile: PreparedDesktopProfile,
        on_failure: FailureCallback,
        thread: Arc<HostThread>,
    ) -> Self {
        Self {
            thread,
            #[cfg(test)]
            trace: Mutex::default(),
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
            thread: self.thread.clone(),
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
            let thread = self.thread.clone();
            // The Host is built, and its schedule driver started, on the host thread.
            let host = self.thread.run(move || {
                let version = crate::client_metadata::desktop_client_version().map_err(|message|
                    BackendFailure::boot_preparation_failure("dsh", BackendFailure::error(message)))?;
                let profile = profile.with_client_version(version).start_for_host()?;
                let mut host = mount(profile, &paths, thread.clone())
                    .map_err(|cause| BackendFailure::boot_plugin_failure("dsh", cause))?;
                start_schedule_driver(&mut host, thread);
                start_session_events(&host);
                Ok::<_, BackendFailure>(host)
            })
            .await
            .map_err(|error| BackendFailure::from_native(&error))?
            .map_err(BackendFailure::host_fatal)?;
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
            // Teardown runs on the host thread; this caller waits for its
            // acknowledgement.
            let owner = self.clone();
            self.thread
                .spawn(move || owner.teardown(host))
                .await
                .map_err(|error| BackendFailure::from_native(&error))?
        })
    }
}

impl NativeHost {
    fn step(&self, _name: &'static str) {
        #[cfg(test)]
        self.trace
            .lock()
            .unwrap()
            .push((_name, crate::host_thread::policy::is_host_thread()));
    }

    /// The original desktop-host's shutdown, in its order: agents close
    /// before local jobs and the schedule, and session persistence closes
    /// last. Runs on the host thread.
    async fn teardown(self: Arc<Self>, host: Arc<Host>) -> BackendResult {
        self.step("quit_inspection.dispose");
        host.quit_inspection.dispose();
        self.step("schedule_driver.dispose");
        if let Some(driver) = &*host.schedule_driver {
            driver.dispose().await;
        }
        // Ends follow, control and remote-access streams and the event forwarder.
        self.step("session_signals.close");
        host.session_signals.close();
        // Drain: the forwarder emits every signal queued before the close
        // (the hub delivers them, then ends), then the streams retire.
        let forwarder = host.session_events_task.lock().unwrap().take();
        if let Some(forwarder) = forwarder {
            let _ = forwarder.await;
        }
        self.step("streams.retire");
        host.streams.retire();
        self.step("uploads.close");
        host.uploads.close();
        self.step("renderer.reset");
        let cleanup = self.reset_renderer_requests().await;
        if let Ok(WorkspaceFile::Observed(feed)) = &*host.workspace_file {
            feed.reset();
        }
        self.step("office_preview.dispose");
        if let Ok(preview) = &host.office_preview {
            preview.dispose().await;
        }
        self.step("admission.drain");
        self.admission.drain().await;
        self.step("model_updates.close");
        if let Ok(Some(provider)) = &*host.deepseek_api_key {
            provider.close_default_model_updates().await;
        }
        self.step("agents.close");
        let agent_cleanup = match &*host.live_agents {
            Ok(Some(agents)) => agents.close().await.map_err(BackendFailure::error),
            _ => Ok(()),
        };
        self.step("local_jobs.dispose");
        if let Ok(Some(jobs)) = &*host.local_jobs {
            jobs.dispose().await;
        }
        self.step("schedule.close");
        let schedule_cleanup = match &*host.schedule_activity {
            Ok(Some(schedule)) => schedule.close().map_err(BackendFailure::error),
            _ => Ok(()),
        };
        self.step("sessions.close");
        let session_cleanup = match &*host.live_sessions {
            Some(sessions) => sessions.close().await.map_err(BackendFailure::error),
            None => Ok(()),
        };
        // Already admitted subscriptions can have raced the first reset.
        if let Ok(WorkspaceFile::Observed(feed)) = &*host.workspace_file {
            feed.reset();
        }
        self.step("renderer.reset");
        let final_cleanup = self.reset_renderer_requests().await;
        cleanup.and(agent_cleanup).and(schedule_cleanup).and(session_cleanup).and(final_cleanup)
    }
}

pub(crate) struct Backend {
    controller: Controller<NativeHost>,
    paths: Arc<Paths>,
    prepared: Arc<Mutex<Option<PreparedDesktopProfile>>>,
    // Hold the application through final teardown, then release its managed-state back-reference.
    shell: Mutex<Option<Arc<AppHandle>>>,
    // The one host thread every Host attempt of this application runs on.
    thread: Arc<HostThread>,
}

impl Backend {
    pub(crate) async fn inspect_update_tasks(&self) -> Result<(Arc<()>, bool), String> {
        let host = self.controller.host().and_then(|backend| backend.acquire())
            .ok_or("Desktop Host is unavailable")?;
        let instance = host.instance.clone();
        let active = host.run(|host| host.quit_inspection.active_for_update())
            .await
            .map_err(|error| error.to_string())??;
        Ok((instance, active))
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
        let active = owner.thread.run(move || host.quit_inspection.active_for_update())
            .await
            .map_err(|error| error.to_string())??;
        Ok((lock, active))
    }

    pub(crate) async fn stop_for_update(&self) -> BackendResult {
        self.controller.stop().await
    }

    pub(crate) fn new(app: &AppHandle, paths: Paths) -> Self {
        let thread = HostThread::start("dsh-host")
            .unwrap_or_else(|error| crate::main_failure::abort(&error));
        let paths = Arc::new(paths);
        let attempt_thread = thread.clone();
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
                    attempt_thread.clone(),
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
            thread,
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
        // The Host is disposed; the host thread exits once it has run every
        // request sent before, and this waits for that acknowledgement.
        self.thread.shutdown().await;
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
