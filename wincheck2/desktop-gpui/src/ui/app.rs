//! The application: start (mount, then the welcome window or the main
//! window), menus, single instance and deep links, the Windows tray, the
//! update checks, quit.
//!
//! Start order (original main.ts): the Host mounts; the welcome facts pick
//! the first window (welcome when no account and no API key is stored); the
//! tray (Windows) and the update checks start. A focus request (a later
//! launch, `dsh://open`, the tray, the Dock) goes to the mandatory-update
//! screen, else the welcome window, else the main window, creating it when
//! none exists (`model::deep_link::focus_target`). Closing the main window
//! hides it (on Windows after a one-time notice); quitting is explicit.
//!
//! Quit order (integrator/handoff/gpui.md): GPUI gives `on_app_quit`
//! futures only `SHUTDOWN_TIMEOUT` (200 ms), and a Backend teardown that
//! blocks the UI thread waits for UI tasks that hold Host admissions. So
//! every quit the shell starts (menu, shortcut, last window on Windows/
//! Linux) runs [`QuitFlow`]: inspect the task roster, confirm where the
//! original confirms, remove the windows (their tasks release admissions),
//! close the Backend on a thread of its own while GPUI keeps running, and
//! only then `cx.quit()`. A quit the system starts (logout, Dock → Quit on
//! macOS) bypasses the shell's action; its `on_app_quit` fallback closes the
//! Backend after GPUI dropped the windows, with a bounded wait. Every task a
//! view starts is owned by the view (see `Shell::hold`), so dropping the
//! windows releases the Host admissions those tasks held.
use crate::host::{MountOptions, ShellHost};
use crate::model::deep_link::{self, FocusTarget, Route};
use crate::model::quit::{CloseOutcome, Phase as QuitPhase, QuitFlow, Step};
use crate::model::tray::{self, BackgroundNotice, CloseStep};
use crate::ui::shell::{self, OpenSettings, Shell};
use crate::ui::text_input;
use crate::ui::updates::{self, UpdateCenter};
use crate::ui::welcome::{self, Welcome};
use gpui::{
    App, AppContext, Bounds, Global, KeyBinding, Menu, MenuItem, PromptLevel, QuitMode, TitlebarOptions,
    WindowBounds, WindowHandle, WindowOptions, actions, px, size,
};
use ported_runtime::desktop_locale::{self, DesktopLocale};
use std::{path::PathBuf, sync::Arc, time::Duration};

actions!(dsh_app, [Quit, CheckForUpdates]);

/// How the system-initiated quit waits for the Backend at most.
pub const FALLBACK_CLOSE_WAIT: Duration = Duration::from_secs(5);

/// Start options.
#[derive(Debug, Clone)]
pub struct AppOptions {
    pub home: PathBuf,
    pub mount: MountOptions,
}

/// The app-wide state: the Host, the main window, the quit sequence.
pub struct ShellApp {
    pub host: Arc<ShellHost>,
    pub options: AppOptions,
    pub main: Option<WindowHandle<Shell>>,
    pub mounted: bool,
    pub quit: QuitFlow,
    /// Set when the shell called `cx.quit()`: whether the Backend had closed
    /// by then (the order the tests assert).
    pub quit_after_close: Option<bool>,
    /// The shell's language (the welcome facts' preference, then the system's).
    pub locale: DesktopLocale,
    pub welcome: Option<WindowHandle<Welcome>>,
    /// The workspace was entered (welcome finished or not needed).
    pub entered: bool,
    /// Why the Host did not mount (shown in the main window).
    pub startup_error: Option<String>,
    pub updates: UpdateCenter,
    /// The one-time "still running in the tray" notice (Windows).
    pub notice: BackgroundNotice,
    #[cfg(windows)]
    tray: Option<crate::platform::tray_windows::Tray>,
    /// Every focus request's outcome, in order (tests and diagnostics).
    pub focus_log: Vec<FocusTarget>,
    /// The main window is hidden (closed by the user), not gone.
    pub main_hidden: bool,
    /// A main window is being opened (its handle arrives asynchronously).
    main_opening: bool,
}

