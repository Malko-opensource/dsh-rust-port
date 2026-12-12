//! Boot IPC settles after the primary document has navigated and the shell has
//! selected the workspace for a specific, still-live native Host.
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Manager, Webview};
use tokio::sync::watch;

#[derive(Clone, Default)]
enum Delivery {
    #[default]
    Waiting,
    Ready(Arc<()>),
    Failed(String),
    Closed,
}

#[derive(Default)]
pub(crate) struct Readiness(watch::Sender<Delivery>);

impl Readiness {
    fn publish(&self, value: Delivery) {
        self.0.send_if_modified(|current| {
            if matches!(current, Delivery::Closed)
                || matches!(&value, Delivery::Ready(_)) && !matches!(current, Delivery::Waiting)
            {
                return false;
            }
            *current = value;
            true
        });
    }

    async fn wait(&self) -> Result<Arc<()>, String> {
        let mut state = self.0.subscribe();
        let settled = state
            .wait_for(|v| !matches!(v, Delivery::Waiting))
            .await
            .expect("the startup owner retains its sender");
        match &*settled {
            Delivery::Ready(instance) => Ok(instance.clone()),
            Delivery::Failed(message) => Err(message.clone()),
            Delivery::Closed => Err("Desktop Host is unavailable".into()),
            Delivery::Waiting => unreachable!(),
        }
    }
}

pub(crate) struct Startup {
    initial_data: Mutex<Option<PathBuf>>,
    readiness: Readiness,
    navigation: watch::Sender<u64>,
}

impl Startup {
    pub(crate) fn new(data: PathBuf) -> Self {
        Self {
            initial_data: Mutex::new(Some(data)),
            readiness: Readiness::default(),
            navigation: watch::channel(0).0,
        }
    }
}

pub(crate) fn invalidate_document(owner: &impl Manager<tauri::Wry>) {
    if let Some(start) = owner.try_state::<Startup>() {
        start
            .navigation
            .send_modify(|generation| *generation = generation.wrapping_add(1));
    }
}

pub(crate) fn starting(app: &AppHandle) {
    crate::welcome_flow::retire(app);
    crate::shell_window::withhold(app);
    if let Some(start) = app.try_state::<Startup>() {
        start.readiness.publish(Delivery::Waiting);
    }
}

pub(crate) fn failed(app: &AppHandle, message: &str) {
    if let Some(start) = app.try_state::<Startup>() {
        start
            .readiness
            .publish(Delivery::Failed(message.to_owned()));
    }
}

pub(crate) fn close(app: &AppHandle) {
    crate::welcome_flow::retire(app);
    if let Some(start) = app.try_state::<Startup>() {
        start.readiness.publish(Delivery::Closed);
    }
}

fn record_workspace_failure(app: &AppHandle) {
    if let Err(error) = crate::update_journal::action(app, ported_runtime::desktop_update_journal::Action::WorkspaceFailed) {
        eprintln!("desktop update journal: {error}");
    }
}

pub(crate) fn navigated(app: &AppHandle) {
    let Some(start) = app.try_state::<Startup>() else {
        return;
    };
    let Some(data) = start.initial_data.lock().unwrap().take() else {
        return;
    };
    if crate::quit::approved(app) {
        return;
    }
    #[cfg(windows)]
    if crate::startup_recovery::active(app) {
        return;
    }
    let startup = app.state::<crate::backend::Backend>().start();
    let owner = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(failure) = startup.await {
            record_workspace_failure(&owner);
            failed(&owner, &failure.message_string());
            crate::shell_window::open_development_tools(&owner);
            return;
        }
        let Ok(host) = crate::backend::access(&owner) else {
            return;
        };
        let attempt = host.instance.clone();
        let selected = crate::welcome_flow::select(&owner, host, data).await;
        if !crate::quit::approved(&owner)
            && crate::backend::access(&owner)
                .is_ok_and(|current| Arc::ptr_eq(&attempt, &current.instance))
        {
            let selected = selected.and_then(|()| crate::update_journal::action(
                &owner, ported_runtime::desktop_update_journal::Action::WorkspaceReady,
            ));
            if let Err(error) = selected {
                record_workspace_failure(&owner);
                selection_failed(&owner, error);
            }
        }
        crate::shell_window::open_development_tools(&owner);
    });
}

pub(crate) fn restore_after_install_failure(app: &AppHandle) -> Result<(), String> {
    let window = app.get_webview("main").ok_or("Workspace window is unavailable")?;
    let data = app.path().app_data_dir().map_err(|error| error.to_string())?;
    *app.state::<Startup>().initial_data.lock().unwrap() = Some(data);
    window.reload().map_err(|error| error.to_string())
}

pub(crate) fn selected(app: &AppHandle, instance: Arc<()>) {
    app.state::<Startup>()
        .readiness
        .publish(Delivery::Ready(instance));
}

pub(crate) fn selection_failed(app: &AppHandle, error: String) {
    failed(app, &error);
    #[cfg(windows)]
    crate::startup_recovery::report(
        app,
        ported_runtime::desktop_recovery::CrashSource::Main,
        error,
    );
    #[cfg(not(windows))]
    {
        eprintln!("Unable to select the initial window: {error}");
        app.exit(1);
    }
}

