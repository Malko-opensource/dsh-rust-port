//! Main-thread WebView2 children. Each workspace owns a private, blank controller
//! so closing the last tab does not end that workspace's InPrivate browsing session.
use super::{loads::{DocumentFailures, DocumentLoad, Failure}, Bounds, GuestInput, Navigation, Observation};
use crate::browser_policy::GuestPolicy;
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
};
use tauri::{ipc::Channel, Manager, Url, Webview};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
// webview2_com's glob also exports `Result<T>` (= Result<T, webview2_com::Error>); this module's
// `Result<T, String>` signatures mean std's.
use std::result::Result;
use windows::core::{w, Error, Interface, Result as WinResult, BOOL, HRESULT, PWSTR};
use wry::{WebView as Child, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

#[derive(Default)]
struct Surfaces {
    keepers: HashMap<String, Rc<Child>>,
    tabs: HashMap<String, Rc<GuestSurface>>,
    last_bounds: HashMap<String, Bounds>,
    covered: bool,
}
struct GuestSurface {
    _failures: Option<failure::Subscription>,
    // Wry closes the controller in Drop, while the denial handlers are still installed.
    child: Child,
    _requests: requests::Subscriptions,
}
thread_local! { static SURFACES: RefCell<Surfaces> = RefCell::new(Surfaces::default()); }

fn error<T>(message: &str) -> WinResult<T> {
    Err(Error::new(HRESULT(0x80004005_u32 as i32), message))
}

fn string(read: impl FnOnce(*mut PWSTR) -> WinResult<()>) -> WinResult<String> {
    let mut output = PWSTR::null();
    read(&mut output)?;
    Ok(take_pwstr(output))
}

fn rect(bounds: Bounds) -> wry::Rect {
    wry::Rect {
        position: wry::dpi::PhysicalPosition::new(bounds.x, bounds.y).into(),
        size: wry::dpi::PhysicalSize::new(bounds.width.max(1), bounds.height.max(1)).into(),
    }
}

fn place(child: &Child, bounds: Bounds) -> Result<(), String> {
    if !bounds.visible {
        return child.set_visible(false).map_err(|e| e.to_string());
    }
    let clip = bounds.clip.ok_or("Missing native browser clip")?;
    child.set_bounds(rect(bounds)).map_err(|e| e.to_string())?;
    // Wry places the WebView2 controller inside this child HWND. Clip that
    // window in local device pixels and preserve the document's full viewport.
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, SetWindowRgn};
    let cropped = clip.left != 0
        || clip.top != 0
        || clip.right != bounds.width as i32
        || clip.bottom != bounds.height as i32;
    unsafe {
        let region = if cropped {
            let region = CreateRectRgn(clip.left, clip.top, clip.right, clip.bottom);
            if region.is_invalid() {
                let _ = child.set_visible(false);
                return Err("Could not allocate native browser clip".into());
            }
            Some(region)
        } else {
            None
        };
        if SetWindowRgn(child.hwnd(), region, true) == 0 {
            // Windows takes ownership only on success.
            if let Some(region) = region {
                let _ = DeleteObject(region.into());
            }
            let _ = child.set_visible(false);
            return Err("Could not apply native browser clip".into());
        }
    }
    child.set_visible(true).map_err(|e| e.to_string())
}

fn wry_theme(value: ported_runtime::desktop_theme::Preference) -> wry::Theme {
    use ported_runtime::desktop_theme::Preference;
    match value { Preference::System => wry::Theme::Auto, Preference::Light => wry::Theme::Light, Preference::Dark => wry::Theme::Dark }
}

pub(super) fn sync_theme(value: ported_runtime::desktop_theme::Preference) {
    // WebView2 stores appearance on the profile. Each keeper owns one workspace profile.
    let keepers = SURFACES.with(|state| state.borrow().keepers.values().cloned().collect::<Vec<_>>());
    for view in keepers {
        if let Err(error) = view.set_theme(wry_theme(value)) {
            eprintln!("Unable to synchronize the workspace browser palette: {error}");
        }
    }
}