impl ShellApp {
    pub fn quitting(&self) -> bool {
        self.quit.phase != QuitPhase::Idle
    }
}

impl Global for ShellApp {}

/// Register the shell's keys, actions and quit sequence (the app and the
/// headless tests share this).
pub fn install(host: Arc<ShellHost>, options: AppOptions, cx: &mut App) {
    // Load the syntax set on the highlight thread before the first code block.
    crate::model::highlight::warm_up();
    text_input::bind_keys(cx);
    shell::bind_keys(cx);
    crate::ui::conversation::bind_keys(cx);
    cx.bind_keys([KeyBinding::new(crate::primary!("q"), Quit, None)]);
    cx.set_quit_mode(QuitMode::Explicit);
    let data = ShellHost::paths(&options.home).data;
    cx.set_global(ShellApp {
        host,
        options,
        main: None,
        mounted: false,
        quit: QuitFlow::new(cfg!(windows)),
        quit_after_close: None,
        locale: desktop_locale::resolve("en"),
        welcome: None,
        entered: false,
        startup_error: None,
        updates: UpdateCenter::default(),
        notice: BackgroundNotice::new(&data),
        #[cfg(windows)]
        tray: None,
        focus_log: Vec::new(),
        main_hidden: false,
        main_opening: false,
    });
    cx.on_action(|_: &Quit, cx| request_quit(cx));
    cx.on_action(|_: &CheckForUpdates, cx| updates::open_prompt(true, cx));
        // The system's own quit (logout, Dock → Quit) skips the action. GPUI
        // runs quit observers, then drops every window (and with them the
        // views' tasks and the Host admissions they hold), then polls the
        // observers' futures for 200 ms. So the close starts in the future,
        // after the windows are gone, and waits there (bounded) for the
        // Backend: nothing on this thread still holds an admission.
        let fallback = cx.global::<ShellApp>().host.clone();
        cx.on_app_quit(move |cx| {
            let pending = cx.global::<ShellApp>().quit_after_close.is_none() && !fallback.is_closed();
            let host = fallback.clone();
            async move {
                if pending && !host.shutdown_blocking(FALLBACK_CLOSE_WAIT) {
                    eprintln!("Desktop Host cleanup did not finish before the app quit");
                }
            }
        })
        .detach();
    // Settings from the menu: forward to the main window's view.
    cx.on_action(|_: &OpenSettings, cx| {
        if let Some(main) = cx.global::<ShellApp>().main {
            main.update(cx, |shell, _, cx| {
                shell.open_settings(None, cx);
            })
            .ok();
        }
    });
}

/// A quit request from the shell (menu, shortcut, window close).
pub fn request_quit(cx: &mut App) {
    let step = cx.global_mut::<ShellApp>().quit.request();
    run_step(step, cx);
}

