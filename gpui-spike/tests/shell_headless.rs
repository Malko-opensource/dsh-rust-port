//! Headless GPUI flows over the real desktop root with the loopback model:
//! session list, live transcript, composer → desktop_sessions, Korean IME
//! composition through the composer's input handler, accessibility tree.
use gpui::{Entity, EntityInputHandler, TestAppContext, VisualContext, VisualTestContext};
use gpui_spike::{composer, host::SpikeHost, ui::Shell};
use std::{path::PathBuf, sync::Arc, time::Duration};

struct Fixture {
    _dir: tempfile::TempDir,
    home: PathBuf,
    host: Arc<SpikeHost>,
    /// The Host reads `$DSH_HOME` from the process environment: one fixture
    /// at a time.
    _home_env: std::sync::MutexGuard<'static, ()>,
}

static HOME_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn fixture() -> Fixture {
    let home_env = HOME_ENV.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let work = concat!(env!("CARGO_MANIFEST_DIR"), "/work");
    std::fs::create_dir_all(work).unwrap();
    let dir = tempfile::Builder::new().prefix("headless-").tempdir_in(work).unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    // SAFETY: fixtures are serialized by HOME_ENV, and the previous one's
    // Host has shut down; nothing else in this test binary reads the variable.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = SpikeHost::start().unwrap();
    // The mount future is runtime-agnostic (a watch on the Backend's start): block on it here.
    let facts = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(host.mount(home.clone(), true))
        .unwrap();
    assert!(facts.root_errors.is_empty(), "{:?}", facts.root_errors);
    Fixture { _dir: dir, home, host, _home_env: home_env }
}