fn child(main: &Webview, env: &ICoreWebView2Environment, partition: &str) -> Result<Child, String> {
    // Wry can fall back on older runtimes. A controller without profile isolation
    // is unsuitable here. Never give either controller a startup URL or app IPC.
    env.cast::<ICoreWebView2Environment10>()
        .map_err(|e| e.to_string())?;
    let theme = *main.state::<crate::shell_theme::Appearance>().0.lock().unwrap();
    let view = WebViewBuilder::new()
        .with_theme(wry_theme(theme))
        .with_environment(env.clone())
        .with_profile_name(partition)
        .with_incognito(true)
        .with_visible(false)
        .with_focused(false)
        .with_devtools(cfg!(debug_assertions))
        .build_as_child(&main.window())
        .map_err(|e| e.to_string())?;
    verify_controller(&view.controller(), partition).map_err(|e| e.to_string())?;
    // Controller creation can pump a queued main-window theme change.
    let current = *main.state::<crate::shell_theme::Appearance>().0.lock().unwrap();
    if current != theme { view.set_theme(wry_theme(current)).map_err(|e| e.to_string())?; }
    Ok(view)
}

fn verify_controller(controller: &ICoreWebView2Controller, partition: &str) -> WinResult<()> {
    unsafe {
        let core = controller.CoreWebView2()?;
        let profile = core.cast::<ICoreWebView2_13>()?.Profile()?;
        let mut private = BOOL::default();
        profile.IsInPrivateModeEnabled(&mut private)?;
        if !private.as_bool()
            || !string(|s| profile.ProfileName(s))?.eq_ignore_ascii_case(partition)
        {
            return error("WebView2 did not create the requested private workspace profile");
        }
        controller
            .cast::<ICoreWebView2Controller4>()?
            .SetAllowExternalDrop(false)?;
        let settings = core.Settings()?;
        settings.SetIsWebMessageEnabled(false)?;
        settings.SetAreHostObjectsAllowed(false)?;
        settings.SetAreDefaultScriptDialogsEnabled(false)?;
        // The native context menu can open windows independent of our tab menu.
        settings.SetAreDefaultContextMenusEnabled(false)?;
        Ok(())
    }
}

