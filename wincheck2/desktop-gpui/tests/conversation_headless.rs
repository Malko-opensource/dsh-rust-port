//! Headless GPUI flows of the conversation (GPUI step 3, first slice) over
//! the real desktop root and the loopback model: a typed prompt streams a
//! reply into the transcript; a tool call shows its card, the Host's
//! approval request takes the composer's place, Enter allows and Escape
//! rejects it; Stop cancels a turn that waits for an approval; Korean text
//! goes through the composer's IME path; what a screen reader sees.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    model::{
        composer::{self, Primary},
        tool_card::{self, RowState},
        transcript::{Notice, Row},
    },
    ui::{
        app::{self, AppOptions, ShellApp},
        conversation::Conversation,
        shell::Shell,
    },
};
use gpui::{Entity, EntityInputHandler, Focusable, TestAppContext, VisualContext, VisualTestContext};
use std::{path::PathBuf, sync::Arc, time::Duration};

struct Fixture {
    _dir: tempfile::TempDir,
    home: PathBuf,
    host: Arc<ShellHost>,
    _home_env: std::sync::MutexGuard<'static, ()>,
}

static HOME_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

fn fixture() -> Fixture {
    let home_env = HOME_ENV.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::Builder::new().prefix("conversation-").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    // SAFETY: fixtures are serialized by HOME_ENV and the previous Host has shut down.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    let facts = block_on(host.mount(home.clone(), MountOptions { loopback: true })).unwrap();
    assert!(facts.root_errors.is_empty(), "{:?}", facts.root_errors);
    Fixture { _dir: dir, home, host, _home_env: home_env }
}

fn shutdown(host: &Arc<ShellHost>, cx: &mut VisualTestContext) {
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

/// The Shell with one Session open in the dock; its conversation.
fn open<'a>(fixture: &Fixture, cx: &'a mut TestAppContext) -> (Entity<Shell>, Entity<Conversation>, String, &'a mut VisualTestContext) {
    cx.executor().allow_parking();
    let host = fixture.host.clone();
    let options = AppOptions { home: fixture.home.clone(), mount: MountOptions { loopback: true } };
    cx.update(|cx| app::install(host.clone(), options, cx));
    let (shell, cx) = cx.add_window_view(|window, cx| Shell::new(host, None, window, cx));
    let handle = cx.window_handle().downcast::<Shell>().unwrap();
    cx.update(|_, cx| cx.global_mut::<ShellApp>().main = Some(handle));
    let session = block_on(fixture.host.create_session(None, Some(fixture.home.join("project")))).unwrap();
    shell.update(cx, |shell, cx| shell.select_session(&session, cx));
    let mut conversation = None;
    for _ in 0..500 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        conversation = shell.read_with(cx, |shell, _| shell.conversations.get(&session).cloned());
        if conversation.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let conversation = conversation.expect("the conversation opens with its tab");
    wait(cx, &conversation, "the snapshot", |c, _| c.transcript.opened);
    (shell, conversation, session, cx)
}

