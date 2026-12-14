#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod renderer_diagnostics;
use desktop_core::main_failure;
mod renderer_startup;
mod welcome_flow;
mod welcome_window;
mod host_stream;
mod schedule_history;
mod native_session;
mod native_upload;
mod file_drag;
mod native_documents;
mod backend;
mod file_drag_contract;
mod file_drag_files;
#[cfg(windows)]
mod file_drag_windows;
mod browser_guest_contract;
mod browser_guests;
mod browser_policy;
mod browser_surface;
mod external_window_contract;
mod shell_navigation;
mod shell_window;
use desktop_core::client_metadata;
mod shell_protocol;
mod shell_theme;
mod first_workspace;
mod operation_report_job;
mod quit;
#[cfg(windows)]
mod command_management;
#[cfg(windows)]
#[path = "quit_windows.rs"]
mod native_dialog;
#[cfg(windows)]
mod startup_recovery;
#[cfg(windows)]
mod device_info;
mod quit_copy;
mod shell_tray;
mod update_configuration;
mod update_feed;
mod mandatory_policy;
mod mandatory_update_window;
mod update_eligibility;
mod update_download;
mod update_signature;
mod update_journal;
mod update_schedule;
mod update_channel;
mod document_owner;
mod file_actions;
mod shell_caption;
#[cfg(windows)]
mod update_resume;
mod shell_tray_contract;
mod shortcut_host;
mod electron_ipc_contracts;
mod electron_ipc_bodies;
mod shortcut_ipc;

use ported_runtime::{
    package_resources,
    wire::WireText, workspace_protocol, workspaces,
};
use ported_runtime::{remote_failure::RemoteFailure, workspaces::WorkspaceFile};
use std::sync::Mutex;
use tauri::{Manager, State, Webview};
use tokio::sync::oneshot;


#[tauri::command]
fn shell_update_status(
    webview: Webview,
) -> Result<serde_json::Value, String> {
    if !shell_window::primary_document(&webview) {
        return Err("Unknown workspace window".into());
    }
    Ok(update_feed::presentation(webview.app_handle()))
}

#[tauri::command]
async fn shell_module_bootstrap(webview: Webview) -> Result<serde_json::Value, String> {
    renderer_startup::graph(&webview).await
}

#[tauri::command]
async fn shell_device_info(webview: Webview) -> Result<String, String> {
    if !shell_window::primary_document(&webview) {
        return Err("Unknown shell document".into());
    }
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(device_info::read_device_info)
            .await.map_err(|error| error.to_string())
    }
    #[cfg(not(windows))]
    Err("Desktop device information is unavailable".into())
}

#[tauri::command]
async fn read_plugin_meta(
    specifier: String,
    backend: State<'_, backend::Backend>,
) -> Result<Option<String>, String> {
    let profile = backend.profile_directory();
    tauri::async_runtime::spawn_blocking(move || {
        package_resources::profile_plugin_meta(&specifier, &profile).map(|value| value.to_string())
    })
    .await
    .map_err(|error| error.to_string())
}

type PickResult = Result<Option<Vec<u16>>, String>;
type Waiter = oneshot::Sender<PickResult>;

#[derive(Default)]
struct Picker(Mutex<Vec<Waiter>>);

impl Picker {
    fn subscribe(&self) -> (bool, oneshot::Receiver<PickResult>) {
        let (sender, receiver) = oneshot::channel();
        let mut waiters = self.0.lock().expect("picker lock");
        let first = waiters.is_empty();
        waiters.push(sender);
        (first, receiver)
    }

    fn settle(&self, result: PickResult) {
        let waiters = std::mem::take(&mut *self.0.lock().expect("picker lock"));
        for waiter in waiters {
            let _ = waiter.send(result.clone());
        }
    }
}

async fn open_directory(webview: &Webview) -> PickResult {
    let window = webview.window();
    if window.is_minimized().map_err(|e| e.to_string())? {
        window.unminimize().map_err(|e| e.to_string())?;
    }
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    let selected = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_can_create_directories(true)
        .pick_folder()
        .await;
    if webview.get_webview("main").is_none() {
        return Ok(None);
    }
    selected
        .map(|handle| workspaces::path_units(handle.path()))
        .transpose()
}

