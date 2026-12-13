use crate::shell_tray_contract::{self as source, Close, Copy};
use ported_runtime::desktop_locale::{self, DesktopLocale};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::{NewWindowResponse, WebviewBuilder},
    AppHandle, Manager, PhysicalPosition, Webview, WebviewUrl, Window, Wry,
};

#[cfg(windows)]
#[path = "shell_tray_windows.rs"]
mod windows_host;
const TRAY: &str = "workspace-tray";
const NOTICE: &str = "shell-notice";
const PAGE: &str = "/background-notice.html";

struct Lifecycle {
    acknowledged: bool,
    quitting: bool,
    pending: Option<String>,
}
pub(crate) struct ShellTray {
    data: PathBuf,
    previous_data: PathBuf,
    open: MenuItem<Wry>,
    #[cfg(windows)]
    command: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    lifecycle: Mutex<Lifecycle>,
}

struct LanguageHost {
    data: PathBuf,
    languages: Vec<String>,
    current: Mutex<DesktopLocale>,
}

fn menu_copy(locale: DesktopLocale) -> &'static Copy {
    source::LANGUAGES.iter().find(|entry| entry.id == locale.id)
        .expect("tray and desktop dictionaries generated from the same source")
}

pub(crate) fn prepare_language(app: &AppHandle, data: &Path) -> tauri::Result<()> {
    #[cfg(windows)]
    let languages = windows_host::preferred_languages().unwrap_or_else(|error| {
        eprintln!("Unable to read Windows display languages: {error}");
        Vec::new()
    });
    #[cfg(not(windows))]
    let languages = Vec::new();
    let previous = app.path().data_dir()?.join(source::LEGACY_PRODUCT);
    let current = desktop_locale::read_cache(data).or_else(|| desktop_locale::read_cache(&previous))
        .unwrap_or_else(|| desktop_locale::startup(None, &languages));
    app.manage(LanguageHost { data: data.to_owned(), languages, current: Mutex::new(current) });
    Ok(())
}
pub(crate) fn focus_content(app:&AppHandle){
        let label = app
            .try_state::<ShellTray>()
            .and_then(|state| state.lifecycle.lock().ok()?.pending.clone());
        if let Some(view) = label
            .and_then(|id| app.get_webview(&id))
            .or_else(|| app.get_webview("main"))
        {
            let _ = view.set_focus();
        }
}

pub(crate) fn install(app: &AppHandle, data: PathBuf) -> tauri::Result<()> {
    let previous_data = app.path().data_dir()?.join(source::LEGACY_PRODUCT);
    let host = app.state::<LanguageHost>();
    let locale = menu_copy(*host.current.lock().unwrap());
    let open = MenuItem::with_id(app, "tray-open", locale.open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", locale.quit, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    #[cfg(windows)]
    let command = MenuItem::with_id(
        app, "tray-command",
        desktop_locale::resolve(current_language(app)).messages.cliCommandMenu,
        true, None::<&str>,
    )?;
    #[cfg(windows)]
    let menu = Menu::with_items(app, &[&open, &command, &separator, &quit])?;
    #[cfg(not(windows))]
    let menu = Menu::with_items(app, &[&open, &separator, &quit])?;
    TrayIconBuilder::with_id(TRAY)
        .icon(tauri::image::Image::from_bytes(include_bytes!(
            "../icons/tray-windows.ico"
        ))?)
        .tooltip(locale.title)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                crate::shell_window::activate(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray-open" => crate::shell_window::activate(app),
            #[cfg(windows)]
            "tray-command" => crate::command_management::open(app),
            "tray-quit" => crate::quit::request(app, 0),
            _ => {}
        })
        .build(app)?;
    app.manage(ShellTray {
        data,
        previous_data,
        open,
        #[cfg(windows)]
        command,
        quit,
        lifecycle: Mutex::new(Lifecycle {
            acknowledged: false,
            quitting: false,
            pending: None,
        }),
    });
    Ok(())
}

pub(crate) fn current_language(app: &AppHandle) -> &'static str {
    app.try_state::<LanguageHost>().map(|host| host.current.lock().unwrap().id).unwrap_or("en")
}
pub(crate) fn dispose(app: &AppHandle) {
    if let Some(tray) = app.try_state::<ShellTray>() {
        let pending = {
            let mut life = tray.lifecycle.lock().unwrap();
            life.quitting = true;
            life.pending.take()
        };
        if let Some(view) = pending.and_then(|id| app.get_webview(&id)) {
            let _ = view.close();
        }
        app.remove_tray_by_id(TRAY);
    }
}

