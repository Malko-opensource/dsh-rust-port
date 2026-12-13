//! Ports of packages/interaction/user-questions/tests (projection,
//! timed-wait, user-questions). The service cases run on a real plugin host
//! with real agents and Session logs; the timed cases use short real
//! timers (the crate has no paused tokio clock).
use super::projection::*;
use super::timed_wait::TimedQuestionWait;
use super::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::projections::{ProjectionDefinition, SessionProjections};
use crate::plugin_host::{Effect, FiberState, Root, RootFacts};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::Instant;

// ---------------------------------------------------------------- projection

const CALL: &str = "call_ask_1";

fn tool_arguments() -> String {
    json!({"questions": [{
        "id": "scope", "question": "Which scope?", "header": "Scope",
        "options": [{"label": "Tool only", "description": "Only the tool package."}, {"label": "Everything"}],
        "multi_select": true,
    }]})
    .to_string()
}

fn questions() -> Vec<AskUserQuestionItem> {
    vec![AskUserQuestionItem {
        header: Some("Scope".into()),
        options: Some(vec![
            AskUserQuestionOption { label: "Tool only".into(), description: Some("Only the tool package.".into()) },
            AskUserQuestionOption { label: "Everything".into(), description: None },
        ]),
        multi_select: Some(true),
        ..AskUserQuestionItem::new("scope", "Which scope?")
    }]
}

fn event(seq: u64, kind: &str, data: Value) -> Value {
    json!({"type": kind, "seq": seq, "time": seq, "data": data})
}

fn legacy_schema() -> Value {
    json!({"name": "ask_user_question", "description": "Ask the user a concise question.", "parameters": {"type": "object", "properties": {"questions": {"type": "array"}}}})
}

fn timed_schema() -> Value {
    json!({"name": "ask_user_question", "description": "Ask brief questions.", "parameters": {"type": "object", "properties": {"questions": {"type": "array"}, "timeout": {"type": "integer"}}}})
}

fn bash_schema() -> Value {
    json!({"name": "bash", "description": "Run a command.", "parameters": {"type": "object", "properties": {}}})
}

fn header(seq: u64, tools: Option<Vec<Value>>) -> Value {
    let mut header = json!({"config": {"provider": "deepseek-official", "model": "deepseek-v4-flash"}});
    if let Some(tools) = tools {
        header["tools"] = Value::Array(tools);
    }
    event(seq, "request/header", json!({"header": header, "reason": "initial"}))
}

fn timed_header() -> Value {
    header(0, Some(vec![bash_schema(), timed_schema()]))
}

fn legacy_header() -> Value {
    header(0, Some(vec![bash_schema(), legacy_schema()]))
}

fn asked() -> Value {
    event(1, "tool/call", json!({"turn": 1, "step": 1, "callId": CALL, "name": "ask_user_question", "arguments": tool_arguments()}))
}

fn result_message(call: &str, content: Value, is_error: bool) -> Value {
    json!({"role": "tool", "toolCallId": call, "source": {"kind": "tool", "callId": call}, "content": content, "isError": is_error, "id": "m"})
}

fn resulted(text: &str, error: Option<(&str, &str)>) -> Value {
    let mut data = json!({"turn": 1, "step": 1, "message": result_message(CALL, json!([{"type": "text", "text": text}]), error.is_some())});
    if let Some((name, code)) = error {
        data["error"] = json!({"name": name, "code": code});
    }
    event(2, "tool/result", data)
}

fn reply(text: &str) -> Value {
    json!({"source": {"kind": "user-question-reply", "callId": CALL, "outcome": "answered"}, "content": [{"type": "text", "text": text}], "role": "user", "id": "reply"})
}

fn view(active: Vec<PendingUserQuestion>, settled: Vec<SettledUserQuestion>) -> UserQuestionProjectionView {
    UserQuestionProjectionView { active, settled }
}

fn pending(call: &str, questions: Vec<AskUserQuestionItem>, state: UserQuestionState) -> PendingUserQuestion {
    PendingUserQuestion { call_id: call.into(), questions, state }
}

fn answer_batch() -> Vec<AskUserQuestionAnswerItem> {
    vec![AskUserQuestionAnswerItem { id: "scope".into(), selected: vec!["Tool only".into()], custom: Some("also docs".into()) }]
}

fn answered_text() -> String {
    json!({"kind": "answer_to_pending_question", "tool": "ask_user_question", "callId": CALL, "questions": questions(), "answers": answer_batch()}).to_string()
}

fn fold(events: &[Value]) -> UserQuestionProjectionView {
    fold_user_questions(events)
}

fn empty() -> UserQuestionProjectionView {
    UserQuestionProjectionView::default()
}

#[test]
fn the_timed_schema_is_recognised_by_its_wait_parameter_alone() {
    assert!(is_timed_ask_user_question_schema("ask_user_question", &timed_schema()["parameters"]));
    assert!(!is_timed_ask_user_question_schema("ask_user_question", &legacy_schema()["parameters"]));
    assert!(!is_timed_ask_user_question_schema("bash", &timed_schema()["parameters"]));
    assert!(!is_timed_ask_user_question_schema("ask_user_question", &json!({"type": "object"})));
}

#[test]
fn a_timed_call_opens_in_service_vocabulary() {
    assert_eq!(fold(&[timed_header(), asked()]), view(vec![pending(CALL, questions(), UserQuestionState::Open)], vec![]));
}

