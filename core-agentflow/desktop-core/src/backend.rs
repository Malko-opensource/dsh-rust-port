//! The shell has one backend controller. A ready attempt owns its profile,
//! native services, and any blocking I/O still running on behalf of a view.
//!
//! Toolkit-free: the window shell (Tauri in desktop/, or GPUI) implements
//! [`BackendShell`] and hands the [`Backend`] a tokio runtime handle; nothing
//! here names a window, a WebView or an application handle.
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
use crate::host_thread::{HostJobError, HostOnly, HostThread};

pub struct Paths {
    pub home: PathBuf,
    pub data: PathBuf,
    pub user_home: PathBuf,
    pub resources: PathBuf,
    pub migrate_legacy: bool,
}

pub struct Host {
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
    /// The plugin-host root (desktop profile on the spine); `Err` names why
    /// it did not mount (owner Sessions then stay on `LiveAgents`).
    pub plugin_root: HostOnly<Result<Arc<ported_runtime::desktop_root::DesktopRoot>, String>>,
    /// Wakes the spine Agent of a Session a schedule reminder was written to.
    pub schedule_wake: Option<Arc<dyn Fn(&ported_runtime::wire::WireText) + Send + Sync>>,
    /// Whether the spine Agent of a Session is running (schedule busy check).
    pub schedule_running: Option<Arc<dyn Fn(&ported_runtime::wire::WireText) -> bool + Send + Sync>>,
    /// Owner Session commands over the root's Agents.
    pub spine_sessions: HostOnly<Option<Arc<ported_runtime::desktop_sessions::DesktopSessions>>>,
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
    pub fn schedule_targets(&self) -> ScheduleTargets {
        ScheduleTargets::new(
            self.workspace_file.as_ref().ok().cloned(),
            (*self.workspace_sessions).clone(),
            self.live_agents.as_ref().ok().and_then(Option::as_ref).cloned(),
            self.session_store.is_ok(),
        ).with_session_writers((*self.live_sessions).clone())
            .with_title_max_bytes(self.session_title_max_bytes)
            .with_wake(self.schedule_wake.clone())
            .with_running(self.schedule_running.clone())
    }
}