fn isolate(
    core: &ICoreWebView2,
    env: &ICoreWebView2Environment,
    policy: GuestPolicy,
) -> WinResult<requests::Subscriptions> {
    unsafe {
        let mut token = 0;
        let top = policy.clone();
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return error("missing navigation arguments");
                };
                let allowed = string(|s| args.Uri(s))
                    .ok()
                    .and_then(|s| Url::parse(&s).ok())
                    .is_some_and(|u| top.allows_navigation(&u));
                if !allowed {
                    args.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        let blocked = env.CreateWebResourceResponse(
            None::<&windows::Win32::System::Com::IStream>,
            403,
            w!("Forbidden"),
            w!("Cache-Control: no-store"),
        )?;
        core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return error("missing resource arguments");
                };
                let allowed = args
                    .Request()
                    .and_then(|req| string(|s| req.Uri(s)))
                    .ok()
                    .and_then(|s| Url::parse(&s).ok())
                    .is_some_and(|u| policy.allows_resource(&u));
                if !allowed {
                    args.SetResponse(&blocked)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        // Include requests from documents, shared workers and service workers.
        core.cast::<ICoreWebView2_22>()?
            .AddWebResourceRequestedFilterWithRequestSourceKinds(
                w!("*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
            )?;
        let requests = requests::install(core, env)?;
        core.cast::<ICoreWebView2_10>()?
            .add_BasicAuthenticationRequested(
                &BasicAuthenticationRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetCancel(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        core.cast::<ICoreWebView2_5>()?
            .add_ClientCertificateRequested(
                &ClientCertificateRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetCancel(true)?;
                        args.SetHandled(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        core.cast::<ICoreWebView2_18>()?
            .add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetCancel(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        Ok(requests)
    }
}

struct Observer {
    events: Channel<Observation>,
    load: RefCell<DocumentLoad>,
    failures: RefCell<DocumentFailures>,
}
impl Observer {
    fn send(&self, core: ICoreWebView2, kind: &'static str, failure: Option<Failure>) -> WinResult<()> {
        let (loading, id) = {
            let load = self.load.borrow();
            (load.loading, load.id)
        };
        if matches!(kind, "failure" | "canceled") {
            // A failed document need not have a readable title, URL or history.
            let mut event = Observation::lifecycle(kind, id);
            event.error_code = failure.map(|(code, _)| code);
            event.error_description = failure.map(|(_,name)| name.to_owned());
            let _ = self.events.send(event);
            return Ok(());
        }
        unsafe {
            let mut back = BOOL::default();
            let mut forward = BOOL::default();
            core.CanGoBack(&mut back)?;
            core.CanGoForward(&mut forward)?;
            let _ = self.events.send(Observation {
                kind,
                navigation_id: id.to_string(),
                url: string(|s| core.Source(s))?,
                title: string(|s| core.DocumentTitle(s))?,
                loading,
                can_go_back: back.as_bool(),
                can_go_forward: forward.as_bool(),
                error_code: None,
                error_description: None,
            });
            Ok(())
        }
    }
}

fn lost_document(kind: COREWEBVIEW2_PROCESS_FAILED_KIND) -> bool {
    matches!(
        kind,
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
            | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
    )
}

struct OwnerHandlers {
    core: ICoreWebView2,
    navigation: i64,
    failure: i64,
}

impl Drop for OwnerHandlers {
    fn drop(&mut self) {
        unsafe {
            let _ = self.core.remove_NavigationStarting(self.navigation);
            let _ = self.core.remove_ProcessFailed(self.failure);
        }
    }
}
thread_local! { static OWNER: RefCell<Option<OwnerHandlers>> = const { RefCell::new(None) }; }

pub(super) fn unbind_owner() {
    let retired = OWNER.with(|cell| cell.borrow_mut().take());
    drop(retired);
}

pub(super) fn bind_owner(
    controller: &ICoreWebView2Controller,
    app: tauri::AppHandle,
    owner: String,
) -> WinResult<()> {
    use crate::{browser_guest_contract::GuestOwnerEvent, browser_guests::BrowserGuests};
    unsafe {
        let core = controller.CoreWebView2()?;
        let current = OWNER.with(|cell| cell.borrow().as_ref().map(|entry| entry.core.clone()));
        if current.is_some_and(|bound| bound == core) {
            return Ok(());
        }
        let nav_app = app.clone();
        let nav_owner = owner.clone();
        let mut navigation = 0;
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut redirected = BOOL::default();
                args.IsRedirected(&mut redirected)?;
                if !redirected.as_bool() {
                    // This top-level event excludes same-document history and hash changes.
                    nav_app.state::<BrowserGuests>().owner_event(
                        &nav_owner,
                        &nav_app,
                        GuestOwnerEvent::Navigation {
                            main_frame: true,
                            in_place: false,
                        },
                    );
                }
                Ok(())
            })),
            &mut navigation,
        )?;
        let mut failure = 0;
        let result = core.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                args.ProcessFailedKind(&mut kind)?;
                if lost_document(kind) {
                    app.state::<BrowserGuests>().owner_event(
                        &owner,
                        &app,
                        GuestOwnerEvent::RendererGone,
                    );
                }
                Ok(())
            })),
            &mut failure,
        );
        if let Err(error) = result {
            let _ = core.remove_NavigationStarting(navigation);
            return Err(error);
        }
        let retired = OWNER.with(|cell| {
            cell.borrow_mut().replace(OwnerHandlers {
                core,
                navigation,
                failure,
            })
        });
        drop(retired);
        Ok(())
    }
}

