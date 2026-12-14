//! `gpui-spike [--home DIR] [--no-island] [--exit-when-ready] [--prompt TEXT]`
//! Opens the GPUI shell over a desktop root mounted under DIR (default
//! gpui-spike/work/home) with the loopback model: no network model.
use gpui::{App, AppContext, Bounds, KeyBinding, WindowBounds, WindowOptions, actions, px, size};
use gpui_spike::{composer, host::SpikeHost, timing, ui::Shell};
use std::sync::atomic::Ordering;

actions!(spike, [Quit]);

fn main() {
    timing::start();
    let mut args = std::env::args().skip(1);
    let mut home = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/work/home"));
    let mut island = true;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--home" => home = args.next().expect("--home DIR").into(),
            "--no-island" => island = false,
            "--prompt" => {
                let _ = timing::AUTO_PROMPT.set(args.next().expect("--prompt TEXT"));
            }
            "--exit-when-ready" => timing::EXIT_WHEN_READY.store(true, Ordering::Relaxed),
            other => panic!("unknown argument {other}"),
        }
    }
    std::fs::create_dir_all(&home).expect("home");
    let home = dunce::canonicalize(&home).expect("home");
    // The Host's plugins resolve `$DSH_HOME` from the process environment
    // (as in the Tauri shell, where the user sets it).
    // SAFETY: no other thread exists yet.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = SpikeHost::start().expect("dsh-host thread");
    gpui_platform::application().run(move |cx: &mut App| {
        composer::bind_keys(cx);
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        cx.on_action(|_: &Quit, cx| cx.quit());
        let quit_host = host.clone();
        cx.on_app_quit(move |_| {
            let host = quit_host.clone();
            async move { host.shutdown().await }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1180.), px(760.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let (host, home) = (host.clone(), home.clone());
        cx.open_window(options, move |window, cx| cx.new(|cx| Shell::new(host, home, island, true, window, cx)))
            .detach();
        cx.activate(true);
        timing::mark("window requested");
    });
}