#[tauri::command]
async fn pick_directory(
    webview: Webview,
    picker: State<'_, Picker>,
    browse_path: Option<Vec<u16>>,
    create_name: Option<Vec<u16>>,
) -> Result<ported_runtime::directory_picker::PickerReply, String> {
    use ported_runtime::directory_picker::{self, BackendKind, PickerReply};

    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let host = backend::access(&webview)?;
    if host.directory_picker == BackendKind::V_browse {
        if let Some(name) = create_name {
            let path = browse_path.ok_or("A parent folder is required")?;
            let created = renderer_startup::directory_picker_operation(
                &webview,
                &host,
                move |_, cancelled| directory_picker::create_directory(&path, &name, cancelled),
            )
            .await?
            .ok_or("Folder browser closed")?;
            return Ok(PickerReply::Created { created });
        }
        let browse = if let Some(path) = browse_path {
            let Some(listing) = renderer_startup::directory_picker_operation(
                &webview,
                &host,
                move |home, cancelled| directory_picker::browse(home, &path, cancelled),
            )
            .await?
            else {
                return Ok(PickerReply::Picked(None));
            };
            Some(listing)
        } else {
            None
        };
        return Ok(PickerReply::Browse { browse });
    }
    if browse_path.is_some() || create_name.is_some() {
        return Err("Folder browser is unavailable".into());
    }
    drop(host);
    let (first, receiver) = picker.subscribe();
    if first {
        tauri::async_runtime::spawn(async move {
            let result = open_directory(&webview).await;
            webview.state::<Picker>().settle(result);
        });
    }
    receiver
        .await
        .map_err(|_| "Directory chooser closed".to_string())?
        .map(PickerReply::Picked)
}

#[tauri::command]
fn workspace_display_title(title: Vec<u16>, localized_default: Vec<u16>) -> Vec<u16> {
    ported_runtime::default_workspace::f_workspaceDisplayTitle(&title, &localized_default).to_vec()
}

/// Workspace registry operations run one at a time in arrival order, like the
/// original registry's operation chain. A turn may span several host jobs:
/// the first workspace's Documents lookup runs between two of them, off the
/// host thread, while other Host work goes on.
#[derive(Default, Clone)]
pub(crate) struct RegistryQueue(std::sync::Arc<tokio::sync::Mutex<()>>);

impl RegistryQueue {
    pub(crate) async fn turn(&self) -> tokio::sync::OwnedMutexGuard<()> {
        self.0.clone().lock_owned().await
    }
}

async fn registry<T: Send + 'static, E: From<String> + Send + 'static>(
    webview: Webview,
    op: impl FnOnce(&backend::HostUse, &WorkspaceFile) -> Result<T, E> + Send + 'static,
) -> Result<T, E> {
    if webview.label() != "main" {
        return Err(E::from("Unknown workspace window".to_string()));
    }
    let queue = webview.state::<RegistryQueue>().inner().clone();
    let _turn = queue.turn().await;
    registry_in_turn(&webview, op).await
}

/// One registry step on the host thread; the caller holds the queue's turn.
pub(crate) async fn registry_in_turn<T: Send + 'static, E: From<String> + Send + 'static>(
    webview: &Webview,
    op: impl FnOnce(&backend::HostUse, &WorkspaceFile) -> Result<T, E> + Send + 'static,
) -> Result<T, E> {
    let host = backend::access(webview)?;
    host.run(move |host| {
        host.workspace_services.clone()?;
        let file = host.workspace_file.clone()?;
        op(host, &file)
    })
    .await
    .map_err(|e| E::from(e.to_string()))?
}

struct HistoryLease {
    instance: std::sync::Arc<()>,
    header: ported_runtime::session_files::Header,
    snapshot: ported_runtime::session_history::Snapshot,
    output: Option<std::sync::Arc<ported_runtime::live_agents::SessionOutput>>,
    closed: tokio::sync::watch::Sender<bool>,
}
impl tauri::Resource for HistoryLease {}

impl HistoryLease {
    fn close(&self) {
        self.closed.send_replace(true);
    }
}

fn session_lease(view: &Webview, id: u32, host: &backend::Host) -> Result<std::sync::Arc<HistoryLease>, String> {
    let lease = view.resources_table().get::<HistoryLease>(id).map_err(|e| e.to_string())?;
    if !std::sync::Arc::ptr_eq(&lease.instance, &host.instance) {
        return Err("Session history belongs to a stopped Host".into());
    }
    Ok(lease)
}

