//! NewWindowRequested exposes a URI but no HTTP verb or request body.
//! Inspect the initial document request in an invisible same-profile controller.
//! The controller answers requests locally and never becomes a user tab.
use super::{error, string, GuestPolicy};
use crate::browser_guest_contract::OPEN_REQUESTED;
use serde::Serialize;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};
use tauri::{Emitter, EventTarget, Manager, Url, Webview};
use uuid::Uuid;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{w, Interface, Result as WinResult, BOOL, HSTRING},
    Win32::System::Com::IStream,
};

#[derive(Clone, Serialize)]
struct OpenRequest<'a> {
    lease: &'a str,
    url: &'a str,
}

thread_local! {
    static PENDING: RefCell<HashMap<Uuid, Rc<Probe>>> = RefCell::new(HashMap::new());
}

struct Probe {
    ticket: Uuid,
    owner: Webview,
    lease: String,
    target: Url,
    controller: RefCell<Option<ICoreWebView2Controller>>,
    deferral: RefCell<Option<ICoreWebView2Deferral>>,
    navigation_seen: Cell<bool>,
    finished: Cell<bool>,
}

fn retire(ticket: Uuid) {
    let pending = PENDING.with(|items| items.borrow_mut().remove(&ticket));
    if let Some(probe) = pending {
        probe.finished.set(true);
        let controller = probe.controller.take();
        if let Some(controller) = controller {
            unsafe {
                let _ = controller.Close();
            }
        }
        let deferral = probe.deferral.take();
        if let Some(deferral) = deferral {
            unsafe {
                let _ = deferral.Complete();
            }
        }
    }
}

pub(super) fn cancel(lease: &str) {
    let tickets: Vec<_> = PENDING.with(|items| {
        items
            .borrow()
            .values()
            .filter(|item| item.lease == lease)
            .map(|item| item.ticket)
            .collect()
    });
    for ticket in tickets {
        retire(ticket);
    }
}

fn owns(owner: &Webview, lease: &str) -> bool {
    super::super::owns(owner, lease).is_ok() && super::get(lease).is_ok()
}

impl Probe {
    fn cleanup_later(&self, delay: Duration) {
        let app = self.owner.app_handle().clone();
        let ticket = self.ticket;
        tauri::async_runtime::spawn(async move {
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let _ = app.run_on_main_thread(move || retire(ticket));
        });
    }

    fn finish(&self, forward: bool) {
        if self.finished.replace(true) {
            return;
        }
        if forward && owns(&self.owner, &self.lease) {
            let _ = self.owner.emit_to(
                EventTarget::webview(self.owner.label()),
                OPEN_REQUESTED,
                OpenRequest {
                    lease: &self.lease,
                    url: self.target.as_str(),
                },
            );
        }
        self.cleanup_later(Duration::ZERO);
    }

    fn ready(&self) -> WinResult<()> {
        if self.finished.get() || !owns(&self.owner, &self.lease) {
            self.finish(false);
            return Ok(());
        }
        let deferral = self.deferral.take();
        if let Some(deferral) = deferral {
            unsafe {
                deferral.Complete()?;
            }
        }
        Ok(())
    }

    fn matches(&self, raw: &str, ignore_fragment: bool) -> bool {
        let Ok(mut url) = Url::parse(raw) else {
            return false;
        };
        if !ignore_fragment {
            return url == self.target;
        }
        url.set_fragment(None);
        let mut target = self.target.clone();
        target.set_fragment(None);
        target == url
    }
}

fn bodyless_get(req: &ICoreWebView2WebResourceRequest) -> WinResult<bool> {
    unsafe {
        if string(|s| req.Method(s))? != "GET" {
            return Ok(false);
        }
        // A successful null IStream denotes an absent body. The generated Rust
        // getter maps null to an error and loses this distinction.
        let mut content = std::ptr::null_mut();
        (Interface::vtable(req).Content)(req.as_raw(), &mut content).ok()?;
        if content.is_null() {
            return Ok(true);
        }
        drop(IStream::from_raw(content));
        Ok(false)
    }
}