fn owns_page(url: &tauri::Url) -> bool {
    matches!(
        (url.scheme(), url.host_str()),
        ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost"))
    ) && url.path() == PAGE
        && url.port().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
}
fn is_pending(app: &AppHandle, label: &str) -> bool {
    app.try_state::<ShellTray>().is_some_and(|state| {
        let life = state.lifecycle.lock().unwrap();
        !life.quitting && life.pending.as_deref() == Some(label)
    })
}

fn open_notice(window: Window, label: String) -> tauri::Result<()> {
    let app = window.app_handle();
    if !is_pending(app, &label) {
        return Ok(());
    }
    let builder = WebviewBuilder::new(&label, WebviewUrl::App(PAGE[1..].into()))
        .on_navigation(owns_page)
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .focused(true)
        .transparent(true)
        .auto_resize();
    let view = window.add_child(builder, PhysicalPosition::new(0, 0), window.inner_size()?)?;
    #[cfg(windows)]
    {
        crate::shell_theme::profile_theme(&view)?;
        windows_host::watch_notice(&view)?;
    }
    if is_pending(app, &label) {
        view.set_focus()?;
    } else {
        view.close()?;
    }
    Ok(())
}
fn cancel_pending(app: &AppHandle, label: &str) {
    let owner = app.clone();
    let label = label.to_owned();
    let _ = app.run_on_main_thread(move || {
        let Some(state) = owner.try_state::<ShellTray>() else {
            return;
        };
        let mut life = state.lifecycle.lock().unwrap();
        if life.pending.as_deref() != Some(label.as_str()) {
            return;
        }
        life.pending = None;
        drop(life);
        if let Some(view) = owner.get_webview(&label) {
            let _ = view.close();
        }
        crate::browser_surface::cover_for_notice(&owner, false);
        if let Some(main) = owner.get_webview("main") {
            let _ = main.set_focus();
        }
    });
}

// Tao handles confirmed WM_ENDSESSION directly. Only ordinary window close
// requests enter here. The window and its document survive a hide. The native close is allowed if
// tray creation failed, so a hidden window cannot strand the user.
pub(crate) fn request_close(window: &Window, api: &tauri::CloseRequestApi) {
    let Some(state) = window.try_state::<ShellTray>() else {
        if cfg!(windows) && !crate::quit::approved(window.app_handle()) {
            api.prevent_close();
            crate::quit::request(window.app_handle(), 0);
        }
        return;
    };
    let mut life = state.lifecycle.lock().unwrap();
    if life.quitting {
        return;
    }
    api.prevent_close();
    let recorded = life.pending.is_none()
        && !life.acknowledged
        && (state.data.join(source::MARKER).exists()
            || state.previous_data.join(source::MARKER).exists());
    let bits = (usize::from(life.pending.is_some()) << 1)
        | (usize::from(life.acknowledged) << 2)
        | (usize::from(recorded) << 3);
    match source::CLOSE[bits] {
        Close::Ignore => {}
        Close::Focus => {
            let label = life.pending.clone();
            drop(life);
            if let Some(view) = label.and_then(|id| window.get_webview(&id)) {
                let _ = view.set_focus();
            }
        }
        Close::Hide => {
            drop(life);
            let _ = window.hide();
        }
        Close::Ask => {
            let label = format!("{NOTICE}-{}", uuid::Uuid::new_v4());
            life.pending = Some(label.clone());
            drop(life);
            crate::browser_surface::cover_for_notice(window.app_handle(), true);
            let window = window.clone();
            tauri::async_runtime::spawn_blocking(move || {
                if let Err(error) = open_notice(window.clone(), label.clone()) {
                    eprintln!("Unable to show background confirmation: {error}");
                    cancel_pending(window.app_handle(), &label);
                }
            });
        }
    }
}

#[derive(serde::Serialize)]
pub(crate) struct Notice {
    copy: &'static Copy,
    accept: i32,
    cancel: i32,
    revision: String,
}

#[tauri::command]
pub(crate) fn shell_notice_status(webview: Webview) -> Result<Notice, String> {
    let label = webview.label();
    if !owns_page(&webview.url().map_err(|e| e.to_string())?)
        || !is_pending(webview.app_handle(), label)
    {
        return Err("Unknown shell dialog".into());
    }
    let host = webview.state::<LanguageHost>();
    let copy = menu_copy(*host.current.lock().unwrap());
    Ok(Notice {
        copy,
        accept: source::ACCEPT,
        cancel: source::CANCEL,
        revision: label.to_owned(),
    })
}

