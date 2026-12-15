//! Headless GPUI flows of the second step-2 slice over the real desktop
//! root (loopback model): the first-run welcome window, focus routing for
//! later launches and `dsh:` links, the update prompt and the blocking
//! mandatory-update screen against a loopback fixture endpoint.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    model::{
        deep_link::{self, FocusTarget},
        update::Phase,
        welcome::{ButtonId, Page},
    },
    ui::{
        app::{self, AppOptions, ShellApp},
        shell::Shell,
        updates,
        welcome::Welcome,
    },
    update::{
        Sources, feed,
        fixture::{Reply, Responder},
        policy,
    },
};
use gpui::{App, TestAppContext, WindowHandle};
use serde_json::json;
use std::{path::PathBuf, sync::Arc, time::Duration};

fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

static HOME_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Fixture {
    _dir: tempfile::TempDir,
    home: PathBuf,
    host: Arc<ShellHost>,
    _home_env: std::sync::MutexGuard<'static, ()>,
}

/// A fresh profile; the app mounts it (`app::start`).
fn fixture() -> Fixture {
    let home_env = HOME_ENV.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::Builder::new().prefix("flows-").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    // SAFETY: fixtures are serialized by HOME_ENV and the previous Host has shut down.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    Fixture { _dir: dir, home, host, _home_env: home_env }
}

fn start(fixture: &Fixture, cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let options = AppOptions { home: fixture.home.clone(), mount: MountOptions { loopback: true } };
    let host = fixture.host.clone();
    cx.update(|cx| {
        app::install(host, options, cx);
        app::start(cx);
    });
}

