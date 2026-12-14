//! The welcome document owns a single, replaceable operation channel. Its native
//! top-level window is independent of the workspace window.
use ported_runtime::desktop_locale::DesktopLocale;
use crate::electron_ipc_bodies as guard;
use serde_json::{json, Value};
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Manager, Url, Webview, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::oneshot;
use uuid::Uuid;

#[path = "welcome_window_contract.rs"]
mod source;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod windows;

pub(crate) enum Action {
    AnalyticsEnabled,
    Analytics { name: String, attributes: Value },
    TakeNotice,
    SaveApiKey(String),
    Skip,
    Start,
    Cancel(String),
    CopyLink(String),
    Closed,
}
pub(crate) type Operations = Arc<
    dyn Fn(Action) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> + Send + Sync,
>;

struct Owner {
    label: String,
    proof: Uuid,
    operations: Operations,
    pending: Option<oneshot::Sender<Result<(), String>>>,
    hidden: bool,
}
#[derive(Default)]
pub(crate) struct Welcome(Mutex<Option<Owner>>);

fn document(url: &Url, scheme: Option<&str>) -> bool {
    url.scheme() == scheme.unwrap_or("tauri")
        && crate::shell_navigation::route(url, scheme) == crate::shell_navigation::Route::App
        && url.path().strip_prefix('/') == Some(source::DOCUMENT)
        && url.query().is_none()
        && url.fragment().is_none()
}
fn owned(app: &AppHandle, label: &str) -> bool {
    app.state::<Welcome>()
        .0
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|w| w.label == label)
}
fn active(app: &AppHandle) -> Option<String> {
    let state = app.try_state::<Welcome>()?;
    let result = state
        .0
        .lock()
        .unwrap()
        .as_ref()
        .map(|owner| owner.label.clone());
    result
}
impl Owner {
    fn settle(&mut self, result: Result<(), String>) {
        if let Some(sender) = self.pending.take() {
            let _ = sender.send(result);
        }
    }
}
impl Welcome {
    fn claim(&self, owner: Owner, valid: impl FnOnce() -> bool) -> Result<Option<Owner>, ()> {
        let mut slot = self.0.lock().unwrap();
        if !valid() {
            return Err(());
        }
        Ok(slot.replace(owner))
    }

    fn take(&self, label: &str) -> Option<Owner> {
        let mut slot = self.0.lock().unwrap();
        if slot.as_ref().is_some_and(|o| o.label == label) {
            slot.take()
        } else {
            None
        }
    }
    fn waiting(&self, label: &str) -> Option<bool> {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .filter(|o| o.label == label && o.pending.is_some())
            .map(|o| !o.hidden)
    }
    fn finish(&self, label: &str) -> Option<Operations> {
        let mut slot = self.0.lock().unwrap();
        let owner = slot
            .as_mut()
            .filter(|o| o.label == label && o.pending.is_some())?;
        owner.settle(Ok(()));
        (!owner.hidden).then(|| owner.operations.clone())
    }
}
fn destroy(app: &AppHandle, mut owner: Owner, result: Result<(), String>) {
    owner.settle(result);
    if let Some(win) = app.get_webview_window(&owner.label) {
        let _ = win.destroy();
    }
}
fn failed(app: &AppHandle, label: &str, error: String) {
    if let Some(owner) = app.state::<Welcome>().take(label) {
        #[cfg(windows)]
        if owner.pending.is_none() {
            crate::startup_recovery::report(
                app,
                ported_runtime::desktop_recovery::CrashSource::Renderer,
                error.clone(),
            );
        }
        destroy(app, owner, Err(error));
    }
}
fn closed(app: &AppHandle, label: &str) {
    if let Some(mut owner) = app.state::<Welcome>().take(label) {
        owner.settle(Ok(()));
        tauri::async_runtime::spawn((owner.operations)(Action::Closed));
    }
}
fn loaded(app: &AppHandle, label: &str) {
    let state = app.state::<Welcome>();
    let Some(show) = state.waiting(label) else {
        return;
    };
    let Some(win) = app.get_webview_window(label) else {
        return;
    };
    // Showing and focusing can synchronously dispatch native window events.
    // Each window label is unique; callbacks below may revoke this one.
    if show {
        if let Err(error) = win.show() {
            failed(app, label, error.to_string());
            return;
        }
        if state.waiting(label) == Some(true) {
            if let Err(error) = win.set_focus() {
                failed(app, label, error.to_string());
                return;
            }
        }
    }
    if let Some(operation) = state.finish(label) {
        // A focus request can arrive while the document is completing hidden.
        if !show {
            let _ = win.show();
            let _ = win.set_focus();
        }
        tauri::async_runtime::spawn(operation(Action::Analytics {
            name: "auth_page_view".into(),
            attributes: json!({}),
        }));
    } else {
        // A close, replacement or quit can arrive during a native show/focus.
        let _ = win.hide();
    }
}

