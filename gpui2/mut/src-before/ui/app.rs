//! The application: start, main window, menus, single instance, quit.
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
//! Backend with a bounded wait.
use crate::host::{MountOptions, ShellHost};
use crate::model::quit::{QuitFlow, Step};
use crate::ui::shell::{self, OpenSettings, Shell};
use crate::ui::text_input;
use gpui::{
    App, AppContext, Bounds, Global, KeyBinding, Menu, MenuItem, PromptLevel, QuitMode, TitlebarOptions,
    WindowBounds, WindowHandle, WindowOptions, actions, px, size,
};
use std::{path::PathBuf, sync::Arc, time::Duration};

actions!(dsh_app, [Quit]);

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
}

impl Global for ShellApp {}

/// Register the shell's keys, actions and quit sequence (the app and the
/// headless tests share this).
pub fn install(host: Arc<ShellHost>, options: AppOptions, cx: &mut App) {
    text_input::bind_keys(cx);
    shell::bind_keys(cx);
    cx.bind_keys([KeyBinding::new(crate::primary!("q"), Quit, None)]);
    cx.set_quit_mode(QuitMode::Explicit);
    cx.set_global(ShellApp {
        host,
        options,
        main: None,
        mounted: false,
        quit: QuitFlow::new(cfg!(windows)),
        quit_after_close: None,
    });
    cx.on_action(|_: &Quit, cx| request_quit(cx));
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
        Step::Nothing | Step::Restore => {}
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
            // The windows go first: their views' tasks drop, releasing the
            // Host admissions the teardown waits for.
            for window in cx.windows() {
                window.update(cx, |_, window, _| window.remove_window()).ok();
            }
            let app = cx.global_mut::<ShellApp>();
            app.main = None;
            let finished = app.host.shutdown_in_background();
            cx.spawn(async move |cx| {
                let _ = finished.await;
                cx.update(|cx| {
                    let step = cx.global_mut::<ShellApp>().quit.backend_closed();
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
        if main.update(cx, |_, window, _| window.activate_window()).is_ok() {
            cx.activate(true);
            return;
        }
    }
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
        // macOS keeps the app running without windows (QuitMode::Explicit);
        // elsewhere closing the main window quits, through the quit sequence.
        window.on_window_should_close(cx, |_, cx| {
            if cfg!(target_os = "macos") {
                return true;
            }
            request_quit(cx);
            false
        });
        cx.new(|cx| Shell::new(host, mount, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Ok(handle) = opened.await {
            cx.update(|cx| cx.global_mut::<ShellApp>().main = Some(handle));
        }
    })
    .detach();
    cx.activate(true);
}

fn menus(cx: &App) {
    cx.set_menus([Menu::new("DSH").items([
        MenuItem::action("Settings…", OpenSettings),
        MenuItem::separator(),
        MenuItem::action("Quit", Quit),
    ])]);
}

/// Run the shell (does not return until the app quits).
pub fn run(options: AppOptions, host: Arc<ShellHost>, instance: Option<crate::platform::single_instance::Primary>) {
    let application = application();
    application.on_reopen(|cx| show_main(cx));
    application.run(move |cx: &mut App| {
        install(host.clone(), options, cx);
        menus(cx);
        // The system's own quit (logout, Dock → Quit) skips the action: close
        // the Backend here, waiting a bounded time on this thread.
        let fallback = host.clone();
        cx.on_app_quit(move |cx| {
            if cx.global::<ShellApp>().quit_after_close.is_none() && !fallback.is_closed() {
                if !fallback.shutdown_blocking(FALLBACK_CLOSE_WAIT) {
                    eprintln!("Desktop Host cleanup did not finish before the app quit");
                }
            }
            async {}
        })
        .detach();
        if let Some(mut instance) = instance {
            cx.spawn(async move |cx| {
                while let Some(_activation) = instance.activations.recv().await {
                    // Deep-link arguments wait for the deep-link step.
                    cx.update(show_main);
                }
                drop(instance);
            })
            .detach();
        }
        show_main(cx);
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