/// Run GPUI until `done` holds; the host thread wakes GPUI tasks from outside.
fn wait(cx: &mut VisualTestContext, shell: &Entity<Shell>, what: &str, done: impl Fn(&Shell) -> bool) {
    for _ in 0..1000 {
        cx.run_until_parked();
        if shell.read_with(cx, |shell, _| done(shell)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let state = shell.read_with(cx, |shell, _| {
        format!("sessions={:?} transcript={:?} status={}", shell.sessions, shell.transcript, shell.status)
    });
    panic!("timed out waiting for {what}: {state}");
}

/// Shut the Host down while GPUI keeps running: the Shell's detached tasks
/// may still hold a request (and its Host admission) that the Backend's
/// teardown drains, so they must be polled to completion meanwhile.
fn shutdown(fixture: Fixture, cx: &mut VisualTestContext) {
    let host = fixture.host.clone();
    let closing = std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(host.shutdown());
    });
    for _ in 0..2000 {
        if closing.is_finished() {
            closing.join().unwrap();
            return;
        }
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the Host did not shut down");
}

#[gpui::test]
fn a_prompt_round_trips_through_the_shell(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let fixture = fixture();
    cx.update(composer::bind_keys);
    let (host, home) = (fixture.host.clone(), fixture.home.clone());
    let (shell, cx) = cx.add_window_view(|window, cx| Shell::new(host, home, false, false, window, cx));
    // An empty profile lists no Sessions.
    cx.run_until_parked();
    wait(cx, &shell, "the first list", |shell| shell.status.is_empty() && shell.sessions.is_empty());
    let composer = shell.read_with(cx, |shell, _| shell.composer.clone());

    // Plain typing reaches the composer through the window's input path.
    cx.focus(&composer);
    cx.simulate_input("hi ");
    assert_eq!(composer.read_with(cx, |c, _| c.text().to_owned()), "hi ");

    // Korean 2-set: the IME sends marked text per jamo, commits a syllable
    // when the next one starts (NSTextInputClient setMarkedText / insertText).
    composer.update_in(cx, |c, window, cx| {
        c.replace_and_mark_text_in_range(None, "ㅎ", None, window, cx);
        assert_eq!(c.marked(), Some(3..6));
        c.replace_and_mark_text_in_range(None, "하", None, window, cx);
        c.replace_and_mark_text_in_range(None, "한", None, window, cx);
        assert_eq!(c.text(), "hi 한");
        assert_eq!(c.marked_text_range(window, cx), Some(3..4), "UTF-16 marked range");
        // Commit 한, start ㄱ.
        c.replace_text_in_range(None, "한", window, cx);
        assert_eq!(c.marked(), None);
        c.replace_and_mark_text_in_range(None, "ㄱ", None, window, cx);
        c.replace_and_mark_text_in_range(None, "그", None, window, cx);
        c.replace_and_mark_text_in_range(None, "글", None, window, cx);
        assert_eq!(c.text(), "hi 한글");
        // Backspace inside the composition: the IME replaces the marked text.
        c.replace_and_mark_text_in_range(None, "그", None, window, cx);
        assert_eq!(c.text(), "hi 한그");
        c.replace_and_mark_text_in_range(None, "글", None, window, cx);
    });
    // The candidate window anchors at the marked text's bounds (after a frame).
    cx.run_until_parked();
    let anchor = composer.update_in(cx, |c, window, cx| {
        let range = c.marked_text_range(window, cx).unwrap();
        let bounds = c.last_bounds_for_test();
        bounds.and_then(|bounds| c.bounds_for_range(range, bounds, window, cx))
    });
    assert!(anchor.is_some(), "the IME candidate window has an anchor");

    // Enter while 글 is still marked: committed once, sent once.
    cx.simulate_keystrokes("enter");
    assert_eq!(composer.read_with(cx, |c, _| c.text().to_owned()), "", "the composer clears");
    wait(cx, &shell, "the reply", |shell| {
        shell.transcript.entries.iter().any(|entry| entry.role == "assistant")
    });
    let entries = shell.read_with(cx, |shell, _| shell.transcript.entries.clone());
    let users: Vec<_> = entries.iter().filter(|entry| entry.role == "user").collect();
    assert_eq!(users.len(), 1, "{entries:?}");
    assert_eq!(users[0].text, "hi 한글");
    assert!(entries.iter().any(|entry| entry.role == "assistant" && entry.text == "Echo: hi 한글"), "{entries:?}");
    // The created Session is listed.
    wait(cx, &shell, "the list", |shell| shell.sessions.len() == 1);

    // A second prompt on the selected Session, with the macOS order for Enter
    // during composition (insertText commit, then the Enter key): sent once.
    composer.update_in(cx, |c, window, cx| {
        c.replace_text_in_range(None, "again ", window, cx);
        c.replace_and_mark_text_in_range(None, "ㅇ", None, window, cx);
        c.replace_and_mark_text_in_range(None, "어", None, window, cx);
        c.replace_text_in_range(None, "어", window, cx);
    });
    cx.simulate_keystrokes("enter");
    // Its reply streams live (text deltas visible before the commit).
    wait(cx, &shell, "live assistant text", |shell| {
        shell.transcript.streaming.as_deref().is_some_and(|text| text.starts_with("Echo"))
    });
    wait(cx, &shell, "the second reply", |shell| {
        shell.transcript.entries.iter().filter(|entry| entry.role == "assistant").count() == 2
    });
    let entries = shell.read_with(cx, |shell, _| shell.transcript.entries.clone());
    let users: Vec<_> = entries.iter().filter(|entry| entry.role == "user").map(|entry| entry.text.as_str()).collect();
    assert_eq!(users, ["hi 한글", "again 어"], "{entries:?}");
    // The list row stops showing `running` once the turn has settled.
    cx.executor().advance_clock(Duration::from_millis(400));
    wait(cx, &shell, "an idle list row", |shell| shell.sessions.len() == 1 && !shell.sessions[0].running);
    let streamed = shell.read_with(cx, |shell, _| shell.transcript.streamed_frames);
    assert!(streamed >= 2, "assistant-stream frames arrived before the commit ({streamed})");

    // Accessibility: what a screen reader sees (AccessKit tree).
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json()).unwrap_or_default();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/work/a11y-tree.json"), &tree).unwrap();
    for label in ["Sessions", "Transcript", "Prompt", "New session", "assistant: Echo: hi 한글", "\"selected\": true"] {
        assert!(tree.contains(label), "a11y tree lacks {label}");
    }
    drop(shell);
    shutdown(fixture, cx);
}

/// Two prompts sent before the first Session exists go to one Session, in order.
#[gpui::test]
fn prompts_before_the_first_session_share_it(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let fixture = fixture();
    cx.update(composer::bind_keys);
    let (host, home) = (fixture.host.clone(), fixture.home.clone());
    let (shell, cx) = cx.add_window_view(|window, cx| Shell::new(host, home, false, false, window, cx));
    let composer = shell.read_with(cx, |shell, _| shell.composer.clone());
    cx.focus(&composer);
    for text in ["one", "two"] {
        composer.update_in(cx, |c, window, cx| c.replace_text_in_range(None, text, window, cx));
        cx.dispatch_action(composer::Submit);
    }
    wait(cx, &shell, "both replies", |shell| {
        shell.transcript.entries.iter().filter(|entry| entry.role == "assistant").count() == 2
    });
    let users: Vec<String> = shell.read_with(cx, |shell, _| {
        shell.transcript.entries.iter().filter(|entry| entry.role == "user").map(|entry| entry.text.clone()).collect()
    });
    assert_eq!(users, ["one", "two"]);
    wait(cx, &shell, "one listed Session", |shell| shell.sessions.len() == 1);
    drop(shell);
    shutdown(fixture, cx);
}
