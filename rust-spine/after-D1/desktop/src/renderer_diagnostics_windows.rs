//! The observer belongs to the primary controller and its UI thread.
#[path = "main_context_menu_windows.rs"]
mod edit_menu;
use super::{browser_log, console_message, current, source, InitialNavigation};
use crate::{
    browser_surface::loads::{net_error, DocumentFailures},
    quit, startup_recovery,
};
use ported_runtime::desktop_recovery::CrashSource;
use std::{cell::RefCell, rc::Rc, sync::Arc};
use tauri::{AppHandle, Manager, WebviewWindow};
use uuid::Uuid;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::core::{w, Interface, Result as WinResult, BOOL, HSTRING, PCWSTR, PWSTR};

struct Navigation {
    id: u64,
    url: String,
    committed: bool,
    failures: DocumentFailures,
}
impl Default for Navigation {
    fn default() -> Self {
        Self {
            id: 0,
            url: String::new(),
            committed: false,
            failures: Default::default(),
        }
    }
}

struct Observer {
    app: AppHandle,
    id: Uuid,
    navigation: RefCell<Navigation>,
}
impl Observer {
    fn live(&self) -> bool {
        current(&self.app, self.id)
            && !quit::approved(&self.app)
            && !startup_recovery::active(&self.app)
    }
    fn fail(&self, message: String) {
        if self.live() {
            startup_recovery::report(&self.app, CrashSource::Renderer, message);
        }
    }
    fn present(&self) {
        let url = tauri::Url::parse(&self.navigation.borrow().url);
        if let (Ok(url), Some(view)) = (url, self.app.get_webview("main")) {
            crate::shell_window::finished(&view, &url);
        }
    }
    fn navigation_failed(&self, id: u64, code: i32, description: &str) {
        let nav = self.navigation.borrow();
        if nav.id == id && code != -3 {
            self.fail(source::load_error(
                &nav.url,
                code,
                if nav.committed { "" } else { description },
            ));
        }
    }
}

struct Bound {
    observer: Rc<Observer>,
    remove: Removals,
}
#[derive(Default)]
struct Removals(Vec<Box<dyn FnOnce()>>);
impl Removals {
    fn push(&mut self, remove: Box<dyn FnOnce()>) {
        self.0.push(remove);
    }
}
impl Drop for Removals {
    fn drop(&mut self) {
        for remove in self.0.drain(..).rev() {
            remove();
        }
    }
}
thread_local! { static PRIMARY: RefCell<Option<Bound>> = const { RefCell::new(None) }; }

pub(crate) fn unbind(app: &AppHandle, id: Uuid) {
    let _ = app.run_on_main_thread(move || {
        let retired = PRIMARY.with(|cell| {
            let mut entry = cell.borrow_mut();
            if entry.as_ref().is_some_and(|bound| bound.observer.id == id) {
                entry.take()
            } else {
                None
            }
        });
        drop(retired);
    });
}
fn string(read: impl FnOnce(*mut PWSTR) -> WinResult<()>) -> WinResult<String> {
    let mut out = PWSTR::null();
    read(&mut out)?;
    Ok(take_pwstr(out))
}