/// Restore the current welcome window, even after the quit UI temporarily hid it.
/// A second activation during load focuses the same window when it becomes ready.
pub(crate) fn focus(app: &AppHandle) -> bool {
    let Some(state) = app.try_state::<Welcome>() else {
        return false;
    };
    let mut slot = state.0.lock().unwrap();
    let Some(owner) = slot.as_mut() else {
        return false;
    };
    owner.hidden = false;
    if owner.pending.is_some() {
        return true;
    }
    let label = owner.label.clone();
    let operation = owner.operations.clone();
    drop(slot);
    if let Some(win) = app.get_webview_window(&label) {
        if !win.is_visible().unwrap_or(true) {
            tauri::async_runtime::spawn(operation(Action::Analytics {
                name: "auth_page_view".into(),
                attributes: json!({}),
            }));
        }
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return true;
    }
    false
}
pub(crate) fn hide(app: &AppHandle) {
    let Some(state) = app.try_state::<Welcome>() else {
        return;
    };
    let label = state.0.lock().unwrap().as_mut().map(|w| {
        w.hidden = true;
        w.label.clone()
    });
    if let Some(win) = label.and_then(|l| app.get_webview_window(&l)) {
        let _ = win.hide();
    }
}
pub(crate) fn close(app: &AppHandle) {
    let Some(state) = app.try_state::<Welcome>() else {
        return;
    };
    let owner = state.0.lock().unwrap().take();
    if let Some(owner) = owner {
        destroy(app, owner, Ok(()));
    }
}
pub(crate) fn account_state(app: &AppHandle, state: &Value) {
    if let Some(win) = active(app).and_then(|label| app.get_webview_window(&label)) {
        // Serialize as a JSON string and parse in the document. This also preserves
        // data keys with special meanings in JavaScript object literals.
        let data = serde_json::to_string(&state.to_string()).expect("JSON string");
        let _ = win.eval(format!(
            "window[{}]?.(JSON.parse({data}))",
            json!(source::STATE)
        ));
    }
}

#[derive(Default)]
struct Navigation {
    armed: bool,
    started: bool,
    waiting: Option<Url>,
}
impl Navigation {
    fn allow(&mut self, url: &Url) -> bool {
        if self.started {
            return false;
        }
        if !self.armed {
            self.waiting = Some(url.clone());
            return false;
        }
        self.started = true;
        true
    }
    #[cfg(windows)]
    fn arm(&mut self) -> Option<Url> {
        self.armed = true;
        self.waiting.take()
    }
}
fn build(app: &AppHandle, label: &str, proof: Uuid, locale: DesktopLocale) -> Result<(), String> {
    // Tauri serves index.html when an asset is missing. Do not install the
    // credential bridge into that fallback document.
    if !app
        .asset_resolver()
        .iter()
        .any(|(key, _)| key.trim_start_matches('/') == source::DOCUMENT)
    {
        return Err(format!("desktop welcome: missing {}", source::DOCUMENT));
    }
    let scheme = crate::shell_window::local_scheme(app);
    let origin = scheme.map_or("tauri://localhost".into(), |s| {
        format!("{s}://tauri.localhost")
    });
    let init = format!(
        "{}({},{},{},{});",
        include_str!("welcome_preload.js"),
        json!(proof.to_string()),
        json!(origin),
        json!(locale),
        cfg!(windows)
    );
    let gate = Arc::new(Mutex::new(Navigation {
        armed: !cfg!(windows),
        ..Default::default()
    }));
    let navigation = gate.clone();
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(source::DOCUMENT.into()))
        .title(locale.messages.welcomeTitle)
        .inner_size(source::SIZE.0, source::SIZE.1)
        .visible(false)
        .focused(false)
        .resizable(false)
        .maximizable(false)
        .fullscreen(false)
        .center()
        .disable_drag_drop_handler()
        .initialization_script(init)
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
        .on_navigation(move |url| document(url, scheme) && navigation.lock().unwrap().allow(url));
    #[cfg(windows)]
    let builder = builder
        .decorations(false)
        .transparent(true)
        .background_color(tauri::window::Color(0, 0, 0, 0))
        .use_https_scheme(scheme == Some("https"))
        .effects(
            tauri::window::EffectsBuilder::new()
                .effect(tauri::window::Effect::Acrylic)
                .build(),
        );
    #[cfg(not(windows))]
    let builder = builder.on_page_load(move |window, page| {
        if matches!(page.event(), tauri::webview::PageLoadEvent::Finished)
            && document(page.url(), scheme)
        {
            loaded(window.app_handle(), window.label());
        }
    });
    let win = builder.build().map_err(|e| e.to_string())?;
    let owner = app.clone();
    let id = label.to_owned();
    win.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            closed(&owner, &id)
        }
    });
    if !owned(app, label) {
        let _ = win.destroy();
        return Ok(());
    }
    #[cfg(windows)]
    windows::observe(&win, gate).map_err(|e| e.to_string())?;
    Ok(())
}
pub(crate) async fn open(
    app: &AppHandle,
    locale: DesktopLocale,
    operations: Operations,
    valid: impl FnOnce() -> bool,
) -> Result<(), String> {
    let label = format!("welcome-{}", Uuid::new_v4().simple());
    let proof = Uuid::new_v4();
    let (send, receive) = oneshot::channel();
    let owner = Owner {
        label: label.clone(),
        proof,
        operations,
        pending: Some(send),
        hidden: false,
    };
    let Ok(old) = app.state::<Welcome>().claim(owner, valid) else {
        return Ok(());
    };
    if let Some(old) = old {
        destroy(app, old, Ok(()));
    }
    let shell = app.clone();
    // A close or replacement settles the waiter immediately, even if Windows
    // is still creating the controller. The eventual builder retires stale HWNDs.
    tauri::async_runtime::spawn(async move {
        let creator = shell.clone();
        let id = label.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            if owned(&creator, &id) {
                build(&creator, &id, proof, locale)
            } else {
                Ok(())
            }
        })
        .await;
        match result {
            Ok(Ok(())) => (),
            Ok(Err(error)) => failed(&shell, &label, error),
            Err(error) => failed(&shell, &label, error.to_string()),
        }
    });
    receive
        .await
        .map_err(|_| "desktop welcome: window closed during load".to_string())?
}