fn wait(cx: &mut VisualTestContext, conversation: &Entity<Conversation>, what: &str, done: impl Fn(&Conversation, &gpui::App) -> bool) {
    for _ in 0..1500 {
        cx.run_until_parked();
        if cx.update(|_, cx| done(conversation.read(cx), cx)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let rows = conversation.read_with(cx, |c, _| format!("{:?} running={} notice={:?}", c.transcript.rows(), c.transcript.running, c.notice));
    panic!("timed out waiting for {what}: {rows}");
}

fn rows(cx: &mut VisualTestContext, conversation: &Entity<Conversation>) -> Vec<Row> {
    conversation.read_with(cx, |c, _| c.transcript.rows())
}

/// Focus the composer and type through its input handler (the path an IME reaches).
fn type_prompt(cx: &mut VisualTestContext, conversation: &Entity<Conversation>, text: &str) {
    let composer = conversation.read_with(cx, |c, _| c.composer.clone());
    cx.update(|window, cx| window.focus(&composer.focus_handle(cx), cx));
    cx.simulate_input(text);
}

fn a11y_tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    cx.update(|window, _| window.debug_a11y_tree_json()).unwrap_or_default()
}

#[gpui::test]
fn a_typed_prompt_streams_a_reply_into_the_transcript(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, conversation, _session, cx) = open(&fixture, cx);
    assert!(rows(cx, &conversation).is_empty());
    // Idle and empty: Send, disabled.
    let bar = conversation.read_with(cx, |c, cx| c.bar(cx));
    assert_eq!((bar.primary, bar.primary_disabled, bar.editable), (Primary::Send, true, true));

    // Korean through the composer's IME path: a marked syllable, then the commit.
    let composer = conversation.read_with(cx, |c, _| c.composer.clone());
    cx.update(|window, cx| window.focus(&composer.focus_handle(cx), cx));
    cx.update(|window, cx| {
        composer.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "ㅎ", None, window, cx);
            input.replace_and_mark_text_in_range(None, "한", None, window, cx);
            input.replace_text_in_range(None, "한", window, cx);
        })
    });
    cx.simulate_input("글 **굵게** and `code`");
    // Shift+Enter breaks the line; Enter sends.
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("- item");
    let draft = composer.read_with(cx, |input, _| input.text().to_owned());
    assert_eq!(draft, "한글 **굵게** and `code`\n- item");
    cx.simulate_keystrokes("enter");
    // The echo shows at once; the composer waits for the Host.
    let first = rows(cx, &conversation);
    assert!(matches!(&first[0], Row::User { pending: true, text, .. } if text == &draft), "{first:?}");
    assert!(conversation.read_with(cx, |c, _| c.follow.active()));

    // A streamed (not yet durable) reply is seen on the way.
    wait(cx, &conversation, "a streaming row", |c, _| c.transcript.rows().iter().any(|row| matches!(row, Row::Text { streaming: true, .. })));
    // While the turn runs with an empty draft, the primary action is Stop.
    wait(cx, &conversation, "the accepted prompt", |c, cx| !c.machine.sending() && c.composer.read(cx).text().is_empty());
    let bar = conversation.read_with(cx, |c, cx| c.bar(cx));
    if conversation.read_with(cx, |c, _| c.transcript.running) {
        assert_eq!((bar.primary, bar.primary_label), (Primary::Stop, composer::copy::STOP));
    }
    wait(cx, &conversation, "the settled turn", |c, _| !c.transcript.running && c.transcript.rows().len() == 2);
    let settled = rows(cx, &conversation);
    assert!(matches!(&settled[0], Row::User { pending: false, text, .. } if text == &draft), "{settled:?}");
    assert!(matches!(&settled[1], Row::Text { streaming: false, markdown, .. } if markdown == &format!("Echo: {draft}")), "{settled:?}");
    // The echo retired into the durable row: one user row, no pending echo.
    assert_eq!(settled.iter().filter(|row| matches!(row, Row::User { .. })).count(), 1);
    assert!(conversation.read_with(cx, |c, _| c.transcript.echoes().is_empty()));

    // What a screen reader sees: the transcript log, the multi-line prompt,
    // the markdown paragraph and list, the model seat and the Send button.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let tree = a11y_tree(cx);
    for label in ["Transcript", "Prompt", "MultilineTextInput", "ListItem", "Model: DeepSeek", "Send message", "You: 한글"] {
        assert!(tree.contains(label), "a11y tree lacks {label}");
    }
    drop((shell, conversation));
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn a_closed_tab_keeps_its_request_and_reopening_answers_it(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, conversation, session, cx) = open(&fixture, cx);
    type_prompt(cx, &conversation, TOOL_PROMPT);
    cx.simulate_keystrokes("enter");
    wait(cx, &conversation, "the approval card", |c, cx| c.pending_approval(cx).is_some());
    // Close the tab: the conversation goes, the request stays the Session's.
    shell.update(cx, |shell, cx| shell.close_tab(&format!("session:{session}"), cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(shell.read_with(cx, |shell, _| shell.conversations.is_empty()));
    assert!(shell.read_with(cx, |shell, cx| shell.approvals.read(cx).desk.waiting(&session)));
    // Reopening the Session shows the card again; its answer reaches the Host.
    shell.update(cx, |shell, cx| shell.select_session(&session, cx));
    let mut reopened = None;
    for _ in 0..200 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        reopened = shell.read_with(cx, |shell, _| shell.conversations.get(&session).cloned());
        if reopened.is_some() {
            break;
        }
    }
    let reopened = reopened.expect("the conversation reopens");
    wait(cx, &reopened, "the card again", |c, cx| c.transcript.opened && c.pending_approval(cx).is_some());
    let key = reopened.read_with(cx, |c, cx| c.pending_approval(cx).unwrap().request.key);
    reopened.update(cx, |c, cx| c.answer(key, desktop_gpui::model::approval::Answer::AllowedOnce, cx));
    wait(cx, &reopened, "the settled turn", |c, _| !c.transcript.running && c.transcript.tool("call-1").is_some_and(|t| t.result.is_some()));
    drop((shell, conversation, reopened));
    shutdown(&fixture.host, cx);
}