fn reason(args: &ICoreWebView2ProcessFailedEventArgs) -> WinResult<Option<&'static str>> {
    unsafe {
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        args.ProcessFailedKind(&mut kind)?;
        if !matches!(
            kind,
            COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                | COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
        ) {
            return Ok(None);
        }
        let Ok(details) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() else {
            return Ok(Some("abnormal-exit"));
        };
        let mut code = 0;
        let mut reason = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
        details.ExitCode(&mut code)?;
        details.Reason(&mut reason)?;
        Ok(exit_reason(reason, code))
    }
}
fn exit_reason(reason: COREWEBVIEW2_PROCESS_FAILED_REASON, code: i32) -> Option<&'static str> {
    match reason {
        COREWEBVIEW2_PROCESS_FAILED_REASON_CRASHED => Some("crashed"),
        COREWEBVIEW2_PROCESS_FAILED_REASON_LAUNCH_FAILED => Some("launch-failed"),
        COREWEBVIEW2_PROCESS_FAILED_REASON_OUT_OF_MEMORY => Some("oom"),
        COREWEBVIEW2_PROCESS_FAILED_REASON_TERMINATED if code != 0 => Some("killed"),
        COREWEBVIEW2_PROCESS_FAILED_REASON_UNEXPECTED
        | COREWEBVIEW2_PROCESS_FAILED_REASON_TERMINATED
            if code == 0 =>
        {
            None
        }
        _ => Some("abnormal-exit"),
    }
}
fn approximate(status: COREWEBVIEW2_WEB_ERROR_STATUS) -> (i32, &'static str) {
    let name = match status {
        COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED => "ERR_ABORTED",
        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => "ERR_NAME_NOT_RESOLVED",
        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET => "ERR_CONNECTION_RESET",
        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED => "ERR_CONNECTION_ABORTED",
        COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => "ERR_TIMED_OUT",
        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => "ERR_INTERNET_DISCONNECTED",
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT => {
            "ERR_CERT_COMMON_NAME_INVALID"
        }
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED => "ERR_CERT_DATE_INVALID",
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED => "ERR_CERT_REVOKED",
        _ => "ERR_FAILED",
    };
    net_error(name).expect("known Chromium error")
}

fn completed(
    core: ICoreWebView2,
    args: ICoreWebView2NavigationCompletedEventArgs,
    state: Rc<Observer>,
) -> WinResult<()> {
    unsafe {
        let mut id = 0;
        let mut ok = BOOL::default();
        args.NavigationId(&mut id)?;
        args.IsSuccess(&mut ok)?;
        if id != state.navigation.borrow().id || !state.live() {
            return Ok(());
        }
        if ok.as_bool() {
            state.present();
            return Ok(());
        }
        let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
        args.WebErrorStatus(&mut status)?;
        if status == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED {
            return Ok(());
        }
        let committed = state.navigation.borrow().committed;
        let mut http = 0;
        if committed
            && args
                .cast::<ICoreWebView2NavigationCompletedEventArgs2>()
                .and_then(|a| a.HttpStatusCode(&mut http))
                .is_ok()
            && (400..=599).contains(&http)
            && matches!(
                status,
                COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN
                    | COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE
                    | COREWEBVIEW2_WEB_ERROR_STATUS_VALID_AUTHENTICATION_CREDENTIALS_REQUIRED
                    | COREWEBVIEW2_WEB_ERROR_STATUS_VALID_PROXY_AUTHENTICATION_REQUIRED
            )
        {
            // A committed HTTP error response is a document in Electron, unlike
            // a WebView2-generated network error page.
            state.present();
            return Ok(());
        }
        let weak = Rc::downgrade(&state);
        let fallback = approximate(status);
        let dispatch = core.CallDevToolsProtocolMethod(
            w!("Page.getFrameTree"),
            w!("{}"),
            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, tree| {
                if let Some(state) = weak.upgrade() {
                    if state.navigation.borrow().id != id {
                        return Ok(());
                    }
                    let exact = result.ok().and_then(|_| {
                        state
                            .navigation
                            .borrow_mut()
                            .failures
                            .take_root(&tree, !committed, id)
                    });
                    let (code, description) = exact.unwrap_or(fallback);
                    state.navigation_failed(id, code, description);
                }
                Ok(())
            })),
        );
        if dispatch.is_err() {
            state.navigation_failed(id, fallback.0, fallback.1);
        }
        Ok(())
    }
}

