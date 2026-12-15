//! `gpui2b-shot MODE HOME OUTDIR`: run the real app (macOS window, Metal)
//! through `app::start` and save frames with `Window::render_to_image`, then
//! quit through the shell's Quit action.
//! - `main`: a seeded profile (gpui2-seed): the workspace with Sessions,
//!   the newest selected → gpui2-main.png.
//! - `welcome`: a fresh profile → gpui2b-welcome.png, then the key page with
//!   a rejected key → gpui2b-welcome-key.png.
//! - `updates`: a seeded profile and loopback fixture endpoints: the
//!   indicator for 9.0.0 → gpui2b-update.png, then the mandatory screen →
//!   gpui2b-mandatory.png.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    model::welcome::ButtonId,
    ui::{app::{self, AppOptions, Quit, ShellApp}, updates},
    update::{Sources, feed, fixture::{Reply, Responder}, policy},
};
use gpui::{AnyWindowHandle, App, AppContext, AsyncApp};
use std::{path::PathBuf, time::Duration};

fn save(cx: &mut App, window: AnyWindowHandle, out: &PathBuf, name: &str) {
    // Draw now: the display link stops while the window is occluded or the
    // display sleeps, and render_to_image reads the last drawn scene.
    let image = window
        .update(cx, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.render_to_image()
        })
        .unwrap()
        .unwrap();
    image.save(out.join(name)).unwrap();
    println!("saved {}", out.join(name).display());
}

async fn until(cx: &mut AsyncApp, what: &str, done: impl Fn(&mut App) -> bool) {
    for _ in 0..(if std::env::var_os("PARITY_FORCE_TIMEOUT").is_some() { 1 } else { 300 }) {
        if cx.update(|cx| done(cx)) {
            return;
        }
        cx.background_executor().timer(Duration::from_millis(50)).await;
    }
    panic!("timed out: {what}");
}

fn main_window(cx: &mut App) -> Option<AnyWindowHandle> {
    let main = cx.global::<ShellApp>().main?;
    main.update(cx, |_, _, _| ()).ok().map(|_| *main)
}

fn welcome_window(cx: &mut App) -> Option<AnyWindowHandle> {
    let welcome = cx.global::<ShellApp>().welcome?;
    welcome.update(cx, |_, _, _| ()).ok().map(|_| *welcome)
}

