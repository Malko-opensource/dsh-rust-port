use crate::{external_window_contract, quit, shell_navigation, shell_theme, shell_tray};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, Webview, WebviewWindowBuilder, Window};
#[path = "welcome_geometry.rs"]
mod onboarding;
#[path = "shell_window_contract.rs"]
mod source;
#[cfg(debug_assertions)]
#[path = "shell_devtools_contract.rs"]
mod devtools;

pub(crate) fn open_development_tools(app: &AppHandle) {
    #[cfg(debug_assertions)]
    if !quit::approved(app)
        && devtools::enabled(std::env::var_os(devtools::SWITCH).as_deref())
    {
        if let Some(view) = app.get_webview("main").filter(primary_document) {
            view.open_devtools();
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = app;
}


#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Phase {
    #[default]
    Missing,
    Loading,
    Loaded,
    Presented,
}
#[derive(Default)]
struct DisplayState {
    phase: Phase,
    onboarding: bool,
    fullscreen: Option<bool>,
    frame: Option<(u32, u32, u64)>,
}
#[derive(Default)]
pub(crate) struct Primary {
    admitted: std::sync::atomic::AtomicBool,
    state: Mutex<DisplayState>,
    #[cfg(windows)]
    pub(crate) restart_focus: source::restart_focus::Launch,
    #[cfg(windows)]
    pub(crate) proof: crate::renderer_diagnostics::PrimaryProof,
    #[cfg(not(windows))]
    theme_bootstrap: Mutex<Option<String>>,
}
fn platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    }
}
pub(crate) fn create(app: &AppHandle) -> tauri::Result<()> {
    let host = app.state::<Primary>();
    {
        let mut s = host.state.lock().unwrap();
        if s.phase != Phase::Missing {
            return Ok(());
        }
        s.phase = Phase::Loading;
    }
    let result = build(app, &host);
    if result.is_err() {
        #[cfg(windows)]
        if let Some(id) = host.proof.retire() {
            crate::renderer_diagnostics::unbind(app, id);
        }
        *host.state.lock().unwrap() = DisplayState::default();
    }
    result
}
fn primary_config(app: &AppHandle) -> &tauri::utils::config::WindowConfig {
    app.config()
        .app
        .windows
        .iter()
        .find(|cfg| cfg.label == "main")
        .expect("primary window configuration")
}
pub(crate) fn local_scheme(app: &AppHandle) -> Option<&'static str> {
    cfg!(windows).then_some(if primary_config(app).use_https_scheme {
        "https"
    } else {
        "http"
    })
}
fn build(app: &AppHandle, primary: &Primary) -> tauri::Result<()> {
    let config = primary_config(app);
    let scheme = local_scheme(app);
    let preference = *app.state::<shell_theme::Appearance>().0.lock().unwrap();
    let builder = WebviewWindowBuilder::from_config(app, config)?
        .inner_size(source::SIZE.0, source::SIZE.1)
        .min_inner_size(source::MIN_SIZE.0, source::MIN_SIZE.1)
        .theme(shell_theme::window_theme(preference))
        .visible(false);
    #[cfg(windows)]
    let id = primary.proof.install();
    #[cfg(windows)]
    let token = id.to_string();
    #[cfg(not(windows))]
    let token = "";
    // Windows caption colors follow the product palette (windowsAppearance).
    let caption = if cfg!(windows) {
        format!("{}({:?});", include_str!("windows_caption.js"), token)
    } else {
        String::new()
    };
    let initialize = format!(
        "{}({:?}); if ((location.protocol === 'tauri:' && location.host === 'localhost') || location.origin === {:?}) {{ {} {}({:?}); {} }}",
        include_str!("primary_platform.js"), platform(),
        format!("{}://tauri.localhost", scheme.unwrap_or("tauri")),
        include_str!("document_identity.js"),
        include_str!("onboarding_bridge.js"), token, caption
    );
    #[cfg(not(windows))]
    let builder = builder.initialization_script(initialize);
    #[cfg(windows)]
    let gate = std::sync::Arc::new(crate::renderer_diagnostics::InitialNavigation::default());
    #[cfg(windows)]
    let navigation = gate.clone();
    #[cfg(windows)]
    let builder = builder.initialization_script(crate::renderer_diagnostics::bootstrap(
        id,
        scheme.expect("Windows local scheme"),
        &initialize,
    ));
    #[cfg(windows)]
    let starting = app.clone();
    let main = builder
        .on_navigation(move |url| match shell_navigation::route(url, scheme) {
            shell_navigation::Route::App => {
                #[cfg(windows)]
                {
                    // NavigationStarting precedes page-load Started (ContentLoading):
                    // cancel the leaving document's native work here.
                    let allowed = navigation.allow(url);
                    if allowed {
                        crate::document_owner::invalidate(&starting);
                    }
                    allowed
                }
                #[cfg(not(windows))]
                {
                    true
                }
            }
            shell_navigation::Route::External => {
                shell_navigation::open_external(url.clone());
                false
            }
            shell_navigation::Route::Deny => false,
        })
        .on_new_window(|url, _| {
            if external_window_contract::EXTERNAL_SCHEMES.contains(&url.scheme()) {
                shell_navigation::open_external(url);
            }
            tauri::webview::NewWindowResponse::Deny
        })
        .build()?;
    #[cfg(windows)]
    {
        let window = main.as_ref().window();
        shell_theme::refresh(&window);
        crate::renderer_diagnostics::attach(&main, id, gate)?;
        if let Err(error) = crate::update_resume::install(&window) {
            eprintln!("Unable to watch desktop resume: {error}");
        }
    }
    #[cfg(not(windows))]
    let _ = (main, primary);
    Ok(())
}
pub(crate) fn destroyed(app: &AppHandle) {
    if let Some(host) = app.try_state::<Primary>() {
        #[cfg(windows)]
        if let Some(id) = host.proof.retire() {
            crate::renderer_diagnostics::unbind(app, id);
        }
        *host.state.lock().unwrap() = DisplayState::default();
    }
}
pub(crate) fn finished(view: &Webview, url: &tauri::Url) {
    let app = view.app_handle();
    if shell_navigation::route(url, local_scheme(app)) != shell_navigation::Route::App {
        return;
    }
    let Some(host) = app.try_state::<Primary>() else {
        return;
    };
    {
        let mut state = host.state.lock().unwrap();
        if state.phase == Phase::Loading {
            state.phase = Phase::Loaded;
        }
    }
    if matches!(url.path(), "/" | "/index.html") {
        crate::renderer_startup::navigated(app);
    }
    #[cfg(not(windows))]
    if let Some(script) = host.theme_bootstrap.lock().unwrap().as_ref() {
        let _ = view.eval(script);
    }
    present(view, &host);
    sync_fullscreen(&view.window(), true);
}

