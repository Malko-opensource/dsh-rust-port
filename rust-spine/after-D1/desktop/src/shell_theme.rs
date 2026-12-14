use ported_runtime::desktop_theme::Preference;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, Webview};

#[cfg(windows)]
include!("shell_theme_contract.rs");

pub(crate) struct Appearance(pub Mutex<Preference>);

pub(crate) fn window_theme(value: Preference) -> Option<tauri::Theme> {
    match value {
        Preference::Light => Some(tauri::Theme::Light),
        Preference::Dark => Some(tauri::Theme::Dark),
        Preference::System => None,
    }
}

#[cfg(windows)]
pub(crate) fn profile_theme(view: &Webview) -> tauri::Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows::core::Interface;
    let app = view.app_handle().clone();
    view.with_webview(move |platform| {
        let preference = *app.state::<Appearance>().0.lock().unwrap();
        let scheme = match preference {
            Preference::System => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
            Preference::Light => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
            Preference::Dark => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
        };
        let set = || unsafe {
            let core = platform
                .controller()
                .CoreWebView2()?
                .cast::<ICoreWebView2_13>()?;
            core.Profile()?.SetPreferredColorScheme(scheme)
        };
        if let Err(error) = set() {
            eprintln!("Unable to synchronize the WebView2 theme: {error}");
        }
    })
}

#[cfg(windows)]
pub(crate) fn paint_workspace(view: &Webview) {
    let window = view.window();
    let color = match window.theme() {
        Ok(tauri::Theme::Dark) => DARK_FILL,
        Ok(_) => LIGHT_FILL,
        Err(error) => {
            eprintln!("Unable to read the workspace theme: {error}");
            return;
        }
    };
    // The native window and its primary WebView2 have separate opaque bases.
    if let Err(error) = window.set_background_color(Some(color)) {
        eprintln!("Unable to set the window background: {error}");
    }
    if let Err(error) = view.set_background_color(Some(color)) {
        eprintln!("Unable to set the workspace document background: {error}");
    }
}

#[cfg(windows)]
pub(crate) fn refresh(window: &tauri::Window) {
    // Wry updates its profiles on ThemeChanged. Restore the selected source
    // (including Auto) and update the opaque native background on the UI thread.
    if let Some(view) = window.app_handle().get_webview("main") {
        if let Err(error) = profile_theme(&view) {
            eprintln!("Unable to synchronize the application palette: {error}");
        }
        paint_workspace(&view);
    }
}

#[tauri::command]
pub(crate) fn shell_native_theme(webview: Webview, value: serde_json::Value) -> Result<(), String> {
    if webview.label() != "main" {
        return Err("Unknown application window".into());
    }
    let app = webview.app_handle();
    let config = &app.config().app.windows[0];
    let scheme = cfg!(windows).then_some(if config.use_https_scheme {
        "https"
    } else {
        "http"
    });
    if crate::shell_navigation::route(&webview.url().map_err(|e| e.to_string())?, scheme)
        != crate::shell_navigation::Route::App
    {
        return Err("Unknown application page".into());
    }
    let Ok(next) = serde_json::from_value::<Preference>(value) else {
        return Ok(());
    };
    apply(app, next)
}

pub(crate) fn apply(app: &AppHandle, value: Preference) -> Result<(), String> {
    *app.state::<Appearance>().0.lock().unwrap() = value;
    let theme = window_theme(value);
    app.set_theme(theme);
    if let Some(window) = app.get_window("main") {
        window.set_theme(theme).map_err(|e| e.to_string())?;
        #[cfg(windows)]
        refresh(&window);
    }
    #[cfg(windows)]
    crate::browser_surface::sync_theme(app)?;
    Ok(())
}
