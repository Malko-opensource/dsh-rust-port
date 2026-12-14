#[cfg(windows)]
use ported_runtime::{desktop_locale, desktop_settings::StartupSettings};
use tauri::{Manager, State, Webview};

#[cfg(windows)]
#[path = "update_configuration_contract.rs"]
mod source;

#[derive(Default)]
pub(crate) struct Prompt(#[cfg(windows)] tokio::sync::Mutex<()>);

#[tauri::command]
pub(crate) async fn shell_update_open(
    view: Webview,
    prompt: State<'_, Prompt>,
) -> Result<(), String> {
    if !crate::shell_window::primary_document(&view) {
        return Err("Unknown workspace window".into());
    }
    if crate::mandatory_policy::snapshot(view.app_handle()).is_blocking() {
        if !crate::mandatory_update_window::focus(view.app_handle()) {
            crate::mandatory_update_window::sync(view.app_handle());
        }
        return Ok(());
    }
    #[cfg(windows)]
    {
        let app = view.app_handle().clone();
        let Ok(_session) = prompt.0.try_lock() else {
            return Ok(());
        };
        crate::update_journal::action(
            &app,
            ported_runtime::desktop_update_journal::Action::CheckRequested,
        )?;
        if app.state::<StartupSettings>().channel_error().is_some() {
            let document = view.clone();
            tauri::async_runtime::spawn_blocking(move || show(&document))
                .await
                .map_err(|error| error.to_string())??;
        }
        crate::update_feed::publish(&app);
        let (_, ordinary) = tokio::join!(
            crate::mandatory_policy::check(&app),
            crate::update_feed::check(&app, true),
        );
        ordinary?;
        if crate::update_feed::install(view.clone(), false, None).await? {
            return Ok(());
        }
        let Some(offer) = crate::update_feed::confirmed_offer(&app) else {
            return Ok(());
        };
        let version = offer.version.clone();
        let (dialog_view, dialog_version) = (view.clone(), version.clone());
        let confirmed = tauri::async_runtime::spawn_blocking(move || {
            confirm_download(&dialog_view, &dialog_version)
        })
        .await
        .map_err(|error| error.to_string())??;
        if confirmed && install_owner(&view, false) {
            crate::update_feed::download(&app, offer).await?;
            crate::update_feed::install(view.clone(), false, Some(version)).await?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = prompt;
        Err("Native update configuration dialog unavailable on this platform".into())
    }
}

#[cfg(windows)]
fn show(view: &Webview) -> Result<(), String> {
    use windows::Win32::Foundation::HWND;

    let app = view.app_handle();
    let settings = app.state::<StartupSettings>();
    while let Some(reason) = settings.channel_error() {
        if crate::quit::approved(app) || !crate::shell_window::primary_document(view) {
            return Ok(());
        }
        let window = view.window();
        let owner = window.hwnd().map_err(|error| error.to_string())?;
        let locale = desktop_locale::resolve(crate::shell_tray::current_language(app));
        let (title, message, labels) = source::copy(reason, locale.messages);
        let path = &settings.file.path;
        let choice = crate::native_dialog::choose_owned(
            title,
            message,
            &path.to_string_lossy(),
            &labels,
            source::RELOAD,
            HWND(owner.0),
            Some(crate::native_dialog::Reveal {
                index: source::REVEAL,
                path,
            }),
        )?;
        if choice != source::RELOAD {
            return Ok(());
        }
        settings.reload_channel();
        // The original reload republishes the channel to every product window.
        crate::update_channel::publish(app, crate::update_channel::state(app));
    }
    Ok(())
}

#[cfg(windows)]
fn confirm_download(view: &Webview, version: &str) -> Result<bool, String> {
    use windows::Win32::Foundation::HWND;

    let app = view.app_handle();
    if crate::quit::approved(app) || !crate::shell_window::primary_document(view) {
        return Ok(false);
    }
    let window = view.window().hwnd().map_err(|error| error.to_string())?;
    let locale = desktop_locale::resolve(crate::shell_tray::current_language(app));
    let text = locale.messages;
    let message = text.updateAvailable.replace("{version}", version);
    crate::native_dialog::choose_owned(
        text.updateCheckTitle,
        &message,
        text.updateDetail,
        &[text.updateDownload, text.later],
        1,
        HWND(window.0),
        None,
    )
    .map(|choice| choice == 0)
}

pub(super) fn install_owner(view: &Webview, mandatory: bool) -> bool {
    let app = view.app_handle();
    if crate::quit::approved(app) {
        return false;
    }
    if mandatory {
        crate::mandatory_update_window::admitted(view).is_ok()
    } else {
        !crate::mandatory_policy::snapshot(app).is_blocking()
            && crate::shell_window::primary_document(view)
    }
}

#[cfg(not(windows))]
pub(super) fn confirm_install(_: &Webview, _: bool, _: &str, _: bool) -> Result<bool, String> {
    Ok(false)
}

#[cfg(windows)]
pub(super) fn confirm_install(
    view: &Webview,
    mandatory: bool,
    version: &str,
    active: bool,
) -> Result<bool, String> {
    use windows::Win32::Foundation::HWND;
    if !install_owner(view, mandatory) || !view.window().is_visible().unwrap_or(false) {
        return Ok(false);
    }
    let text =
        desktop_locale::resolve(crate::shell_tray::current_language(view.app_handle())).messages;
    let hwnd = view.window().hwnd().map_err(|error| error.to_string())?;
    let title = text.mandatoryVersion.replace("{version}", version);
    let (message, detail, labels): (&str, &str, &[&str]) = if active {
        (
            text.updateActiveTasks,
            text.updateActiveTasksDetail,
            &[text.updateStopTasks, text.updateLater],
        )
    } else {
        (
            text.mandatoryReady,
            text.mandatoryReadyDetail,
            &[text.installAndRestart, text.updateLater],
        )
    };
    crate::native_dialog::choose_owned(&title, message, detail, labels, 1, HWND(hwnd.0), None)
        .map(|response| response == 0)
}
