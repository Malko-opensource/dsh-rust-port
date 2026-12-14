//! The welcome window and the workspace share a Host. The decision to skip
//! welcome lasts for this process only, including a cancelled quit.
use crate::{
    backend, quit, renderer_startup, shell_theme, shell_tray, shell_window, welcome_window,
};
use ported_runtime::desktop_locale::DesktopLocale;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Manager, Webview};

#[derive(Default)]
struct Selected {
    host: Option<Arc<()>>,
    workspace: bool,
    window: Option<Arc<()>>,
    locale: Option<DesktopLocale>,
}

impl Selected {
    fn owns(&self, host: &Arc<()>) -> bool {
        self.host
            .as_ref()
            .is_some_and(|value| Arc::ptr_eq(value, host))
    }
    fn owns_window(&self, host: &Arc<()>, window: &Arc<()>) -> bool {
        self.owns(host)
            && !self.workspace
            && self
                .window
                .as_ref()
                .is_some_and(|value| Arc::ptr_eq(value, window))
    }
}

#[derive(Default)]
pub(crate) struct Selection(Mutex<Selected>);

pub(crate) fn waiting_for_welcome(app: &AppHandle) -> bool {
    app.try_state::<Selection>().is_some_and(|state| {
        let selected = state.0.lock().unwrap();
        selected.host.is_some() && !selected.workspace
    })
}

pub(crate) fn retire(app: &AppHandle) {
    if let Some(state) = app.try_state::<Selection>() {
        let had_window = {
            let mut choice = state.0.lock().unwrap();
            choice.host = None;
            choice.locale = None;
            choice.window.take().is_some()
        };
        if had_window {
            welcome_window::close(app);
        }
    }
}

fn stopped(app: &AppHandle) -> bool {
    #[cfg(windows)]
    if crate::startup_recovery::active(app) {
        return true;
    }
    quit::approved(app)
}

fn live(app: &AppHandle, instance: &Arc<()>) -> Result<backend::HostUse, String> {
    let host = backend::access(app)?;
    if stopped(app) || !Arc::ptr_eq(instance, &host.instance) {
        return Err("Desktop Host is unavailable".into());
    }
    Ok(host)
}

/// A UI-thread round trip; `admission` is released before it (see
/// [`backend::ui_round_trip`]), and `work` re-admits on the UI thread.
async fn on_ui<T: Send + 'static>(
    app: &AppHandle,
    admission: backend::HostUse,
    work: impl FnOnce(&AppHandle) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let owner = app.clone();
    backend::ui_round_trip(
        Some(admission),
        |job| app.run_on_main_thread(job).map_err(|e| e.to_string()),
        move || work(&owner),
    )
    .await
}

pub(crate) async fn select(
    app: &AppHandle,
    host: backend::HostUse,
    data: PathBuf,
) -> Result<(), String> {
    let service = host.welcome.clone()?;
    let state = host
        .blocking(move || service.read())
        .await
        .map_err(|e| e.to_string())??;
    let instance = host.instance.clone();
    let this_host = instance.clone();
    let welcome = on_ui(app, host, move |app| {
        let host = live(app, &this_host)?;
        shell_theme::apply(app, state.theme_preference)?;
        let locale = shell_tray::select_language(app, state.locale_preference.as_deref())?;
        if cfg!(windows) {
            if let Err(error) = shell_tray::install(app, data) {
                eprintln!("Unable to create the Windows tray: {error}");
            }
        }
        let needs_welcome = {
            let control = app.state::<Selection>();
            let mut choice = control.0.lock().unwrap();
            choice.host = Some(this_host);
            choice.locale = Some(locale);
            !choice.workspace && state.needs_welcome()
        };
        if needs_welcome {
            #[cfg(windows)]
            app.state::<shell_window::Primary>().restart_focus.choose_welcome();
        } else {
            enter(app, &host, None)?;
        }
        Ok(needs_welcome)
    })
    .await?;
    if welcome {
        open(app, &instance).await?;
    }
    // The original boot IPC settles once the initial window has loaded. Its
    // hidden workspace is allowed to finish booting behind the welcome window.
    live(app, &instance)?;
    renderer_startup::selected(app, instance);
    Ok(())
}

fn enter(app: &AppHandle, host: &backend::HostUse, window: Option<&Arc<()>>) -> Result<(), String> {
    let from_welcome = {
        let control = app.state::<Selection>();
        let mut choice = control.0.lock().unwrap();
        if !choice.owns(&host.instance)
            || window.is_some_and(|w| !choice.owns_window(&host.instance, w))
        {
            return Err("desktop welcome: window is no longer active".into());
        }
        choice.workspace = true;
        choice.window.take().is_some()
    };
    shell_window::admit(app, host.theme_bootstrap.as_ref());
    if from_welcome {
        if let Some(view) = app.get_webview("main") {
            let win = view.window();
            if !win.is_visible().map_err(|e| e.to_string())? {
                win.show().map_err(|e| e.to_string())?;
            }
            win.set_focus().map_err(|e| e.to_string())?;
            welcome_window::close(app);
            if shell_window::primary_document(&view) {
                view.eval(include_str!("welcome_focus.js"))
                    .map_err(|e| e.to_string())?;
            }
        } else {
            welcome_window::close(app);
            shell_window::create(app).map_err(|e| e.to_string())?;
        }
        if window.is_some() {
            shell_window::open_development_tools(app);
        }
    }
    Ok(())
}