#[tauri::command]
pub(crate) async fn shell_notice_respond(
    webview: Webview,
    revision: String,
    index: i32,
) -> Result<(), String> {
    if revision != webview.label()
        || !owns_page(&webview.url().map_err(|e| e.to_string())?)
        || ![source::ACCEPT, source::CANCEL].contains(&index)
    {
        return Err("Invalid shell response".into());
    }
    // Close and restore on the event loop; recheck ownership when dispatched.
    let app = webview.app_handle().clone();
    let (send, reply) = tokio::sync::oneshot::channel();
    webview
        .run_on_main_thread(move || {
            let result = (|| {
                let state = app.state::<ShellTray>();
                let mut life = state.lifecycle.lock().unwrap();
                if life.quitting || life.pending.as_deref() != Some(&revision) {
                    return Err("Stale shell response".into());
                }
                if index == source::ACCEPT {
                    life.acknowledged = true;
                }
                life.pending = None;
                drop(life);
                if index == source::ACCEPT {
                    if let Err(error) = fs::create_dir_all(&state.data)
                        .and_then(|_| fs::write(state.data.join(source::MARKER), []))
                    {
                        eprintln!("Unable to record background confirmation: {error}");
                    }
                    if let Some(main) = app.get_window("main") {
                        let _ = main.hide();
                    }
                }
                if let Some(view) = app.get_webview(&revision) {
                    let _ = view.close();
                }
                crate::browser_surface::cover_for_notice(&app, false);
                if index == source::CANCEL {
                    if let Some(main) = app.get_webview("main") {
                        let _ = main.set_focus();
                    }
                }
                Ok(())
            })();
            let _ = send.send(result);
        })
        .map_err(|e| e.to_string())?;
    reply.await.map_err(|e| e.to_string())?
}

#[derive(serde::Serialize)]
pub(crate) struct LanguageBootstrap {
    languages: Vec<String>,
    preference: Option<String>,
}

#[tauri::command]
pub(crate) async fn shell_startup_language(webview: Webview) -> Result<LanguageBootstrap, String> {
    if !crate::shell_window::primary_document(&webview) {
        return Err("Unknown shell document".into());
    }
    let languages = webview.state::<LanguageHost>().languages.clone();
    let host = crate::backend::access(&webview)?;
    let welcome = host.welcome.clone()?;
    let preference = host.blocking(move || welcome.locale_preference())
        .await.map_err(|error| error.to_string())??;
    Ok(LanguageBootstrap { languages, preference })
}

#[tauri::command]
pub(crate) async fn shell_set_language_preference(webview: Webview, language_id: String) -> Result<(), String> {
    if !crate::shell_window::primary_document(&webview) {
        return Err("Unknown shell document".into());
    }
    let host = crate::backend::access(&webview)?;
    let welcome = host.welcome.clone()?;
    host.blocking(move || welcome.set_locale_preference(&language_id))
        .await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) fn shell_tray_language(webview: Webview, language_id: String) -> Result<(), String> {
    if !crate::shell_window::primary_document(&webview) {
        return Err("Unknown shell document".into());
    }
    select_language(webview.app_handle(), Some(&language_id)).map(|_| ())
}

pub(crate) fn select_language(app: &AppHandle, preference: Option<&str>) -> Result<desktop_locale::DesktopLocale, String> {
    let host = app.state::<LanguageHost>();
    let selected = desktop_locale::startup(preference, &host.languages);
    desktop_locale::write_cache(&host.data, selected);
    let mut current = host.current.lock().unwrap();
    if selected.id == current.id { return Ok(selected); }
    *current = selected;
    drop(current);
    if let Some(state) = app.try_state::<ShellTray>() {
        let locale = menu_copy(selected);
        state.open.set_text(locale.open).map_err(|e| e.to_string())?;
        state.quit.set_text(locale.quit).map_err(|e| e.to_string())?;
        #[cfg(windows)]
        state.command.set_text(selected.messages.cliCommandMenu).map_err(|e| e.to_string())?;
        if let Some(tray) = app.tray_by_id(TRAY) {
            tray.set_tooltip(Some(locale.title)).map_err(|e| e.to_string())?;
        }
    }
    Ok(selected)
}