fn analytics(args: &[Value]) -> Result<Action, String> {
    let attrs = guard::ipc_dsh_welcome_analytics_guard_1(args.get(1))?;
    let name = args.first().and_then(Value::as_str).unwrap_or_default();
    match name {
        "auth_page_click"
            if attrs.len() == 1
                && matches!(
                    attrs.get("button_name").and_then(Value::as_str),
                    Some("sign_in" | "api-key")
                ) =>
        {
            ()
        }
        "auth_page_view" | "api_key_save_click" if attrs.is_empty() => (),
        _ => return Err(source::EVENT.into()),
    }
    Ok(Action::Analytics {
        name: name.into(),
        attributes: Value::Object(attrs.clone()),
    })
}
#[tauri::command]
pub(crate) async fn welcome_action(
    webview: Webview,
    token: String,
    channel: String,
    args: Vec<Value>,
) -> Result<Value, String> {
    let app = webview.app_handle();
    let label = webview.label();
    let proof = Uuid::parse_str(&token).map_err(|_| source::FOREIGN)?;
    if webview.window().label() != label
        || !webview
            .url()
            .is_ok_and(|u| document(&u, crate::shell_window::local_scheme(app)))
    {
        return Err(source::FOREIGN.into());
    }
    let operation = app
        .state::<Welcome>()
        .0
        .lock()
        .unwrap()
        .as_ref()
        .filter(|o| o.label == label && o.proof == proof)
        .map(|o| o.operations.clone())
        .ok_or(source::FOREIGN)?;
    let action = match channel.as_str() {
        source::ANALYTICS_ENABLED => Action::AnalyticsEnabled,
        source::ANALYTICS => analytics(&args)?,
        source::TAKE_NOTICE => Action::TakeNotice,
        source::SKIP => Action::Skip,
        source::START => Action::Start,
        source::SAVE_API_KEY => match guard::ipc_dsh_welcome_save_api_key_guard_1(args.first()) {
            Ok(value) => Action::SaveApiKey(value.to_owned()),
            Err(reply) => return Ok(reply),
        },
        source::CANCEL => Action::Cancel(guard::ipc_dsh_welcome_cancel_guard_1(args.first())?.into()),
        source::COPY_LINK => Action::CopyLink(guard::ipc_dsh_welcome_copy_link_guard_1(args.first())?.into()),
        "window-minimize" | "window-close" | "window-drag" if cfg!(windows) => {
            let window = webview.window();
            let result = match channel.as_str() {
                "window-close" => window.close(),
                "window-minimize" => window.minimize(),
                _ => window.start_dragging(),
            };
            return result.map(|_| Value::Null).map_err(|e| e.to_string());
        }
        _ => return Err(source::FOREIGN.into()),
    };
    operation(action).await
}