/// The Session host over this mount's stores; built only when the profile
/// mounts the Session controller and its store opened.
fn session_host(
    store: Arc<dyn SessionReader>,
    live: Option<Arc<LiveSqliteSessions>>,
    agents: Option<Arc<dyn ported_runtime::plugins::session_host::SessionAgents>>,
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
                    if let Err(error) = agents.resume(&header).await {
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

/// Why owner Sessions do not run on the plugin root.
enum RootFailure {
    /// The root did not mount (e.g. a segmented SQLite Session store).
    Refused(String),
    /// It mounted, but a row failed: kept only for teardown to unload.
    Partial(Arc<ported_runtime::desktop_root::DesktopRoot>, String),
}

/// Mount the desktop profile on the plugin-host root (host thread): the
/// Host's JSONL store and its live writers are the root's
/// `sessionPersistence`. A profile that stores Sessions in the segmented
/// SQLite store is refused by the root (no plugin-host port).
fn mount_root(
    profile: &DesktopProfile,
    home: &std::path::Path,
    thread: &Arc<HostThread>,
    jsonl_store: &Result<Option<Arc<ported_runtime::session_files::SessionStore>>, String>,
    live: Option<&Arc<LiveSqliteSessions>>,
) -> Result<Arc<ported_runtime::desktop_root::DesktopRoot>, RootFailure> {
    use ported_runtime::desktop_root::{compose_rows, DesktopRoot, DesktopRootParts, RootProfile};
    use ported_runtime::plugins::session_persistence_jsonl::SessionPersistence;
    let persistence = match (jsonl_store.as_ref().map_err(|error| RootFailure::Refused(error.clone()))?, live) {
        (Some(store), Some(live)) => Some(Arc::new(SessionPersistence::new(store.clone(), live.clone()))),
        _ => None,
    };
    let snapshot = &profile.launch_environment.snapshot;
    let parts = DesktopRootParts {
        home: home.to_path_buf(),
        profile: RootProfile::of(profile, home).map_err(RootFailure::Refused)?,
        env: profile.launch_environment.process_env(),
        launch_environment: snapshot.clone(),
        telemetry_disabled_env: snapshot.get("DSH_TELEMETRY_DISABLED").map(|entry| entry.value.to_owned()),
        mailbox: thread.mailbox(),
        persistence,
        compose: Some(compose_rows()),
    };
    let root = Arc::new(DesktopRoot::mount(parts).map_err(RootFailure::Refused)?);
    let errors = &root.report().errors;
    if !errors.is_empty() {
        // A row failed to start: owner Sessions must not run on a partial
        // composition. The root stays for teardown to unload.
        let message = format!("{} row(s) failed to start: {}", errors.len(), errors.join("; "));
        return Err(RootFailure::Partial(root.clone(), message));
    }
    Ok(root)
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
    // One concrete JSONL store when the profile stores JSONL: the plugin
    // root's `sessionPersistence` shares it (and its live writers).
    let jsonl_store = profile.jsonl_session_store(home);
    let session_store = match &jsonl_store {
        Ok(Some(store)) => Ok(store.clone() as Arc<dyn SessionReader>),
        _ => profile.session_store(home),
    };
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
    let welcome = profile.mount_welcome(home).map(Arc::new);
    let deepseek_api_key = profile.deepseek_api_key_provider(home, &paths.user_home, welcome.as_ref().ok().map(Arc::as_ref))
        .map(|provider| provider.map(Arc::new));
    // The root mounts in full or owner Sessions stay on the desktop's own
    // agents (loudly); a partial root is kept only so teardown unloads it.
    let (plugin_root, usable_root) = match mount_root(&profile, home, &thread, &jsonl_store, live_sessions.as_ref()) {
        Ok(root) => (Ok(root.clone()), Some(root)),
        Err(RootFailure::Refused(error)) => {
            eprintln!("Desktop plugin root is not mounted; owner Sessions run on the desktop's own agents: {error}");
            (Err(error), None)
        }
        Err(RootFailure::Partial(root, error)) => {
            eprintln!("Desktop plugin root is incomplete; owner Sessions run on the desktop's own agents: {error}");
            (Ok(root), None)
        }
    };
    let mut spine_sessions = usable_root.as_ref().and_then(|root| {
        ported_runtime::desktop_sessions::DesktopSessions::new(root.context())
            .inspect_err(|error| eprintln!("Desktop plugin root serves no Agents; owner Sessions run on the desktop's own agents: {error}"))
            .ok()
    });
    let live_session_agents = active_agents.cloned().map(|agents| agents as Arc<dyn ported_runtime::plugins::session_host::SessionAgents>);
    let session_agents: Option<Arc<dyn ported_runtime::plugins::session_host::SessionAgents>> = match (&spine_sessions, &usable_root) {
        (Some(sessions), Some(root)) => {
            let spine = Arc::new(ported_runtime::desktop_sessions::SpineSessionAgents {
                sessions: sessions.clone(),
                default: {
                    let provider = deepseek_api_key.as_ref().ok().cloned().flatten();
                    Arc::new(move || provider.as_deref().and_then(ported_runtime::desktop_sessions::default_selection))
                },
            });
            // The Web Session controller is the shell's: its `resolveAgent`
            // is the root's `sessionController` (tool-session-control, ask B7).
            use ported_runtime::plugins::leaves2::tool_session_control::{SessionControllerService, CONTROLLER_SERVICE as SERVICE};
            if let Err(error) = root.context().provide(SERVICE, Arc::new(SessionControllerService(spine.clone())), None) {
                eprintln!("Desktop plugin root serves no sessionController: {error}");
            }
            Some(spine)
        }
        _ => live_session_agents.clone(),
    };
    let projection_registry = profile.projection_registry();
    let session_title_max_bytes = profile.session_title_max_bytes().unwrap_or_else(|error| {
        eprintln!("Session title configuration unavailable: {error}");
        None
    });
    let attachments = profile.attachment_store(home, &paths.user_home);
    // The whole Session controller capability is exported only when the
    // profile mounts it: no routes, unary methods or remote events otherwise.
    let build_session_host = |agents: Option<Arc<dyn ported_runtime::plugins::session_host::SessionAgents>>| match profile.session_controller().and(session_store.clone()) {
        Ok(store) => Some(session_host(
            store.clone(),
            live_sessions.clone(),
            agents,
            projection_registry.as_ref().ok().cloned().flatten(),
            session_signals.clone(),
            session_title_max_bytes,
            attachments.as_ref().ok().cloned(),
            session_search(&profile, home, store, live_sessions.clone()),
            thread.clone(),
        )),
        Err(error) => {
            eprintln!("Session controller is unavailable: {error}");
            None
        }
    };
    // The Session host listens to the root's Agents (`attach_spine`): it
    // reads the same store and writers, and its signals see spine turns.
    // Without that, owner Sessions do not move to the root.
    let session_host = match (build_session_host(session_agents), spine_sessions.is_some(), &usable_root) {
        (Some(mut host), true, Some(root)) => match root.attach_session_host(&mut host) {
            Ok(()) => Some(host),
            Err(error) => {
                eprintln!("Session controller cannot observe the plugin root's Agents; owner Sessions run on the desktop's own agents: {error}");
                spine_sessions = None;
                build_session_host(live_session_agents.clone())
            }
        },
        (host, _, _) => host,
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
    let roster: Option<Arc<dyn AgentRoster>> = match (&spine_sessions, active_agents) {
        (Some(spine), Some(live)) => Some(Arc::new(ported_runtime::desktop_sessions::Rosters(vec![
            spine.clone() as Arc<dyn AgentRoster>,
            live.clone() as Arc<dyn AgentRoster>,
        ]))),
        (Some(spine), None) => Some(spine.clone() as Arc<dyn AgentRoster>),
        (None, live) => live.cloned().map(|agents| agents as Arc<dyn AgentRoster>),
    };
    let mut quit_inspection = DesktopTasks::new(
        roster,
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
        plugin_root: HostOnly::new("Host.plugin_root", plugin_root),
        schedule_wake: spine_sessions.clone().map(|spine| {
            // Reminders are delivered from the schedule driver: wake on the host thread.
            let thread = thread.clone();
            Arc::new(move |id: &ported_runtime::wire::WireText| {
                let (spine, id) = (spine.clone(), id.clone());
                if let Err(error) = thread.post(move || {
                    spine.wake(&id);
                }) {
                    eprintln!("Schedule reminder could not wake its Session: {error}");
                }
            }) as Arc<dyn Fn(&ported_runtime::wire::WireText) + Send + Sync>
        }),
        schedule_running: spine_sessions.as_ref().map(|spine| spine.running_view()),
        spine_sessions: HostOnly::new("Host.spine_sessions", spine_sessions),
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
    let changed: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        if crate::host_thread::policy::is_host_thread() {
            notify();
        } else if let Err(error) = thread.post({
            let notify = notify.clone();
            move || notify()
        }) {
            eprintln!("Schedule change notification failed: {error}");
        }
    });
    let driver = ScheduleDriver::start(activity.clone(), host.schedule_targets(), {
        let changed = changed.clone();
        move || changed()
    });
    match driver {
        Ok(driver) => {
            // The plugin root's `schedule` (tool-schedule) is this Host's
            // schedule: the same activity, targets and driver, no second owner.
            if host.spine_sessions.is_some() {
                if let Ok(root) = &*host.plugin_root {
                    let targets = host.schedule_targets();
                    let hooks = ported_runtime::plugins::schedule::ScheduleHooks { changed, drive: driver.requester() };
                    if let Err(error) = ported_runtime::plugins::schedule::provide_shared(
                        root.context(),
                        activity.clone(),
                        Arc::new(move || targets.clone()),
                        hooks,
                    ) {
                        eprintln!("Desktop plugin root serves no schedule: {error}");
                    }
                }
            }
            *host.schedule_driver.get_mut() = Some(driver)
        }
        Err(error) => eprintln!("Schedule time source could not start: {error}"),
    }
}

/// Cloning a request retains the same admission while its blocking task runs.
/// A cancelled frontend waiter cannot release an executing disk operation.
#[derive(Clone)]
pub struct HostUse {
    host: Arc<Host>,
    _call: Arc<RequestLease>,
    on_failure: FailureCallback,
    thread: Arc<HostThread>,
    runtime: tokio::runtime::Handle,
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
    pub fn run<F, T>(&self, work: F) -> impl std::future::Future<Output = Result<T, HostJobError>>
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
    /// awaiting (as the shell runtime's `spawn` it replaces did).
    pub fn spawn<F, Fut, T>(&self, work: F) -> impl std::future::Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce(HostUse) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = T> + 'static,
        T: Send + 'static,
    {
        let lease = self.clone();
        self.thread.spawn(move || work(lease))
    }

    /// Queue `work` on the host thread without waiting for it.
    pub fn post(&self, work: impl FnOnce(&HostUse) + Send + 'static) {
        let lease = self.clone();
        let _ = self.thread.post(move || work(&lease));
    }

    /// Give up the admission but keep this Host generation, for a caller that
    /// must not hold shutdown back (an idle stream pull, a quit dialog).
    pub fn detach(self) -> HostRef {
        HostRef {
            host: self.host.clone(),
            thread: self.thread.clone(),
            runtime: self.runtime.clone(),
        }
    }

    /// The shell's tokio runtime (the Backend's): detached work a request
    /// leaves behind runs there, whatever executor awaited the request.
    pub fn runtime(&self) -> &tokio::runtime::Handle {
        &self.runtime
    }

    /// Run blocking native work off the host thread, keeping this admission
    /// until it returns. It starts at once (before the handle is polled) and
    /// keeps running when the caller stops awaiting; the handle resolves to
    /// `Err` when `work` panicked, which also revokes the ready attempt.
    pub fn blocking<F, T>(&self, work: F) -> tokio::task::JoinHandle<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let lease = self.clone();
        // `offthread::blocking` marks the worker foreign (thread policy); the
        // spawned task starts it now and turns its resumed panic into the
        // handle's `Err`, as the shell runtime's `spawn_blocking` did.
        self.runtime.spawn(ported_runtime::offthread::blocking(move || {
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
        }))
    }
}

/// Run `work` on the UI thread through `post` (`run_on_main_thread`) and
/// return its result. The caller's Host admission is released first: at
/// `RunEvent::Exit` the UI thread waits for teardown, and teardown drains
/// every admission, so an admission held across this round trip would never be
/// released. `work` re-admits itself on the UI thread when it needs the Host.
pub async fn ui_round_trip<T: Send + 'static>(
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
pub struct HostRef {
    host: Arc<Host>,
    thread: Arc<HostThread>,
    runtime: tokio::runtime::Handle,
}

impl HostRef {
    /// Run an async job against this Host generation on the host thread.
    pub fn spawn<F, Fut, T>(&self, work: F) -> impl std::future::Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce(Arc<Host>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = T> + 'static,
        T: Send + 'static,
    {
        let host = self.host.clone();
        self.thread.spawn(move || work(host))
    }

    /// The shell's tokio runtime (see [`HostUse::runtime`]).
    pub fn runtime(&self) -> &tokio::runtime::Handle {
        &self.runtime
    }
}

/// What the window shell does for the [`Backend`]. The Tauri shell
/// implements it over its `AppHandle`; the GPUI shell over its app state.
pub trait BackendShell: Send + Sync + 'static {
    /// The controller's state changed (`Starting`, `Ready`, `Error`, ...):
    /// startup reporting, recovery, readiness. Called on the controller's
    /// runtime; a failure the shell cannot recover from ends the process.
    fn backend_state(&self, state: BackendState);
    /// A Host generation stops: drop the shell's requests tied to it (open
    /// documents, file drags, picker operations). Called on a blocking
    /// worker during teardown, twice (before and after admissions drain).
    fn reset_requests(&self);
}

struct NativeHost {
    shell: Weak<dyn BackendShell>,
    paths: Arc<Paths>,
    profile: Mutex<Option<PreparedDesktopProfile>>,
    // Serialize a concurrent stop with native startup and its publication.
    lifecycle: tokio::sync::Mutex<bool>,
    services: Mutex<Option<Arc<Host>>>,
    admission: Arc<Admission>,
    on_failure: FailureCallback,
    // Mounts, serves and disposes the Host (one per application).
    thread: Arc<HostThread>,
    runtime: tokio::runtime::Handle,
    // Teardown steps and whether each ran on the host thread (tests only).
    #[cfg(test)]
    trace: Mutex<Vec<(&'static str, bool)>>,
}

impl NativeHost {
    fn new(
        shell: Weak<dyn BackendShell>,
        paths: Arc<Paths>,
        profile: PreparedDesktopProfile,
        on_failure: FailureCallback,
        thread: Arc<HostThread>,
        runtime: tokio::runtime::Handle,
    ) -> Self {
        Self {
            thread,
            runtime,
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
        let Some(shell) = self.shell.upgrade() else {
            return Ok(());
        };
        self.runtime
            .spawn(ported_runtime::offthread::blocking(move || shell.reset_requests()))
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
            runtime: self.runtime.clone(),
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
        // The plugin root unloads while the streams still serve: its Agents
        // close their turns and writers, and the Session host forwards the
        // resulting signals before the hub closes. `appReady` fires first on
        // an early quit (hmr's unload waits for readiness).
        self.step("plugin_root.dispose");
        if let Ok(root) = &*host.plugin_root {
            root.ready();
            root.dispose().await;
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

pub struct Backend {
    controller: Controller<NativeHost>,
    paths: Arc<Paths>,
    prepared: Arc<Mutex<Option<PreparedDesktopProfile>>>,
    // Hold the shell through final teardown, then release its back-reference.
    shell: Mutex<Option<Arc<dyn BackendShell>>>,
    // The one host thread every Host attempt of this application runs on.
    thread: Arc<HostThread>,
    runtime: tokio::runtime::Handle,
}

impl Backend {
    pub async fn inspect_update_tasks(&self) -> Result<(Arc<()>, bool), String> {
        let host = self.controller.host().and_then(|backend| backend.acquire())
            .ok_or("Desktop Host is unavailable")?;
        let instance = host.instance.clone();
        let active = host.run(|host| host.quit_inspection.active_for_update())
            .await
            .map_err(|error| error.to_string())??;
        Ok((instance, active))
    }

    pub async fn lock_update(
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

    pub async fn stop_for_update(&self) -> BackendResult {
        self.controller.stop().await
    }

    /// Start the host thread and the controller. `shell` is held until
    /// [`Backend::close`] (the shell's own state may hold this Backend: close
    /// breaks that cycle); attempts and state reports reach it weakly.
    /// `runtime` runs the controller's start/stop and detached request work.
    pub fn new(shell: Arc<dyn BackendShell>, runtime: tokio::runtime::Handle, paths: Paths) -> Self {
        let thread = HostThread::start("dsh-host")
            .unwrap_or_else(|error| crate::main_failure::abort(&error));
        let paths = Arc::new(paths);
        let attempt_thread = thread.clone();
        let notify = Arc::downgrade(&shell);
        let owner = Arc::downgrade(&shell);
        let prepared = Arc::new(Mutex::new(None));
        let selection = prepared.clone();
        let locations = paths.clone();
        let attempt_runtime = runtime.clone();
        let controller = Controller::new(
            runtime.clone(),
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
                    attempt_runtime.clone(),
                )))
            },
            move |state| {
                if let Some(shell) = notify.upgrade() {
                    shell.backend_state(state);
                }
            },
        );
        Self {
            controller,
            paths,
            prepared,
            shell: Mutex::new(Some(shell)),
            thread,
            runtime,
        }
    }

    pub fn profile_directory(&self) -> PathBuf {
        ported_runtime::desktop_ownership::DesktopPaths::from_home(&self.paths.home).profile
    }

    pub fn start(&self) -> Operation {
        let paths = self.paths.clone();
        let runtime = self.runtime.clone();
        let selection = self.prepared.clone();
        self.controller.start(move || async move {
            let prepared = runtime
                .spawn(ported_runtime::offthread::blocking(move || PreparedDesktopProfile::prepare(&paths.home)))
                .await
            .map_err(|error| BackendFailure::from_native(&error))?
            .map_err(BackendFailure::error)?;
            *selection.lock().unwrap() = Some(prepared);
            Ok(())
        })
    }

    pub async fn close(&self) -> BackendResult {
        let result = self.controller.close().await;
        self.prepared.lock().unwrap().take();
        // The Host is disposed; the host thread exits once it has run every
        // request sent before, and this waits for that acknowledgement.
        self.thread.shutdown().await;
        self.shell.lock().unwrap().take();
        result
    }
}

impl Backend {
    /// Admit one request against the published Host generation (`None`
    /// while it starts, after it failed, and once it stops). The shell's
    /// accessor (Tauri: `backend::access`) wraps this.
    pub fn acquire(&self) -> Option<HostUse> {
        self.controller.host().and_then(|host| host.acquire())
    }

    /// The controller's current state (`Starting`, `Ready`, `Error`, ...).
    pub fn state(&self) -> BackendState {
        self.controller.state()
    }
}

#[cfg(test)]
#[path = "backend_lifecycle_tests.rs"]
mod tests;