fn run_step(step: Step, cx: &mut App) {
    match step {
        Step::Nothing => {}
        // Declined, or the close could not start: the window comes back.
        Step::Restore => {
            if cx.global::<ShellApp>().main.is_none() {
                show_main(cx);
            }
        }
        Step::Inspect => {
            let host = cx.global::<ShellApp>().host.clone();
            cx.spawn(async move |cx| {
                let row = host.quit_row().await;
                cx.update(|cx| {
                    let step = cx.global_mut::<ShellApp>().quit.inspected(row);
                    run_step(step, cx);
                });
            })
            .detach();
        }
        Step::Confirm { detail } => {
            let window = cx.global::<ShellApp>().main.map(|main| *main);
            let answer = window.and_then(|window| {
                window
                    .update(cx, |_, window, cx| window.prompt(PromptLevel::Warning, "Quit?", Some(detail), &["Quit", "Cancel"], cx))
                    .ok()
            });
            match answer {
                Some(answer) => {
                    cx.spawn(async move |cx| {
                        // A dismissed dialog declines.
                        let accepted = answer.await.is_ok_and(|button| button == 0);
                        cx.update(|cx| {
                            let step = cx.global_mut::<ShellApp>().quit.confirmed(accepted);
                            run_step(step, cx);
                        });
                    })
                    .detach();
                }
                // No window to ask in: the original finishes the quit.
                None => {
                    let step = cx.global_mut::<ShellApp>().quit.confirmed(true);
                    run_step(step, cx);
                }
            }
        }
        Step::CloseBackend => {
            // `finishQuit`: late notice answers are ignored, the tray icon goes.
            {
                let app = cx.global_mut::<ShellApp>();
                app.notice.dispose();
                #[cfg(windows)]
                app.tray.take();
                app.welcome = None;
            }
            // The windows go first: their views' tasks drop, releasing the
            // Host admissions the teardown waits for.
            for window in cx.windows() {
                window.update(cx, |_, window, _| window.remove_window()).ok();
            }
            let app = cx.global_mut::<ShellApp>();
            app.main = None;
            let finished = app.host.shutdown_in_background();
            cx.spawn(async move |cx| {
                // A dropped sender: the close never ran.
                let outcome = finished.await.unwrap_or_else(|_| CloseOutcome::NotStarted("Desktop Host cleanup stopped".into()));
                cx.update(|cx| {
                    if let CloseOutcome::NotStarted(error) = &outcome {
                        eprintln!("{error}");
                    }
                    let step = cx.global_mut::<ShellApp>().quit.close_finished(outcome);
                    run_step(step, cx);
                });
            })
            .detach();
        }
        Step::QuitApp => {
            let app = cx.global_mut::<ShellApp>();
            app.quit_after_close = Some(app.host.is_closed());
            cx.quit();
        }
    }
}