#[test]
fn the_blocking_legacy_tool_is_never_tracked() {
    let legacy = [legacy_header(), asked()];
    assert_eq!(fold(&legacy), empty());
    let mut answered = legacy.to_vec();
    answered.push(resulted(r#"{"answers":[{"id":"scope","selected":["Tool only"]}]}"#, None));
    assert_eq!(fold(&answered), empty());
    let mut unknown = legacy.to_vec();
    unknown.push(resulted("The tool call was interrupted after it was recorded.", Some(("SessionFormatError", TOOL_OUTCOME_UNKNOWN))));
    assert_eq!(fold(&unknown), empty());
    assert_eq!(fold(&[asked()]), empty());
    assert_eq!(fold(&[header(0, None), asked()]), empty());
    assert_eq!(
        fold(&[event(0, "request/header", json!({"header": {"config": {}, "tools": "{{tools}}"}, "reason": "initial"})), asked()]),
        empty()
    );
}

#[test]
fn the_latest_header_decides() {
    let later = event(3, "tool/call", json!({"turn": 2, "step": 1, "callId": "call_ask_2", "name": "ask_user_question", "arguments": tool_arguments()}));
    assert_eq!(
        fold(&[legacy_header(), asked(), header(2, Some(vec![timed_schema()])), later.clone()]),
        view(vec![pending("call_ask_2", questions(), UserQuestionState::Open)], vec![])
    );
    assert_eq!(
        fold(&[timed_header(), asked(), header(2, Some(vec![legacy_schema()])), later]),
        view(vec![pending(CALL, questions(), UserQuestionState::Open)], vec![])
    );
}

#[test]
fn an_in_time_batch_settles_and_every_failure_drops() {
    let base = [timed_header(), asked()];
    let with = |last: Value| {
        let mut events = base.to_vec();
        events.push(last);
        fold(&events)
    };
    assert_eq!(
        with(resulted(r#"{"answers":[{"id":"scope","selected":["Tool only"]}]}"#, None)),
        view(vec![], vec![SettledUserQuestion { call_id: CALL.into(), answers: vec![AskUserQuestionAnswerItem { id: "scope".into(), selected: vec!["Tool only".into()], custom: None }] }])
    );
    for (text, error) in [
        ("cancelled", Some(("UserQuestionError", "ASK_CANCELLED"))),
        ("aborted", Some(("UserQuestionError", "ASK_ABORTED"))),
        ("boom", Some(("Error", "UNEXPECTED"))),
        ("not json at all", None),
        (r#"{"answers":"nope"}"#, None),
    ] {
        assert_eq!(with(resulted(text, error)), empty(), "{text}");
    }
    assert_eq!(
        with(event(2, "tool/result", json!({"turn": 1, "step": 1, "message": result_message(CALL, json!([{"type": "text", "text": r#"{"answers":[]}"#}]), true)}))),
        empty()
    );
}

#[test]
fn a_pending_or_unfinished_call_stays_continued() {
    let continued = view(vec![pending(CALL, questions(), UserQuestionState::Continued)], vec![]);
    assert_eq!(fold(&[timed_header(), asked(), resulted(r#"{"pending":true,"callId":"call_ask_1"}"#, None)]), continued);
    assert_eq!(
        fold(&[timed_header(), asked(), resulted("The tool call was interrupted after it was recorded.", Some(("SessionFormatError", TOOL_OUTCOME_UNKNOWN)))]),
        continued
    );
}

fn continued_log() -> Vec<Value> {
    vec![timed_header(), asked(), resulted(r#"{"pending":true,"callId":"call_ask_1"}"#, None)]
}

#[test]
fn a_continued_question_closes_only_when_its_reply_is_admitted() {
    let mut queued = continued_log();
    queued.push(event(3, "agent/inbox/spliced", json!({"target": "next-step", "start": 0, "inserted": [reply("{}")]})));
    queued.push(event(4, "agent/inbox/spliced", json!({"target": "next-step", "start": 0, "removedCount": 1, "inserted": [], "outcome": "canceled"})));
    assert_eq!(fold(&queued), view(vec![pending(CALL, questions(), UserQuestionState::Continued)], vec![]));
    let mut admitted = continued_log();
    admitted.push(event(3, "user/message", reply("{}")));
    assert_eq!(fold(&admitted), view(vec![], vec![SettledUserQuestion { call_id: CALL.into(), answers: vec![] }]));
}

#[test]
fn a_reply_records_its_answers_exactly_once() {
    let settled = view(vec![], vec![SettledUserQuestion { call_id: CALL.into(), answers: answer_batch() }]);
    let mut direct = continued_log();
    direct.push(event(3, "user/message", reply(&answered_text())));
    assert_eq!(fold(&direct), settled);
    let mut spliced = continued_log();
    spliced.push(event(3, "agent/inbox/spliced", json!({"target": "next-step", "start": 0, "inserted": [reply(&answered_text())]})));
    spliced.push(event(4, "user/message", reply(&answered_text())));
    assert_eq!(fold(&spliced), settled);
}

#[test]
fn a_pending_ptc_sub_call_continues() {
    let sub = "run_1:ptc:1";
    let dispatch = |patch: Value| {
        let mut data = json!({
            "rootCallId": "run_1", "parentCallId": "run_1", "subCallId": sub, "name": "ask_user_question",
            "arguments": serde_json::from_str::<Value>(&tool_arguments()).unwrap(), "isError": false,
            "content": [{"type": "text", "text": json!({"pending": true, "callId": sub}).to_string()}],
        });
        for (key, value) in patch.as_object().unwrap() {
            data[key] = value.clone();
        }
        event(2, "tool/ptc-dispatch", data)
    };
    let run_code = header(0, Some(vec![json!({"name": "run_code", "description": "Run code.", "parameters": {"type": "object"}})]));
    let continued = view(vec![pending(sub, questions(), UserQuestionState::Continued)], vec![]);
    assert_eq!(fold(&[run_code.clone(), dispatch(json!({}))]), continued);
    assert_eq!(fold(&[run_code.clone(), dispatch(json!({})), dispatch(json!({}))]), continued);
    assert_eq!(fold(&[run_code.clone(), dispatch(json!({"arguments": {"questions": "invalid"}}))]), empty());
    assert_eq!(fold(&[run_code.clone(), dispatch(json!({"isError": true}))]), empty());
    assert_eq!(fold(&[run_code, dispatch(json!({"content": [{"type": "text", "text": "{\"answers\":[]}"}]}))]), empty());
}

#[test]
fn a_reply_without_a_readable_batch_settles_with_no_answers() {
    let settled = view(vec![], vec![SettledUserQuestion { call_id: CALL.into(), answers: vec![] }]);
    for message in [reply("no json here"), reply(r#"{"answers":"nope"}"#), {
        let mut empty = reply("");
        empty["content"] = json!([]);
        empty
    }] {
        let mut events = continued_log();
        events.push(event(3, "user/message", message));
        assert_eq!(fold(&events), settled);
    }
}

#[test]
fn unrelated_and_unreadable_events_change_nothing() {
    let mut state = UserQuestionFold::default();
    for event in [timed_header(), asked()] {
        state = apply_user_question_event(&state, &event).unwrap_or(state);
    }
    let unchanged = [
        event(5, "turn/start", json!({"turn": 2})),
        header(5, Some(vec![timed_schema()])),
        event(5, "tool/call", json!({"turn": 1, "step": 2, "callId": "other", "name": "bash", "arguments": "{}"})),
        event(5, "tool/call", json!({"turn": 1, "step": 2, "callId": "broken", "name": "ask_user_question", "arguments": "{not json"})),
        event(5, "agent/inbox/spliced", json!({"target": "next-step", "start": 0, "inserted": [{"source": {"kind": "user"}, "content": [{"type": "text", "text": "hi"}], "role": "user", "id": "u"}]})),
        event(5, "user/message", json!({"source": {"kind": "user"}, "content": [{"type": "text", "text": "hi"}], "role": "user", "id": "u"})),
        event(5, "user/message", json!({"source": {"kind": "user-question-reply", "callId": "other", "outcome": "answered"}, "content": [{"type": "text", "text": "{}"}], "role": "user", "id": "u"})),
        event(2, "tool/result", json!({"turn": 1, "step": 1, "message": result_message("other", json!([{"type": "text", "text": "{}"}]), false)})),
    ];
    for event in unchanged {
        assert_eq!(apply_user_question_event(&state, &event), None, "{event}");
    }
}

#[test]
fn several_calls_are_tracked_and_a_reused_id_reasks_in_place() {
    let other = event(3, "tool/call", json!({"turn": 1, "step": 2, "callId": "call_ask_2", "name": "ask_user_question", "arguments": r#"{"questions":[{"id":"name","question":"Name?"}]}"#}));
    let step = |state: UserQuestionFold, event: &Value| apply_user_question_event(&state, event).unwrap_or(state);
    let both = [timed_header(), asked(), other].iter().fold(UserQuestionFold::default(), step);
    let ids = |state: &UserQuestionFold| state.questions.active.iter().map(|q| (q.call_id.clone(), q.state)).collect::<Vec<_>>();
    assert_eq!(ids(&both), [(CALL.to_owned(), UserQuestionState::Open), ("call_ask_2".to_owned(), UserQuestionState::Open)]);
    let continued = step(both, &resulted(r#"{"pending":true,"callId":"call_ask_1"}"#, None));
    assert_eq!(ids(&continued), [(CALL.to_owned(), UserQuestionState::Continued), ("call_ask_2".to_owned(), UserQuestionState::Open)]);
    let reasked = step(continued, &asked());
    assert_eq!(ids(&reasked), [("call_ask_2".to_owned(), UserQuestionState::Open), (CALL.to_owned(), UserQuestionState::Open)]);
}

#[test]
fn a_result_without_text_closes_the_call() {
    assert_eq!(
        fold(&[timed_header(), asked(), event(2, "tool/result", json!({"turn": 1, "step": 1, "message": result_message(CALL, json!([]), false)}))]),
        empty()
    );
}

#[test]
fn a_checkpoint_restores_in_service_vocabulary_and_refuses_duplicates() {
    let full = json!({
        "callId": "call_ask_1",
        "questions": [
            {"id": "plan", "question": "Approve?", "detail": "# Plan", "header": "Review",
             "options": [{"label": "Approve", "description": "Ship it."}, {"label": "Refuse"}], "multiSelect": false},
            {"id": "bare", "question": "Anything else?"},
        ],
        "state": "continued",
    });
    let wire = json!({"active": [full], "settled": [{"callId": "call_ask_0", "answers": answer_batch()}]});
    let restored = restore_state(&json!({"inheritedEventCount": 3, "timed": true, "questions": wire})).unwrap();
    assert_eq!(restored.inherited_event_count, 3);
    assert!(restored.fold.timed);
    assert_eq!(serde_json::to_value(&*restored.fold.questions).unwrap(), wire);
    assert_eq!(restored.fold.questions.active[0].questions[1].options, None);
    let mut open = full.clone();
    open["state"] = "open".into();
    assert_eq!(parse_view(&json!({"active": [full, open], "settled": []})).unwrap_err(), "callIds must be unique");
    let mut unnamed = full.clone();
    unnamed["callId"] = "".into();
    assert!(parse_view(&json!({"active": [unnamed], "settled": []})).is_err());
    let mut extra = full;
    extra["questions"][0]["intent"] = json!({"kind": "plan-review", "approve": "Approve"});
    assert!(parse_view(&json!({"active": [extra], "settled": []})).is_err());
}

#[test]
fn only_well_formed_batches_are_read() {
    assert_eq!(questions_of(r#"{"questions":[]}"#), None);
    assert_eq!(questions_of(r#"{"questions":[{"id":"x"}]}"#), None);
    assert_eq!(questions_of("[]"), None);
    assert_eq!(questions_of(r#"{"questions":[{"id":"x","question":"Q?"}]}"#), Some(vec![AskUserQuestionItem::new("x", "Q?")]));
    assert_eq!(questions_of(r#"{"questions":[{"id":"x","question":"Q?","header":null}]}"#), None);
}

#[test]
fn a_fork_inherits_no_question_and_the_wire_view_is_shared_until_it_changes() {
    let unit = UserQuestionProjection;
    let mut inherited = unit.init(&Value::Null, 2);
    let before = inherited.clone();
    unit.apply(&mut inherited, &timed_header());
    unit.apply(&mut inherited, &asked());
    assert_eq!(inherited, before);

    let fresh = unit.init(&Value::Null, 0);
    let mut armed = fresh.clone();
    unit.apply(&mut armed, &timed_header());
    assert!(armed.fold.timed);
    assert!(Arc::ptr_eq(&armed.fold.questions, &fresh.fold.questions));
    let mut opened = armed.clone();
    unit.apply(&mut opened, &asked());
    assert_eq!(*opened.fold.questions, view(vec![pending(CALL, questions(), UserQuestionState::Open)], vec![]));
    let shared = opened.fold.questions.clone();
    unit.apply(&mut opened, &event(5, "turn/start", json!({"turn": 2})));
    assert!(Arc::ptr_eq(&opened.fold.questions, &shared));
    assert_eq!((unit.key(), unit.state_version()), ("userQuestions", 2));
}

// ---------------------------------------------------------------- timed wait

const UNIT: u64 = 40;

fn ms(units: u64) -> Duration {
    Duration::from_millis(units * UNIT)
}

fn timeout_error() -> QuestionError {
    QuestionError::user("question timed out", "ASK_TIMED_OUT")
}

fn start(parent: Option<watch::Receiver<bool>>) -> Arc<TimedQuestionWait> {
    TimedQuestionWait::new(Instant::now() + ms(10), parent, timeout_error())
}

fn never() -> watch::Receiver<bool> {
    crate::plugin_host::registries::never()
}

#[tokio::test]
async fn an_unclaimed_wait_expires_and_releases_its_timer() {
    let wait = start(None);
    tokio::time::sleep(ms(5)).await;
    assert!(!wait.is_aborted());
    tokio::time::timeout(ms(20), wait.done()).await.unwrap();
    assert_eq!(wait.reason(), Some(timeout_error()));
    assert!(!wait.timer_armed());
}

#[tokio::test]
async fn a_claimed_wait_outlives_its_deadline_until_the_last_claim_leaves() {
    let wait = start(None);
    let (first, first_signal) = watch::channel(false);
    let (second, second_signal) = watch::channel(false);
    let mut a = wait.attach(first_signal);
    let mut b = wait.attach(second_signal);
    let remaining = a.recv().await.unwrap().unwrap();
    assert!(remaining > (9 * UNIT) && remaining <= 10 * UNIT, "{remaining}");
    b.recv().await.unwrap().unwrap();
    tokio::time::sleep(ms(15)).await;
    first.send_replace(true);
    assert_eq!(a.recv().await, Ok(None));
    tokio::time::sleep(ms(1)).await;
    assert!(!wait.is_aborted());
    second.send_replace(true);
    assert_eq!(b.recv().await, Ok(None));
    tokio::time::timeout(ms(5), wait.done()).await.unwrap();
    assert_eq!(wait.reason(), Some(timeout_error()));
}

#[tokio::test]
async fn a_released_claim_resumes_the_original_deadline() {
    let wait = start(None);
    let (client, signal) = watch::channel(false);
    tokio::time::sleep(ms(2)).await;
    let mut stream = wait.attach(signal);
    let remaining = stream.recv().await.unwrap().unwrap();
    assert!(remaining <= 8 * UNIT, "{remaining}");
    tokio::time::sleep(ms(3)).await;
    client.send_replace(true);
    assert_eq!(stream.recv().await, Ok(None));
    // Deadline at 10 units; now at about 5.
    tokio::time::sleep(ms(3)).await;
    assert!(!wait.is_aborted());
    tokio::time::timeout(ms(6), wait.done()).await.unwrap();
}

#[tokio::test]
async fn a_consumer_returning_releases_its_claim() {
    let wait = start(None);
    let mut stream = wait.attach(never());
    stream.recv().await.unwrap().unwrap();
    drop(stream);
    tokio::time::timeout(ms(15), wait.done()).await.unwrap();
    assert_eq!(wait.reason(), Some(timeout_error()));
}

#[tokio::test]
async fn the_parent_cancellation_ends_claims_without_being_aborted_by_expiry() {
    let (parent, parent_signal) = watch::channel(false);
    let wait = start(Some(parent_signal));
    let mut stream = wait.attach(never());
    stream.recv().await.unwrap().unwrap();
    parent.send_replace(true);
    assert_eq!(tokio::time::timeout(ms(5), stream.recv()).await.unwrap(), Ok(None));
    assert!(wait.reason().unwrap().is_user("ASK_ABORTED"));
    assert!(!wait.timer_armed());

    let (other_parent, other_signal) = watch::channel(false);
    let other = start(Some(other_signal));
    tokio::time::timeout(ms(15), other.done()).await.unwrap();
    assert!(!*other_parent.borrow());
}

#[tokio::test]
async fn an_unpolled_claim_stream_holds_nothing() {
    // The original's generator claims on its first iteration.
    let wait = start(None);
    let _unpolled = wait.attach(never());
    tokio::time::timeout(ms(15), wait.done()).await.unwrap();
    assert_eq!(wait.reason(), Some(timeout_error()));
}

#[tokio::test]
async fn a_cancelled_claim_releases_without_another_poll() {
    // The generator's abort listener releases the claim as the stream is
    // cancelled, while the consumer never pulls again.
    let wait = start(None);
    let (client, signal) = watch::channel(false);
    let mut stream = wait.attach(signal);
    stream.recv().await.unwrap().unwrap();
    client.send_replace(true);
    tokio::time::timeout(ms(15), wait.done()).await.unwrap();
    assert_eq!(wait.reason(), Some(timeout_error()));
    drop(stream);
}

#[tokio::test]
async fn a_cancelled_or_expired_wait_takes_no_claim() {
    let (_parent, parent_signal) = watch::channel(true);
    let wait = start(Some(parent_signal));
    assert_eq!(wait.attach(never()).recv().await, Ok(None));
    assert!(!wait.timer_armed());

    let live = TimedQuestionWait::new(Instant::now() + ms(1), None, timeout_error());
    let (_cancelled, cancelled_signal) = watch::channel(true);
    assert_eq!(live.attach(cancelled_signal).recv().await, Ok(None));
    std::thread::sleep(ms(2));
    // Past the deadline before the timer ran: attaching expires it.
    let expired = TimedQuestionWait::new(Instant::now(), None, timeout_error());
    assert_eq!(expired.attach(never()).recv().await, Ok(None));
    assert!(expired.is_aborted());
}

// ------------------------------------------------------------------ service

struct Host {
    ctx: Context,
    _dir: tempfile::TempDir,
    gates: AtomicUsize,
    steers: Arc<AtomicUsize>,
}

fn package(name: &str) -> Arc<dyn Plugin> {
    super::super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn host(projections: bool) -> Host {
    let dir = tempfile::Builder::new().prefix("uq-test-").tempdir().unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: "/process/cwd".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    let host = Host { ctx, _dir: dir, gates: AtomicUsize::new(0), steers: Arc::default() };
    host.mount(package("@deepseek-ai/dsh-session-persistence-jsonl"), json!({"root": root, "compression": "none"}));
    for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-agent-loop"] {
        let fiber = host.mount(package(name), json!({}));
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
    if projections {
        host.ctx.provide("sessionProjections", SessionProjections::new(), None).unwrap();
    }
    let fiber = host.mount(package(PACKAGE), json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    // As the original specs stub `agent.steer`: queue for the next step
    // without starting a turn on the test agent.
    let steers = host.steers.clone();
    *host.service().steer_hook.lock().unwrap() = Some(Arc::new(move |agent: &AgentRef, message: Value| {
        steers.fetch_add(1, Ordering::SeqCst);
        agent.inject(message)
    }));
    host
}

type Listener = Arc<<UserQuestionRequestEvent as Event>::Listener>;

struct Scoped(Box<dyn Fn(&Context) -> Result<(), String> + Send + Sync>);
impl Plugin for Scoped {
    fn name(&self) -> &str {
        "scoped"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        (self.0)(ctx)
    }
}

impl Host {
    fn mount(&self, plugin: Arc<dyn Plugin>, config: Value) -> Arc<crate::plugin_host::Fiber> {
        self.ctx.plugin(plugin, config, Scope::default()).expect("plugin")
    }
    fn service(&self) -> Arc<UserQuestionService> {
        self.ctx.get::<UserQuestionService>("userQuestions").unwrap()
    }
    /// Register an answerer; disposing the effect unloads it.
    fn answerer(&self, listener: Listener, receiver: Option<String>) -> Effect {
        let gate = format!("uq-gate-{}", self.gates.fetch_add(1, Ordering::SeqCst));
        let effect = self.ctx.provide(&gate, Arc::new(()), None).unwrap();
        let plugin = Arc::new(Scoped(Box::new(move |ctx| ctx.on::<UserQuestionRequestEvent>(listener.clone()).map(drop))));
        let fiber = self
            .ctx
            .plugin(plugin, json!({}), Scope { inject: vec![gate], receiver, ..Scope::default() })
            .unwrap();
        assert_eq!(fiber.state(), FiberState::Active);
        effect
    }
    async fn agent(&self, id: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let agent: Arc<Agent> = agents.create(id, "/ws", "mock", "mock").await.unwrap();
        agent
    }
}

/// An answerer selecting `label` for every question, recording requests.
fn provider(label: &'static str, seen: Arc<Mutex<Vec<Arc<AskUserQuestionRequest>>>>) -> Listener {
    Arc::new(move |request, _next| {
        seen.lock().unwrap().push(request.clone());
        let answers = request
            .questions
            .iter()
            .map(|question| AskUserQuestionAnswerItem { id: question.id.clone(), selected: vec![label.into()], custom: None })
            .collect();
        Box::pin(async move { Ok(AskUserQuestionAnswer { answers }) })
    })
}

fn rejecting(error: QuestionError) -> Listener {
    Arc::new(move |_request, _next| {
        let error = error.clone();
        Box::pin(async move { Err(error) })
    })
}

fn confirm() -> Vec<AskUserQuestionItem> {
    vec![AskUserQuestionItem { options: Some(vec![AskUserQuestionOption { label: "yes".into(), description: None }]), ..AskUserQuestionItem::new("confirm", "Proceed?") }]
}

fn ask_of(questions: Vec<AskUserQuestionItem>) -> AskUserQuestionRequest {
    AskUserQuestionRequest { questions, ..Default::default() }
}

fn seen() -> Arc<Mutex<Vec<Arc<AskUserQuestionRequest>>>> {
    Arc::default()
}

#[tokio::test]
async fn ask_delegates_to_the_answerer_and_fails_without_one() {
    let h = host(false);
    let error = h.service().ask(ask_of(confirm())).await.unwrap_err();
    assert!(error.is_user("NO_PROVIDER"), "{error:?}");
    let requests = seen();
    let registered = h.answerer(provider("yes", requests.clone()), None);
    assert_eq!(
        h.service().ask(ask_of(confirm())).await.unwrap(),
        AskUserQuestionAnswer { answers: vec![AskUserQuestionAnswerItem { id: "confirm".into(), selected: vec!["yes".into()], custom: None }] }
    );
    let request = requests.lock().unwrap()[0].clone();
    assert_eq!((request.questions.clone(), request.agent.is_none(), request.wait.clone()), (confirm(), true, None));
    // HMR-safe disposal: unloading the answerer leaves no provider.
    registered.dispose();
    assert!(h.service().ask(ask_of(confirm())).await.unwrap_err().is_user("NO_PROVIDER"));
}

#[tokio::test]
async fn composed_answerers_delegate_with_next() {
    let h = host(false);
    let delegated = Arc::new(AtomicUsize::new(0));
    let count = delegated.clone();
    let _first = h.answerer(
        Arc::new(move |_request, next| {
            count.fetch_add(1, Ordering::SeqCst);
            next()
        }),
        None,
    );
    let _second = h.answerer(provider("yes", seen()), None);
    assert_eq!(h.service().ask(ask_of(confirm())).await.unwrap().answers[0].selected, ["yes"]);
    assert_eq!(delegated.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cancellation_maps_to_ask_aborted_but_keeps_a_domain_rejection() {
    let h = host(false);
    let requests = seen();
    let _answerer = h.answerer(provider("too late", requests.clone()), None);
    let (_abort, signal) = watch::channel(true);
    let error = h.service().ask(AskUserQuestionRequest { signal: Some(signal), ..ask_of(confirm()) }).await.unwrap_err();
    assert!(error.is_user("ASK_ABORTED"));
    assert!(requests.lock().unwrap().is_empty());

    // In flight: the answerer rejects after the signal aborted.
    let h = host(false);
    let (abort, signal) = watch::channel(false);
    let abort = Arc::new(abort);
    let trigger = abort.clone();
    let reason = QuestionError::error("AbortError", "This operation was aborted", None);
    let rejection = reason.clone();
    let _answerer = h.answerer(
        Arc::new(move |_request, _next| {
            trigger.send_replace(true);
            let rejection = rejection.clone();
            Box::pin(async move { Err(rejection) })
        }),
        None,
    );
    let error = h.service().ask(AskUserQuestionRequest { signal: Some(signal.clone()), ..ask_of(confirm()) }).await.unwrap_err();
    assert!(error.is_user("ASK_ABORTED"));
    assert_eq!(error.cause.as_deref(), Some(&reason));

    let h = host(false);
    let cancelled = QuestionError::user("the user cancelled ask_user_question", "ASK_CANCELLED");
    let (abort, signal) = watch::channel(false);
    let abort = Arc::new(abort);
    let trigger = abort.clone();
    let rejection = cancelled.clone();
    let _answerer = h.answerer(
        Arc::new(move |_request, _next| {
            trigger.send_replace(true);
            let rejection = rejection.clone();
            Box::pin(async move { Err(rejection) })
        }),
        None,
    );
    assert_eq!(h.service().ask(AskUserQuestionRequest { signal: Some(signal), ..ask_of(confirm()) }).await.unwrap_err(), cancelled);
}

#[tokio::test]
async fn answerer_failures_are_restored_or_classified() {
    let transported = QuestionError::error("UserQuestionError", "the user cancelled ask_user_question", Some("ASK_CANCELLED"));
    let cases = [
        (transported.clone(), QuestionError::user("the user cancelled ask_user_question", "ASK_CANCELLED").with_cause(transported)),
        (
            QuestionError::error("Error", "provider failed", None),
            QuestionError::user("provider failed", "PROVIDER_ERROR").with_cause(QuestionError::error("Error", "provider failed", None)),
        ),
        (
            QuestionError::error("UserQuestionError", "provider failed", None),
            QuestionError::user("provider failed", "PROVIDER_ERROR").with_cause(QuestionError::error("UserQuestionError", "provider failed", None)),
        ),
        (
            QuestionError::value("UserQuestionError", Some("ASK_CANCELLED"), None),
            QuestionError::user("the user-questions answerer failed before the user answered", "PROVIDER_ERROR")
                .with_cause(QuestionError::value("UserQuestionError", Some("ASK_CANCELLED"), None)),
        ),
        (
            QuestionError::harness("HarnessError", "provider failed", "PROVIDER_OFFLINE"),
            QuestionError::harness("HarnessError", "provider failed", "PROVIDER_OFFLINE"),
        ),
    ];
    for (rejection, expected) in cases {
        let h = host(false);
        let _answerer = h.answerer(rejecting(rejection), None);
        assert_eq!(h.service().ask(ask_of(confirm())).await.unwrap_err(), expected);
    }
    // A panicking answerer is a provider failure too.
    let h = host(false);
    let _answerer = h.answerer(Arc::new(|_request, _next| panic!("provider crashed")), None);
    let error = h.service().ask(ask_of(confirm())).await.unwrap_err();
    assert!(error.is_user("PROVIDER_ERROR"));
    assert_eq!(error.message.as_deref(), Some("provider crashed"));
}

#[tokio::test]
async fn callers_are_checked_before_the_answerer() {
    let h = host(false);
    let requests = seen();
    let _answerer = h.answerer(provider("yes", requests.clone()), None);
    let empty = h.service().ask(ask_of(vec![])).await.unwrap_err();
    assert!(empty.is_user("EMPTY_QUESTIONS"));
    assert_eq!(empty.message.as_deref(), Some("ask_user_question requires at least one question"));

    // A subagent-origin agent, resumed live.
    let persistence = h
        .ctx
        .get::<crate::plugins::session_persistence_jsonl::SessionPersistence>("sessionPersistence")
        .unwrap();
    let header = |id: &str, origin: Option<&str>, depth: u64| crate::session_files::Header {
        version: crate::session_files::CURRENT,
        stored_version: crate::session_files::CURRENT,
        id: id.into(),
        created_at: 1,
        cwd: Some("/ws".into()),
        parent: None,
        seeded: false,
        origin: origin.map(str::to_owned),
        delegation_depth: depth,
        agent_preset: None,
    };
    for (id, origin, depth) in [("child", Some("subagent"), 0), ("resumed-root", None, 1)] {
        // A Session materializes with its first event.
        let session = persistence.create(&header(id, origin, depth)).unwrap();
        let input = crate::sqlite_sessions::SessionEventInput {
            event_type: "turn/start".into(),
            data: serde_json::value::to_raw_value(&json!({"turn": 1})).unwrap(),
            source_event_seqs: None,
            surface_op: None,
        };
        session.append(vec![input]).unwrap();
        persistence.dispose(&session).await.unwrap();
    }
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    let child: AgentRef = agents.resume("child", "mock", "mock").await.unwrap();
    let error = h.service().ask(AskUserQuestionRequest { agent: Some(child), ..ask_of(confirm()) }).await.unwrap_err();
    assert_eq!(error, QuestionError::user("human interaction is unavailable while the calling agent is owned by another live agent; include the unresolved question or decision in the child agent's final result", "DELEGATED_CALLER"));
    // A lineage-bearing session resumed as a runtime root still asks.
    let resumed: AgentRef = agents.resume("resumed-root", "mock", "mock").await.unwrap();
    assert!(h.service().ask(AskUserQuestionRequest { agent: Some(resumed), ..ask_of(confirm()) }).await.is_ok());
    assert_eq!(requests.lock().unwrap().len(), 1);
}

/// An agent handle that is not the registry's live instance.
struct Stale(AgentRef);
impl AgentHandle for Stale {
    fn id(&self) -> String {
        self.0.id()
    }
    fn header(&self) -> Value {
        self.0.header()
    }
    fn cwd(&self) -> String {
        self.0.cwd()
    }
    fn context(&self) -> Context {
        self.0.context()
    }
    fn append(&self, kind: &str, data: Value, seqs: Option<Vec<u64>>, surface: bool) -> Result<u64, String> {
        self.0.append(kind, data, seqs, surface)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        self.0.messages()
    }
    fn inject(&self, message: Value) -> Result<(), String> {
        self.0.inject(message)
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.0.event_at(seq)
    }
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
        self.0.snapshot_events(from, to)
    }
    fn status(&self) -> crate::plugin_host::registries::AgentStatusKind {
        self.0.status()
    }
}

#[tokio::test]
async fn only_the_exact_live_agent_may_ask() {
    let h = host(false);
    let requests = seen();
    let _answerer = h.answerer(provider("yes", requests.clone()), None);
    let live = h.agent("same-id").await;
    let stale: AgentRef = Arc::new(Stale(live.clone()));
    for agent in [stale] {
        let error = h.service().ask(AskUserQuestionRequest { agent: Some(agent), ..ask_of(confirm()) }).await.unwrap_err();
        assert!(error.is_user("CALLER_NOT_LIVE"));
    }
    // No registry at all cannot attest anyone.
    let bare = Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    bare.plugin(package(PACKAGE), json!({}), Scope::default()).unwrap();
    let service = bare.get::<UserQuestionService>("userQuestions").unwrap();
    assert!(service.ask(AskUserQuestionRequest { agent: Some(live), ..ask_of(confirm()) }).await.unwrap_err().is_user("CALLER_NOT_LIVE"));
    assert!(requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn an_agent_scoped_answerer_hears_only_its_agent() {
    let h = host(false);
    let mine = h.agent("scoped-mine").await;
    let other = h.agent("scoped-other").await;
    let requests = seen();
    let _scoped = h.answerer(provider("yes", requests.clone()), Some(mine.id()));
    assert!(h.service().ask(AskUserQuestionRequest { agent: Some(mine), ..ask_of(confirm()) }).await.is_ok());
    assert!(h.service().ask(AskUserQuestionRequest { agent: Some(other), ..ask_of(confirm()) }).await.unwrap_err().is_user("NO_PROVIDER"));
    // An unscoped ask reaches every answerer, scoped ones included (Cordis).
    assert!(h.service().ask(ask_of(confirm())).await.is_ok());
    assert_eq!(requests.lock().unwrap().len(), 2);
}

fn option(label: &str) -> AskUserQuestionOption {
    AskUserQuestionOption { label: label.into(), description: None }
}

#[tokio::test]
async fn intents_are_validated_before_display() {
    let h = host(false);
    let requests = seen();
    let _answerer = h.answerer(provider("Approve", requests.clone()), None);
    let plan = |options: Option<Vec<AskUserQuestionOption>>, approve: &str, detail: Option<&str>| AskUserQuestionItem {
        detail: detail.map(str::to_owned),
        options,
        intent: Some(AskUserQuestionIntent::PlanReview { approve: approve.into(), call_id: None }),
        ..AskUserQuestionItem::new("plan-review", "Approve?")
    };
    let bad = |error: QuestionError| (error.code.unwrap(), error.message.unwrap());
    for options in [Some(vec![option("Approve")]), None] {
        let error = h.service().ask(ask_of(vec![plan(options, "Ship it", Some("# Plan"))])).await.unwrap_err();
        assert_eq!(bad(error), ("BAD_INTENT".into(), "question plan-review declares intent plan-review whose approve label \"Ship it\" names none of its options".into()));
    }
    let error = h.service().ask(ask_of(vec![plan(Some(vec![option("Approve"), option("Keep planning")]), "Approve", None)])).await.unwrap_err();
    assert_eq!(bad(error), ("BAD_INTENT".into(), "question plan-review declares intent plan-review without the detail it reviews".into()));
    assert!(requests.lock().unwrap().is_empty());
    let passing = plan(Some(vec![option("Approve"), option("Keep planning")]), "Approve", Some("# Plan"));
    let plain = AskUserQuestionItem { options: Some(vec![option("Approve")]), ..AskUserQuestionItem::new("plain", "Proceed?") };
    let answer = h.service().ask(ask_of(vec![plain, passing.clone()])).await.unwrap();
    assert_eq!(answer.answers.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ["plain", "plan-review"]);
    assert_eq!(requests.lock().unwrap()[0].questions[1].intent, passing.intent);
}

fn approval_question(always: Option<&str>) -> AskUserQuestionItem {
    let mut options = vec![option("Task"), option("Deny")];
    if always.is_some() {
        options.push(option("Always"));
    }
    AskUserQuestionItem {
        detail: Some("Scope of access".into()),
        options: Some(options),
        intent: Some(AskUserQuestionIntent::Approval {
            approve: "Task".into(),
            reject: "Deny".into(),
            always: always.map(str::to_owned),
            subject: None,
            display: None,
        }),
        ..AskUserQuestionItem::new("access", "Allow access?")
    }
}

#[tokio::test]
async fn fixed_approval_choices_pass_through_and_malformed_ones_are_refused() {
    for persistent in [true, false] {
        let h = host(false);
        let selected = if persistent { "Always" } else { "Task" };
        let requests = seen();
        let _answerer = h.answerer(provider(selected, requests.clone()), None);
        let item = approval_question(persistent.then_some("Always"));
        assert_eq!(h.service().ask(ask_of(vec![item.clone()])).await.unwrap().answers[0].selected, [selected]);
        assert_eq!(requests.lock().unwrap()[0].questions[0].intent, item.intent);
    }
    let h = host(false);
    let requests = seen();
    let _answerer = h.answerer(provider("Task", requests.clone()), None);
    let with_intent = |change: &dyn Fn(&mut AskUserQuestionItem)| {
        let mut item = approval_question(Some("Always"));
        change(&mut item);
        item
    };
    fn set(approve: Option<&'static str>, always: Option<&'static str>) -> impl Fn(&mut AskUserQuestionItem) {
        move |item: &mut AskUserQuestionItem| {
            if let Some(AskUserQuestionIntent::Approval { approve: a, always: w, .. }) = &mut item.intent {
                if let Some(approve) = approve {
                    *a = approve.into();
                }
                if let Some(always) = always {
                    *w = Some(always.into());
                }
            }
        }
    }
    let cases: Vec<(AskUserQuestionRequest, &str)> = vec![
        (ask_of(vec![with_intent(&set(Some("Unknown"), None))]), "question access declares intent approval whose action label \"Unknown\" names none of its options"),
        (ask_of(vec![with_intent(&set(None, Some("Task")))]), "approval question access requires distinct action labels; received [\"Task\",\"Deny\",\"Task\"]"),
        (ask_of(vec![with_intent(&|item| item.options.as_mut().unwrap().push(option("Something else")))]), "approval question access requires 3 options matching its actions; received 4"),
        (ask_of(vec![with_intent(&|_| {}), with_intent(&|item| item.id = "other".into())]), "approval presentation requires one question; received 2"),
        (ask_of(vec![with_intent(&|item| item.multi_select = Some(true))]), "approval question access does not support multiSelect"),
        (
            AskUserQuestionRequest { wait: Some(QuestionWait { call_id: "call".into(), timed: None }), ..ask_of(vec![with_intent(&|_| {})]) },
            "approval question access requires a blocking request without wait",
        ),
        (ask_of(vec![with_intent(&|item| item.detail = None)]), "question access declares intent approval without the scope detail it requires"),
    ];
    for (request, message) in cases {
        let error = h.service().ask(request).await.unwrap_err();
        assert_eq!((error.code.as_deref(), error.message.as_deref()), (Some("BAD_INTENT"), Some(message)));
    }
    assert!(requests.lock().unwrap().is_empty());
}

// ------------------------------------------------------------------ askTimed

fn timed_questions() -> Vec<AskUserQuestionItem> {
    vec![AskUserQuestionItem { options: Some(vec![option("Tool only")]), ..AskUserQuestionItem::new("scope", "Which scope?") }]
}

const TIMED_CALL: &str = "ask-timed";

fn timed_request(agent: &AgentRef, signal: Option<Signal>) -> AskUserQuestionRequest {
    AskUserQuestionRequest { questions: timed_questions(), agent: Some(agent.clone()), signal, wait: None }
}

fn tool_only() -> AskUserQuestionAnswer {
    AskUserQuestionAnswer { answers: vec![AskUserQuestionAnswerItem { id: "scope".into(), selected: vec!["Tool only".into()], custom: None }] }
}

/// An answerer that never settles until its forwarded signal aborts.
fn hanging() -> Listener {
    Arc::new(|request, _next| {
        let mut signal = request.signal.clone().unwrap_or_else(never);
        Box::pin(async move {
            let _ = signal.wait_for(|aborted| *aborted).await;
            Err(QuestionError::error("Error", "forwarded request aborted", None))
        })
    })
}

#[tokio::test]
async fn sibling_waits_are_independent_and_unloading_cancels_the_rest() {
    let h = host(true);
    let agent = h.agent("timed-sibling-waits").await;
    let service = h.service();
    let first = tokio::spawn({
        let service = service.clone();
        let request = timed_request(&agent, None);
        async move { service.ask_timed(request, TIMED_CALL, (5 * UNIT) as f64).await }
    });
    let later = tokio::spawn({
        let service = service.clone();
        let request = timed_request(&agent, None);
        async move { service.ask_timed(request, "ask-later", (20 * UNIT) as f64).await }
    });
    assert_eq!(first.await.unwrap(), Ok(TimedUserQuestionResult::Pending { call_id: TIMED_CALL.into() }));
    let mut claim = service.attach_wait(&agent, "ask-later", never());
    assert!(claim.recv().await.unwrap().unwrap() <= 15 * UNIT);
    h.ctx.dispose_all().await;
    assert!(later.await.unwrap().unwrap_err().is_user("ASK_ABORTED"));
    assert_eq!(claim.recv().await, Ok(None));
}

#[tokio::test]
async fn an_unanswered_forwarded_request_expires_to_pending() {
    let h = host(true);
    let agent = h.agent("timed-no-client").await;
    let forwarded = Arc::new(Mutex::new(None::<Signal>));
    let record = forwarded.clone();
    let inner = hanging();
    let _answerer = h.answerer(
        Arc::new(move |request, next| {
            *record.lock().unwrap() = request.signal.clone();
            inner(request, next)
        }),
        None,
    );
    let (turn, turn_signal) = watch::channel(false);
    let result = h.service().ask_timed(timed_request(&agent, Some(turn_signal)), TIMED_CALL, (5 * UNIT) as f64).await;
    assert_eq!(result, Ok(TimedUserQuestionResult::Pending { call_id: TIMED_CALL.into() }));
    assert!(*forwarded.lock().unwrap().as_ref().unwrap().borrow());
    assert!(!*turn.borrow());
    assert!(!h.service().has_wait(&agent, TIMED_CALL));
}

#[tokio::test]
async fn a_claimed_wait_stays_open_until_the_answer_settles() {
    let h = host(true);
    let agent = h.agent("timed-claimed").await;
    let (answer, answered) = tokio::sync::oneshot::channel::<AskUserQuestionAnswer>();
    let answered = Arc::new(Mutex::new(Some(answered)));
    let _answerer = h.answerer(
        Arc::new(move |_request, _next| {
            let answered = answered.lock().unwrap().take().unwrap();
            Box::pin(async move { answered.await.map_err(|_| QuestionError::error("Error", "dropped", None)) })
        }),
        None,
    );
    let service = h.service();
    let result = tokio::spawn({
        let service = service.clone();
        let request = timed_request(&agent, None);
        async move { service.ask_timed(request, TIMED_CALL, (5 * UNIT) as f64).await }
    });
    let mut stream = loop {
        if service.has_wait(&agent, TIMED_CALL) {
            break service.attach_wait(&agent, TIMED_CALL, never());
        }
        tokio::task::yield_now().await;
    };
    assert!(stream.recv().await.unwrap().unwrap() <= 5 * UNIT);
    tokio::time::sleep(ms(10)).await;
    assert!(!result.is_finished());
    let duplicate = service.ask_timed(timed_request(&agent, None), TIMED_CALL, (5 * UNIT) as f64).await.unwrap_err();
    assert!(duplicate.is_user("DUPLICATE_WAIT"));
    answer.send(tool_only()).unwrap();
    assert_eq!(result.await.unwrap(), Ok(TimedUserQuestionResult::Answered(tool_only())));
    assert_eq!(stream.recv().await, Ok(None));
    assert_eq!(service.attach_wait(&agent, TIMED_CALL, never()).recv().await, Ok(None));
}

#[tokio::test]
async fn an_answer_inside_the_window_is_returned_with_the_wait_key() {
    let h = host(true);
    let agent = h.agent("timed-answered").await;
    let requests = seen();
    let _answerer = h.answerer(provider("Tool only", requests.clone()), None);
    let result = h.service().ask_timed(timed_request(&agent, None), TIMED_CALL, 120_000.0).await.unwrap();
    assert_eq!(result, TimedUserQuestionResult::Answered(tool_only()));
    assert_eq!(requests.lock().unwrap()[0].wait, Some(QuestionWait { call_id: TIMED_CALL.into(), timed: Some(true) }));
}

fn wire_rejection(code: &str) -> QuestionError {
    QuestionError::error("UserQuestionError", format!("client rejected with {code}"), Some(code))
}

#[tokio::test]
async fn the_client_deadline_maps_to_pending_and_other_codes_rethrow() {
    let h = host(true);
    let agent = h.agent("timed-expired").await;
    let answerer = h.answerer(rejecting(wire_rejection("ASK_TIMED_OUT")), None);
    assert_eq!(
        h.service().ask_timed(timed_request(&agent, None), TIMED_CALL, 120_000.0).await,
        Ok(TimedUserQuestionResult::Pending { call_id: TIMED_CALL.into() })
    );
    answerer.dispose();
    let _answerer = h.answerer(rejecting(wire_rejection("ASK_CANCELLED")), None);
    assert!(h.service().ask_timed(timed_request(&agent, None), TIMED_CALL, 120_000.0).await.unwrap_err().is_user("ASK_CANCELLED"));
}

#[tokio::test]
async fn an_unclaimed_request_is_held_until_the_deadline() {
    let h = host(true);
    let agent = h.agent("timed-unclaimed").await;
    let started = std::time::Instant::now();
    let result = h.service().ask_timed(timed_request(&agent, None), TIMED_CALL, (5 * UNIT) as f64).await;
    assert_eq!(result, Ok(TimedUserQuestionResult::Pending { call_id: TIMED_CALL.into() }));
    assert!(started.elapsed() >= ms(5) - Duration::from_millis(2));
}

#[tokio::test]
async fn the_turn_signal_aborts_the_hold() {
    let h = host(true);
    let agent = h.agent("timed-aborted-hold").await;
    let (turn, signal) = watch::channel(false);
    let service = h.service();
    let result = tokio::spawn({
        let service = service.clone();
        let request = timed_request(&agent, Some(signal));
        async move { service.ask_timed(request, TIMED_CALL, (50 * UNIT) as f64).await }
    });
    tokio::time::sleep(ms(2)).await;
    turn.send_replace(true);
    assert!(tokio::time::timeout(ms(10), result).await.unwrap().unwrap().unwrap_err().is_user("ASK_ABORTED"));
}

#[tokio::test]
async fn timed_provider_failures_and_bad_timeouts_are_classified() {
    let h = host(true);
    let agent = h.agent("timed-provider-crash").await;
    let crash = QuestionError::error("TypeError", "provider crashed", None);
    let answerer = h.answerer(rejecting(crash.clone()), None);
    assert_eq!(
        h.service().ask_timed(timed_request(&agent, None), TIMED_CALL, 120_000.0).await.unwrap_err(),
        QuestionError::user("provider crashed", "PROVIDER_ERROR").with_cause(crash)
    );
    answerer.dispose();

    // The turn ended while the request went unclaimed: no hold starts.
    let (turn, signal) = watch::channel(false);
    let turn = Arc::new(turn);
    let trigger = turn.clone();
    let preaborted = h.answerer(
        Arc::new(move |_request, _next| {
            trigger.send_replace(true);
            Box::pin(async { Err(wire_rejection("NO_PROVIDER")) })
        }),
        None,
    );
    let error = tokio::time::timeout(ms(10), h.service().ask_timed(timed_request(&agent, Some(signal)), TIMED_CALL, (500 * UNIT) as f64))
        .await
        .unwrap()
        .unwrap_err();
    assert!(error.is_user("ASK_ABORTED"));
    preaborted.dispose();

    let requests = seen();
    let _answerer = h.answerer(provider("x", requests.clone()), None);
    for timeout in [0.0, -1.0, 1.5, 2_147_483_648.0] {
        let error = h.service().ask_timed(timed_request(&agent, None), TIMED_CALL, timeout).await.unwrap_err();
        assert!(error.is_user("BAD_TIMEOUT"), "{timeout}");
    }
    assert!(requests.lock().unwrap().is_empty());
}

// --------------------------------------------------------------- late replies

fn ask_in_log(agent: &AgentRef, call: &str, tools: Vec<Value>) {
    agent.append("turn/start", json!({"turn": 1}), None, false).unwrap();
    agent.append("step/start", json!({"turn": 1, "step": 1}), None, false).unwrap();
    agent
        .append(
            "request/header",
            json!({"header": {"config": {"provider": "deepseek-official", "model": "deepseek-v4-flash"}, "tools": tools}, "reason": "initial"}),
            None,
            false,
        )
        .unwrap();
    agent
        .append(
            "tool/call",
            json!({"turn": 1, "step": 1, "callId": call, "name": "ask_user_question", "arguments": json!({"questions": timed_questions()}).to_string()}),
            None,
            false,
        )
        .unwrap();
}

fn continue_in_log(agent: &AgentRef, call: &str) {
    agent
        .append(
            "tool/result",
            json!({"turn": 1, "step": 1, "message": result_message(call, json!([{"type": "text", "text": json!({"pending": true, "callId": call}).to_string()}]), false)}),
            None,
            true,
        )
        .unwrap();
}

fn timed_tool() -> Value {
    json!({"name": "ask_user_question", "description": "Ask brief questions.", "parameters": {"type": "object", "properties": {"questions": {"type": "array"}, "timeout": {"type": "integer"}}}})
}

/// The pending next-step replies, replayed from the agent's committed inbox.
fn queued_replies(agent: &AgentRef) -> Vec<Value> {
    let mut queue: Vec<Value> = Vec::new();
    for event in agent.snapshot_events(0, None) {
        if event["type"] == "agent/inbox/spliced" && event["data"]["target"] == "next-step" {
            let data = &event["data"];
            let start = (js_count(&data["start"]).unwrap() as usize).min(queue.len());
            let count = (js_count(&data["removedCount"]).unwrap_or(0) as usize).min(queue.len() - start);
            queue.splice(start..start + count, data["inserted"].as_array().cloned().unwrap_or_default());
        }
    }
    queue
}

fn batch() -> AskUserQuestionAnswer {
    tool_only()
}

/// A live agent with a continued timed question.
async fn continued_agent(h: &Host, id: &str) -> AgentRef {
    let agent = h.agent(id).await;
    ask_in_log(&agent, TIMED_CALL, vec![timed_tool()]);
    continue_in_log(&agent, TIMED_CALL);
    agent
}

fn emit_claimed(h: &Host, agent: &AgentRef, message: &Value, turn: u64) {
    for listener in h.ctx.listeners::<AgentInboxClaimed>() {
        listener(agent, message, turn);
    }
}

fn emit_discarded(h: &Host, agent: &AgentRef, message: &Value) {
    for listener in h.ctx.listeners::<AgentInboxDiscarded>() {
        listener(agent, message);
    }
}

fn admit(agent: &AgentRef, message: &Value) {
    agent.append("user/message", message.clone(), None, true).unwrap();
}

#[tokio::test]
async fn a_late_answer_is_steered_and_closes_once_admitted() {
    let h = host(true);
    let agent = continued_agent(&h, "late-answer").await;
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    let steered = queued_replies(&agent).pop().unwrap();
    assert_eq!(steered["source"], json!({"kind": "user-question-reply", "callId": TIMED_CALL, "outcome": "answered"}));
    let text: Value = serde_json::from_str(steered["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        text,
        json!({"kind": "answer_to_pending_question", "tool": "ask_user_question", "callId": TIMED_CALL, "questions": timed_questions(), "answers": batch().answers})
    );
    admit(&agent, &steered);
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(false));
}

#[tokio::test]
async fn replies_for_different_continued_calls_queue_in_order() {
    let h = host(true);
    let agent = continued_agent(&h, "late-out-of-order").await;
    agent
        .append("tool/call", json!({"turn": 1, "step": 1, "callId": "another-timed-batch", "name": "ask_user_question", "arguments": json!({"questions": timed_questions()}).to_string()}), None, false)
        .unwrap();
    continue_in_log(&agent, "another-timed-batch");
    assert_eq!(h.service().answer(&agent, "another-timed-batch", &batch()), Ok(true));
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    let sources: Vec<Value> = queued_replies(&agent).iter().map(|message| message["source"]["callId"].clone()).collect();
    assert_eq!(sources, [json!("another-timed-batch"), json!(TIMED_CALL)]);
}

#[tokio::test]
async fn one_reply_queues_and_a_discard_permits_a_retry() {
    let h = host(true);
    let agent = continued_agent(&h, "late-duplicate").await;
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    assert!(h.service().answer(&agent, TIMED_CALL, &batch()).unwrap_err().is_user("REPLY_QUEUED"));
    let first = queued_replies(&agent).pop().unwrap();
    // The inbox cancels it (a committed discard), and the agent reports it.
    agent
        .append("agent/inbox/spliced", json!({"target": "next-step", "start": 0, "removedCount": 1, "inserted": [], "outcome": "canceled"}), None, false)
        .unwrap();
    emit_discarded(&h, &agent, &first);
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    assert_eq!(queued_replies(&agent).len(), 1);
}

#[tokio::test]
async fn a_reply_already_in_the_durable_inbox_is_refused() {
    let h = host(true);
    let agent = continued_agent(&h, "late-inbox").await;
    let reply = json!({"source": {"kind": "user-question-reply", "callId": TIMED_CALL, "outcome": "answered"}, "content": [{"type": "text", "text": "queued reply"}], "role": "user", "id": "restored"});
    for target in ["next-step", "next-turn"] {
        agent.append("agent/inbox/spliced", json!({"target": target, "start": 0, "inserted": [reply]}), None, false).unwrap();
        assert!(h.service().answer(&agent, TIMED_CALL, &batch()).unwrap_err().is_user("REPLY_QUEUED"));
        agent
            .append("agent/inbox/spliced", json!({"target": target, "start": 0, "removedCount": 1, "inserted": [], "outcome": "canceled"}), None, false)
            .unwrap();
    }
}

#[tokio::test]
async fn a_claimed_reply_reserves_the_call_until_its_turn_ends() {
    let h = host(true);
    let agent = continued_agent(&h, "late-restored-claim").await;
    let reply = json!({"source": {"kind": "user-question-reply", "callId": TIMED_CALL, "outcome": "answered"}, "content": [{"type": "text", "text": "restored reply"}], "role": "user", "id": "restored"});
    emit_claimed(&h, &agent, &reply, 1);
    assert!(h.service().answer(&agent, TIMED_CALL, &batch()).unwrap_err().is_user("REPLY_QUEUED"));
    // A second claim for the same call does not replace the reservation.
    let other = json!({"source": {"kind": "user-question-reply", "callId": TIMED_CALL, "outcome": "answered"}, "content": [], "role": "user", "id": "other"});
    emit_claimed(&h, &agent, &other, 2);
    agent.append("turn/end", json!({"turn": 1, "reason": {"kind": "aborted", "reason": {"kind": "user"}}}), None, false).unwrap();
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
}

#[tokio::test]
async fn unrelated_inbox_and_session_events_keep_the_reservation() {
    let h = host(true);
    let agent = continued_agent(&h, "late-unrelated").await;
    let unrelated_agent = h.agent("other-session").await;
    unrelated_agent.append("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}), None, false).unwrap();
    let other = json!({"source": {"kind": "user"}, "content": [{"type": "text", "text": "other"}], "role": "user", "id": "o1"});
    let other_reply = json!({"source": {"kind": "user-question-reply", "callId": "other-call", "outcome": "answered"}, "content": [{"type": "text", "text": "other reply"}], "role": "user", "id": "o2"});
    emit_claimed(&h, &agent, &other_reply, 1);
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    for message in [&other, &other_reply] {
        emit_claimed(&h, &agent, message, 1);
        emit_discarded(&h, &agent, message);
    }
    for message in [&other, &other_reply] {
        admit(&agent, message);
    }
    agent.append("step/end", json!({"turn": 1, "step": 1}), None, false).unwrap();
    agent.append("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}), None, false).unwrap();
    assert!(h.service().answer(&agent, TIMED_CALL, &batch()).unwrap_err().is_user("REPLY_QUEUED"));
}

#[tokio::test]
async fn a_claimed_reply_that_ends_unadmitted_permits_a_retry() {
    let h = host(true);
    let agent = continued_agent(&h, "late-claimed").await;
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    let first = queued_replies(&agent).pop().unwrap();
    agent
        .append("agent/inbox/spliced", json!({"target": "next-step", "start": 0, "removedCount": 1, "inserted": []}), None, false)
        .unwrap();
    emit_claimed(&h, &agent, &first, 1);
    assert!(h.service().answer(&agent, TIMED_CALL, &batch()).unwrap_err().is_user("REPLY_QUEUED"));
    agent.append("turn/end", json!({"turn": 1, "reason": {"kind": "aborted", "reason": {"kind": "user"}}}), None, false).unwrap();
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
}

#[tokio::test]
async fn without_session_projections_nothing_is_answerable() {
    let h = host(false);
    let agent = continued_agent(&h, "late-no-projections").await;
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &AskUserQuestionAnswer { answers: vec![] }), Ok(false));
    assert!(queued_replies(&agent).is_empty());
}

#[tokio::test]
async fn open_and_unknown_calls_are_not_answerable() {
    let h = host(true);
    let agent = h.agent("late-open").await;
    ask_in_log(&agent, TIMED_CALL, vec![timed_tool()]);
    let none = AskUserQuestionAnswer { answers: vec![] };
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &none), Ok(false));
    assert_eq!(h.service().answer(&agent, "never-asked", &none), Ok(false));
    assert!(queued_replies(&agent).is_empty());
}

#[tokio::test]
async fn a_batch_must_name_each_question_exactly_once() {
    let h = host(true);
    let agent = continued_agent(&h, "late-malformed").await;
    let item = |id: &str, selected: &[&str]| AskUserQuestionAnswerItem { id: id.into(), selected: selected.iter().map(|s| (*s).to_owned()).collect(), custom: None };
    for answers in [
        vec![],
        vec![item("other", &["Tool only"])],
        vec![item("scope", &["Tool only"]), item("scope", &[])],
        vec![item("scope", &["Tool only"]), item("other", &[])],
    ] {
        let error = h.service().answer(&agent, TIMED_CALL, &AskUserQuestionAnswer { answers }).unwrap_err();
        assert!(error.is_user("BAD_ANSWER"));
        assert_eq!(error.message.as_deref(), Some("the answer batch for ask-timed must name each of its 1 questions exactly once"));
    }
    assert!(queued_replies(&agent).is_empty());
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &AskUserQuestionAnswer { answers: vec![item("scope", &[])] }), Ok(true));
}

#[tokio::test]
async fn a_blocking_ask_never_becomes_answerable() {
    let h = host(true);
    let agent = h.agent("approval-blocking").await;
    ask_in_log(&agent, TIMED_CALL, vec![timed_tool()]);
    let answerer = h.answerer(provider("Tool only", seen()), None);
    assert_eq!(h.service().ask(timed_request(&agent, None)).await, Ok(tool_only()));
    let state = h.service().projection_of(agent.as_ref()).unwrap();
    assert_eq!(state.fold.questions.active.iter().map(|q| (q.call_id.as_str(), q.state)).collect::<Vec<_>>(), [(TIMED_CALL, UserQuestionState::Open)]);
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &tool_only()), Ok(false));
    answerer.dispose();

    let (abort, signal) = watch::channel(false);
    let abort = Arc::new(abort);
    let trigger = abort.clone();
    ask_in_log(&agent, "approval-cancelled", vec![timed_tool()]);
    let _answerer = h.answerer(
        Arc::new(move |_request, _next| {
            trigger.send_replace(true);
            Box::pin(async { Err(QuestionError::error("Error", "the answer UI closed", None)) })
        }),
        None,
    );
    assert!(h.service().ask(timed_request(&agent, Some(signal))).await.unwrap_err().is_user("ASK_ABORTED"));
    let state = h.service().projection_of(agent.as_ref()).unwrap();
    assert_eq!(state.fold.questions.active[1].state, UserQuestionState::Open);
    assert_eq!(h.service().answer(&agent, "approval-cancelled", &tool_only()), Ok(false));
    assert!(queued_replies(&agent).is_empty());
}

#[tokio::test]
async fn a_legacy_call_is_never_listed_even_when_unfinished() {
    let h = host(true);
    let agent = h.agent("legacy-interrupted").await;
    let legacy = json!({"name": "ask_user_question", "description": "Ask brief questions.", "parameters": {"type": "object", "properties": {"questions": {"type": "array"}}}});
    ask_in_log(&agent, TIMED_CALL, vec![legacy]);
    agent
        .append(
            "tool/result",
            json!({"turn": 1, "step": 1, "message": result_message(TIMED_CALL, json!([{"type": "text", "text": "The tool call was interrupted after it was recorded."}]), true), "error": {"name": "SessionFormatError", "code": TOOL_OUTCOME_UNKNOWN}}),
            None,
            true,
        )
        .unwrap();
    assert_eq!(*h.service().projection_of(agent.as_ref()).unwrap().fold.questions, UserQuestionProjectionView::default());
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &AskUserQuestionAnswer { answers: vec![AskUserQuestionAnswerItem { id: "scope".into(), selected: vec![], custom: None }] }), Ok(false));
}

#[tokio::test]
async fn a_steer_failure_releases_the_reservation() {
    let h = host(true);
    let agent = continued_agent(&h, "late-steer-error").await;
    let fail_once = Arc::new(AtomicUsize::new(0));
    let attempts = fail_once.clone();
    *h.service().steer_hook.lock().unwrap() = Some(Arc::new(move |agent: &AgentRef, message: Value| {
        if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
            return Err("steer failed".into());
        }
        agent.inject(message)
    }));
    let error = h.service().answer(&agent, TIMED_CALL, &batch()).unwrap_err();
    assert_eq!((error.name.as_str(), error.message.as_deref()), ("Error", Some("steer failed")));
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    assert_eq!(fail_once.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn the_default_steer_queues_for_the_next_step() {
    // Without the hook the reply goes through the live agent's inbox.
    let h = host(true);
    let agent = continued_agent(&h, "late-default-steer").await;
    *h.service().steer_hook.lock().unwrap() = None;
    assert_eq!(h.service().answer(&agent, TIMED_CALL, &batch()), Ok(true));
    let spliced = agent
        .snapshot_events(0, None)
        .iter()
        .any(|event| event["type"] == "agent/inbox/spliced" && event["data"]["inserted"][0]["source"]["kind"] == "user-question-reply");
    assert!(spliced);
}

#[tokio::test]
async fn an_answer_during_an_aborted_activity_queues_for_the_next_turn() {
    // agent.steer: waking input that arrives while the running activity is
    // already aborted cannot join it, so the reply starts the next turn.
    use crate::agent_inbox_driver::CancelCause;
    use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision};
    let h = host(true);
    let agent = continued_agent(&h, "late-steer-aborted").await;
    *h.service().steer_hook.lock().unwrap() = None;
    let live = h.ctx.get::<Agents>("agents").unwrap().get("late-steer-aborted").unwrap();
    let (entered, mut entering) = watch::channel(false);
    let (release, released) = watch::channel(false);
    let _hook = h
        .ctx
        .on::<AgentPreStep>(Arc::new(move |_input: Arc<PreStep>, _next| {
            let (entered, mut released) = (entered.clone(), released.clone());
            Box::pin(async move {
                entered.send_replace(true);
                let _ = released.wait_for(|go| *go).await;
                Ok(PreStepDecision::Reject)
            })
        }))
        .unwrap();
    let reminder = crate::session_inbox::InboxMessage::schedule_reminder(&crate::wire::WireText::from("run")).unwrap();
    live.followup(serde_json::from_str(reminder.json().get()).unwrap()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), entering.wait_for(|entered| *entered)).await.unwrap().unwrap();
    live.cancel(CancelCause::User, true).unwrap();
    let answered = h.service().answer(&agent, TIMED_CALL, &batch());
    let target = agent
        .snapshot_events(0, None)
        .iter()
        .find(|event| event["type"] == "agent/inbox/spliced" && event["data"]["inserted"][0]["source"]["kind"] == "user-question-reply")
        .map(|event| event["data"]["target"].clone());
    release.send_replace(true);
    let _ = tokio::time::timeout(Duration::from_secs(5), live.when_idle()).await;
    assert_eq!(answered, Ok(true));
    assert_eq!(target, Some(json!("next-turn")));
}

#[tokio::test]
async fn a_fork_cannot_answer_its_parents_question() {
    let h = host(true);
    let parent = continued_agent(&h, "fork-parent").await;
    // Seed a fork with the parent's whole log as its inherited prefix.
    let mut seed: Vec<String> = Vec::new();
    for event in parent.snapshot_events(0, None) {
        if event["type"] == "session" {
            continue;
        }
        let mut event = (*event).clone();
        event["seq"] = json!(seed.len());
        seed.push(event.to_string());
    }
    let inherited = seed.len() as u64;
    seed.push(json!({"type": "session/end-seed", "seq": inherited, "time": inherited, "data": {"inherited": true}}).to_string());
    let persistence = h
        .ctx
        .get::<crate::plugins::session_persistence_jsonl::SessionPersistence>("sessionPersistence")
        .unwrap();
    let parent_id = crate::wire::WireText::from("fork-parent");
    let child = crate::session_files::Header {
        version: crate::session_files::CURRENT,
        stored_version: crate::session_files::CURRENT,
        id: "fork-child".into(),
        created_at: 1,
        cwd: Some("/ws".into()),
        parent: Some(parent_id.clone()),
        seeded: true,
        origin: None,
        delegation_depth: 0,
        agent_preset: None,
    };
    let source = crate::sqlite_sessions::ForkSource { session_id: &parent_id, end_seq: 0, events: &seed };
    let binding = persistence.live.fork(&child, Some(inherited), source).unwrap().unwrap();
    persistence.dispose(&binding).await.unwrap();
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    let fork: AgentRef = agents.resume("fork-child", "mock", "mock").await.unwrap();
    // The fork lists no inherited question and cannot answer it, through
    // the real registry (`state_of`) and the service.
    assert_eq!(*h.service().projection_of(fork.as_ref()).unwrap().fold.questions, UserQuestionProjectionView::default());
    assert_eq!(h.service().answer(&fork, TIMED_CALL, &batch()), Ok(false));
    assert!(queued_replies(&fork).is_empty());
    // The parent still can.
    assert_eq!(h.service().answer(&parent, TIMED_CALL, &batch()), Ok(true));
}

#[tokio::test]
async fn a_cancelled_ask_timed_leaves_no_registration() {
    let h = host(true);
    let agent = h.agent("timed-cancelled").await;
    let _answerer = h.answerer(hanging(), None);
    let service = h.service();
    let task = tokio::spawn({
        let service = service.clone();
        let request = timed_request(&agent, None);
        async move { service.ask_timed(request, TIMED_CALL, (500 * UNIT) as f64).await }
    });
    while !service.has_wait(&agent, TIMED_CALL) {
        tokio::task::yield_now().await;
    }
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(!service.has_wait(&agent, TIMED_CALL));
    // A retry is not refused as a duplicate.
    let retry = tokio::time::timeout(ms(10), service.ask_timed(timed_request(&agent, None), TIMED_CALL, UNIT as f64)).await.unwrap();
    assert_eq!(retry, Ok(TimedUserQuestionResult::Pending { call_id: TIMED_CALL.into() }));
}

#[tokio::test]
async fn concurrent_answers_queue_exactly_one_reply() {
    // Both contenders pass the early checks and meet at the reservation
    // decision; a steer is then held until the other contender has returned
    // or reached steering too. Only the check-and-insert can separate them.
    let h = host(true);
    let agent = continued_agent(&h, "late-concurrent").await;
    let service = h.service();
    let meet = Arc::new((Mutex::new(0usize), std::sync::Condvar::new()));
    // A rendezvous that timed out ran some other schedule: counted, then
    // asserted absent, so the test proves the interleaving it names.
    let missed = Arc::new(AtomicUsize::new(0));
    let missed_meeting = missed.clone();
    *service.reserve_hook.lock().unwrap() = Some(Arc::new(move || {
        let (count, arrived) = &*meet;
        let mut count = count.lock().unwrap();
        *count += 1;
        arrived.notify_all();
        let (count, waited) = arrived.wait_timeout_while(count, Duration::from_secs(5), |count| *count < 2).unwrap();
        drop(count);
        if waited.timed_out() {
            missed_meeting.fetch_add(1, Ordering::SeqCst);
        }
    }));
    // (contenders steering, contenders returned)
    let progress = Arc::new((Mutex::new((0usize, 0usize)), std::sync::Condvar::new()));
    let held = progress.clone();
    let steers = h.steers.clone();
    let missed_hold = missed.clone();
    *service.steer_hook.lock().unwrap() = Some(Arc::new(move |agent: &AgentRef, message: Value| {
        steers.fetch_add(1, Ordering::SeqCst);
        let (lock, changed) = &*held;
        let mut state = lock.lock().unwrap();
        state.0 += 1;
        changed.notify_all();
        let (state, waited) = changed
            .wait_timeout_while(state, Duration::from_secs(5), |(steering, returned)| *steering < 2 && *returned == 0)
            .unwrap();
        drop(state);
        if waited.timed_out() {
            missed_hold.fetch_add(1, Ordering::SeqCst);
        }
        agent.inject(message)
    }));
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let (service, agent, progress) = (service.clone(), agent.clone(), progress.clone());
            let runtime = tokio::runtime::Handle::current();
            std::thread::spawn(move || {
                let _entered = runtime.enter();
                let outcome = service.answer(&agent, TIMED_CALL, &batch());
                let (lock, changed) = &*progress;
                lock.lock().unwrap().1 += 1;
                changed.notify_all();
                outcome
            })
        })
        .collect();
    let outcomes: Vec<_> = threads.into_iter().map(|thread| thread.join().unwrap()).collect();
    assert_eq!(missed.load(Ordering::SeqCst), 0, "a rendezvous timed out: the schedule was not the intended one");
    assert_eq!(outcomes.iter().filter(|outcome| **outcome == Ok(true)).count(), 1, "{outcomes:?}");
    assert!(outcomes.iter().all(|outcome| *outcome == Ok(true) || outcome.as_ref().unwrap_err().is_user("REPLY_QUEUED")));
    assert_eq!(h.steers.load(Ordering::SeqCst), 1);
    assert_eq!(queued_replies(&agent).len(), 1);
}

#[tokio::test]
async fn a_replacement_agent_does_not_inherit_its_predecessors_reservation() {
    // Reservations are keyed by the live instance (the original's
    // `WeakMap<Session, …>`), not by the Session id.
    let h = host(true);
    let first = continued_agent(&h, "late-replaced").await;
    let reply = json!({"source": {"kind": "user-question-reply", "callId": TIMED_CALL, "outcome": "answered"}, "content": [], "role": "user", "id": "claimed-by-first"});
    emit_claimed(&h, &first, &reply, 1);
    assert!(h.service().answer(&first, TIMED_CALL, &batch()).unwrap_err().is_user("REPLY_QUEUED"));
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    agents.dispose("late-replaced").await.unwrap();
    let second: AgentRef = agents.resume("late-replaced", "mock", "mock").await.unwrap();
    assert!(!std::ptr::addr_eq(Arc::as_ptr(&first), Arc::as_ptr(&second)));
    assert_eq!(h.service().answer(&second, TIMED_CALL, &batch()), Ok(true));
}

#[tokio::test]
async fn attach_wait_finds_a_wait_registered_after_the_call() {
    // The original generator looks the wait up on its first iteration.
    let h = host(true);
    let agent = h.agent("timed-lazy-attach").await;
    let _answerer = h.answerer(hanging(), None);
    let service = h.service();
    let mut stream = service.attach_wait(&agent, TIMED_CALL, never());
    let task = tokio::spawn({
        let service = service.clone();
        let request = timed_request(&agent, None);
        async move { service.ask_timed(request, TIMED_CALL, (5 * UNIT) as f64).await }
    });
    while !service.has_wait(&agent, TIMED_CALL) {
        tokio::task::yield_now().await;
    }
    assert!(stream.recv().await.unwrap().unwrap() <= 5 * UNIT);
    drop(stream);
    assert_eq!(task.await.unwrap(), Ok(TimedUserQuestionResult::Pending { call_id: TIMED_CALL.into() }));
}

#[tokio::test]
async fn attach_wait_checks_its_caller_on_the_first_iteration() {
    // The original generator runs assertLiveRoot on its first iteration: an
    // agent disposed after attachWait but before that raises CALLER_NOT_LIVE
    // instead of ending silently, and the stream ends after the error.
    let h = host(true);
    let agent = h.agent("timed-attach-disposed").await;
    let service = h.service();
    let mut stream = service.attach_wait(&agent, TIMED_CALL, never());
    h.ctx.get::<Agents>("agents").unwrap().dispose("timed-attach-disposed").await.unwrap();
    let error = stream.recv().await.unwrap_err();
    assert!(error.is_user("CALLER_NOT_LIVE"), "{error:?}");
    assert_eq!(stream.recv().await, Ok(None));
}

#[tokio::test]
async fn an_ask_timed_after_the_unload_drain_is_refused() {
    let h = host(true);
    let agent = h.agent("timed-after-drain").await;
    let _answerer = h.answerer(hanging(), None);
    let service = h.service();
    service.close_waits();
    let refused = tokio::time::timeout(ms(10), service.ask_timed(timed_request(&agent, None), TIMED_CALL, (5 * UNIT) as f64))
        .await
        .unwrap()
        .unwrap_err();
    assert!(refused.is_user("ASK_ABORTED"), "{refused:?}");
    assert!(!service.has_wait(&agent, TIMED_CALL));
}
