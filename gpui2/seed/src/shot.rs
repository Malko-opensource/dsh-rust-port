//! `gpui2-shot HOME OUTDIR`: run the real app (macOS window, Metal), select
//! the newest Session, and save main / picker / settings frames with
//! `Window::render_to_image`, then quit through the shell's quit sequence.
use desktop_gpui::{host::{MountOptions, ShellHost}, ui::app::{self, AppOptions, ShellApp}};
use gpui::{App, AppContext};
use std::{path::PathBuf, time::Duration};

fn save(cx: &mut App, out: &PathBuf, name: &str) {
    let main = cx.global::<ShellApp>().main.expect("main window");
    let image = main.update(cx, |_, window, _| window.render_to_image()).unwrap().unwrap();
    image.save(out.join(name)).unwrap();
    println!("saved {}", out.join(name).display());
}

fn main() {
    // A timeout or failed capture prints its reason and exits 1: a panic
    // inside the AppKit run loop would abort (SIGABRT) and raise the macOS
    // crash dialog in front of the user.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("FAILED: {info}");
        std::process::exit(1);
    }));
    let mut args = std::env::args().skip(1);
    let home = std::fs::canonicalize(args.next().unwrap()).unwrap();
    let out = PathBuf::from(args.next().unwrap());
    std::fs::create_dir_all(&out).unwrap();
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    gpui_platform::application().run(move |cx: &mut App| {
        app::install(host.clone(), AppOptions { home, mount: MountOptions { loopback: true } }, cx);
        // Registered after the shell's fallback: its future is polled after it.
        let probe = host.clone();
        cx.on_app_quit(move |_| {
            let probe = probe.clone();
            async move { println!("system quit: backend closed = {}", probe.is_closed()); }
        })
        .detach();
        app::show_main(cx);
        cx.spawn(async move |cx| {
            let pause = |ms| cx.background_executor().timer(Duration::from_millis(ms));
            pause(5000).await;
            cx.update(|cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, _, cx| {
                    let newest = shell.sessions.effective().by_id.values().max_by(|a, b| a.updated_at.total_cmp(&b.updated_at)).map(|s| s.id.clone());
                    let oldest = shell.sessions.effective().by_id.values().min_by(|a, b| a.updated_at.total_cmp(&b.updated_at)).map(|s| s.id.clone());
                    for id in [oldest, newest].into_iter().flatten() { shell.select_session(&id, cx); }
                    cx.notify();
                }).unwrap();
            });
            pause(800).await;
            cx.update(|cx| save(cx, &out, "gpui2-main.png"));
            cx.update(|cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, window, cx| shell.set_picker_open(true, window, cx)).unwrap();
            });
            pause(800).await;
            cx.update(|cx| save(cx, &out, "gpui2-picker.png"));
            cx.update(|cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, window, cx| { shell.set_picker_open(false, window, cx); shell.open_settings(Some("models"), cx); }).unwrap();
            });
            pause(800).await;
            cx.update(|cx| save(cx, &out, "gpui2-settings.png"));
            // A system-initiated quit (no Quit action), with a request in flight.
            cx.update(|cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, _, cx| shell.refresh_list(cx)).unwrap();
                cx.quit();
            });
        }).detach();
    });
    println!("quit cleanly");
}