/// Open the main window (or bring the existing one forward).
pub fn show_main(cx: &mut App) {
    if let Some(main) = cx.global::<ShellApp>().main {
        let hidden = std::mem::take(&mut cx.global_mut::<ShellApp>().main_hidden);
        let shown = main.update(cx, |_, window, _| {
            if hidden {
                crate::ui::window_visibility::show(window);
            }
            window.activate_window()
        });
        if shown.is_ok() {
            cx.activate(true);
            return;
        }
    }
    // One open at a time: a second focus request meanwhile only activates.
    if cx.global::<ShellApp>().main_opening {
        cx.activate(true);
        return;
    }
    cx.global_mut::<ShellApp>().main_opening = true;
    let (host, options, mounted) = {
        let app = cx.global::<ShellApp>();
        (app.host.clone(), app.options.clone(), app.mounted)
    };
    let mount = (!mounted).then(|| (options.home.clone(), options.mount.clone()));
    cx.global_mut::<ShellApp>().mounted = true;
    let bounds = Bounds::centered(None, size(px(1180.), px(760.)), cx);
    let window_options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions { title: Some("DSH".into()), ..Default::default() }),
        app_id: Some("dsh-desktop-gpui".into()),
        window_min_size: Some(size(px(720.), px(480.))),
        ..Default::default()
    };
    let opened = cx.open_window(window_options, move |window, cx| {
        // Closing hides (original main.ts: "the page and the Host keep
        // running"): the window and its view stay (hidden; on Linux it
        // closes), the Host stays; a focus request shows it again. Windows
        // asks once first.
        window.on_window_should_close(cx, |window, cx| close_main(window, cx));
        cx.new(|cx| Shell::new(host, mount, window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opened.await;
        cx.update(|cx| {
            let app = cx.global_mut::<ShellApp>();
            app.main_opening = false;
            if let Ok(handle) = opened {
                app.main = Some(handle);
                app.main_hidden = false;
            }
        });
    })
    .detach();
    cx.activate(true);
}

/// Hide the main window, keeping it and its view (`hideMainWindow`):
/// `false` = the window stays open (hidden); `true` = close it instead
/// (Linux: GPUI 0.3 offers no hide there).
fn hide_main(window: &mut gpui::Window, cx: &mut App) -> bool {
    if cfg!(target_os = "macos") {
        // The shell's only window: hiding the app hides it; the Dock or a
        // focus request shows it again.
        cx.global_mut::<ShellApp>().main_hidden = true;
        cx.hide();
        return false;
    }
    if crate::ui::window_visibility::hide(window) {
        cx.global_mut::<ShellApp>().main_hidden = true;
        return false;
    }
    true
}

/// The main window's close request: hide now, or after the Windows notice.
fn close_main(window: &mut gpui::Window, cx: &mut App) -> bool {
    if cx.global::<ShellApp>().quitting() {
        return false;
    }
    if !tray::PLATFORM_HAS_TRAY {
        return hide_main(window, cx);
    }
    match cx.global_mut::<ShellApp>().notice.close() {
        CloseStep::Hide => hide_main(window, cx),
        CloseStep::Nothing | CloseStep::FocusNotice => false,
        CloseStep::Ask => {
            let copy = tray::notice_copy(&cx.global::<ShellApp>().locale);
            let answer = window.prompt(PromptLevel::Info, &copy.message, None, &[copy.confirm.as_str()], cx);
            let handle = window.window_handle();
            cx.spawn(async move |cx| {
                let response = answer.await.ok().map(|index| index as i32);
                cx.update(|cx| {
                    if cx.global_mut::<ShellApp>().notice.answered(response) {
                        handle
                            .update(cx, |_, window, cx| {
                                if hide_main(window, cx) {
                                    window.remove_window();
                                }
                            })
                            .ok();
                    }
                });
            })
            .detach();
            false
        }
    }
}

fn menus(cx: &App) {
    let m = cx.global::<ShellApp>().locale.messages;
    cx.set_menus([Menu::new("DSH").items([
        MenuItem::action(m.checkUpdatesMenu, CheckForUpdates),
        MenuItem::action("Settings…", OpenSettings),
        MenuItem::separator(),
        MenuItem::action(m.quitApplication, Quit),
    ])]);
}

/// Whether a window handle still names an open window.
fn alive<V: 'static>(handle: Option<WindowHandle<V>>, cx: &mut App) -> bool {
    handle.is_some_and(|handle| handle.update(cx, |_, _, _| ()).is_ok())
}

/// `focusPrimaryWindow`: raise the window that matters now, or create the main one.
pub fn focus_primary(cx: &mut App) {
    let windows = {
        let (welcome, main) = (cx.global::<ShellApp>().welcome, cx.global::<ShellApp>().main);
        let welcome = alive(welcome, cx);
        let main = alive(main, cx);
        let app = cx.global::<ShellApp>();
        deep_link::Windows {
            quitting: app.quitting(),
            mandatory: app.updates.mandatory(),
            welcome,
            main,
            entered_workspace: app.entered || main,
        }
    };
    let target = deep_link::focus_target(windows);
    trace(&format!("focus {target:?}"));
    cx.global_mut::<ShellApp>().focus_log.push(target);
    match target {
        FocusTarget::Nothing => {}
        // The screen lives in the main (or welcome) window.
        FocusTarget::Mandatory => {
            if windows.welcome {
                activate(cx.global::<ShellApp>().welcome, cx);
            } else {
                show_main(cx);
            }
        }
        FocusTarget::Welcome => activate(cx.global::<ShellApp>().welcome, cx),
        FocusTarget::Main => show_main(cx),
        FocusTarget::CreateMain => open_initial(cx),
    }
}

fn activate<V: 'static>(handle: Option<WindowHandle<V>>, cx: &mut App) {
    if let Some(handle) = handle {
        handle.update(cx, |_, window, _| window.activate_window()).ok();
        cx.activate(true);
    }
}