fn observe_navigation(view: &Webview) -> Result<watch::Receiver<u64>, String> {
    let startup = view
        .try_state::<Startup>()
        .ok_or("Desktop Host is unavailable")?;
    Ok(startup.navigation.subscribe())
}

pub(crate) async fn directory_picker_operation<T: Send + 'static>(
    view: &Webview,
    host: &crate::backend::HostUse,
    operation: impl FnOnce(&std::path::Path, &dyn Fn() -> bool) -> Result<T, String> + Send + 'static,
) -> Result<Option<T>, String> {
    let mut navigation = observe_navigation(view)?;
    let document = navigation.clone();
    let home = host.directory_picker_home.clone();
    let task = host.blocking(move || {
        operation(&home, &|| document.has_changed().unwrap_or(true))
    });
    tokio::select! {
        biased;
        _ = navigation.changed() => Ok(None),
        result = task => {
            if view.get_webview("main").is_none() {
                return Ok(None);
            }
            let current = crate::backend::access(view)?;
            if !Arc::ptr_eq(&current.instance, &host.instance) {
                return Ok(None);
            }
            result.map_err(|error| error.to_string())?.map(Some)
        }
    }
}

async fn ready_host(
    view: &Webview,
    navigation: &mut watch::Receiver<u64>,
) -> Result<crate::backend::HostUse, String> {
    let owner = view
        .try_state::<Startup>()
        .ok_or("Desktop Host is unavailable")?;
    let instance = tokio::select! {
        biased;
        _ = navigation.changed() => return Err("Workspace document changed during startup".into()),
        ready = owner.readiness.wait() => ready?,
    };
    let host = crate::backend::access(view)?;
    if !Arc::ptr_eq(&instance, &host.instance) {
        return Err("Desktop Host is unavailable".into());
    }
    Ok(host)
}

// Older packaged clients ask only for the graph and still share the real startup.
pub(crate) async fn graph(view: &Webview) -> Result<serde_json::Value, String> {
    if view.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let mut navigation = observe_navigation(view)?;
    Ok(ready_host(view, &mut navigation)
        .await?
        .module_bootstrap
        .clone())
}

/// `GET /api/experimental-inspector/bootstrap` (host/plugin.ts `bootstrapResponse`) for the
/// packaged Client: wait until the Host is ready, then answer the running inspector's Client
/// bootstrap, or `null` (the route's 503) when the profile does not enable it or it failed to
/// start. A navigation abandons the wait and answers `null`, as the abandoned route answered
/// 503. The Client calls it at start and on every `connection/reset`.
#[tauri::command]
pub(crate) async fn experimental_inspector_bootstrap(
    webview: Webview,
) -> Result<Option<serde_json::Value>, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let mut navigation = observe_navigation(&webview)?;
    let witness = navigation.clone();
    let host = match ready_host(&webview, &mut navigation).await {
        Ok(host) => host,
        // The browser abandoned the pinned request on navigation, which the route answered 503.
        Err(_) if witness.has_changed().unwrap_or(true) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(host
        .inspector
        .as_ref()
        .map(|inspector| inspector.endpoint.client.clone()))
}

#[tauri::command]
pub(crate) async fn shell_boot_ready(
    webview: Webview,
    token: String,
    document_id: String,
) -> Result<serde_json::Value, String> {
    #[cfg(windows)]
    {
        if !webview
            .url()
            .is_ok_and(|url| matches!(url.path(), "/" | "/index.html"))
        {
            return Err("Unknown workspace window".into());
        }
        let mut navigation = observe_navigation(&webview)?;
        crate::renderer_diagnostics::verify_document(&webview, &token, &document_id).await?;
        let host = ready_host(&webview, &mut navigation).await?;
        crate::renderer_diagnostics::verify_document(&webview, &token, &document_id).await?;
        let current = crate::backend::access(&webview)?;
        if !Arc::ptr_eq(&current.instance, &host.instance) {
            return Err("Desktop Host is unavailable".into());
        }
        Ok(serde_json::json!({ "carrier": "packaged", "injections": &host.injections }))
    }
    #[cfg(not(windows))]
    {
        let _ = (webview, token, document_id);
        Err("Unknown workspace window".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn document_waits_for_workspace_selection_and_cannot_reopen_a_closed_boot() {
        let ready = Readiness::default();
        let instance = Arc::new(());
        let reader = ready.wait();
        tokio::pin!(reader);
        tokio::select! {
            biased;
            _ = &mut reader => panic!("document was released before the workspace was selected"),
            _ = std::future::ready(()) => {}
        }
        ready.publish(Delivery::Ready(instance.clone()));
        assert!(Arc::ptr_eq(&reader.await.unwrap(), &instance));
        ready.publish(Delivery::Waiting);
        ready.publish(Delivery::Failed("startup failed".into()));
        assert_eq!(ready.wait().await.unwrap_err(), "startup failed");
        ready.publish(Delivery::Ready(instance.clone()));
        assert_eq!(ready.wait().await.unwrap_err(), "startup failed");
        ready.publish(Delivery::Closed);
        ready.publish(Delivery::Ready(instance));
        assert_eq!(
            ready.wait().await.unwrap_err(),
            "Desktop Host is unavailable"
        );
    }
}
