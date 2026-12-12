//! Resolve a failed main navigation against the network error of the same Chromium loader.
use super::super::loads::{net_error, Failure, IGNORED};
use super::{string, Observer};
use std::rc::Rc;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::core::{w, Interface, Result as WinResult};

pub(super) struct Subscription {
    receiver: ICoreWebView2DevToolsProtocolEventReceiver,
    token: i64,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        unsafe {
            let _ = self
                .receiver
                .remove_DevToolsProtocolEventReceived(self.token);
        }
    }
}

pub(super) fn subscribe(core: &ICoreWebView2, state: &Rc<Observer>) -> WinResult<Subscription> {
    let weak = Rc::downgrade(state);
    unsafe {
        let receiver = core.GetDevToolsProtocolEventReceiver(w!("Network.loadingFailed"))?;
        let mut token = 0;
        receiver.add_DevToolsProtocolEventReceived(
            &DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |core, args| {
                if let (Some(core), Some(state), Some(args)) = (core, weak.upgrade(), args) {
                    let json = string(|out| args.ParameterObjectAsJson(out))?;
                    let matched = state.failures.borrow_mut().record(&json);
                    if let Some((id, (code, name))) = matched {
                        if state.load.borrow().id == id && !state.load.borrow().loading {
                            if code == IGNORED {
                                state.send(core, "canceled", None)?;
                            } else {
                                let committed = state.load.borrow().content == Some(true);
                                state.send(
                                    core,
                                    "failure",
                                    Some((code, if committed { "" } else { name })),
                                )?;
                            }
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let subscription = Subscription { receiver, token };
        core.CallDevToolsProtocolMethod(
            w!("Network.enable"),
            w!(r#"{"maxTotalBufferSize":0,"maxResourceBufferSize":0,"maxPostDataSize":0}"#),
            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
        )?;
        Ok(subscription)
    }
}

fn fallback(status: COREWEBVIEW2_WEB_ERROR_STATUS) -> Option<Failure> {
    let name = match status {
        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => "ERR_NAME_NOT_RESOLVED",
        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET => "ERR_CONNECTION_RESET",
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT => {
            "ERR_CERT_COMMON_NAME_INVALID"
        }
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED => "ERR_CERT_DATE_INVALID",
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED => "ERR_CERT_REVOKED",
        _ => return None,
    };
    net_error(name)
}

fn ordinary_http_document(
    args: &ICoreWebView2NavigationCompletedEventArgs,
    status: COREWEBVIEW2_WEB_ERROR_STATUS,
    content: Option<bool>,
) -> bool {
    if content != Some(true) {
        return false;
    }
    let mut http = 0;
    let read = unsafe {
        args.cast::<ICoreWebView2NavigationCompletedEventArgs2>()
            .and_then(|extended| extended.HttpStatusCode(&mut http))
    };
    read.is_ok()
        && (400..=599).contains(&http)
        && matches!(
            status,
            COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN
                | COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE
                | COREWEBVIEW2_WEB_ERROR_STATUS_VALID_AUTHENTICATION_CREDENTIALS_REQUIRED
                | COREWEBVIEW2_WEB_ERROR_STATUS_VALID_PROXY_AUTHENTICATION_REQUIRED
        )
}

pub(super) fn report(
    core: ICoreWebView2,
    state: &Rc<Observer>,
    id: u64,
    status: COREWEBVIEW2_WEB_ERROR_STATUS,
    args: &ICoreWebView2NavigationCompletedEventArgs,
) -> WinResult<()> {
    let content = state.load.borrow().content;
    let coarse = fallback(status);
    let ordinary_http = ordinary_http_document(args, status, content);
    let publish = move |state: &Observer, core: ICoreWebView2, exact: Option<Failure>| {
        if exact.is_some_and(|(code, _)| code == IGNORED) || (exact.is_none() && ordinary_http) {
            return state.send(core, "stop", None);
        }
        // Electron's post-commit DidFailLoad carries an empty description.
        // Its failed provisional navigation carries ErrorToShortString(code).
        let detail = exact
            .or(coarse)
            .map(|(code, name)| (code, if content == Some(true) { "" } else { name }));
        state.send(core, "failure", detail)
    };
    let Some(visible_document) = content else {
        return publish(state, core, None);
    };
    let callback_core = core.clone();
    let weak = Rc::downgrade(state);
    let query = unsafe {
        core.CallDevToolsProtocolMethod(
            w!("Page.getFrameTree"),
            w!("{}"),
            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, json| {
                let Some(state) = weak.upgrade() else {
                    return Ok(());
                };
                if state.load.borrow().id != id {
                    return Ok(());
                }
                let exact = result.ok().and_then(|()| {
                    state
                        .failures
                        .borrow_mut()
                        .take_root(&json, !visible_document, id)
                });
                publish(&state, callback_core, exact)
            })),
        )
    };
    if query.is_err() && state.load.borrow().id == id {
        publish(state, core, None)?;
    }
    Ok(())
}