// The navigation can finish before the native profile has selected this
// workspace. A second-instance activation must not reveal the hidden window.
pub(crate) fn withhold(app: &AppHandle) {
    if let Some(host) = app.try_state::<Primary>() {
        host.admitted
            .store(false, std::sync::atomic::Ordering::Release);
    }
}

pub(crate) fn admit(app: &AppHandle, theme: Option<&serde_json::Value>) {
    let host = app.state::<Primary>();
    host.admitted
        .store(true, std::sync::atomic::Ordering::Release);
    #[cfg(not(windows))]
    {
        let script = theme.map(|value| format!("{}({value});", include_str!("theme_boot.js")));
        if let (Some(view), Some(script)) = (app.get_webview("main"), script.as_ref()) {
            let _ = view.eval(script);
        }
        *host.theme_bootstrap.lock().unwrap() = script;
    }
    #[cfg(windows)]
    let _ = theme; // Applied by the ordered profile injection table inside the page.
    if let Some(view) = app.get_webview("main") {
        #[cfg(windows)]
        shell_theme::paint_workspace(&view);
        present(&view, &host);
    }
}

fn present(view: &Webview, host: &Primary) {
    let app = view.app_handle();
    if !host.admitted.load(std::sync::atomic::Ordering::Acquire) || quit::approved(app) {
        return;
    }
    #[cfg(windows)]
    if crate::startup_recovery::active(app) {
        return;
    }
    let first = {
        let mut state = host.state.lock().unwrap();
        match state.phase {
            Phase::Loaded => {
                state.phase = Phase::Presented;
                true
            }
            Phase::Presented => false,
            _ => return,
        }
    };
    let window = view.window();
    if let Err(error) = adjust_frame(&window, first) {
        eprintln!("Unable to apply workspace geometry: {error}");
    }
    if first {
        if let Err(error) = window.show() {
            eprintln!("Unable to show the workspace: {error}");
            return;
        }
        #[cfg(windows)]
        host.restart_focus.after_show(
            || {
                if let Err(error) = raise_workspace(&window) {
                    eprintln!("Unable to raise the workspace: {error}");
                }
            },
            || {
                if let Err(error) = window.set_focus() {
                    eprintln!("Unable to focus the workspace: {error}");
                }
            },
        );
        crate::mandatory_update_window::sync(app);
    }
}
#[cfg(windows)]
fn raise_workspace(window: &Window) -> Result<(), String> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    // Reorder this application window without changing its size, position or topmost style.
    unsafe {
        SetWindowPos(hwnd, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
    }
    .map_err(|e| e.to_string())
}
fn inner_for_outer(outer: (f64, f64), frame: (u32, u32), scale: f64) -> tauri::PhysicalSize<u32> {
    let pixels = |extent: f64, border: u32| {
        ((extent * scale).round() as u32)
            .saturating_sub(border)
            .max(1)
    };
    tauri::PhysicalSize::new(pixels(outer.0, frame.0), pixels(outer.1, frame.1))
}

