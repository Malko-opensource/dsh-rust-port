use super::{document, failed, loaded, Navigation};
use ::windows::core::{Interface, Result as WinResult, BOOL, HSTRING, PWSTR};
use std::{
    cell::Cell,
    rc::Rc,
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Manager, WebviewWindow};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};

fn install(
    core: ICoreWebView2,
    app: AppHandle,
    label: String,
    gate: Arc<Mutex<Navigation>>,
) -> WinResult<()> {
    unsafe {
        if let Ok(settings) = core.Settings()?.cast::<ICoreWebView2Settings9>() {
            settings.SetIsNonClientRegionSupportEnabled(true)?;
        }
        let mut token = 0;
        core.add_FrameNavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_, args| {
                if let Some(args) = args {
                    args.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        let target = Rc::new(Cell::new(None));
        let started = target.clone();
        let scheme = crate::shell_window::local_scheme(&app);
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut cancelled = BOOL::default();
                args.Cancel(&mut cancelled)?;
                if !cancelled.as_bool() {
                    let mut uri = PWSTR::null();
                    args.Uri(&mut uri)?;
                    if tauri::Url::parse(&take_pwstr(uri)).is_ok_and(|u| document(&u, scheme)) {
                        let mut id = 0;
                        args.NavigationId(&mut id)?;
                        started.set(Some(id));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let owner = app.clone();
        let id = label.clone();
        core.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut nav = 0;
                args.NavigationId(&mut nav)?;
                if target.get() != Some(nav) {
                    return Ok(());
                }
                target.set(None);
                let mut success = BOOL::default();
                args.IsSuccess(&mut success)?;
                let mut status = 0;
                if let Ok(http) = args.cast::<ICoreWebView2NavigationCompletedEventArgs2>() {
                    http.HttpStatusCode(&mut status)?;
                }
                if success.as_bool() && (status == 0 || (200..300).contains(&status)) {
                    loaded(&owner, &id);
                } else {
                    let mut error = Default::default();
                    args.WebErrorStatus(&mut error)?;
                    failed(
                        &owner,
                        &id,
                        format!(
                            "desktop welcome: navigation failed (HTTP {status}, WebView2 {})",
                            error.0
                        ),
                    );
                }
                Ok(())
            })),
            &mut token,
        )?;
        // The handlers hold no reference to the source WebView. WebView2 releases
        // every handler with this controller when the window is destroyed.
        core.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut kind = Default::default();
                    args.ProcessFailedKind(&mut kind)?;
                    if matches!(
                        kind,
                        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                            | COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                    ) {
                        failed(&app, &label, "desktop welcome: renderer exited".into());
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let retry = gate.lock().unwrap().arm();
        if let Some(url) = retry {
            core.Navigate(&HSTRING::from(url.as_str()))?;
        }
        Ok(())
    }
}
pub(super) fn observe(window: &WebviewWindow, gate: Arc<Mutex<Navigation>>) -> tauri::Result<()> {
    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    window.with_webview(move |platform| {
        let result = unsafe { platform.controller().CoreWebView2() }
            .and_then(|core| install(core, app.clone(), label.clone(), gate));
        if let Err(error) = result {
            failed(&app, &label, error.to_string());
        }
    })
}