fn intercept(
    probe: &Rc<Probe>,
    core: &ICoreWebView2,
    env: &ICoreWebView2Environment,
) -> WinResult<()> {
    unsafe {
        let mut token = 0;
        let pending = Rc::downgrade(probe);
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut redirected = BOOL::default();
                args.IsRedirected(&mut redirected)?;
                let Some(probe) = pending.upgrade() else {
                    return args.SetCancel(true);
                };
                let accept = !probe.finished.get()
                    && !probe.navigation_seen.get()
                    && !redirected.as_bool()
                    && string(|s| args.Uri(s)).is_ok_and(|uri| probe.matches(&uri, false));
                if accept {
                    probe.navigation_seen.set(true);
                } else {
                    args.SetCancel(true)?;
                    probe.finish(false);
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.add_FrameNavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.cast::<ICoreWebView2_18>()?
            .add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                    if let Some(a) = args {
                        a.SetCancel(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        core.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetCancel(true)?;
                    a.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        let empty = env.CreateWebResourceResponse(
            None::<&IStream>,
            204,
            w!("No Content"),
            w!("Cache-Control: no-store"),
        )?;
        let pending = Rc::downgrade(probe);
        core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                args.SetResponse(&empty)?;
                let Some(probe) = pending.upgrade() else {
                    return Ok(());
                };
                let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
                args.ResourceContext(&mut context)?;
                if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT
                    && probe.navigation_seen.get()
                {
                    let request = args.Request()?;
                    let approved = string(|s| request.Uri(s))
                        .is_ok_and(|uri| probe.matches(&uri, true))
                        && bodyless_get(&request).unwrap_or(false);
                    probe.finish(approved);
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.cast::<ICoreWebView2_22>()?
            .AddWebResourceRequestedFilterWithRequestSourceKinds(
                w!("*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
            )?;
        Ok(())
    }
}

fn prepare(
    probe: Rc<Probe>,
    controller: ICoreWebView2Controller,
    args: &ICoreWebView2NewWindowRequestedEventArgs,
    partition: &str,
    env: &ICoreWebView2Environment,
) -> WinResult<()> {
    if probe.finished.get() {
        return unsafe { controller.Close() };
    }
    probe.controller.replace(Some(controller.clone()));
    unsafe {
        controller.SetIsVisible(false)?;
        let core = controller.CoreWebView2()?;
        super::verify_controller(&controller, partition)?;
        let settings = core.Settings()?;
        settings.SetIsScriptEnabled(false)?;
        settings.SetAreDevToolsEnabled(false)?;
        args.SetNewWindow(&core)?;
        // The assigned WebView acquires new web contents. Attach the filter to
        // those contents before completing the opener's deferral.
        intercept(&probe, &core, env)?;
        let cache_core = core.clone();
        core.CallDevToolsProtocolMethod(
            w!("Network.setBypassServiceWorker"),
            w!(r#"{"bypass":true}"#),
            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |status, _| {
                if status.is_err() || probe.finished.get() {
                    probe.finish(false);
                    return Ok(());
                }
                let release = probe.clone();
                let result = cache_core.CallDevToolsProtocolMethod(
                    w!("Network.setCacheDisabled"),
                    w!(r#"{"cacheDisabled":true}"#),
                    &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                        move |status, _| {
                            if status.is_err() || release.ready().is_err() {
                                release.finish(false);
                            }
                            Ok(())
                        },
                    )),
                );
                if result.is_err() {
                    probe.finish(false);
                }
                Ok(())
            })),
        )?;
    }
    Ok(())
}

pub(super) fn install(
    owner: &Webview,
    lease: &str,
    partition: &str,
    core: &ICoreWebView2,
    env: &ICoreWebView2Environment,
    policy: GuestPolicy,
) -> WinResult<()> {
    let env = env.clone();
    let owner = owner.clone();
    let lease = lease.to_owned();
    let partition = partition.to_owned();
    let hwnd = owner
        .window()
        .hwnd()
        .map_err(|_| windows::core::Error::from_thread())?;
    unsafe {
        let mut token = 0;
        core.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return error("Missing popup arguments");
                };
                args.SetHandled(true)?;
                let target = string(|s| args.Uri(s))
                    .ok()
                    .and_then(|s| Url::parse(&s).ok());
                let Some(target) = target.filter(|u| policy.allows_navigation(u)) else {
                    return Ok(());
                };
                if !owns(&owner, &lease) {
                    return Ok(());
                }
                let options_env = env.cast::<ICoreWebView2Environment10>()?;
                let options = options_env.CreateCoreWebView2ControllerOptions()?;
                options.SetProfileName(&HSTRING::from(partition.as_str()))?;
                options.SetIsInPrivateModeEnabled(true)?;
                let probe = Rc::new(Probe {
                    ticket: Uuid::new_v4(),
                    owner: owner.clone(),
                    lease: lease.clone(),
                    target,
                    controller: RefCell::new(None),
                    deferral: RefCell::new(Some(args.GetDeferral()?)),
                    navigation_seen: Cell::new(false),
                    finished: Cell::new(false),
                });
                PENDING.with(|items| items.borrow_mut().insert(probe.ticket, probe.clone()));
                probe.cleanup_later(Duration::from_secs(15));
                let weak = Rc::downgrade(&probe);
                let profile = partition.clone();
                let environment = env.clone();
                let result = options_env.CreateCoreWebView2ControllerWithOptions(
                    hwnd,
                    &options,
                    &CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                        move |status, controller| {
                            let Some(p) = weak.upgrade() else {
                                if let Some(controller) = controller {
                                    let _ = controller.Close();
                                }
                                return Ok(());
                            };
                            if status.is_err() {
                                p.finish(false);
                                return Ok(());
                            }
                            let Some(controller) = controller else {
                                p.finish(false);
                                return Ok(());
                            };
                            if prepare(p.clone(), controller, &args, &profile, &environment)
                                .is_err()
                            {
                                p.finish(false);
                            }
                            Ok(())
                        },
                    )),
                );
                if result.is_err() {
                    probe.finish(false);
                }
                Ok(())
            })),
            &mut token,
        )
    }
}