fn main() {
    // Never abort a GUI capture process (a macOS crash dialog): report and exit(1).
    std::panic::set_hook(Box::new(|info| {
        eprintln!("FAILED: {info}");
        std::process::exit(1);
    }));
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap();
    let home = std::fs::canonicalize(args.next().unwrap()).unwrap();
    let out = PathBuf::from(args.next().unwrap());
    std::fs::create_dir_all(&out).unwrap();
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    let servers = (mode == "updates").then(|| {
        (
            Responder::start(vec![Reply::json(403, &serde_json::json!({"code": 40005, "data": {"desktop_app_link": "https://dl.example/download", "show_content": {"title": "Update to continue", "detail": "This version is no longer supported. Update to continue. Tasks in progress will keep running until you confirm installation and restart."}}}))]),
            Responder::start(vec![Reply::text(200, "version: 9.0.0\nfiles:\n  - url: DSH-9.0.0.zip\n")]),
        )
    });
    let home_for_sources = home.clone();
    gpui_platform::application().run(move |cx: &mut App| {
        app::install(host.clone(), AppOptions { home: home.clone(), mount: MountOptions { loopback: true } }, cx);
        if let Some((policy_server, feed_server)) = &servers {
            let config = home_for_sources.join("resources/app-update.yml");
            std::fs::write(&config, format!("provider: generic\nurl: {}\n", feed_server.origin())).unwrap();
            let identity = policy::Identity::current("en").unwrap_or_else(|_| policy::Identity {
                platform: Some(ported_runtime::platform_client_metadata::DesktopPlatform::MacOs),
                arch: "arm64",
                client_version: "0.2.3-alpha.3".into(),
                bundled_version: "0.2.3".into(),
                locale: "en".into(),
            });
            let config_json = serde_json::json!({"origin": policy_server.origin(), "allowedPageOrigins": ["https://dl.example"]});
            updates::set_sources(
                Sources {
                    feed: Some(feed::Install {
                        config,
                        data: home_for_sources.join("shell-data"),
                        client_version: identity.client_version.clone(),
                        bundled_version: identity.bundled_version.clone(),
                        channel: "nightly".into(),
                        channel_source: "default",
                        config_version: "0".into(),
                    }),
                    policy: Some(policy::Policy::new(policy::Config::resolve(&config_json, true).unwrap(), identity).unwrap()),
                    errors: Vec::new(),
                },
                cx,
            );
        }
        app::start(cx);
        let mode = mode.clone();
        let out = out.clone();
        cx.spawn(async move |cx| {
            let executor = cx.background_executor().clone();
            let pause = |ms| executor.timer(Duration::from_millis(ms));
            match mode.as_str() {
                "main" => {
                    until(cx, "the main window", |cx| main_window(cx).is_some()).await;
                    until(cx, "the Sessions", |cx| {
                        let main = cx.global::<ShellApp>().main.unwrap();
                        main.update(cx, |shell, _, _| shell.sessions.effective().by_id.len() >= 3).unwrap_or(false)
                    })
                    .await;
                    cx.update(|cx| {
                        let main = cx.global::<ShellApp>().main.unwrap();
                        main.update(cx, |shell, _, cx| {
                            let mut ids: Vec<_> = shell.sessions.effective().by_id.values().map(|s| (s.updated_at, s.id.clone())).collect();
                            ids.sort_by(|a, b| a.0.total_cmp(&b.0));
                            for (_, id) in ids { shell.select_session(&id, cx); }
                            cx.notify();
                        }).unwrap();
                    });
                    pause(1200).await;
                    cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui2-main.png") });
                }
                "empty" => {
                    // Seeded profile, nothing opened: the sidebar and the dock's empty state.
                    until(cx, "the main window", |cx| main_window(cx).is_some()).await;
                    until(cx, "the Sessions", |cx| {
                        let main = cx.global::<ShellApp>().main.unwrap();
                        main.update(cx, |shell, _, _| shell.sessions.effective().by_id.len() >= 3).unwrap_or(false)
                    })
                    .await;
                    pause(1200).await;
                    cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "parity-empty.png") });
                }
                "welcome" => {
                    until(cx, "the welcome window", |cx| welcome_window(cx).is_some()).await;
                    pause(1200).await;
                    cx.update(|cx| { let w = welcome_window(cx).unwrap(); save(cx, w, &out, "gpui2b-welcome.png") });
                    cx.update(|cx| {
                        let welcome = cx.global::<ShellApp>().welcome.unwrap();
                        welcome.update(cx, |view, window, cx| {
                            view.press(ButtonId::ApiKey, window, cx);
                            view.key.update(cx, |key, cx| key.set_text("DEEPSEEK_API_KEY=sk-1", window, cx));
                        }).unwrap();
                    });
                    pause(300).await;
                    cx.update(|cx| {
                        let welcome = cx.global::<ShellApp>().welcome.unwrap();
                        welcome.update(cx, |view, window, cx| view.press(ButtonId::SaveKey, window, cx)).unwrap();
                    });
                    pause(1200).await;
                    cx.update(|cx| { let w = welcome_window(cx).unwrap(); save(cx, w, &out, "gpui2b-welcome-key.png") });
                }
                "updates" => {
                    until(cx, "the main window", |cx| main_window(cx).is_some()).await;
                    cx.update(updates::check_feed);
                    until(cx, "the offer", |cx| updates::indicator(cx).is_some()).await;
                    pause(1200).await;
                    cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui2b-update.png") });
                    cx.update(|cx| updates::check_policy("startup", cx));
                    until(cx, "the block", |cx| cx.global::<ShellApp>().updates.policy.blocking).await;
                    pause(1200).await;
                    cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui2b-mandatory.png") });
                }
                other => panic!("unknown mode {other}"),
            }
            // Quit through the shell's own sequence (Backend first).
            cx.update(|cx| cx.dispatch_action(&Quit));
            until(cx, "the quit", |cx| cx.global::<ShellApp>().quit_after_close.is_some()).await;
            cx.update(|cx| println!("quit: backend closed first = {:?}", cx.global::<ShellApp>().quit_after_close));
        })
        .detach();
    });
}