/// Fenced code in three languages, echoed back by the loopback model.
const CODE_PROMPT: &str = "Three fences:\n```rust\nfn main() { let n = 1; }\n```\n```py\ndef add(a, b):\n    return a + b\n```\n```json\n{\"ok\": true}\n```";

#[gpui::test]
fn fenced_code_renders_highlighted_once_the_highlight_thread_answers(cx: &mut TestAppContext) {
    use desktop_gpui::{model::highlight::{self, TokenClass}, ui::markdown_view};
    let fixture = fixture();
    let (shell, conversation, _session, cx) = open(&fixture, cx);
    type_prompt(cx, &conversation, CODE_PROMPT);
    cx.simulate_keystrokes("enter");
    wait(cx, &conversation, "the settled turn", |c, _| !c.transcript.running && c.transcript.rows().len() == 2);
    let Row::Text { key, markdown, .. } = rows(cx, &conversation)[1].clone() else { panic!("no reply row") };
    assert_eq!(markdown, format!("Echo: {CODE_PROMPT}"));
    // Blocks of the reply: 0 the paragraph, 1..=3 the fences. Rendering them
    // asks the highlight thread (nothing else does); the view re-renders on
    // each published result until every block is coloured.
    let fences = [(1, "rust", "fn main() { let n = 1; }", "fn"), (2, "py", "def add(a, b):\n    return a + b", "def"), (3, "json", "{\"ok\": true}", "true")];
    for _ in 0..500 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let done = fences.iter().all(|(at, _, code, _)| highlight::latest(&format!("{key}.{at}")).is_some_and(|result| result.text == *code));
        if done {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for (at, lang, code, keyword) in fences {
        let result = highlight::latest(&format!("{key}.{at}")).unwrap_or_else(|| panic!("{lang} block never highlighted"));
        assert_eq!(result.text, code);
        let first = result.spans.iter().find(|(range, _)| &code[range.clone()] == keyword).unwrap_or_else(|| panic!("{lang}: {:?}", result.spans));
        assert!(matches!(first.1.class, Some(TokenClass::Keyword | TokenClass::Constant)), "{lang}: {first:?}");
        // The runs the block draws with: coloured, and the frame draws them.
        let runs = markdown_view::code_runs(&format!("{key}.{at}"), Some(lang), code, &highlight::Palette::LIGHT);
        assert!(runs.iter().any(|(_, style)| style.color.is_some()), "{lang}: {runs:?}");
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // A published result notifies the conversation (it re-renders).
    let notified = std::rc::Rc::new(std::cell::Cell::new(0));
    let counter = notified.clone();
    let _watch = cx.update(|_, cx| cx.observe(&conversation, move |_, _| counter.set(counter.get() + 1)));
    let _ = highlight::request("headless.probe", Some("rust"), "let probe = 1;");
    for _ in 0..500 {
        cx.run_until_parked();
        if notified.get() > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(notified.get() > 0, "the conversation was not notified of the highlight result");
    drop((shell, conversation));
    shutdown(&fixture.host, cx);
}

const TOOL_PROMPT: &str = r#"#tool loopback_command {"description":"List files","command":"ls -la"}"#;

#[gpui::test]
fn a_tool_call_waits_for_the_approval_card_and_enter_allows_it(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, conversation, session, cx) = open(&fixture, cx);
    type_prompt(cx, &conversation, TOOL_PROMPT);
    cx.simulate_keystrokes("enter");

    // The card takes the composer's place; the call shows as waiting.
    wait(cx, &conversation, "the approval card", |c, cx| c.pending_approval(cx).is_some());
    let pending = conversation.read_with(cx, |c, cx| c.pending_approval(cx).unwrap());
    assert_eq!(pending.request.session_id, session);
    assert_eq!(pending.request.tool_name, "loopback_command");
    assert_eq!(pending.request.title(&["en"]), "Tool loopback_command requests privileged execution");
    wait(cx, &conversation, "the waiting card", |c, _| c.transcript.awaiting_approval("call-1"));
    let row = conversation.read_with(cx, |c, _| {
        let state = c.transcript.tool("call-1").unwrap();
        tool_card::tool_row(&state.name, "call-1", &state.phase(), None, None)
    });
    assert_eq!((row.title, row.summary.as_str(), row.state), ("Tool call", "loopback_command · List files", RowState::Running));
    // Input is blocked; a running turn keeps Stop.
    let bar = conversation.read_with(cx, |c, cx| c.bar(cx));
    assert_eq!((bar.editable, bar.primary), (false, Primary::Stop));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let tree = a11y_tree(cx);
    for label in ["Approval details", "Allow once", "Reject", "Waiting for approval"] {
        assert!(tree.contains(label), "a11y tree lacks {label}");
    }

    // The card has the keyboard (the composer had it): Enter allows once.
    cx.simulate_keystrokes("enter");
    wait(cx, &conversation, "the tool result", |c, _| {
        c.transcript.tool("call-1").is_some_and(|tool| tool.result.is_some())
    });
    assert!(conversation.read_with(cx, |c, cx| c.pending_approval(cx).is_none()));
    let row = conversation.read_with(cx, |c, _| {
        let state = c.transcript.tool("call-1").unwrap();
        tool_card::tool_row(&state.name, "call-1", &state.phase(), None, None)
    });
    assert_eq!((row.state, row.output.as_deref()), (RowState::Ok, Some("ran: ls -la")));
    wait(cx, &conversation, "the settled turn", |c, _| !c.transcript.running);
    let settled = rows(cx, &conversation);
    assert!(matches!(&settled[1], Row::Tool { call_id, .. } if call_id == "call-1"), "{settled:?}");
    assert!(matches!(&settled[2], Row::Text { markdown, .. } if markdown.starts_with("Echo: #tool")), "{settled:?}");
    // Expanding the card shows its input and output.
    conversation.update(cx, |c, cx| c.toggle("tool:call-1", cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let tree = a11y_tree(cx);
    assert!(tree.contains("\"expanded\": true") || tree.contains("expanded"), "the card did not expand");
    drop((shell, conversation));
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn escape_rejects_and_stop_withdraws_a_pending_approval(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, conversation, _session, cx) = open(&fixture, cx);
    type_prompt(cx, &conversation, TOOL_PROMPT);
    cx.simulate_keystrokes("enter");
    wait(cx, &conversation, "the approval card", |c, cx| c.pending_approval(cx).is_some());
    cx.simulate_keystrokes("escape");
    wait(cx, &conversation, "the rejected result", |c, _| c.transcript.tool("call-1").is_some_and(|tool| tool.result.is_some()));
    let row = conversation.read_with(cx, |c, _| {
        let state = c.transcript.tool("call-1").unwrap();
        tool_card::tool_row(&state.name, "call-1", &state.phase(), None, None)
    });
    assert_eq!((row.state, row.error_summary.as_deref()), (RowState::Error, Some("Error: not approved (rejected)")));
    wait(cx, &conversation, "the first turn's end", |c, _| !c.transcript.running);

    // A second request, then Stop: the Host withdraws it and the turn stops.
    type_prompt(cx, &conversation, TOOL_PROMPT);
    cx.simulate_keystrokes("enter");
    wait(cx, &conversation, "the second card", |c, cx| c.pending_approval(cx).is_some());
    conversation.update(cx, |c, cx| c.stop(cx));
    wait(cx, &conversation, "the withdrawn card", |c, cx| c.pending_approval(cx).is_none() && !c.transcript.running);
    let ended = rows(cx, &conversation);
    assert!(ended.iter().any(|row| matches!(row, Row::Notice { notice: Notice::Stopped, .. })), "{ended:?}");
    assert!(!conversation.read_with(cx, |c, _| c.stopping));
    // The composer is back and usable.
    let bar = conversation.read_with(cx, |c, cx| c.bar(cx));
    assert!(bar.editable);
    drop((shell, conversation));
    shutdown(&fixture.host, cx);
}

/// A window that listens anew (a recreated main window) is shown the
/// requests still waiting, and its answer reaches the Host.
#[test]
fn a_new_listener_sees_the_requests_still_waiting() {
    use desktop_gpui::{host::ApprovalEvent, model::approval::Answer};
    let fixture = fixture();
    let host = fixture.host.clone();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let mut first = host.approvals().events;
        let session = host.create_session(None, Some(fixture.home.join("project"))).await.unwrap();
        let mut frames = host.follow(session.clone()).await.unwrap();
        host.prompt(session.clone(), "r1".into(), TOOL_PROMPT.into()).await.unwrap();
        let within = Duration::from_secs(10);
        let Ok(Some(ApprovalEvent::Asked(asked))) = tokio::time::timeout(within, first.recv()).await else { panic!("no request") };
        let listener = host.approvals();
        let mut second = listener.events;
        let Ok(Some(ApprovalEvent::Asked(again))) = tokio::time::timeout(within, second.recv()).await else { panic!("not shown again") };
        assert_eq!(again, asked);
        // The superseded window's stale card cannot answer.
        assert!(host.answer_approval(listener.generation - 1, again.key, Answer::Rejected).is_err());
        host.answer_approval(listener.generation, again.key, Answer::AllowedOnce).unwrap();
        assert!(host.answer_approval(listener.generation, again.key, Answer::AllowedOnce).is_err(), "answered twice");
        loop {
            let frame = tokio::time::timeout(Duration::from_secs(10), frames.recv()).await.unwrap().unwrap().unwrap();
            if frame.contains("\"tool/result\"") {
                assert!(frame.contains("ran: ls -la"), "{frame}");
                break;
            }
        }
        // A window that stops listening with a request pending: it
        // delegates (no other answerer: unavailable), the turn ends, and
        // the Host still shuts down.
        drop((first, second));
        host.prompt(session.clone(), "r2".into(), TOOL_PROMPT.into()).await.unwrap();
        // Turn 1's remaining frames come first; turn 2 ends after its result.
        let (mut delegated, mut ended) = (false, false);
        while let Ok(Some(Ok(frame))) = tokio::time::timeout(Duration::from_secs(10), frames.recv()).await {
            if frame.contains("\"tool/result\"") && frame.contains("call-3") {
                assert!(frame.contains("not approved (unavailable)"), "{frame}");
                delegated = true;
            }
            if delegated && frame.contains("\"turn/end\"") {
                ended = true;
                break;
            }
        }
        assert!(ended, "the turn did not end");
        let mut late = host.approvals().events;
        let window = tokio::time::timeout(Duration::from_millis(300), late.recv()).await;
        assert!(window.is_err(), "a delegated request was shown again: {window:?}");
        host.shutdown().await.unwrap();
    });
}

/// A window that closes while a request is pending (no window listens
/// when the request is asked either): the request delegates.
#[test]
fn a_closed_window_delegates_its_pending_request() {
    use desktop_gpui::host::ApprovalEvent;
    let fixture = fixture();
    let host = fixture.host.clone();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let mut window = host.approvals().events;
        let session = host.create_session(None, Some(fixture.home.join("project"))).await.unwrap();
        let mut frames = host.follow(session.clone()).await.unwrap();
        host.prompt(session.clone(), "r1".into(), TOOL_PROMPT.into()).await.unwrap();
        let Ok(Some(ApprovalEvent::Asked(_))) = tokio::time::timeout(Duration::from_secs(10), window.recv()).await else { panic!("no request") };
        // The window closes while the card waits.
        drop(window);
        let mut result = None;
        while let Ok(Some(Ok(frame))) = tokio::time::timeout(Duration::from_secs(10), frames.recv()).await {
            if frame.contains("\"tool/result\"") {
                result = Some(frame);
                break;
            }
        }
        let result = result.expect("the pending request stayed parked");
        assert!(result.contains("not approved (unavailable)"), "{result}");
        host.shutdown().await.unwrap();
    });
}