fn wait(cx: &mut TestAppContext, what: &str, done: impl Fn(&mut App) -> bool) {
    for _ in 0..1500 {
        cx.run_until_parked();
        if cx.update(|cx| done(cx)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("timed out waiting for {what}");
}

fn alive<V: 'static>(handle: Option<WindowHandle<V>>, cx: &mut App) -> bool {
    handle.is_some_and(|handle| handle.update(cx, |_, _, _| ()).is_ok())
}

fn welcome(cx: &mut App) -> Option<WindowHandle<Welcome>> {
    cx.global::<ShellApp>().welcome
}

fn main(cx: &mut App) -> Option<WindowHandle<Shell>> {
    cx.global::<ShellApp>().main
}

fn press(cx: &mut TestAppContext, id: ButtonId) {
    cx.update(|cx| {
        let handle = welcome(cx).expect("welcome window");
        handle.update(cx, |view, window, cx| view.press(id, window, cx)).unwrap();
    });
    cx.run_until_parked();
}

fn shutdown(host: &Arc<ShellHost>, cx: &mut TestAppContext) {
    let mut finished = host.shutdown_in_background();
    for _ in 0..2000 {
        if finished.try_recv().is_ok() {
            return;
        }
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the Host did not shut down");
}

#[gpui::test]
fn a_fresh_profile_welcomes_and_a_saved_key_enters_the_workspace(cx: &mut TestAppContext) {
    let fixture = fixture();
    start(&fixture, cx);
    wait(cx, "the welcome window", |cx| alive(welcome(cx), cx));
    // Only the welcome window: the workspace waits.
    assert!(!cx.update(|cx| alive(main(cx), cx)));
    let copy = cx.update(|cx| {
        let handle = welcome(cx).unwrap();
        handle.update(cx, |view, _, _| view.flow.copy(view.locale.messages)).unwrap()
    });
    assert!(copy.starts_with("DeepSeek Harness\nDeepSeek Harness\n"), "{copy}");
    // A later launch focuses the welcome window, not a new main window.
    cx.update(|cx| app::route(deep_link::route_launch(&["dsh://anything".into()]), cx));
    assert_eq!(cx.update(|cx| cx.global::<ShellApp>().focus_log.last().copied()), Some(FocusTarget::Welcome));
    // Sign in: no sign-in service in this port, so the failure page with retry and key.
    press(cx, ButtonId::SignIn);
    let ids = cx.update(|cx| {
        let handle = welcome(cx).unwrap();
        handle.update(cx, |view, _, _| view.flow.buttons(view.locale.messages).iter().map(|b| b.id).collect::<Vec<_>>()).unwrap()
    });
    assert_eq!(ids, [ButtonId::AuthRetry, ButtonId::AuthApiKey]);
    // The key page: a rejected key stays, a valid one is stored and enters the workspace.
    press(cx, ButtonId::AuthApiKey);
    cx.update(|cx| {
        let handle = welcome(cx).unwrap();
        handle
            .update(cx, |view, window, cx| {
                assert_eq!(view.flow.page, Page::Key);
                view.key.update(cx, |key, cx| key.set_text("DEEPSEEK_API_KEY=sk-1", window, cx));
            })
            .unwrap();
    });
    press(cx, ButtonId::SaveKey);
    assert!(cx.update(|cx| alive(welcome(cx), cx)));
    cx.update(|cx| {
        let handle = welcome(cx).unwrap();
        handle.update(cx, |view, window, cx| view.key.update(cx, |key, cx| key.set_text(" sk-gpui2b-test ", window, cx))).unwrap();
    });
    press(cx, ButtonId::SaveKey);
    wait(cx, "the workspace", |cx| alive(main(cx), cx) && !alive(welcome(cx), cx));
    assert!(cx.update(|cx| cx.global::<ShellApp>().entered));
    // The welcome window is gone, not just forgotten.
    assert_eq!(cx.windows().len(), 1);
    // The key is stored: the next start would not welcome.
    let facts = block_on(fixture.host.welcome()).unwrap();
    assert!(facts.has_api_key && !facts.needs_welcome());
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn links_and_later_launches_focus_or_recreate_the_main_window(cx: &mut TestAppContext) {
    let fixture = fixture();
    start(&fixture, cx);
    wait(cx, "the welcome window", |cx| alive(welcome(cx), cx));
    press(cx, ButtonId::ApiKey);
    press(cx, ButtonId::SkipKey);
    wait(cx, "the workspace", |cx| alive(main(cx), cx) && !alive(welcome(cx), cx));
    // Close (hide) the main window: the app keeps running.
    cx.update(|cx| {
        let handle = main(cx).unwrap();
        handle.update(cx, |_, window, _| window.remove_window()).unwrap();
    });
    cx.run_until_parked();
    assert!(!cx.update(|cx| alive(main(cx), cx)));
    // Another link: nothing.
    cx.update(|cx| app::route(deep_link::route_urls(&["dsh://other".into()]), cx));
    cx.run_until_parked();
    assert!(!cx.update(|cx| alive(main(cx), cx)));
    // `dsh://open/`: the main window comes back.
    cx.update(|cx| app::route(deep_link::route_urls(&["dsh://open/".into()]), cx));
    wait(cx, "the main window again", |cx| alive(main(cx), cx));
    // A later launch raises it.
    cx.update(|cx| app::route(deep_link::route_launch(&[]), cx));
    let log = cx.update(|cx| cx.global::<ShellApp>().focus_log.clone());
    assert_eq!(log, [FocusTarget::CreateMain, FocusTarget::Main]);
    shutdown(&fixture.host, cx);
}

fn sources(fixture: &Fixture, policy_origin: &str, feed_origin: &str) -> Sources {
    let config = fixture.home.join("app-update.yml");
    std::fs::write(&config, format!("provider: generic\nurl: {feed_origin}\n")).unwrap();
    let identity = policy::Identity {
        platform: Some(ported_runtime::platform_client_metadata::DesktopPlatform::MacOs),
        arch: "arm64",
        client_version: "0.2.3-alpha.3".into(),
        bundled_version: "0.2.3".into(),
        locale: "en".into(),
    };
    let config_json = json!({"origin": policy_origin, "allowedPageOrigins": ["https://dl.example"]});
    Sources {
        feed: Some(feed::Install {
            config,
            data: fixture.home.join("shell-data"),
            client_version: "0.2.3-alpha.3".into(),
            bundled_version: "0.2.3".into(),
            channel: "nightly".into(),
            channel_source: "default",
            config_version: "0".into(),
        }),
        policy: Some(policy::Policy::new(policy::Config::resolve(&config_json, true).unwrap(), identity).unwrap()),
        errors: Vec::new(),
    }
}

#[gpui::test]
fn the_mandatory_screen_blocks_until_the_policy_clears(cx: &mut TestAppContext) {
    let fixture = fixture();
    let policy_server = Responder::start(vec![
        Reply::json(403, &json!({"code": 40005, "data": {"desktop_app_link": "https://dl.example/get", "show_content": {"title": "Update required", "detail": "This build is retired."}}})),
        Reply::json(200, &json!({"code": 0, "data": {"biz_code": 0, "biz_data": null}})),
    ]);
    let feed_server = Responder::start(vec![Reply::text(200, "version: 0.0.1\npath: old.zip\n")]);
    start(&fixture, cx);
    wait(cx, "the welcome window", |cx| alive(welcome(cx), cx));
    press(cx, ButtonId::ApiKey);
    press(cx, ButtonId::SkipKey);
    wait(cx, "the workspace", |cx| alive(main(cx), cx));
    let sources = sources(&fixture, &policy_server.origin(), &feed_server.origin());
    cx.update(|cx| {
        updates::set_sources(sources, cx);
        updates::check_policy("startup", cx);
    });
    wait(cx, "the block", |cx| cx.global::<ShellApp>().updates.policy.blocking);
    let screen = cx.update(|cx| {
        let app = cx.global::<ShellApp>();
        app.updates.screen(&app.locale)
    });
    assert_eq!((screen.title.as_str(), screen.detail.as_str()), ("Update required", "This build is retired."));
    assert_eq!(screen.page.as_deref(), Some("Download from the official website"));
    // A focus request goes to the screen.
    cx.update(|cx| app::route(deep_link::route_launch(&[]), cx));
    assert_eq!(cx.update(|cx| cx.global::<ShellApp>().focus_log.last().copied()), Some(FocusTarget::Mandatory));
    // Copy puts the allowed page on the clipboard.
    cx.update(|cx| updates::act(desktop_gpui::model::update::Action::Copy, cx));
    assert_eq!(cx.read_from_clipboard().and_then(|item| item.text()).as_deref(), Some("https://dl.example/get"));
    // Check again: the policy clears, the screen goes.
    cx.update(|cx| updates::act(desktop_gpui::model::update::Action::Refresh, cx));
    wait(cx, "the block to clear", |cx| !cx.global::<ShellApp>().updates.policy.blocking && !cx.global::<ShellApp>().updates.policy.checking);
    assert!(!cx.update(|cx| cx.global::<ShellApp>().updates.screen(&cx.global::<ShellApp>().locale).visible));
    let requests = policy_server.requests();
    assert_eq!(requests[0].target, "/api/v0/check_client_update?scenario=startup");
    assert_eq!(requests[1].target, "/api/v0/check_client_update?scenario=manual");
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn the_update_prompt_checks_the_fixture_feed_and_offers_the_release(cx: &mut TestAppContext) {
    let fixture = fixture();
    let feed_server = Responder::start(vec![
        Reply::text(200, "version: 9.0.0\nfiles:\n  - url: DSH-9.0.0.zip\n"),
        Reply::text(200, "version: 9.0.0\nfiles:\n  - url: DSH-9.0.0.zip\n"),
    ]);
    let policy_server = Responder::start(vec![Reply::json(200, &json!({"code": 0, "data": {"biz_code": 0, "biz_data": null}}))]);
    start(&fixture, cx);
    wait(cx, "the welcome window", |cx| alive(welcome(cx), cx));
    press(cx, ButtonId::ApiKey);
    press(cx, ButtonId::SkipKey);
    wait(cx, "the workspace", |cx| alive(main(cx), cx));
    let sources = sources(&fixture, &policy_server.origin(), &feed_server.origin());
    cx.update(|cx| {
        updates::set_sources(sources, cx);
        updates::check_feed(cx);
    });
    for _ in 0..1500 {
        cx.run_until_parked();
        if cx.update(|cx| !matches!(cx.global::<ShellApp>().updates.state.phase, Phase::Idle | Phase::Checking)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let state = cx.update(|cx| cx.global::<ShellApp>().updates.state.clone());
    assert_eq!(state.phase, Phase::Available, "{state:?} requests={}", feed_server.requests().len());
    assert_eq!(cx.update(|cx| updates::indicator(cx)).as_deref(), Some("New version available: 9.0.0"));
    // "Check for Updates…": checks again, then offers the download.
    cx.update(|cx| updates::open_prompt(true, cx));
    for _ in 0..500 {
        cx.run_until_parked();
        if cx.has_pending_prompt() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let (message, detail) = cx.pending_prompt().expect("the offer");
    assert!(message.contains("New version available: 9.0.0"), "{message}");
    assert_eq!(detail, "Once the download is complete, you can install the update and restart the app.");
    cx.simulate_prompt_answer("Download update");
    // Downloads are not part of this slice: a download failure, reported.
    for _ in 0..500 {
        cx.run_until_parked();
        if cx.has_pending_prompt() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let (message, _) = cx.pending_prompt().expect("the failure");
    assert!(message.contains("Could not download the update"), "{message}");
    cx.simulate_prompt_answer("OK");
    cx.run_until_parked();
    let state = cx.update(|cx| cx.global::<ShellApp>().updates.state.clone());
    assert_eq!((state.phase, state.version.as_deref()), (Phase::Error, Some("9.0.0")));
    assert_eq!(feed_server.requests().len(), 2);
    shutdown(&fixture.host, cx);
}