impl Bound {
    fn protocol(
        &mut self,
        core: &ICoreWebView2,
        name: PCWSTR,
        receive: impl Fn(&Observer, &str) + 'static,
    ) -> WinResult<()> {
        let weak = Rc::downgrade(&self.observer);
        unsafe {
            let receiver = core.GetDevToolsProtocolEventReceiver(name)?;
            let mut token = 0;
            receiver.add_DevToolsProtocolEventReceived(
                &DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |_, args| {
                    if let (Some(state), Some(args)) = (weak.upgrade(), args) {
                        let json = string(|out| args.ParameterObjectAsJson(out))?;
                        receive(&state, &json);
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            self.remove.push(Box::new(move || {
                let _ = receiver.remove_DevToolsProtocolEventReceived(token);
            }));
        }
        Ok(())
    }
}

fn install(
    core: &ICoreWebView2,
    controller: &ICoreWebView2Controller,
    state: Rc<Observer>,
) -> WinResult<Bound> {
    let mut bound = Bound {
        observer: state.clone(),
        remove: Default::default(),
    };
    unsafe {
        let weak = Rc::downgrade(&state);
        let menu_core = core.clone();
        let menu = edit_menu::install(core, controller, move |uri| {
            let state = weak.upgrade()?;
            if !state.live() {
                return None;
            }
            let current = string(|out| menu_core.Source(out)).ok()?;
            if !edit_menu::owned_document(
                uri,
                &current,
                crate::shell_window::local_scheme(&state.app),
            ) {
                return None;
            }
            let nav = state.navigation.borrow();
            nav.committed.then(|| {
                (
                    nav.id,
                    ported_runtime::desktop_locale::resolve(crate::shell_tray::current_language(
                        &state.app,
                    ))
                    .messages,
                )
            })
        });
        let cancel_menu = match menu {
            Ok(menu) => {
                let cancel = menu.on_navigation();
                bound.remove.push(Box::new(move || drop(menu)));
                Some(cancel)
            }
            Err(error) => {
                core.Settings()?.SetAreDefaultContextMenusEnabled(false)?;
                eprintln!("Unable to install the primary edit menu: {error}");
                None
            }
        };
        let mut token = 0;
        let weak = Rc::downgrade(&state);
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let (Some(state), Some(args)) = (weak.upgrade(), args) else {
                    return Ok(());
                };
                let mut cancelled = BOOL::default();
                args.Cancel(&mut cancelled)?;
                if cancelled.as_bool() {
                    return Ok(());
                }
                let mut id = 0;
                args.NavigationId(&mut id)?;
                let url = string(|out| args.Uri(out))?;
                let mut nav = state.navigation.borrow_mut();
                let replaced = nav.id != id;
                if replaced {
                    nav.failures.supersede();
                    nav.committed = false;
                }
                nav.id = id;
                nav.url = url;
                drop(nav);
                if replaced {
                    if let Some(cancel) = &cancel_menu {
                        cancel();
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let owner = core.clone();
        bound.remove.push(Box::new(move || {
            let _ = owner.remove_NavigationStarting(token);
        }));
        let weak = Rc::downgrade(&state);
        core.add_ContentLoading(
            &ContentLoadingEventHandler::create(Box::new(move |_, args| {
                if let (Some(state), Some(args)) = (weak.upgrade(), args) {
                    let mut id = 0;
                    let mut error = BOOL::default();
                    args.NavigationId(&mut id)?;
                    args.IsErrorPage(&mut error)?;
                    let mut nav = state.navigation.borrow_mut();
                    if nav.id == id {
                        nav.committed = !error.as_bool();
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let owner = core.clone();
        bound.remove.push(Box::new(move || {
            let _ = owner.remove_ContentLoading(token);
        }));
        let weak = Rc::downgrade(&state);
        core.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |core, args| {
                if let (Some(core), Some(args), Some(state)) = (core, args, weak.upgrade()) {
                    completed(core, args, state)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        let owner = core.clone();
        bound.remove.push(Box::new(move || {
            let _ = owner.remove_NavigationCompleted(token);
        }));
        let weak = Rc::downgrade(&state);
        core.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                if let (Some(args), Some(state)) = (args, weak.upgrade()) {
                    if let Some(reason) = reason(&args)? {
                        state.fail(source::process_error(reason));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let owner = core.clone();
        bound.remove.push(Box::new(move || {
            let _ = owner.remove_ProcessFailed(token);
        }));
    }
    bound.protocol(core, w!("Network.loadingFailed"), |state, json| {
        state.navigation.borrow_mut().failures.record(json);
    })?;
    for (name, format) in [
        (
            w!("Console.messageAdded"),
            console_message as fn(&str) -> Option<String>,
        ),
        (w!("Log.entryAdded"), browser_log),
    ] {
        bound.protocol(core, name, move |state, json| {
            if let Some(line) = format(json) {
                if current(&state.app, state.id) {
                    startup_recovery::renderer_console(&state.app, line);
                }
            }
        })?;
    }
    Ok(bound)
}

pub(crate) fn attach(
    window: &WebviewWindow,
    id: Uuid,
    gate: Arc<InitialNavigation>,
) -> tauri::Result<()> {
    let app = window.app_handle().clone();
    window.with_webview(move |platform| {
        if !current(&app, id) {
            return;
        }
        let observer = Rc::new(Observer {
            app,
            id,
            navigation: Default::default(),
        });
        let start = || unsafe {
            let controller = platform.controller();
            let core = controller.CoreWebView2()?;
            let bound = install(&core, &controller, observer.clone())?;
            let retired = PRIMARY.with(|cell| cell.borrow_mut().replace(bound));
            drop(retired);
            // Domain enablement replays retained console errors. Await its reply before
            // admitting the first product document, including when Navigate ran during build().
            let domains = [
                (
                    w!("Network.enable"),
                    w!(r#"{"maxTotalBufferSize":0,"maxResourceBufferSize":0,"maxPostDataSize":0}"#),
                ),
                (w!("Console.enable"), w!("{}")),
                (w!("Log.enable"), w!("{}")),
            ];
            let remaining = Rc::new(std::cell::Cell::new(domains.len()));
            for (method, params) in domains {
                let ready = core.clone();
                let weak = Rc::downgrade(&observer);
                let remaining = remaining.clone();
                let gate = gate.clone();
                core.CallDevToolsProtocolMethod(
                    method,
                    params,
                    &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                        move |result, _| {
                            let Some(state) = weak.upgrade() else {
                                return Ok(());
                            };
                            if !state.live() {
                                return Ok(());
                            }
                            let nav = result.and_then(|_| {
                                remaining.set(remaining.get() - 1);
                                if remaining.get() == 0 {
                                    if let Some(url) = gate.open() {
                                        ready.Navigate(&HSTRING::from(url.as_str()))?;
                                    }
                                }
                                Ok(())
                            });
                            if let Err(error) = nav {
                                state.fail(error.to_string());
                                unbind(&state.app, state.id);
                            }
                            Ok(())
                        },
                    )),
                )?;
            }
            WinResult::Ok(())
        };
        if let Err(error) = start() {
            observer.fail(error.to_string());
            unbind(&observer.app, observer.id);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_registration_is_released_once_in_reverse_order() {
        let released = Rc::new(RefCell::new(Vec::new()));
        let partial = || -> std::result::Result<(), ()> {
            let mut registrations = Removals::default();
            for index in 1..=3 {
                let released = released.clone();
                registrations.push(Box::new(move || released.borrow_mut().push(index)));
            }
            Err(())
        };
        assert_eq!(partial(), Err(()));
        assert_eq!(&*released.borrow(), &[3, 2, 1]);
    }
    #[test]
    fn completed_renderer_exits_and_chromium_errors() {
        assert_eq!(
            exit_reason(COREWEBVIEW2_PROCESS_FAILED_REASON_UNEXPECTED, 0),
            None
        );
        assert_eq!(
            exit_reason(COREWEBVIEW2_PROCESS_FAILED_REASON_CRASHED, -1),
            Some("crashed")
        );
        assert_eq!(
            exit_reason(COREWEBVIEW2_PROCESS_FAILED_REASON_OUT_OF_MEMORY, -1),
            Some("oom")
        );
        assert_eq!(
            approximate(COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED).0,
            -3
        );
        assert_eq!(
            source::load_error("app", -2, "ERR_FAILED"),
            "Desktop page failed to load: app (-2: ERR_FAILED)"
        );
    }
}
