use ported_runtime::shortcut_preferences::{GuestShortcutSettings, Preferences, Snapshot};
use serde_json::Value;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex, RwLock,
};
use tauri::{Emitter, Manager, Webview};

pub(crate) struct ShortcutHost {
    preferences: Mutex<Preferences>,
    guest_settings: RwLock<Arc<GuestShortcutSettings>>,
    generation: AtomicU64,
    operations: tokio::sync::Mutex<()>,
}

impl ShortcutHost {
    pub(crate) fn new(preferences: Preferences) -> Self {
        Self {
            guest_settings: RwLock::new(Arc::new(preferences.guest_settings())),
            preferences: Mutex::new(preferences),
            generation: AtomicU64::new(0),
            operations: Default::default(),
        }
    }
    #[cfg(windows)]
    pub(crate) fn guest_settings(&self) -> Arc<GuestShortcutSettings> {
        self.guest_settings
            .read()
            .expect("shortcut state poisoned")
            .clone()
    }
    fn refresh_guests(&self, prefs: &Preferences) {
        *self
            .guest_settings
            .write()
            .expect("shortcut state poisoned") = Arc::new(prefs.guest_settings());
    }
    pub(crate) fn reset(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        let mut prefs = self.preferences.lock().expect("shortcut storage poisoned");
        prefs.detach();
        self.refresh_guests(&prefs);
    }
}

fn authorize(webview: &Webview) -> Result<Arc<ShortcutHost>, String> {
    if !crate::shell_window::primary_document(webview) {
        return Err("desktop shortcuts: rejected sender".into());
    }
    Ok(webview.state::<Arc<ShortcutHost>>().inner().clone())
}

async fn access<T: Send + 'static>(
    view: Webview,
    f: impl FnOnce(&mut Preferences, &Webview) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let host = authorize(&view)?;
    let generation = host.generation.load(Ordering::Acquire);
    let _ordered = host.operations.lock().await;
    let inner = host.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut prefs = inner
            .preferences
            .lock()
            .map_err(|_| "Shortcut storage closed")?;
        if generation != inner.generation.load(Ordering::Acquire) {
            return Err("Shortcut document closed".into());
        }
        let result = f(&mut prefs, &view);
        inner.refresh_guests(&prefs);
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

fn publish(view: &Webview, snapshot: &Snapshot) {
    if !crate::shell_window::primary_document(view) {
        return;
    }
    let _ = view.emit_to(
        tauri::EventTarget::webview("main"),
        crate::shortcut_ipc::CHANGED,
        snapshot,
    );
}

#[tauri::command]
pub(crate) async fn shortcuts_get(
    webview: Webview,
    definitions: Value,
) -> Result<Snapshot, String> {
    access(webview, move |prefs, view| {
        prefs.get(&definitions, |s| publish(view, s))
    })
    .await
}

#[tauri::command]
pub(crate) async fn shortcuts_edit(
    webview: Webview,
    edit: Value,
    revision: String,
) -> Result<Value, String> {
    access(webview, move |prefs, view| {
        prefs.edit(&edit, &revision, |s| publish(view, s))
    })
    .await
}

#[tauri::command]
pub(crate) async fn shortcuts_recording(webview: Webview, active: crate::electron_ipc_contracts::shortcuts_recording::Active) -> Result<crate::electron_ipc_contracts::shortcuts_recording::Reply, String> {
    access(webview, move |prefs, _| {
        prefs.recording = active;
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) fn shortcuts_platform(webview: Webview) -> Result<&'static str, String> {
    authorize(&webview)?;
    Ok(ported_runtime::host_environment::platform())
}

#[tauri::command]
pub(crate) async fn shortcuts_close_window(
    webview: Webview,
    revision: String,
) -> Result<(), String> {
    let host = authorize(&webview)?;
    let window = webview.window();
    let (reply, receive) = tokio::sync::oneshot::channel();
    webview
        .run_on_main_thread(move || {
            let result = (|| {
                let permitted = {
                    let prefs = host
                        .preferences
                        .lock()
                        .map_err(|_| "Shortcut storage closed".to_owned())?;
                    !prefs.recording && prefs.active_revision() == Some(revision.as_str())
                };
                if permitted
                    && window.is_focused().map_err(|e| e.to_string())?
                    && window.is_enabled().map_err(|e| e.to_string())?
                {
                    window.close().map_err(|e| e.to_string())?;
                }
                Ok(())
            })();
            let _ = reply.send(result);
        })
        .map_err(|e| e.to_string())?;
    receive
        .await
        .map_err(|_| "Shortcut window closed".to_owned())?
}