pub(crate) fn primary_document(view: &Webview) -> bool {
    view.label() == "main"
        && view.window().label() == "main"
        && view.url().is_ok_and(|url| {
            matches!(url.path(), "/" | "/index.html")
                && shell_navigation::route(&url, local_scheme(view.app_handle()))
                    == shell_navigation::Route::App
        })
}

#[tauri::command]
pub(crate) async fn shell_onboarding_active(
    webview: Webview,
    token: String,
    document_id: String,
    active: serde_json::Value,
) -> Result<(), String> {
    let Some(active) = active.as_bool() else {
        return Ok(());
    };
    verify_primary_document(&webview, &token, &document_id).await?;
    {
        let primary = webview.state::<Primary>();
        let mut state = primary.state.lock().unwrap();
        state.onboarding = active;
        state.frame = None;
    }
    adjust_frame(&webview.window(), false).map_err(|error| error.to_string())
}

pub(crate) async fn verify_primary_document(
    webview: &Webview,
    token: &str,
    document_id: &str,
) -> Result<(), String> {
    if !primary_document(webview) {
        return Err("Unknown workspace window".into());
    }
    #[cfg(windows)]
    crate::renderer_diagnostics::verify_document(webview, token, document_id).await?;
    #[cfg(not(windows))]
    let _ = (token, document_id);
    Ok(())
}

