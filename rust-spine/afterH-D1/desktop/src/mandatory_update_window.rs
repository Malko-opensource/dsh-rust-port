//! Own the mandatory-update document and its restricted bridge.
use ported_runtime::desktop_locale::{self, DesktopLocale};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Mutex;
use tauri::{
    AppHandle, Manager, Url, Webview, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window,
};

const DOCUMENT: &str = "mandatory-update.html";
const EVENT: &str = "desktop:mandatory-update-status";

struct OpenSurface {
    label: String,
    owner: Window,
    disabled_owner: bool,
}

#[derive(Default)]
pub(crate) struct Surface {
    open: Mutex<Option<OpenSurface>>,
    action: tokio::sync::Mutex<()>,
}

fn document(url: &Url, scheme: Option<&str>) -> bool {
    let host = match scheme {
        Some(scheme) => url.scheme() == scheme && url.host_str() == Some("tauri.localhost"),
        None => url.scheme() == "tauri" && url.host_str() == Some("localhost"),
    };
    host && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.path() == "/mandatory-update.html"
}

fn change_owner(owner: &OpenSurface) {
    if owner.disabled_owner {
        let _ = owner.owner.set_enabled(true);
    }
}

fn destroy(app: &AppHandle) {
    let Some(surface) = app.try_state::<Surface>() else {
        return;
    };
    let open = surface.open.lock().unwrap().take();
    if let Some(open) = open {
        change_owner(&open);
        if let Some(window) = app.get_webview_window(&open.label) {
            let restore_focus = window.is_focused().unwrap_or(false) && !crate::quit::approved(app);
            let _ = window.destroy();
            if restore_focus && open.owner.is_visible().unwrap_or(false) {
                let _ = open.owner.set_focus();
            }
        }
    }
}

fn destroyed(app: &AppHandle, label: &str) {
    let Some(surface) = app.try_state::<Surface>() else {
        return;
    };
    let previous = {
        let mut open = surface.open.lock().unwrap();
        if open.as_ref().is_none_or(|open| open.label != label) {
            return;
        }
        open.take()
    };
    if let Some(previous) = previous {
        change_owner(&previous);
        sync(app);
    }
}

fn create(app: &AppHandle, owner: Window, locale: DesktopLocale) -> Result<(), String> {
    if !app
        .asset_resolver()
        .iter()
        .any(|(name, _)| name.trim_start_matches('/') == DOCUMENT)
    {
        return Err(format!("Missing shell document {DOCUMENT}"));
    }
    let scheme = crate::shell_window::local_scheme(app);
    let label = format!("mandatory-update-{}", uuid::Uuid::new_v4().simple());
    let builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(DOCUMENT.into()))
        .title(locale.messages.mandatoryTitle)
        .theme(owner.theme().ok())
        .inner_size(530.0, 510.0)
        .min_inner_size(375.0, 340.0)
        .visible(false)
        .skip_taskbar(true)
        .maximizable(false)
        .closable(false)
        .center()
        .disable_drag_drop_handler()
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
        .on_navigation(move |url| document(url, scheme));
    #[cfg(windows)]
    let builder = builder
        .use_https_scheme(scheme == Some("https"))
        .owner_raw(owner.hwnd().map_err(|error| error.to_string())?);
    let enabled = owner.is_enabled().map_err(|error| error.to_string())?;
    let surface = app.state::<Surface>();
    *surface.open.lock().unwrap() = Some(OpenSurface {
        label: label.clone(),
        owner: owner.clone(),
        disabled_owner: false,
    });
    let window = match builder.build() {
        Ok(window) => window,
        Err(error) => {
            destroy(app);
            return Err(error.to_string());
        }
    };
    if enabled {
        if let Err(error) = owner.set_enabled(false) {
            destroy(app);
            return Err(error.to_string());
        }
        if let Some(open) = surface.open.lock().unwrap().as_mut() {
            open.disabled_owner = true;
        }
    }
    let app_owner = app.clone();
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::CloseRequested { api, .. } if !crate::quit::approved(&app_owner) => {
            api.prevent_close();
        }
        tauri::WindowEvent::Destroyed => destroyed(&app_owner, &label),
        _ => {}
    });
    if let Err(error) = window.show() {
        destroy(app);
        return Err(error.to_string());
    }
    let _ = window.set_focus();
    Ok(())
}

pub(crate) fn sync(app: &AppHandle) {
    let driver = app.clone();
    let _ = app.run_on_main_thread(move || {
        if !crate::mandatory_policy::snapshot(&driver).is_blocking()
            || crate::quit::approved(&driver)
        {
            destroy(&driver);
            return;
        }
        #[cfg(windows)]
        if crate::startup_recovery::active(&driver) {
            destroy(&driver);
            return;
        }
        let Some(owner) = driver.get_window("main") else {
            return;
        };
        if !owner.is_visible().unwrap_or(false) {
            return;
        }
        if surface_window(&driver).is_some() {
            return;
        }
        destroy(&driver);
        let locale = desktop_locale::resolve(crate::shell_tray::current_language(&driver));
        if let Err(error) = create(&driver, owner, locale) {
            #[cfg(windows)]
            crate::startup_recovery::report(
                &driver,
                ported_runtime::desktop_recovery::CrashSource::Renderer,
                error,
            );
            #[cfg(not(windows))]
            eprintln!("Mandatory update window: {error}");
        }
    });
}