/// `DSH_GPUI_TRACE=1`: activations and focus decisions on stderr (live checks).
fn trace(line: &str) {
    if std::env::var_os("DSH_GPUI_TRACE").is_some() {
        eprintln!("dsh-gpui: {line}");
    }
}

/// A later launch (single instance) or a delivered link.
pub fn route(route: Route, cx: &mut App) {
    trace(&format!("route {route:?}"));
    if route == Route::Focus {
        focus_primary(cx);
    }
}

/// `openInitialWindow`: no window is open; the welcome facts pick one again.
pub fn open_initial(cx: &mut App) {
    if cx.global::<ShellApp>().entered {
        show_main(cx);
        return;
    }
    let host = cx.global::<ShellApp>().host.clone();
    let facts = host.welcome();
    cx.spawn(async move |cx| {
        let facts = facts.await;
        cx.update(|cx| match facts {
            Ok(facts) if facts.needs_welcome() => open_welcome(cx),
            _ => enter_workspace(cx),
        });
    })
    .detach();
}

/// The welcome window (or bring it forward).
pub fn open_welcome(cx: &mut App) {
    let existing = cx.global::<ShellApp>().welcome;
    if alive(existing, cx) {
        activate(existing, cx);
        return;
    }
    let (host, locale) = {
        let app = cx.global::<ShellApp>();
        (app.host.clone(), app.locale)
    };
    let bounds = Bounds::centered(None, size(px(welcome::SIZE.0), px(welcome::SIZE.1)), cx);
    let window_options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions { title: Some(locale.messages.welcomeTitle.into()), ..Default::default() }),
        app_id: Some("dsh-desktop-gpui".into()),
        is_resizable: false,
        ..Default::default()
    };
    let opened = cx.open_window(window_options, move |window, cx| {
        // Closing the welcome window: macOS keeps the app (the Dock reopens
        // it); elsewhere it quits (desktop/src/welcome_flow.rs `Closed`).
        window.on_window_should_close(cx, |_, cx| {
            if cfg!(target_os = "macos") {
                cx.global_mut::<ShellApp>().welcome = None;
                return true;
            }
            request_quit(cx);
            false
        });
        cx.new(|cx| Welcome::new(host, locale, window, cx))
    });
    cx.spawn(async move |cx| match opened.await {
        Ok(handle) => cx.update(|cx| cx.global_mut::<ShellApp>().welcome = Some(handle)),
        Err(error) => eprintln!("The welcome window did not open: {error}"),
    })
    .detach();
    cx.activate(true);
}

/// Leave the welcome flow (a key saved, "Set up later", or not needed): the
/// main window takes over.
pub fn enter_workspace(cx: &mut App) {
    let welcome = {
        let app = cx.global_mut::<ShellApp>();
        app.entered = true;
        app.welcome.take()
    };
    // Deferred: the welcome view may be the one calling.
    cx.defer(move |cx| {
        if let Some(welcome) = welcome {
            welcome.update(cx, |_, window, _| window.remove_window()).ok();
        }
        show_main(cx);
    });
}

/// Mount the Host, then pick the first window and start the tray and the
/// update checks (the app; the headless tests drive the pieces directly).
pub fn start(cx: &mut App) {
    let (host, options) = {
        let app = cx.global_mut::<ShellApp>();
        app.mounted = true;
        (app.host.clone(), app.options.clone())
    };
    cx.spawn(async move |cx| {
        let mounted = host.mount(options.home.clone(), options.mount.clone()).await;
        let facts = match &mounted {
            Ok(_) => host.welcome().await.ok(),
            Err(_) => None,
        };
        cx.update(|cx| {
            let languages: Vec<String> = sys_locale::get_locales().collect();
            let preference = facts.as_ref().and_then(|facts| facts.locale_preference.clone());
            let app = cx.global_mut::<ShellApp>();
            app.locale = desktop_locale::startup(preference.as_deref(), &languages);
            app.startup_error = match mounted {
                Ok(facts) if facts.root_errors.is_empty() => None,
                Ok(facts) => Some(format!("Some plugins failed to start: {:?}", facts.root_errors)),
                Err(error) => Some(format!("The desktop Host did not start: {error}")),
            };
            menus(cx);
            register_scheme();
            install_tray(cx);
            if facts.is_some_and(|facts| facts.needs_welcome()) {
                open_welcome(cx);
            } else {
                enter_workspace(cx);
            }
            updates::start(cx);
        });
    })
    .detach();
}