fn observe(
    core: &ICoreWebView2,
    events: Channel<Observation>,
    input: Rc<keyboard::GuestKeyboard>,
) -> WinResult<Option<failure::Subscription>> {
    let state = Rc::new(Observer {
        events,
        load: RefCell::new(DocumentLoad::default()),
        failures: RefCell::new(DocumentFailures::default()),
    });
    let failures = failure::subscribe(core, &state).ok();
    unsafe {
        let mut token = 0;
        let changed = state.clone();
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |core, args| {
                if let (Some(core), Some(args)) = (core, args) {
                    let mut id = 0;
                    args.NavigationId(&mut id)?;
                    let mut redirected = BOOL::default();
                    args.IsRedirected(&mut redirected)?;
                    if !changed.load.borrow_mut().start(id, redirected.as_bool()) { return Ok(()) }
                    input.reset();
                    changed.failures.borrow_mut().supersede();
                    changed.send(core, "start", None)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        let changed = state.clone();
        core.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |core, args| {
                if let (Some(core), Some(args)) = (core, args) {
                    let mut new_document = BOOL::default();
                    args.IsNewDocument(&mut new_document)?;
                    if new_document.as_bool() {
                        changed.load.borrow_mut().new_source = true;
                    } else if changed.load.borrow().can_show_document() {
                        changed.send(core, "in-page", None)?;
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let changed = state.clone();
        core.add_ContentLoading(
            &ContentLoadingEventHandler::create(Box::new(move |core, args| {
                if let (Some(core), Some(args)) = (core, args) {
                    let mut id = 0;
                    let mut error_page = BOOL::default();
                    args.NavigationId(&mut id)?;
                    args.IsErrorPage(&mut error_page)?;
                    let commit = changed.load.borrow_mut().content(id, error_page.as_bool());
                    if commit { changed.send(core, "commit", None)?; }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let changed = state.clone();
        core.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |core, _| {
                if let Some(core) = core {
                    changed.send(core, "history", None)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        let changed = state.clone();
        core.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |core, _| {
                if let Some(core) = core {
                    if changed.load.borrow().can_show_document() {
                        changed.send(core, "title", None)?;
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let changed = state.clone();
        core.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |core, args| {
                if let (Some(core), Some(args)) = (core, args) {
                    let mut id = 0;
                    args.NavigationId(&mut id)?;
                    let mut success = BOOL::default();
                    args.IsSuccess(&mut success)?;
                    let commit = changed.load.borrow_mut().finish(id, success.as_bool());
                    let Some(commit) = commit else { return Ok(()) };
                    if commit { changed.send(core.clone(), "commit", None)?; }
                    let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                    if !success.as_bool() {
                        args.WebErrorStatus(&mut status)?;
                    }
                    if success.as_bool()
                        || status == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED
                    {
                        changed.send(core, "stop", None)?;
                    } else {
                        failure::report(core, &changed, id, status, &args)?;
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                args.ProcessFailedKind(&mut kind)?;
                if !lost_document(kind) {
                    return Ok(());
                }
                // A failed renderer may no longer answer URL or history queries.
                let id = state.load.borrow().id;
                let _ = state.events.send(Observation::lifecycle("lost", id));
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(failures)
}

#[path = "browser_guest_requests_windows.rs"]
mod requests;

#[path = "browser_failure_windows.rs"]
mod failure;

#[path = "browser_popup_windows.rs"]
mod popup;

#[path = "browser_keyboard_windows.rs"]
mod keyboard;

pub(super) fn attach(
    main: &Webview,
    wv: tauri::webview::PlatformWebview,
    id: &str,
    partition: &str,
    bounds: Bounds,
    policy: GuestPolicy,
    events: Channel<Observation>,
    focus: Channel<GuestInput>,
) -> Result<(), String> {
    let env = wv.environment();
    // Keep a new partition's blank controller only after its first guest is usable.
    let keeper = if SURFACES.with(|s| s.borrow().keepers.contains_key(partition)) {
        None
    } else {
        Some(Rc::new(child(main, &env, partition)?))
    };
    let guest = child(main, &env, partition)?;
    let core = unsafe { guest.controller().CoreWebView2() }.map_err(|e| e.to_string())?;
    let requests = isolate(&core, &env, policy.clone()).map_err(|e| e.to_string())?;
    popup::install(main, id, partition, &core, &env, policy).map_err(|e| e.to_string())?;
    let input = keyboard::install(main, id, guest.hwnd(), &guest.controller(), focus)
        .map_err(|e| e.to_string())?;
    let failures = observe(&core, events, input).map_err(|e| e.to_string())?;
    if let Some(view) = &keeper {
        let theme = *main.state::<crate::shell_theme::Appearance>().0.lock().unwrap();
        view.set_theme(wry_theme(theme)).map_err(|e| e.to_string())?;
    }
    // Controller creation pumps Windows messages; the owner can close during it.
    super::owns(main, id)?;
    let surface = Rc::new(GuestSurface { _failures: failures, child: guest, _requests: requests });
    SURFACES.with(|s| s.borrow_mut().tabs.insert(id.into(), surface));
    if let Err(e) = apply_bounds(id, bounds) {
        remove(id);
        return Err(e);
    }
    if let Some(keeper) = keeper {
        SURFACES.with(|s| s.borrow_mut().keepers.insert(partition.to_owned(), keeper));
    }
    Ok(())
}

fn get(id: &str) -> Result<Rc<GuestSurface>, String> {
    SURFACES
        .with(|s| s.borrow().tabs.get(id).cloned())
        .ok_or_else(|| "Browser guest closed".into())
}
fn apply_bounds(id: &str, mut bounds: Bounds) -> Result<(), String> {
    let surface = get(id)?;
    SURFACES.with(|surfaces| {
        let mut surfaces = surfaces.borrow_mut();
        surfaces.last_bounds.insert(id.to_owned(), bounds);
        if surfaces.covered {
            bounds.visible = false;
        }
    });
    place(&surface.child, bounds)
}
pub(super) fn bounds(id: &str, bounds: Bounds) -> Result<(), String> {
    apply_bounds(id, bounds)
}
pub(super) fn cover_for_notice(covered: bool) {
    let placements = SURFACES.with(|surfaces| {
        let mut surfaces = surfaces.borrow_mut();
        surfaces.covered = covered;
        surfaces.last_bounds.clone()
    });
    for (id, bounds) in placements {
        if let Err(error) = apply_bounds(&id, bounds) {
            eprintln!("Unable to restore browser placement: {error}");
        }
    }
}
pub(super) fn navigate(id: &str, command: Navigation, target: Option<Url>) -> Result<(), String> {
    let surface = get(id)?;
    let child = &surface.child;
    let core = unsafe { child.controller().CoreWebView2() }.map_err(|e| e.to_string())?;
    unsafe {
        match command {
            Navigation::Load => {
                return child
                    .load_url(target.ok_or("Missing browser target")?.as_str())
                    .map_err(|e| e.to_string())
            }
            Navigation::GoBack => core.GoBack(),
            Navigation::GoForward => core.GoForward(),
            Navigation::Reload => core.Reload(),
            Navigation::ClearHistory => core.CallDevToolsProtocolMethod(
                w!("Page.resetNavigationHistory"),
                w!("{}"),
                &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
            ),
        }
    }
    .map_err(|e| e.to_string())
}
pub(super) fn remove(id: &str) {
    popup::cancel(id);
    // Drop after releasing the map borrow, as COM cleanup can dispatch messages.
    let removed = SURFACES.with(|s| {
        let mut surfaces = s.borrow_mut();
        surfaces.last_bounds.remove(id);
        surfaces.tabs.remove(id)
    });
    drop(removed);
}
