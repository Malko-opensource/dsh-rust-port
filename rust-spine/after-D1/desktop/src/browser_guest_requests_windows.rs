//! A sidebar child owns its request-denial handlers for exactly its attached lifetime.
use crate::browser_guest_contract::{GuestRequest, GUEST_REQUESTS};
use webview2_com::{
    take_pwstr, DownloadStartingEventHandler, Microsoft::Web::WebView2::Win32::*,
    PermissionRequestedEventHandler, ScreenCaptureStartingEventHandler,
};
use windows::{
    core::{Error, Interface, Result, PWSTR},
    Win32::Foundation::E_POINTER,
};

enum Handler {
    Permission(ICoreWebView2, i64),
    ScreenCapture(ICoreWebView2_27, i64),
    Download(ICoreWebView2_4, i64),
}

impl Drop for Handler {
    fn drop(&mut self) {
        unsafe {
            let _ = match self {
                Self::Permission(core, token) => core.remove_PermissionRequested(*token),
                Self::ScreenCapture(core, token) => core.remove_ScreenCaptureStarting(*token),
                Self::Download(core, token) => core.remove_DownloadStarting(*token),
            };
        }
    }
}

pub(super) struct Subscriptions {
    _handlers: Vec<Handler>,
}

fn register(core: &ICoreWebView2, request: GuestRequest) -> Result<Handler> {
    let mut token = 0;
    unsafe {
        match request {
            GuestRequest::Permission => {
                core.add_PermissionRequested(
                    &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                        args.ok_or_else(|| Error::from_hresult(E_POINTER))?
                            .SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)
                    })),
                    &mut token,
                )?;
                Ok(Handler::Permission(core.clone(), token))
            }
            GuestRequest::ScreenCapture => {
                // Require this runtime interface before the hidden child can navigate.
                let capture = core.cast::<ICoreWebView2_27>()?;
                capture.add_ScreenCaptureStarting(
                    &ScreenCaptureStartingEventHandler::create(Box::new(|_, args| {
                        let args = args.ok_or_else(|| Error::from_hresult(E_POINTER))?;
                        args.SetCancel(true)?;
                        args.SetHandled(true)
                    })),
                    &mut token,
                )?;
                Ok(Handler::ScreenCapture(capture, token))
            }
            GuestRequest::Download => {
                let download = core.cast::<ICoreWebView2_4>()?;
                download.add_DownloadStarting(
                    &DownloadStartingEventHandler::create(Box::new(|_, args| {
                        let args = args.ok_or_else(|| Error::from_hresult(E_POINTER))?;
                        args.SetCancel(true)?;
                        args.SetHandled(true)
                    })),
                    &mut token,
                )?;
                Ok(Handler::Download(download, token))
            }
        }
    }
}

fn register_all<T, E>(
    mut register: impl FnMut(GuestRequest) -> std::result::Result<T, E>,
) -> std::result::Result<Vec<T>, E> {
    GUEST_REQUESTS
        .iter()
        .map(|&request| register(request))
        .collect()
}

pub(super) fn install(
    core: &ICoreWebView2,
    env: &ICoreWebView2Environment,
) -> Result<Subscriptions> {
    let handlers = register_all(|request| {
        register(core, request).map_err(|err| {
            let mut version = PWSTR::null();
            let version = unsafe { env.BrowserVersionString(&mut version) }
                .map(|()| take_pwstr(version))
                .unwrap_or_else(|_| "unknown".into());
            Error::new(err.code(), format!("Cannot install sidebar browser {request:?} policy in WebView2 {version}: {err}"))
        })
    })?;
    Ok(Subscriptions {
        _handlers: handlers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn releases_successful_registrations_on_later_failure_and_on_detach() {
        struct Token<'a> {
            kind: GuestRequest,
            removed: &'a RefCell<Vec<GuestRequest>>,
        }
        impl Drop for Token<'_> {
            fn drop(&mut self) {
                self.removed.borrow_mut().push(self.kind);
            }
        }

        for stop in 0..=GUEST_REQUESTS.len() {
            let removed = RefCell::new(Vec::new());
            let mut registered = Vec::new();
            let result = register_all(|kind| {
                if registered.len() == stop {
                    return Err(());
                }
                registered.push(kind);
                Ok(Token {
                    kind,
                    removed: &removed,
                })
            });
            assert_eq!(registered, &GUEST_REQUESTS[..stop]);
            if stop == GUEST_REQUESTS.len() {
                assert!(result.is_ok());
                assert!(removed.borrow().is_empty());
            } else {
                assert!(result.is_err());
                assert_eq!(*removed.borrow(), registered);
            }
            drop(result);
            assert_eq!(*removed.borrow(), registered);
        }
    }
}