async fn open(app: &AppHandle, instance: &Arc<()>) -> Result<(), String> {
    live(app, instance)?;
    let (window, locale) = {
        let control = app.state::<Selection>();
        let mut choice = control.0.lock().unwrap();
        if !choice.owns(instance) || choice.workspace || choice.window.is_some() {
            return Ok(());
        }
        let locale = choice.locale.ok_or("desktop welcome: locale unavailable")?;
        let window = Arc::new(());
        choice.window = Some(window.clone());
        (window, locale)
    };
    let app_owner = app.clone();
    let host_owner = instance.clone();
    let window_owner = window.clone();
    let operations: welcome_window::Operations = Arc::new(move |action| {
        let app = app_owner.clone();
        let id = host_owner.clone();
        let window = window_owner.clone();
        Box::pin(async move { handle(&app, id, window, action).await })
    });
    let result = welcome_window::open(app, locale, operations, || {
        app.state::<Selection>().0.lock().unwrap().owns_window(instance, &window)
    }).await;
    let control = app.state::<Selection>();
    let mut choice = control.0.lock().unwrap();
    if !choice.owns_window(instance, &window) {
        return Ok(());
    }
    if result.is_err() {
        choice.window = None;
    }
    result
}

fn admitted(
    app: &AppHandle,
    instance: &Arc<()>,
    window: &Arc<()>,
) -> Result<backend::HostUse, String> {
    let host = live(app, instance)?;
    if !app
        .state::<Selection>()
        .0
        .lock()
        .unwrap()
        .owns_window(instance, window)
    {
        return Err("desktop welcome: window is no longer active".into());
    }
    Ok(host)
}

async fn handle(
    app: &AppHandle,
    instance: Arc<()>,
    window: Arc<()>,
    action: welcome_window::Action,
) -> Result<Value, String> {
    use welcome_window::Action;
    let host = admitted(app, &instance, &window)?;
    match action {
        Action::SaveApiKey(value) => {
            let Ok(service) = host.welcome.clone() else {
                return Ok(json!({"ok":false}));
            };
            if !host
                .blocking(move || service.save(&value))
                .await
                .map_err(|e| e.to_string())?
            {
                return Ok(json!({"ok":false}));
            }
            on_ui(app, host, move |app| {
                let host = admitted(app, &instance, &window)?;
                enter(app, &host, Some(&window))
            })
            .await?;
            Ok(json!({"ok":true}))
        }
        Action::Skip => {
            on_ui(app, host, move |app| {
                let host = admitted(app, &instance, &window)?;
                enter(app, &host, Some(&window))
            })
            .await?;
            Ok(Value::Null)
        }
        Action::Closed => {
            on_ui(app, host, move |app| {
                admitted(app, &instance, &window)?;
                app.state::<Selection>().0.lock().unwrap().window = None;
                #[cfg(target_os = "macos")]
                if let Some(main) = app.get_window("main") {
                    main.destroy().map_err(|e| e.to_string())?;
                }
                #[cfg(not(target_os = "macos"))]
                quit::request(app, 0);
                Ok(())
            })
            .await?;
            Ok(Value::Null)
        }
        Action::AnalyticsEnabled => {
            let service = host.welcome.clone()?;
            let enabled = host
                .blocking(move || service.analytics_enabled())
                .await
                .map_err(|e| e.to_string())?
                .unwrap_or(false);
            admitted(app, &instance, &window)?;
            Ok(Value::Bool(enabled))
        }
        Action::TakeNotice => Ok(Value::Null),
        Action::Start => Err("desktop welcome: account sign-in service unavailable".into()),
        Action::Cancel(_) => {
            // No local attempt has been started. The source returns the current
            // safe projection when a cancel id does not match a live attempt.
            let service = host.welcome.clone()?;
            let view = host
                .blocking(move || service.account_view())
                .await
                .map_err(|e| e.to_string())??;
            admitted(app, &instance, &window)?;
            Ok(view)
        }
        Action::CopyLink(_) => Err("desktop welcome: login link is unavailable".into()),
        // Like the original track() wrapper, a missing report sink cannot interrupt onboarding.
        Action::Analytics { .. } => Ok(Value::Null),
    }
}

pub(crate) fn restore(app: &AppHandle) {
    if stopped(app) || !waiting_for_welcome(app) || welcome_window::focus(app) {
        return;
    }
    let control = app.state::<Selection>();
    let instance = control.0.lock().unwrap().host.clone();
    if let Some(instance) = instance {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(error) = open(&app, &instance).await {
                if live(&app, &instance).is_ok() {
                    renderer_startup::selection_failed(&app, error);
                }
            }
        });
    }
}

#[tauri::command]
pub(crate) async fn shell_onboarding_api_key(
    webview: Webview,
    token: String,
    document_id: String,
) -> Result<bool, String> {
    shell_window::verify_primary_document(&webview, &token, &document_id).await?;
    let host = backend::access(&webview)?;
    let service = host.welcome.clone()?;
    let state = host
        .blocking(move || service.read())
        .await
        .map_err(|e| e.to_string())??;
    shell_window::verify_primary_document(&webview, &token, &document_id).await?;
    live(webview.app_handle(), &host.instance)?;
    Ok(state.has_api_key)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_reopened_window_and_a_replaced_host_reject_retired_owners() {
        let host = Arc::new(());
        let window = Arc::new(());
        let mut selected = Selected {
            host: Some(host.clone()),
            window: Some(window.clone()),
            ..Default::default()
        };
        assert!(selected.owns_window(&host, &window));
        selected.window = Some(Arc::new(()));
        assert!(!selected.owns_window(&host, &window));
        let current = selected.window.as_ref().unwrap().clone();
        assert!(!selected.owns_window(&Arc::new(()), &current));
        selected.workspace = true;
        assert!(!selected.owns_window(&host, &current));
    }
}