// Electron's width and minimum size describe the entire window.
// Tauri expects client sizes, so account for the actual native frame at this DPI.
pub(crate) fn adjust_frame(window: &Window, initial: bool) -> tauri::Result<()> {
    let Some(host) = window.try_state::<Primary>() else {
        return Ok(());
    };
    if host.state.lock().unwrap().phase != Phase::Presented {
        return Ok(());
    }
    if window.is_minimized()? || window.is_maximized()? || window.is_fullscreen()? {
        return Ok(());
    }
    let outer = window.outer_size()?;
    let inner = window.inner_size()?;
    let scale = window.scale_factor()?;
    let frame = (
        outer.width.saturating_sub(inner.width),
        outer.height.saturating_sub(inner.height),
    );
    let key = (frame.0, frame.1, scale.to_bits());
    let onboarding = {
        let mut state = host.state.lock().unwrap();
        if state.phase != Phase::Presented || (!initial && state.frame == Some(key)) {
            return Ok(());
        }
        state.frame = Some(key);
        state.onboarding
    };
    let result = (|| {
        let min = if onboarding {
            onboarding::ACTIVE
        } else {
            onboarding::NORMAL
        };
        window.set_min_size(Some(inner_for_outer(min, frame, scale)))?;
        if initial {
            window.set_size(inner_for_outer(
                (source::SIZE.0.max(min.0), source::SIZE.1),
                frame,
                scale,
            ))?;
        } else if onboarding && (outer.width as f64) < min.0 * scale {
            let width = inner_for_outer(min, frame, scale).width;
            window.set_size(tauri::PhysicalSize::new(width, inner.height))?;
        }
        Ok(())
    })();
    if result.is_err() {
        let mut state = host.state.lock().unwrap();
        if state.frame == Some(key) {
            state.frame = None;
        }
    }
    result
}
pub(crate) fn sync_fullscreen(window: &Window, reload: bool) {
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    let Some(host) = window.try_state::<Primary>() else {
        return;
    };
    let Some(view) = window.get_webview("main") else {
        return;
    };
    let Ok(value) = window.is_fullscreen() else {
        return;
    };
    {
        let mut s = host.state.lock().unwrap();
        if s.phase != Phase::Presented || (!reload && s.fullscreen == Some(value)) {
            return;
        }
        s.fullscreen = Some(value);
    }
    if let Err(error) = view.eval(format!(
        "{}({value});",
        include_str!("primary_fullscreen.js")
    )) {
        let mut s = host.state.lock().unwrap();
        if s.fullscreen == Some(value) {
            s.fullscreen = None;
        }
        eprintln!("Unable to publish fullscreen state: {error}");
    }
}
// Called by second-instance, tray and Dock activation. Only the owner builds
// the profile. Do not disclose or navigate to arguments from another launch.
pub(crate) fn activate(app: &AppHandle) {
    #[cfg(windows)]
    if crate::startup_recovery::active(app) {
        return;
    }
    let Some(host) = app.try_state::<Primary>() else {
        return;
    };
    if quit::approved(app) {
        return;
    }
    if crate::mandatory_update_window::focus(app) {
        return;
    }
    if crate::welcome_window::focus(app) {
        return;
    }
    if crate::welcome_flow::waiting_for_welcome(app) {
        #[cfg(target_os = "macos")]
        crate::welcome_flow::restore(app);
        return;
    }
    let phase = host.state.lock().unwrap().phase;
    match phase {
        Phase::Missing => {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                if !quit::approved(&app) {
                    if let Err(e) = create(&app) {
                        #[cfg(windows)]
                        crate::startup_recovery::report(
                            &app,
                            ported_runtime::desktop_recovery::CrashSource::Main,
                            e.to_string(),
                        );
                        #[cfg(not(windows))]
                        eprintln!("Unable to reopen the workspace: {e}");
                    }
                }
            });
        }
        Phase::Loading | Phase::Loaded => {}
        Phase::Presented => {
            if !host.admitted.load(std::sync::atomic::Ordering::Acquire) {
                return;
            }
            if let Some(main) = app.get_window("main") {
                if main.is_minimized().unwrap_or(false) {
                    let _ = main.unminimize();
                }
                let _ = main.show();
                crate::mandatory_update_window::sync(app);
                let _ = main.set_focus();
                shell_tray::focus_content(app);
            }
        }
    }
}