#[tauri::command]
async fn open_session_history(
    webview: Webview,
    workspace_id: String,
    session_id: Vec<u16>,
) -> Result<u32, String> {
    let requests = webview.state::<native_documents::Requests>();
    let epoch = requests.epoch();
    let lease = registry(webview.clone(), move |host, file| -> Result<_,String> {
        let store = host.session_store.clone()?;
        let (header,snapshot) = workspaces::observe_session_history(file, &workspace_id, store.as_ref(), &WireText(session_id))?;
        let output = host.live_agents.as_ref().ok().and_then(Option::as_ref)
            .map(|agents| agents.observe_output(&header.id));
        Ok(HistoryLease {
            instance:host.instance.clone(), header, snapshot, output,
            closed:tokio::sync::watch::channel(false).0,
        })
    }).await?;
    let id = webview.resources_table().add(lease);
    if !requests.open_history(epoch, id) {
        if let Ok(history) = webview.resources_table().take::<HistoryLease>(id) { history.close(); }
        return Err("Workspace window changed while opening session".into());
    }
    Ok(id)
}
#[tauri::command]
async fn session_history_page(
    webview: Webview,
    lease: u32,
    request: ported_runtime::session_history::Window,
) -> Result<String, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let host = backend::access(&webview)?;
    let handle = session_lease(&webview, lease, &host)?;
    host.run(move |host| {
        let projections = host.projection_registry.clone()?;
        #[derive(serde::Serialize)]
        struct WorkspacePage<'a> {
            #[serde(flatten)]
            page: ported_runtime::session_history::ObservedPage<'a>,
            #[serde(skip_serializing_if = "Option::is_none")]
            queue: Option<&'a [ported_runtime::session_inbox::InboxMessage]>,
        }
        let page = handle.snapshot.observed_page(&request, &handle.header, projections.as_ref())?;
        let queue = if request.before_seq.is_none() && request.through_seq.is_none() {
            handle.snapshot.inbox().ok()
                .map(|inbox| inbox.queue(ported_runtime::session_inbox::InboxTarget::NextTurn))
        } else {
            None
        };
        serde_json::to_string(&WorkspacePage {page, queue}).map_err(|error| error.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn session_output_next(
    webview: Webview,
    lease: u32,
    after_revision: Option<u64>,
) -> Result<Option<String>, String> {
    native_documents::trusted(&webview)?;
    let handle = {
        let host = backend::access(&webview)?;
        session_lease(&webview, lease, &host)?
    };
    let Some(output) = &handle.output else { return Ok(None); };
    let mut closed = handle.closed.subscribe();
    let mut changed = output.subscribe();
    loop {
        if *closed.borrow() {
            return Ok(None);
        }
        let snapshot = output.snapshot();
        if snapshot.closed {
            return Ok(None);
        }
        if Some(snapshot.revision) != after_revision {
            return serde_json::to_string(&snapshot).map(Some).map_err(|error| error.to_string());
        }
        tokio::select! {
            biased;
            _ = closed.wait_for(|value| *value) => return Ok(None),
            change = changed.changed() => {
                if change.is_err() { return Ok(None); }
            }
        }
    }
}

#[tauri::command]
async fn session_history_tail(
    webview: Webview,
    lease: u32,
    after: i64,
    through: i64,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    let host = backend::access(&webview)?;
    let handle = session_lease(&webview, lease, &host)?;
    host.run(move |host| {
        let store = host.session_store.clone()?;
        #[derive(serde::Serialize)]
        struct Tail<'a, O> {
            cursor: i64,
            records: Vec<ported_runtime::session_history::Record<'a>>,
            outline: O,
            queue: Vec<ported_runtime::session_inbox::InboxMessage>,
        }
        let snapshot = store.read_history(&handle.header)?;
        let records = snapshot.records_after(after, through)?;
        let queue = snapshot.next_turn_at(through)?;
        serde_json::to_string(&Tail {
            cursor:through, records, outline:snapshot.turn_outline(), queue,
        }).map_err(|error| error.to_string())
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn session_turn_outline(webview: Webview, lease: u32) -> Result<String, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let host = backend::access(&webview)?;
    let handle = session_lease(&webview, lease, &host)?;
    host.run(move |_| {
        serde_json::to_string(handle.snapshot.turn_outline()).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn read_session_image(
    webview: Webview,
    lease: u32,
    attachment: ported_runtime::image_store::ImageReference,
) -> Result<tauri::ipc::Response, String> {
    if webview.label() != "main" {
        return Err(RemoteFailure::internal("Unknown workspace window").into_ipc());
    }
    // The open session grants the read scope; the reference itself selects a digest, never a path.
    let host = backend::access(&webview).map_err(|e| RemoteFailure::internal(&e).into_ipc())?;
    session_lease(&webview, lease, &host).map_err(|e| RemoteFailure::internal(&e).into_ipc())?;
    let store = host.attachments
        .clone()
        .map_err(|_| RemoteFailure::internal("Unable to read image attachment.").into_ipc())?;
    host.blocking(move || {
        store.read_history_image(&attachment)
            .map(tauri::ipc::Response::new)
            .map_err(|e| RemoteFailure::attachment(e).into_ipc())
    })
    .await
    .map_err(|_| RemoteFailure::internal("Unable to read image attachment.").into_ipc())?
}
#[tauri::command]
fn close_session_history(webview: Webview, lease: u32) -> Result<(), String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    webview.resources_table().take::<HistoryLease>(lease).map_err(|e| e.to_string())?.close();
    webview.state::<native_documents::Requests>().close_history(lease);
    Ok(())
}

#[tauri::command]
async fn list_workspace_sessions(webview: Webview, workspace_id: String) -> Result<String, String> {
    registry(webview, move |host, file| {
        let store = host.session_store.clone()?;
        serde_json::to_string(&workspaces::list_sessions(
            file,
            &workspace_id,
            store.as_ref(),
        )?)
        .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn set_session_pin(
    webview: Webview,
    session_id: Vec<u16>,
    pinned: bool,
) -> Result<String, String> {
    registry(webview, move |host, file| {
        let store = host.session_store.clone();
        workspace_protocol::set_session_pin(file, WireText(session_id), pinned, move |id| {
            Ok(store?.headers()?.iter().any(|header| header.id == *id))
        })
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

#[tauri::command]
async fn unarchive_workspace_session(webview: Webview, request: String) -> Result<String, String> {
    registry(webview, move |_, file| {
        workspace_protocol::unarchive_session(file, &request)
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

fn main_workspace_feed(
    host: &backend::Host,
) -> Result<std::sync::Arc<workspaces::WorkspaceFeed>, String> {
    host.workspace_services.clone()?;
    match host.workspace_file.clone()? {
        WorkspaceFile::Observed(feed) => Ok(feed),
        _ => Err("Workspace feed unavailable".into()),
    }
}

fn main_workspace_host(webview: &Webview) -> Result<backend::HostUse, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    backend::access(webview)
}

#[tauri::command]
async fn follow_workspaces(
    webview: Webview,
    subscription: String,
    frames: tauri::ipc::Channel<String>,
) -> Result<String, String> {
    let host = main_workspace_host(&webview)?;
    host.run(move |host| {
        let feed = main_workspace_feed(host)?;
        let id = uuid::Uuid::parse_str(&subscription).map_err(|e| e.to_string())?;
        // Read on the host thread: a reset sent before this request has
        // already advanced it, one sent after closes this subscription.
        let generation = feed.generation();
        feed.follow(id, generation, move |frame| {
            frames.send(frame.to_owned()).is_ok()
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn unfollow_workspaces(webview: Webview, subscription: String) -> Result<(), String> {
    let host = main_workspace_host(&webview)?;
    host.run(move |host| {
        let feed = main_workspace_feed(host)?;
        let id = uuid::Uuid::parse_str(&subscription).map_err(|e| e.to_string())?;
        feed.cancel(id)
    })
        .await
        .map_err(|e| e.to_string())?
}

fn reset_workspace_requests(window: &impl Manager<tauri::Wry>) {
    document_owner::invalidate(window);
    renderer_startup::invalidate_document(window);
    if let Some(requests) = window.try_state::<native_documents::Requests>() {
        let histories = requests.reset();
        if !histories.is_empty() {
            if let Some(view) = window.get_webview("main") {
                let mut table = view.resources_table();
                for id in histories {
                    if let Ok(history) = table.take::<HistoryLease>(id) { history.close(); }
                }
            }
        }
    }
    if let Some(lookups) = window.try_state::<first_workspace::Lookups>() {
        lookups.reset();
    }
    if let Ok(host) = backend::access(window) {
        // Queued behind every Host request the old document sent.
        host.post(|host| {
            host.streams.reset();
            if let Ok(WorkspaceFile::Observed(feed)) = &*host.workspace_file {
                feed.reset();
            }
        });
    }
}

#[tauri::command]
async fn list_workspaces(webview: Webview) -> Result<String, String> {
    registry(webview, |_, file| workspace_protocol::list(file))
        .await
        .map_err(RemoteFailure::into_ipc)
}

#[tauri::command]
async fn create_workspace(webview: Webview, request: String) -> Result<String, String> {
    registry(webview, move |_, file| {
        workspace_protocol::create(file, &request)
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

#[tauri::command]
async fn rename_workspace(webview: Webview, request: String) -> Result<String, String> {
    registry(webview, move |_, file| {
        workspace_protocol::rename(file, &request)
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

#[tauri::command]
async fn delete_workspace(webview: Webview, request: String) -> Result<String, String> {
    registry(webview, move |_, file| {
        workspace_protocol::remove(file, &request)
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

#[tauri::command]
async fn order_workspace_session(webview: Webview, request: String) -> Result<String, String> {
    registry(webview, move |host, file| {
        let store = host.session_store.clone().map_err(|e| RemoteFailure::internal(&e))?;
        workspace_protocol::order_session(file, store.as_ref(), &request)
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

#[tauri::command]
async fn order_workspace(webview: Webview, request: String) -> Result<String, String> {
    registry(webview, move |_, file| {
        workspace_protocol::order(file, &request)
    })
    .await
    .map_err(RemoteFailure::into_ipc)
}

fn application_context() -> std::io::Result<tauri::Context<tauri::Wry>> {
    let context = tauri::generate_context!();
    #[cfg(debug_assertions)]
    let context = {
        let mut context = context;
        let data = ported_runtime::desktop_user_data::development_data(std::env::args_os().skip(1))?;
        if let Some(data) = data {
            let config = context.config_mut();
            let default_data = dirs::data_dir().map(|dir| dir.join(&config.identifier));
            // The instance plugin uses this identifier for both the mutex and its notification window.
            if !default_data.as_ref().is_some_and(|dir| data.is_directory(dir)) {
                config.identifier.push_str(".dev.p");
                config.identifier.push_str(&data.instance_suffix);
            }
            config.app.app_directories_override = Some(tauri::utils::config::AppDirectoriesOverride::Root(data.directory));
        }
        context
    };
    Ok(context)
}

fn initialize_desktop(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    app.manage(command_management::CommandManager::default());
    let old_data = app.path().app_data_dir()?;
    app.manage(ported_runtime::operation_history::OperationJournal::for_desktop(&old_data));
    let startup_settings = ported_runtime::desktop_settings::StartupSettings::open(&old_data);
    app.manage(startup_settings);
    update_journal::initialize(app.handle())?;
    let prefs = ported_runtime::shortcut_preferences::Preferences::new(
        &old_data,
        std::env::consts::OS,
    )
    .map_err(std::io::Error::other)?;
    app.manage(std::sync::Arc::new(shortcut_host::ShortcutHost::new(prefs)));
    let env_home = std::env::var_os("DSH_HOME").map(std::path::PathBuf::from);
    let home = ported_runtime::home_paths::resolve_home(
        &app.path().home_dir()?,
        None,
        env_home.as_deref(),
    )
    .map_err(std::io::Error::other)?;
    #[cfg(windows)]
    startup_recovery::set_home(app.handle(), &home);
    shell_tray::prepare_language(app.handle(), &old_data)?;
    app.manage(first_workspace::Lookups::default());
    app.manage(RegistryQueue::default());
    let paths = backend::Paths {
        home, data: old_data.clone(), user_home: app.path().home_dir()?,
        resources: app.path().resource_dir()?,
        migrate_legacy: env_home.as_deref().is_none_or(|p| p.as_os_str().is_empty()),
    };
    let backend = backend::new(app.handle(), paths);
    app.manage(backend);
    app.manage(renderer_startup::Startup::new(old_data));
    app.manage(welcome_flow::Selection::default());
    app.manage(welcome_window::Welcome::default());
    app.manage(shell_theme::Appearance(Mutex::new(Default::default())));
    app.manage(shell_window::Primary::default());
    shell_window::create(app.handle())?;
    mandatory_policy::initialize(app.handle()).map_err(std::io::Error::other)?;
    #[cfg(windows)]
    {
        update_feed::initialize(app.handle()).map_err(std::io::Error::other)?;
    }
    Ok(())
}

fn main() {
    // The Windows ACL runner (`--sandbox-acl-runner`) runs before any other init.
    if let Some(code) = ported_runtime::plugins::permissions::windows_acl::runner::dispatch() {
        std::process::exit(code);
    }
    if let Some(code) = operation_report_job::worker_mode() { std::process::exit(code); }
    #[cfg(windows)]
    {
        let args: Vec<_> = std::env::args_os().map(|arg| arg.to_string_lossy().into_owned()).collect();
        if !shell_protocol::activates_from_launch(&args) {
            return;
        }
    }
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if shell_protocol::activates_from_launch(&args) {
                shell_window::activate(app);
            }
        }));
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_deep_link::init());
    builder
        .manage(operation_report_job::Supervisor::default())
        .manage(quit::Quit::default())
        .manage(Picker::default())
        .manage(update_configuration::Prompt::default())
        .manage(update_channel::ChannelRequests::default())
        .manage(document_owner::Lifetime::default())
        .manage(file_actions::Transfers::default())
        .manage(update_feed::Checker::default())
        .manage(mandatory_policy::MandatoryPolicy::default())
        .manage(mandatory_update_window::Surface::default())
        .manage(file_drag::Transfers::default())
        .manage(native_documents::Requests::default())
        .manage(browser_guests::BrowserGuests::default())
        .on_page_load(|view, payload| {
            #[cfg(not(windows))]
            if view.label() == "main" && matches!(payload.event(),tauri::webview::PageLoadEvent::Finished){shell_window::finished(view,payload.url());}
            if view.label() == "main"
                && matches!(payload.event(), tauri::webview::PageLoadEvent::Started)
            {
                reset_workspace_requests(view);
                if let Some(host) = view.try_state::<std::sync::Arc<shortcut_host::ShortcutHost>>()
                {
                    host.reset();
                }
                #[cfg(not(windows))]
                view.state::<browser_guests::BrowserGuests>().owner_event(view.label(), view.app_handle(),
                    browser_guest_contract::GuestOwnerEvent::Navigation { main_frame: true, in_place: false });
            }
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                #[cfg(windows)]
                if matches!(event, tauri::WindowEvent::Focused(true)) {
                    update_feed::wake(window.app_handle(), None);
                    mandatory_policy::wake(window.app_handle());
                }
                if matches!(event,tauri::WindowEvent::Resized(_)|tauri::WindowEvent::ScaleFactorChanged{..}){
                    if let Err(error)=shell_window::adjust_frame(window,false){eprintln!("Unable to update workspace geometry: {error}");}
                    shell_window::sync_fullscreen(window,false);
                }
                #[cfg(windows)]
                if matches!(event, tauri::WindowEvent::ThemeChanged(_)) && window.try_state::<shell_theme::Appearance>().is_some() {
                    shell_theme::refresh(window);
                }
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    shell_tray::request_close(window, api);
                }
            }
            if matches!(event, tauri::WindowEvent::Destroyed) {
                if window.label() == "main" {
                    file_drag::reset(window.app_handle());
                    shell_window::destroyed(window.app_handle());
                    #[cfg(windows)]
                    browser_surface::unbind_owner(window.app_handle());
                    reset_workspace_requests(window);
                    if let Some(host) =
                        window.try_state::<std::sync::Arc<shortcut_host::ShortcutHost>>()
                    {
                        host.reset();
                    }
                }
                window
                    .state::<browser_guests::BrowserGuests>()
                    .owner_event(window.label(), window.app_handle(), browser_guest_contract::GuestOwnerEvent::Destroyed);
            }
        })
        .setup(|app| {
            #[cfg(windows)]
            {
                app.manage(startup_recovery::Diagnostics::default());
                startup_recovery::prune(app.handle());
            }
            let setup = initialize_desktop(app);
            #[cfg(windows)]
            if setup.is_ok() {
                shell_protocol::register(app.handle());
            }
            #[cfg(windows)]
            if let Err(error) = setup {
                let diagnostic = ported_runtime::desktop_recovery::inspect_native_error(error.as_ref());
                main_failure::record(&diagnostic);
                startup_recovery::report_diagnostic(app.handle(), ported_runtime::desktop_recovery::CrashSource::Main,
                    error.to_string(), diagnostic, None);
                return Ok(());
            }
            setup
        })
        .invoke_handler(tauri::generate_handler![
            renderer_startup::shell_boot_ready,
            welcome_window::welcome_action,
            welcome_flow::shell_onboarding_api_key,
            shell_window::shell_onboarding_active,
            renderer_diagnostics::shell_boot_failed,
            host_stream::host_stream_open,
            host_stream::host_stream_next,
            host_stream::host_stream_close,
            schedule_history::schedule_delivery_history,
            schedule_history::schedule_request,
            native_session::session_fork,
            native_session::session_prompt,
            native_session::session_cancel,
            native_session::session_update_queue,
            native_session::session_create,
            native_session::session_select_model,
            native_session::session_model_catalog,
            native_session::session_file_upload,
            native_session::session_host_request,
            native_session::session_host_cancel,
            native_session::plugin_remote_request,
            native_upload::file_upload_begin,
            native_upload::file_upload_chunk,
            native_upload::file_upload_end,
            native_documents::native_document_begin,
            native_documents::native_document_call,
            native_documents::native_document_watch_next,
            native_documents::native_document_end,
            shell_tray::shell_notice_status,
            shell_tray::shell_notice_respond,
            file_drag::file_drag_prepare,
            file_drag::file_drag_cancel,
            file_drag::file_drag_start,
            file_drag::file_drag_release,
            update_channel::shell_update_channel,
            update_channel::shell_update_channel_set,
            file_actions::shell_file_save,
            file_actions::shell_clipboard_image_read,
            shell_caption::shell_windows_appearance,
            shell_update_status,
            mandatory_update_window::mandatory_update_status,
            mandatory_update_window::mandatory_update_action,
            update_configuration::shell_update_open,
            shell_tray::shell_tray_language,
            shell_tray::shell_set_language_preference,
            shell_tray::shell_startup_language,
            shortcut_host::shortcuts_platform,
            shortcut_host::shortcuts_close_window,
            shortcut_host::shortcuts_get,
            shortcut_host::shortcuts_edit,
            shortcut_host::shortcuts_recording,
            browser_guests::browser_acquire,
            browser_guests::browser_release,
            browser_surface::browser_attach,
            browser_surface::browser_bounds,
            browser_surface::browser_navigate,
            shell_module_bootstrap,
            shell_theme::shell_native_theme,
            read_plugin_meta,
            shell_device_info,
            pick_directory,
            workspace_display_title,
            list_workspaces,
            follow_workspaces,
            unfollow_workspaces,
            list_workspace_sessions,
            open_session_history,
            session_history_page,
            session_history_tail,
            session_output_next,
            session_turn_outline,
            close_session_history,
            read_session_image,
            set_session_pin,
            unarchive_workspace_session,
            first_workspace::begin_workspace_lookup,
            first_workspace::close_workspace_lookup,
            first_workspace::initialize_default_workspace,
            create_workspace,
            rename_workspace,
            delete_workspace,
            order_workspace,
            order_workspace_session
        ])
        .build(application_context().unwrap_or_else(|error| main_failure::abort(&error)))
        .unwrap_or_else(|error| main_failure::abort(&error))
        .run(|app, event| match event {
            #[cfg(windows)]
            tauri::RunEvent::ExitRequested { api, code: None, .. }
                if startup_recovery::active(app) && !quit::approved(app) => {
                    api.prevent_exit();
                }
            tauri::RunEvent::ExitRequested { api, code, .. }
                if cfg!(windows)
                    && code != Some(tauri::RESTART_EXIT_CODE)
                    && !quit::completed(app) =>
            {
                api.prevent_exit();
                quit::request(app, code.unwrap_or(0));
            }
            #[cfg(target_os="macos")]
            tauri::RunEvent::Reopen { has_visible_windows:false, .. } => shell_window::activate(app),
            tauri::RunEvent::Exit => {
                if let Err(error) = quit::stop_and_wait(app) {
                    eprintln!("Desktop Host cleanup failed: {}", error.message_string());
                }
            },
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_requests_share_settlement_and_next_request_rearms() {
        let picker = Picker::default();
        let (owner, mut first) = picker.subscribe();
        let (second_owner, mut second) = picker.subscribe();
        assert!(owner && !second_owner);
        let result = Ok(Some(vec![0xd800, 65]));
        picker.settle(result.clone());
        assert_eq!(first.try_recv().unwrap(), result);
        assert_eq!(second.try_recv().unwrap(), result);
        let (owner, mut third) = picker.subscribe();
        assert!(owner);
        picker.settle(Ok(None));
        assert_eq!(third.try_recv().unwrap(), Ok(None));
    }
}