fn surface_window(app: &AppHandle) -> Option<WebviewWindow> {
    let label = app
        .try_state::<Surface>()?
        .open
        .lock()
        .ok()?
        .as_ref()?
        .label
        .clone();
    app.get_webview_window(&label)
}

pub(crate) fn focus(app: &AppHandle) -> bool {
    if !crate::mandatory_policy::snapshot(app).is_blocking() {
        return false;
    }
    let Some((owner, window)) = app.try_state::<Surface>().and_then(|surface| {
        let open = surface.open.lock().ok()?;
        let open = open.as_ref()?;
        Some((open.owner.clone(), app.get_webview_window(&open.label)?))
    }) else {
        return false;
    };
    if owner.is_minimized().unwrap_or(false) {
        let _ = owner.unminimize();
    }
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    true
}

pub(crate) fn dispose(app: &AppHandle) {
    let driver = app.clone();
    let _ = app.run_on_main_thread(move || destroy(&driver));
}

#[derive(Clone, Serialize)]
pub(crate) struct Status {
    locale: DesktopLocale,
    policy: crate::mandatory_policy::PolicyState,
    update: Value,
}

fn view(app: &AppHandle, update: Value) -> Status {
    Status {
        locale: desktop_locale::resolve(crate::shell_tray::current_language(app)),
        policy: crate::mandatory_policy::snapshot(app),
        update,
    }
}

pub(crate) fn publish(app: &AppHandle, update: &Value) {
    let Some(window) = surface_window(app) else {
        return;
    };
    if !window
        .url()
        .is_ok_and(|url| document(&url, crate::shell_window::local_scheme(app)))
    {
        return;
    }
    let Ok(payload) = serde_json::to_string(&view(app, update.clone())) else {
        return;
    };
    let script = format!(
        "window.dispatchEvent(new CustomEvent({event}, {{detail: JSON.parse({payload})}}));",
        event = serde_json::json!(EVENT),
        payload = serde_json::json!(payload),
    );
    let _ = window.eval(script);
}

pub(super) fn admitted(view: &Webview) -> Result<(), String> {
    let app = view.app_handle();
    let allowed = !crate::quit::approved(app)
        && crate::mandatory_policy::snapshot(app).is_blocking()
        && view
            .url()
            .is_ok_and(|url| document(&url, crate::shell_window::local_scheme(app)))
        && surface_window(app).is_some_and(|owner| owner.label() == view.label());
    if allowed {
        Ok(())
    } else {
        Err("Mandatory update document is unavailable".into())
    }
}

#[tauri::command]
pub(crate) fn mandatory_update_status(webview: Webview) -> Result<Status, String> {
    admitted(&webview)?;
    let app = webview.app_handle();
    Ok(view(app, crate::update_feed::presentation(app)))
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Action {
    Refresh,
    Download,
    Install,
    Page,
}

#[tauri::command]
pub(crate) async fn mandatory_update_action(
    webview: Webview,
    action: Action,
    version: Option<String>,
) -> Result<(), String> {
    admitted(&webview)?;
    let app = webview.app_handle().clone();
    let surface = app.state::<Surface>();
    let _action = surface.action.lock().await;
    admitted(&webview)?;
    match action {
        Action::Refresh => {
            let (_, ordinary) = tokio::join!(
                crate::mandatory_policy::check(&app),
                crate::update_feed::check(&app, true)
            );
            ordinary
        }
        Action::Download => {
            let offer = crate::update_feed::confirmed_offer(&app)
                .filter(|offer| version.as_deref() == Some(offer.version.as_str()))
                .ok_or("The requested update is no longer available")?;
            crate::update_feed::download(&app, offer).await
        }
        Action::Install => {
            let version = version.ok_or("The confirmed installer version is required")?;
            if crate::update_feed::install(webview, true, Some(version)).await? {
                Ok(())
            } else {
                Err("No prepared update is available".into())
            }
        }
        Action::Page => {
            let page =
                crate::mandatory_policy::allowed_page(&app).ok_or("No allowed update page")?;
            tauri::async_runtime::spawn_blocking(move || {
                open::that(page).map_err(|error| error.to_string())
            })
            .await
            .map_err(|error| error.to_string())?
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owned_shell_document_matches() {
        for (url, scheme, allow) in [
            ("tauri://localhost/mandatory-update.html", None, true),
            (
                "https://tauri.localhost/mandatory-update.html",
                Some("https"),
                true,
            ),
            (
                "http://tauri.localhost/mandatory-update.html",
                Some("https"),
                false,
            ),
            ("https://tauri.localhost/index.html", Some("https"), false),
            (
                "https://tauri.localhost/mandatory-update.html?x=1",
                Some("https"),
                false,
            ),
            (
                "https://tauri.localhost.test/mandatory-update.html",
                Some("https"),
                false,
            ),
        ] {
            assert_eq!(document(&Url::parse(url).unwrap(), scheme), allow);
        }
    }
}
