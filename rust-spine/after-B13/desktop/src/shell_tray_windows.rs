use tauri::{Manager, Webview};
use webview2_com::{
    Microsoft::Web::WebView2::Win32::*, NavigationCompletedEventHandler, ProcessFailedEventHandler,
};

pub(super) fn preferred_languages() -> windows::core::Result<Vec<String>> {
    use windows::Win32::{
        Foundation::ERROR_INSUFFICIENT_BUFFER,
        Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME},
    };
    let mut count = 0;
    loop {
        let mut length = 0;
        unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut length) }?;
        if length == 0 {
            return Ok(Vec::new());
        }
        let mut buffer = vec![0u16; length as usize];
        let result = unsafe {
            GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut count,
                Some(windows::core::PWSTR(buffer.as_mut_ptr())),
                &mut length,
            )
        };
        match result {
            Ok(()) => {
                return Ok(buffer[..length as usize]
                    .split(|unit| *unit == 0)
                    .take_while(|tag| !tag.is_empty())
                    .map(String::from_utf16_lossy)
                    .collect())
            }
            Err(error) if error.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => continue,
            Err(error) => return Err(error),
        }
    }
}

pub(super) fn watch_notice(view: &Webview) -> tauri::Result<()> {
    let app = view.app_handle().clone();
    let label = view.label().to_owned();
    view.with_webview(move |handle| {
        let cancel = move || {
            let app = app.clone();
            let label = label.clone();
            // Release the active COM callback before destroying its controller.
            tauri::async_runtime::spawn_blocking(move || super::cancel_pending(&app, &label));
        };
        let install = || unsafe {
            let core = handle.controller().CoreWebView2()?;
            let mut token = 0;
            let failed = cancel.clone();
            core.add_ProcessFailed(
                &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                        args.ProcessFailedKind(&mut kind)?;
                        if matches!(
                            kind,
                            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                                | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                        ) {
                            failed();
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            let failed = cancel.clone();
            core.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut ok = windows::core::BOOL::default();
                        args.IsSuccess(&mut ok)?;
                        if !ok.as_bool() {
                            failed();
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )
        };
        if let Err(error) = install() {
            eprintln!("Unable to monitor shell dialog: {error}");
            cancel();
        }
    })
}