/// Windows: point `dsh:` links at this executable when packaged (a release
/// build here) or opted in (`DSH_DESKTOP_DEV_APP=1`). macOS registers through
/// the bundle's Info.plist; Linux through the package's .desktop entry.
#[cfg(windows)]
fn register_scheme() {
    let flag = std::env::var(deep_link::DEVELOPMENT_FLAG).ok();
    if deep_link::registers(!cfg!(debug_assertions), flag.as_deref()) {
        if let Err(error) = crate::platform::deep_link_windows::register(deep_link::SCHEME) {
            eprintln!("Unable to register desktop protocol: {error}");
        }
    }
}

#[cfg(not(windows))]
fn register_scheme() {}

/// The Windows tray for the whole run (`new DesktopTray` in main.ts).
#[cfg(windows)]
fn install_tray(cx: &mut App) {
    let menu = tray::menu(&cx.global::<ShellApp>().locale);
    let icon = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join("tray.ico"))).filter(|path| path.exists());
    match crate::platform::tray_windows::Tray::start(menu, icon) {
        Ok((handle, mut commands)) => {
            cx.global_mut::<ShellApp>().tray = Some(handle);
            cx.spawn(async move |cx| {
                while let Some(command) = commands.recv().await {
                    cx.update(|cx| match command {
                        tray::Command::Open => focus_primary(cx),
                        tray::Command::Quit => request_quit(cx),
                    });
                }
            })
            .detach();
        }
        Err(error) => eprintln!("desktop tray: unavailable: {error}"),
    }
}

#[cfg(not(windows))]
fn install_tray(_cx: &mut App) {}

/// Run the shell (does not return until the app quits).
pub fn run(options: AppOptions, host: Arc<ShellHost>, instance: Option<crate::platform::single_instance::Primary>) {
    let application = application();
    // macOS: the Dock icon of a running app with no visible window.
    application.on_reopen(focus_primary);
    // macOS delivers `dsh:` links here (the bundle's CFBundleURLTypes); the
    // callback has no app context, so the links travel through a channel.
    let (links, mut delivered) = tokio::sync::mpsc::unbounded_channel::<Vec<String>>();
    application.on_open_urls(move |urls| {
        let _ = links.send(urls);
    });
    application.run(move |cx: &mut App| {
        install(host.clone(), options, cx);
        menus(cx);
        cx.spawn(async move |cx| {
            while let Some(urls) = delivered.recv().await {
                trace(&format!("open-url {urls:?}"));
                cx.update(|cx| route(deep_link::route_urls(&urls), cx));
            }
        })
        .detach();
        if let Some(mut instance) = instance {
            cx.spawn(async move |cx| {
                while let Some(activation) = instance.activations.recv().await {
                    trace(&format!("second-instance {:?}", activation.args));
                    cx.update(|cx| route(deep_link::route_launch(&activation.args), cx));
                }
                drop(instance);
            })
            .detach();
        }
        start(cx);
    });
}

#[cfg(target_os = "linux")]
fn application() -> gpui::Application {
    use crate::platform::linux::{DisplayEnv, IslandSettings, choose};
    crate::platform::linux::application(choose(&DisplayEnv::detect(), IslandSettings::default()))
}

#[cfg(not(target_os = "linux"))]
fn application() -> gpui::Application {
    gpui_platform::application()
}
