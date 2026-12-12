//! Recorded original outputs (`test_frames/timeline_core.json`, from
//! `tests/rust-port/record-core.spec.ts` in the checks copy) replayed through the port.

use serde_json::{Map, Value};

use super::checkpoint::Checkpoint;
use super::json::{js_number_value, stringify};
use super::prompt::parse_summary;
use super::protocol::parse_edit_request;
use super::receipts::task_receipt;
use super::records::{parse_task, to_value, Task, Tree};
use super::tasks::{
    measure_all, parse_patches, patch_tasks, prioritized_tasks, record_task_history, Measure,
};
use super::zod::Check;
use crate::experimental::liveshare_protocol::js_json::JsJson;
use crate::experimental::liveshare_protocol::js_string;

fn frames() -> Value {
    serde_json::from_str(include_str!("test_frames/timeline_core.json")).expect("fixture")
}

fn tasks_of(value: &Value) -> Vec<Task> {
    value
        .as_array()
        .expect("task list")
        .iter()
        .map(|item| {
            let mut c = Check::new();
            let task = parse_task(&mut c, Some(item));
            assert!(c.ok(), "{:?}", c.issues);
            task.expect("task")
        })
        .collect()
}

fn measure_value(m: &Measure) -> Value {
    let mut out = Map::new();
    out.insert("progress".into(), js_number_value(m.progress));
    out.insert(
        "remaining".into(),
        m.remaining.map_or(Value::Null, js_number_value),
    );
    out.insert("status".into(), m.status.as_str().into());
    if let Some(parts) = &m.parts {
        let mut p = Map::new();
        for (name, part) in super::tasks::PROGRESS_STATES.iter().zip(parts.iter()) {
            let mut q = Map::new();
            q.insert("fraction".into(), js_number_value(part.fraction));
            q.insert("leaves".into(), part.leaves.into());
            q.insert("titles".into(), to_value(&part.titles));
            p.insert((*name).into(), Value::Object(q));
        }
        out.insert("parts".into(), Value::Object(p));
    }
    Value::Object(out)
}

#[test]
fn patch_tasks_matches_the_original() {
    let frames = frames();
    let mut checked = 0;
    for case in frames["patch"].as_array().unwrap() {
        let prev = tasks_of(&case["prev"]);
        let limit = case["limit"].as_f64().unwrap() as usize;
        let at = case["at"].as_f64().unwrap();
        let result = parse_patches(&case["patches"], limit)
            .and_then(|p| patch_tasks(&prev, &p, at, limit, case["checkpoint"] == true));
        match (&result, case.get("ok"), case.get("err")) {
            (Ok(tasks), Some(ok), _) => assert_eq!(stringify(&to_value(tasks)), stringify(ok)),
            (Err(message), _, Some(err)) => assert_eq!(message, err.as_str().unwrap()),
            _ => panic!("outcome differs for {case}: {result:?}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 25);
}

#[test]
fn history_measures_and_priorities_match_the_original() {
    let frames = frames();
    let patches: Vec<&Value> = frames["patch"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c.get("ok").is_some())
        .collect();
    let measures = frames["measure"].as_array().unwrap();
    assert_eq!(patches.len(), measures.len());
    for (case, expected) in patches.iter().zip(measures) {
        let prev = tasks_of(&case["prev"]);
        let tasks = tasks_of(&expected["tasks"]);
        let at = case["at"].as_f64().unwrap();
        let history = record_task_history(&prev, &tasks, at);
        assert_eq!(
            stringify(&to_value(&history)),
            stringify(&expected["history"])
        );
        let all = measure_all(&tasks, true);
        let pairs = expected["parts"].as_array().unwrap();
        assert_eq!(all.len(), pairs.len());
        for pair in pairs {
            let key = pair[0].as_str().map(str::to_owned);
            let got = all.get(&key).expect("measured");
            assert_eq!(
                stringify(&measure_value(got)),
                stringify(&pair[1]),
                "{key:?}"
            );
        }
        // The recorder assigns P-, P0, P2, P1 in turn so the ordering is exercised.
        let mut ranked = tasks.clone();
        for (i, task) in ranked.iter_mut().enumerate() {
            task.priority = [None, Some("P0"), Some("P2"), Some("P1")][i % 4].map(str::to_owned);
        }
        let prioritized = prioritized_tasks([("t", &ranked[..])], 12);
        assert_eq!(
            stringify(&to_value(&prioritized)),
            stringify(&expected["prioritized"])
        );
        // Across two trees, ranked together and cut at three.
        let mut other = tasks.clone();
        for (i, task) in other.iter_mut().enumerate() {
            task.priority = [Some("P1"), None, Some("P0"), Some("P3")][i % 4].map(str::to_owned);
        }
        let across = prioritized_tasks([("u", &other[..]), ("t", &ranked[..])], 3);
        assert_eq!(
            stringify(&to_value(&across)),
            stringify(&expected["across"])
        );
    }
}

/// `foldRecord` over a recorded record sequence (valid, duplicate, foreign and unknown records).
#[test]
fn folds_match_the_original() {
    use super::projection::{fold_record, init, SessionHeader};
    let frames = frames();
    let folds = frames["fold"].as_array().unwrap();
    assert_eq!(folds.len(), 21);
    let header = SessionHeader {
        id: "s".into(),
        created_at: 0.0,
        is_seeded: false,
    };
    let mut state = init(&header, 0.0);
    assert_eq!(stringify(&to_value(&state)), stringify(&folds[0]["init"]));
    for case in &folds[1..] {
        let kind = case["type"].as_str().unwrap();
        if let Some(next) = fold_record(&state, kind, &case["data"]) {
            state = next;
        }
        assert_eq!(
            stringify(&to_value(&state)),
            stringify(&case["state"]),
            "{kind} {}",
            case["data"]
        );
    }
}

#[test]
fn receipts_match_the_original() {
    let frames = frames();
    for case in frames["receipt"].as_array().unwrap() {
        let tree = Tree {
            id: "tree-1".into(),
            title: "Tree".into(),
            description: String::new(),
            tasks: tasks_of(&case["tree"]["tasks"]),
            created_at: 1.0,
            last_task_update: None,
        };
        let tasks = tasks_of(&case["tasks"]);
        let patches = parse_patches(&case["patches"], 1000).unwrap();
        let receipt = task_receipt(&tree, &tasks, &patches, case["at"].as_f64().unwrap());
        let got = receipt.as_ref().map_or(Value::Null, to_value);
        assert_eq!(stringify(&got), stringify(&case["receipt"]["ok"]));
    }
}

#[test]
fn checkpoints_match_the_original() {
    let frames = frames();
    let cases = frames["checkpoint"].as_array().unwrap();
    assert_eq!(cases.len(), 13);
    // Four cases reach restore: the sample, then mixed statuses, a finished tree, two leaves.
    assert_eq!(
        cases.iter().filter(|c| c.get("restored").is_some()).count(),
        4
    );
    for case in cases {
        let text = case["text"].as_str().unwrap();
        let result = Checkpoint::from_string(text);
        match (&result, case.get("err")) {
            (Ok(checkpoint), None) => {
                assert_eq!(stringify(&checkpoint.to_json()), stringify(&case["json"]));
                assert_eq!(
                    checkpoint.to_text().unwrap(),
                    case["string"].as_str().unwrap()
                );
                let restored = checkpoint.restore("tree-restored", 1_000_000.0).unwrap();
                let expected = &case["restored"];
                assert_eq!(
                    stringify(&to_value(&restored.tree)),
                    stringify(&expected["tree"])
                );
                assert_eq!(to_value(&restored.resume), expected["resume"]);
                let notes: Vec<Value> = restored
                    .annotations
                    .iter()
                    .map(|n| {
                        let mut v = to_value(n);
                        v.as_object_mut().unwrap().shift_remove("id");
                        v
                    })
                    .collect();
                assert_eq!(
                    stringify(&Value::Array(notes)),
                    stringify(&expected["notes"])
                );
            }
            (Err(message), Some(err)) => assert_eq!(message, err.as_str().unwrap()),
            _ => panic!("outcome differs for {text}: {result:?}"),
        }
    }
}

#[test]
fn summaries_match_the_original() {
    let frames = frames();
    for case in frames["summary"].as_array().unwrap() {
        let result = parse_summary(case["text"].as_str().unwrap(), case["language"].as_str());
        match (&result, case.get("ok")) {
            (Ok(summary), Some(ok)) => assert_eq!(stringify(&to_value(summary)), stringify(ok)),
            (Err(error), None) => assert_eq!(error.issue_text(), case["issues"].as_str().unwrap()),
            _ => panic!("outcome differs for {case}: {result:?}"),
        }
    }
}

/// `editRequestSchema.parse(...)` output, in schema key order.
fn edit_value(request: &super::protocol::UserEdit) -> Value {
    use super::protocol::UserEdit;
    use serde_json::json;
    match request {
        UserEdit::Import {
            session_id,
            id,
            content,
            copy,
            continue_,
        } => json!({
            "action": "import", "sessionId": session_id, "id": id, "content": content,
            "copy": copy, "continue": continue_
        }),
        UserEdit::Remove {
            session_id,
            tree,
            draft,
        } => {
            let mut v = json!({"action": "remove", "sessionId": session_id, "tree": tree});
            if let Some(draft) = draft {
                v["draft"] = json!(draft);
            }
            v
        }
        UserEdit::Control {
            session_id,
            target,
            id,
            intent,
            text,
        } => json!({
            "action": "control", "sessionId": session_id, "target": to_value(target), "id": id,
            "intent": intent, "text": text
        }),
        UserEdit::Delivery {
            session_id,
            id,
            delivery,
        } => json!({
            "action": "delivery", "sessionId": session_id, "id": id, "delivery": delivery
        }),
        UserEdit::Annotate {
            session_id,
            target,
            id,
            text,
        } => json!({
            "action": "annotate", "sessionId": session_id, "target": to_value(target), "id": id,
            "text": text
        }),
        UserEdit::Priority {
            session_id,
            tree,
            task,
            priority,
        } => json!({
            "action": "priority", "sessionId": session_id, "tree": tree, "task": task,
            "priority": priority
        }),
    }
}

#[test]
fn edit_requests_match_the_original() {
    let frames = frames();
    for case in frames["edit"].as_array().unwrap() {
        let result = parse_edit_request(&JsJson::from_plain(case["input"].clone()));
        match (&result, case["err"].as_str()) {
            (Ok(request), None) => assert_eq!(
                stringify(&edit_value(request)),
                stringify(&case["ok"]),
                "{case}"
            ),
            (Err(message), Some(err)) => assert_eq!(message, err),
            _ => panic!("outcome differs for {case}: {result:?}"),
        }
    }
}

mod scenario {
    use std::collections::VecDeque;

    use serde_json::{json, Value};

    use super::super::config::Config;
    use super::super::error::TimelineError;
    use super::super::projection::{init, parse_state, SessionHeader};
    use super::super::protocol::parse_edit_request;
    use super::super::storage::{
        edit, EditOutcome, SessionEntry, SessionHost, TimelineSession, INBOX_SPLICED,
    };
    use super::super::tools::{
        execute_pull, execute_read, execute_reply, execute_tasks, execute_tree,
    };
    use super::frames;
    use crate::experimental::liveshare_protocol::js_json::JsJson;

    /// A scripted Session host: each flush takes the next scripted result (default success). A
    /// follow-up parks the message in the next-turn inbox and reports the inbox splice; clearing
    /// `next_turn` is the agent running it (`whenIdle`).
    #[derive(Default)]
    struct Host {
        script: VecDeque<Result<bool, String>>,
        persisted: Vec<SessionEntry>,
        followups: Vec<(String, String)>,
        /// The Session's own sequence for entries the host appends.
        seq: f64,
        warnings: Vec<String>,
        /// Fail the flush that follows an admission.
        fail_receipt: bool,
        next_turn: Vec<String>,
        priority: usize,
        flushes: usize,
        /// Maintenance and admission steps in order.
        steps: Vec<&'static str>,
    }

    impl SessionHost for Host {
        fn flush(&mut self, pending: &[SessionEntry]) -> Result<bool, String> {
            self.flushes += 1;
            if self.fail_receipt && self.steps.last() == Some(&"followup") {
                return Err("disk full".into());
            }
            let result = self.script.pop_front().unwrap_or(Ok(true));
            if result == Ok(true) {
                self.persisted.extend(pending.iter().cloned());
            }
            result
        }
        fn priority_changed(&mut self) {
            self.priority += 1;
        }
        fn run_maintenance(
            &mut self,
            work: &mut dyn FnMut(&mut dyn SessionHost) -> Result<(), TimelineError>,
        ) -> Result<(), TimelineError> {
            self.steps.push("maintenance");
            let result = work(self);
            self.steps.push("released");
            result
        }
        fn followup(&mut self, id: &str, text: &str) -> Result<Vec<SessionEntry>, String> {
            self.steps.push("followup");
            self.followups.push((id.into(), text.into()));
            self.next_turn.push(id.into());
            self.seq += 1.0;
            Ok(vec![SessionEntry {
                seq: 10_000.0 + self.seq,
                time: 2_000.0,
                kind: INBOX_SPLICED.into(),
                data: JsJson::from_plain(json!({"inserted": [{"id": id, "role": "user"}]})),
                ignorable: false,
            }])
        }
        fn now(&self) -> f64 {
            1_000.0
        }
        fn continuation_failed(&mut self, cause: &str) {
            self.warnings.push(cause.into());
        }
        fn next_turn(&self) -> Vec<String> {
            self.next_turn.clone()
        }
    }

    fn header() -> SessionHeader {
        SessionHeader {
            id: "s1".into(),
            created_at: 0.0,
            is_seeded: false,
        }
    }

    fn session() -> (TimelineSession, Config) {
        (
            TimelineSession::new("s1", init(&header(), 0.0)),
            Config::defaults("en"),
        )
    }

    fn parse(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    fn import(
        s: &mut TimelineSession,
        host: &mut Host,
        id: &str,
        copy: bool,
        proceed: bool,
    ) -> Result<EditOutcome, String> {
        let content = frames()["checkpoint"][0]["text"]
            .as_str()
            .unwrap()
            .to_owned();
        let request = parse_edit_request(&JsJson::from_plain(json!({
            "action": "import", "sessionId": "s1", "id": id, "content": content,
            "copy": copy, "continue": proceed
        })))
        .unwrap();
        let mut n = 0;
        let mut ids = || {
            n += 1;
            format!("123e4567-e89b-42d3-a456-42661417400{n}")
        };
        edit(
            s,
            host,
            &request,
            &Config::defaults("en"),
            1_000.0,
            &mut ids,
        )
        .map_err(|e| e.message)
    }

    /// `agent.whenIdle()`: the agent ran what its next-turn inbox held.
    fn run_queued(host: &mut Host) {
        host.next_turn.clear();
    }

    #[test]
    fn plan_pull_annotate_and_reply() {
        let (mut s, config) = session();
        let mut host = Host::default();
        let content = execute_tree(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"action": "start", "title": " Ship it "})),
            "call-1",
            10.0,
        )
        .unwrap();
        let tree = parse(&content)["activeTree"].as_str().unwrap().to_owned();
        assert_eq!(parse(&content)["trees"][0]["title"], "Ship it");
        // The same call id is idempotent.
        execute_tree(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"action": "start", "title": "x"})),
            "call-1",
            11.0,
        )
        .unwrap();
        assert_eq!(s.state.view.trees.len(), 1);
        assert_eq!(
            execute_tree(
                &mut s,
                &mut host,
                &config,
                &JsJson::from_plain(json!({"action": "select", "id": "nope"})),
                "c",
                1.0
            )
            .unwrap_err()
            .message,
            "Unknown task tree"
        );

        let (content, receipt) = execute_tasks(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"tasks": [
                {"id": "a", "title": "Build"},
                {"id": "b", "parent": "a", "title": "Write", "done": [1, 2], "weight": 3},
                {"id": "c", "parent": "a", "title": "Test", "status": "blocked", "note": "needs b"}
            ]})),
            "call-2",
            20.0,
        )
        .unwrap();
        let out = parse(&content);
        assert_eq!(out["tree"], tree.as_str());
        assert_eq!(out["progress"]["status"], "active");
        assert_eq!(receipt.unwrap().total, 3.0);
        assert_eq!(s.state.view.trees[0].last_task_update, Some(20.0));
        assert!(s.state.view.trees[0]
            .tasks
            .iter()
            .all(|t| t.history.len() == 1));

        let pull = parse(&execute_pull(&s, &config, &JsJson::from_plain(json!({}))).unwrap());
        assert_eq!(pull["next"], "work");
        assert_eq!(pull["counts"]["blocked"], 1);
        assert_eq!(pull["tasks"][0]["id"], "b");
        assert_eq!(pull["hasMore"], false);
        let bad = execute_pull(&s, &config, &JsJson::from_plain(json!({"limit": 0}))).unwrap_err();
        assert_eq!(
            bad.message,
            "Invalid Timeline argument. limit: Too small: expected number to be >=1"
        );

        let note = "123e4567-e89b-42d3-a456-426614174000";
        let request = parse_edit_request(&JsJson::from_plain(json!({
            "action": "annotate", "sessionId": "s1",
            "target": {"kind": "task", "tree": tree, "task": "b"}, "id": note, "text": "Why?"
        })))
        .unwrap();
        let outcome = edit(&mut s, &mut host, &request, &config, 30.0, &mut || {
            "m".into()
        })
        .unwrap();
        assert_eq!(outcome.result["context"]["taskTitle"], "Write");
        assert_eq!(outcome.result["context"]["progress"]["progress"], 0.5);

        let read =
            parse(&execute_read(&s, &JsJson::from_plain(json!({"status": "unfinished"}))).unwrap());
        assert_eq!(read["tasks"][0]["openAnnotations"], 1);
        let reply = execute_reply(
            &mut s,
            &mut host,
            &JsJson::from_plain(json!({"id": note, "text": "Because."})),
            40.0,
        )
        .unwrap();
        assert_eq!(parse(&reply), json!({"annotation": note, "resolved": true}));
        assert_eq!(
            execute_reply(
                &mut s,
                &mut host,
                &JsJson::from_plain(json!({"id": note, "text": "Other"})),
                41.0
            )
            .unwrap_err()
            .message,
            "A saved annotation reply cannot be replaced"
        );
        assert_eq!(
            execute_read(
                &s,
                &JsJson::from_plain(json!({"task": "b", "status": "done"}))
            )
            .unwrap_err()
            .message,
            "Use either task or a status query"
        );
        // Every accepted change was flushed, in order.
        let kinds: Vec<&str> = host.persisted.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(
            kinds,
            [
                "plugin:timeline/tree",
                "plugin:timeline/tree",
                "plugin:timeline/annotation",
                "plugin:timeline/reply"
            ]
        );
        assert_eq!(s.durable, s.log.len());
    }

    #[test]
    fn priority_edits_are_urgent_only_around_p0() {
        let (mut s, config) = session();
        let mut host = Host::default();
        execute_tree(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"action": "start", "title": "T"})),
            "c1",
            1.0,
        )
        .unwrap();
        execute_tasks(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"tasks": [{"id": "a", "title": "A"}]})),
            "c2",
            2.0,
        )
        .unwrap();
        let tree = s.state.view.trees[0].id.clone();
        let set = |s: &mut TimelineSession, host: &mut Host, p: Value| {
            let request = parse_edit_request(&JsJson::from_plain(json!({
                "action": "priority", "sessionId": "s1", "tree": tree, "task": "a", "priority": p
            })))
            .unwrap();
            let before = host.priority;
            edit(s, host, &request, &config, 3.0, &mut || "m".into()).unwrap();
            host.priority - before
        };
        assert_eq!(set(&mut s, &mut host, json!("P1")), 0);
        assert_eq!(set(&mut s, &mut host, json!("P0")), 1);
        assert_eq!(set(&mut s, &mut host, json!("P0")), 0);
        assert_eq!(set(&mut s, &mut host, json!(null)), 1);
    }

    // transfer.spec.ts: 'recovers a prepared import after a failed flush and delivers
    // continuation only once'.
    #[test]
    fn prepared_import_recovers_after_a_failed_flush() {
        let (mut s, _) = session();
        let mut host = Host::default();
        host.script = VecDeque::from([
            Ok(true),
            Err("Interrupted after appending the import".into()),
        ]);
        let error = import(&mut s, &mut host, "retry-save", false, true).unwrap_err();
        assert!(error.contains("could not save"), "{error}");
        assert!(s.state.view.trees.is_empty());
        assert!(host.followups.is_empty());

        // Closing with `preserve` flushes the buffered import, then the Session reopens.
        s.flush_raw(&mut host, "").unwrap();
        let mut recovered = s.reopen(init(&header(), 0.0));
        assert!(recovered.state.view.trees.is_empty());
        assert!(recovered.state.prepared_import.is_some());
        let mut host = Host::default();
        let error = import(&mut recovered, &mut host, "retry-save", true, true).unwrap_err();
        assert!(error.contains("identity was already used"), "{error}");
        let result = import(&mut recovered, &mut host, "retry-save", false, true).unwrap();
        assert_eq!(result.result["reused"], true);
        assert_eq!(result.result["notified"], true);
        run_queued(&mut host);
        assert_eq!(
            import(&mut recovered, &mut host, "retry-save", false, true).unwrap(),
            result
        );
        assert_eq!(host.followups.len(), 1);
        let tree = &recovered.state.view.trees[0];
        let verify = tree.tasks.iter().find(|t| t.id == "verify").unwrap();
        let paused: Vec<&Value> = verify
            .history
            .iter()
            .filter(|r| r["status"] == "paused")
            .collect();
        assert_eq!(paused.len(), 1);
        let last = verify.history.last().unwrap();
        assert_eq!(last["status"], "paused");
        assert_eq!(last["previousProgress"], 0.4);
        assert_eq!(last["progress"], 0.4);
    }

    // transfer.spec.ts: 'acknowledges a buffered continuation once when the inbox flush recovers'.
    #[test]
    fn buffered_continuation_is_acknowledged_once() {
        let (mut s, _) = session();
        let mut host = Host::default();
        host.script = VecDeque::from([Ok(true), Ok(true), Ok(true), Ok(false)]);
        let first = import(&mut s, &mut host, "retry-notice", false, true).unwrap();
        assert_eq!(first.result["notified"], false);
        run_queued(&mut host);
        let again = import(&mut s, &mut host, "retry-notice", false, true).unwrap();
        assert_eq!(again.result["reused"], true);
        assert_eq!(again.result["notified"], true);
        assert_eq!(host.followups.len(), 1);
    }

    // transfer.spec.ts: 'recovers an unacknowledged ready marker without a second tree or
    // continuation'.
    #[test]
    fn unacknowledged_ready_marker_recovers() {
        let (mut s, _) = session();
        let mut host = Host::default();
        host.script = VecDeque::from([
            Ok(true),
            Ok(true),
            Err("Interrupted while saving the ready marker".into()),
        ]);
        let error = import(&mut s, &mut host, "retry-ready", false, true).unwrap_err();
        assert!(error.contains("could not save"), "{error}");
        assert!(host.followups.is_empty());
        let again = import(&mut s, &mut host, "retry-ready", false, true).unwrap();
        assert_eq!(again.result["reused"], true);
        assert_eq!(again.result["notified"], true);
        assert_eq!(s.state.view.trees.len(), 1);
        assert_eq!(host.followups.len(), 1);
    }

    // transfer.spec.ts:244: 'keeps a parked continuation across restart and never queues it
    // twice'.
    #[test]
    fn a_parked_continuation_survives_restart_exactly_once() {
        let (mut s, _) = session();
        let mut host = Host::default();
        let first = import(&mut s, &mut host, "parked-notice", false, true).unwrap();
        assert_eq!(first.result["notified"], true);
        // The maintenance window is released before the agent is woken.
        assert_eq!(host.steps, ["maintenance", "released", "followup"]);
        let id = host.next_turn[0].clone();
        // Restart after the inbox record commits and before the driver claims the message: the
        // restored inbox still holds it.
        assert_eq!(host.persisted.last().unwrap().kind, INBOX_SPLICED);
        let mut recovered = s.reopen(init(&header(), 0.0));
        let mut host = Host {
            next_turn: vec![id.clone()],
            ..Host::default()
        };
        let again = import(&mut recovered, &mut host, "parked-notice", false, true).unwrap();
        assert_eq!(again.result["reused"], true);
        assert_eq!(again.result["notified"], false);
        assert_eq!(host.next_turn, [id]);
        assert!(host.followups.is_empty());
        run_queued(&mut host);
        let done = import(&mut recovered, &mut host, "parked-notice", false, true).unwrap();
        assert_eq!(done.result["notified"], true);
        assert!(host.followups.is_empty());
    }

    /// Codex a4: a restart replays turns, tool calls and their times with the records, so a
    /// started conversation stays started (projection.ts:128).
    #[test]
    fn a_restart_replays_turns_and_tool_calls() {
        let (mut s, _) = session();
        let mut host = Host::default();
        let entry = |seq: f64, time: f64, kind: &str| SessionEntry {
            seq,
            time,
            kind: kind.into(),
            data: JsJson::from_plain(json!({})),
            ignorable: false,
        };
        import(&mut s, &mut host, "replayed", false, false).unwrap();
        s.record_events(vec![
            entry(5.0, 100.0, "turn/start"),
            entry(6.0, 150.0, "tool/call"),
            entry(7.0, 160.0, "tool/call"),
            entry(8.0, 500.0, "turn/end"),
        ]);
        s.flush_raw(&mut host, "x").unwrap();
        let live = s.state.clone();
        assert!(live.has_turn);
        assert_eq!(live.tool_count, 2.0);
        assert_eq!(live.activity.ranges, [(100.0, 500.0)]);
        let mut recovered = s.reopen(init(&header(), 0.0));
        assert_eq!(recovered.state, live);
        assert_eq!(recovered.next_seq, 9.0);
        // Removing the tree as a draft is refused, as for the live Session.
        let tree = recovered.state.view.trees[0].id.clone();
        let request = parse_edit_request(&JsJson::from_plain(json!({
            "action": "remove", "sessionId": "s1", "tree": tree, "draft": true
        })))
        .unwrap();
        let mut ids = || "123e4567-e89b-42d3-a456-426614174009".to_owned();
        let refused = edit(
            &mut recovered,
            &mut host,
            &request,
            &Config::defaults("en"),
            1_000.0,
            &mut ids,
        )
        .unwrap_err();
        assert_eq!(
            refused.message,
            "This conversation has started. Remove the task tree from its menu instead."
        );
        // Timeline's own records keep their order after the replayed entries.
        let seqs: Vec<f64> = recovered.log.iter().map(|e| e.seq).collect();
        assert!(seqs.windows(2).all(|w| w[0] < w[1]), "{seqs:?}");
    }

    /// Codex a4: a saved import whose notification fails reports the cause to the host.
    #[test]
    fn a_failed_continuation_is_reported_with_its_cause() {
        let (mut s, _) = session();
        let mut host = Host::default();
        host.fail_receipt = true;
        let outcome = import(&mut s, &mut host, "warned", false, true).unwrap();
        assert_eq!(outcome.result["notified"], false);
        assert_eq!(host.warnings, ["disk full"]);
    }

    // transfer.spec.ts: 'rejects damaged imports and uncertain saves without publishing a
    // partial tree' (the save check before any change).
    #[test]
    fn an_uncertain_save_publishes_nothing() {
        let (mut s, _) = session();
        let mut host = Host::default();
        host.script = VecDeque::from([Err("Interrupted save".into())]);
        assert_eq!(
            import(&mut s, &mut host, "failed", false, true).unwrap_err(),
            "Interrupted save"
        );
        assert!(s.state.view.trees.is_empty());
        assert!(host.followups.is_empty());
    }

    #[test]
    fn request_records_are_validated_and_deep_json_is_kept() {
        let (mut s, _) = session();
        let mut host = Host::default();
        let error = s
            .append(&mut host, "plugin:timeline/request", |_| {
                Ok(Some(
                    json!({"version": 1, "sessionId": "s1", "id": "r", "contextSeq": 1.5,
                    "prefixLength": 0, "request": {}}),
                ))
            })
            .unwrap_err();
        assert!(error.message.contains("expected int"), "{}", error.message);
        assert!(s.log.is_empty());
        let mut deep = json!(1);
        for _ in 0..300 {
            deep = json!([deep]);
        }
        s.append(&mut host, "plugin:timeline/request", |_| {
            Ok(Some(
                json!({"version": 1, "sessionId": "s1", "id": "r", "contextSeq": 0,
                "prefixLength": 0, "request": {"messages": deep}}),
            ))
        })
        .unwrap();
        assert_eq!(host.persisted.len(), 1);
    }

    /// Codex a4: a request nested past the original's stack fails loudly with V8's `RangeError`
    /// message and saves nothing (Node 26: 2,000 levels pass, 2,050 throw; see `STACK_DEPTH`).
    #[test]
    fn a_request_nested_past_the_stack_fails_loudly() {
        let (mut s, _) = session();
        let mut host = Host::default();
        let mut deep = json!(1);
        for _ in 0..2_050 {
            // Moved, not `json!`-serialized: building the value must not recurse.
            deep = Value::Array(vec![deep]);
        }
        let error = s
            .append(&mut host, "plugin:timeline/request", |_| {
                Ok(Some({
                    let mut record = json!({"version": 1, "sessionId": "s1", "id": "r",
                            "contextSeq": 0, "prefixLength": 0, "request": {}});
                    record["request"]["messages"] = deep;
                    record
                }))
            })
            .unwrap_err();
        assert_eq!(error.message, "Maximum call stack size exceeded");
        assert!(host.persisted.is_empty() && s.log.is_empty());
    }

    #[test]
    fn a_note_cut_inside_a_pair_keeps_its_lone_surrogate_escape() {
        let (mut s, config) = session();
        let mut host = Host::default();
        execute_tree(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"action": "start", "title": "T"})),
            "c1",
            1.0,
        )
        .unwrap();
        let note = format!("{}\u{1F600}", "a".repeat(159));
        execute_tasks(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_plain(json!({"tasks": [{"id": "a", "title": "A", "note": note}]})),
            "c2",
            2.0,
        )
        .unwrap();
        let context = super::super::guidance::plan_context(&s.state.view);
        // JSON.stringify("a".repeat(159) + "\u{1F600}".slice(0, 1)) ends in the escape.
        assert!(
            context.contains(&format!("\"note\":\"{}\\ud83d\"", "a".repeat(159))),
            "{context}"
        );
    }

    #[test]
    fn version_nine_recovery_follows_the_state_schema() {
        let (s, _) = session();
        let mut saved = serde_json::to_value(&s.state).unwrap();
        let map = saved.as_object_mut().unwrap();
        map.remove("hasTurn");
        map.remove("calls");
        let state = parse_state(&saved).unwrap();
        assert!(!state.has_turn);
        assert!(state.calls.is_empty());
        saved["toolCount"] = json!(1.5);
        assert!(parse_state(&saved).unwrap_err().contains("expected int"));
        saved["toolCount"] = json!(0);
        let call = json!({"id": "c", "tree": "tree-1"});
        saved["calls"] = Value::Array(vec![call; 65]);
        assert!(parse_state(&saved).unwrap_err().contains("<=64 items"));
    }
}

#[test]
fn checkpoints_accept_deep_metadata_and_restore_checks_the_tree_id() {
    let mut deep = String::from("1");
    // The original reads and writes 1,000 levels (and overflows its stack near 3,000).
    for _ in 0..1000 {
        deep = format!("[{deep}]");
    }
    let text = format!(
        r#"{{"format":"dsh-timeline-tree","version":1,"title":"x","tasks":[],"metadata":{{"deep":{deep}}}}}"#
    );
    let checkpoint = Checkpoint::from_string(&text).expect("deep metadata is valid");
    assert!(checkpoint.to_text().unwrap().contains("\"deep\""));
    assert!(checkpoint
        .restore("  ", 1.0)
        .unwrap_err()
        .contains("too_small"));
    assert!(checkpoint
        .restore(&"x".repeat(81), 1.0)
        .unwrap_err()
        .contains("too_big"));
    assert_eq!(
        checkpoint.restore(" tree-1 ", 1.0).unwrap().tree.id,
        "tree-1"
    );
}

/// V8 `JSON.parse` diagnostics recorded by tests/rust-port/record-json-errors.mjs (Node 26).
#[test]
fn json_parse_errors_match_v8() {
    // Read as `JSON.parse` reads it: 44 messages keep a lone unit V8 cut from a pair.
    let cases = crate::experimental::liveshare_protocol::js_json::parse(include_str!(
        "test_frames/json_parse_errors.json"
    ))
    .unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 480);
    let mut lone = 0;
    for case in cases {
        let text = case[0].as_str().unwrap();
        let expected = case[1].as_str();
        lone += usize::from(expected.is_some_and(js_string::has_lone));
        assert_eq!(
            super::json::json_parse_error(text).as_deref(),
            expected,
            "{text:?}"
        );
    }
    assert_eq!(lone, 44);
}

/// The loader's results recorded by tests/rust-port/record-config.spec.ts.
#[test]
fn config_matches_the_loader() {
    use super::config::parse_config;
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("test_frames/timeline_config.json")).unwrap();
    assert_eq!(cases.len(), 62);
    for case in cases {
        let input = match &case["input"] {
            serde_json::Value::String(s) if s == "__undefined__" => serde_json::Value::Null,
            input => input.clone(),
        };
        let result = parse_config(&input, "en-US");
        if let Some(issues) = case.get("issues") {
            let issue = result.expect_err(&input.to_string());
            assert_eq!(issues.as_array().unwrap().len(), 1);
            assert_eq!(issues[0]["message"], issue.message.as_str(), "{input}");
            assert_eq!(
                issues[0]["path"],
                serde_json::Value::Array(issue.path),
                "{input}"
            );
            continue;
        }
        let config = result.unwrap_or_else(|e| panic!("{input}: {e:?}"));
        let want = &case["value"];
        let got = serde_json::json!({
            "reportsEnabled": config.reports_enabled,
            "intervalMs": config.interval_ms,
            "rollupFactors": config.rollup_factors,
            "language": config.language,
            "uiLanguage": config.ui_language,
            "progressDecimals": config.progress_decimals,
            "segmentedProgress": config.segmented_progress,
            "allowTodo": config.allow_todo,
            "autoOpenSidebar": config.auto_open_sidebar,
            "reminderIterations": config.reminder_iterations,
            "maxTasks": config.max_tasks,
            "maxTrees": config.max_trees,
            "maxConcurrent": config.max_concurrent,
            "timeoutMs": config.timeout_ms,
            "maxResponseBytes": config.max_response_bytes,
            "reportMaxTokens": config.report_max_tokens,
            "summaryPrompt": config.summary_prompt.encode_utf16().count(),
            "taskPrompt": config.task_prompt.encode_utf16().count(),
        });
        for key in want.as_object().unwrap().keys() {
            assert!(
                got.get(key).is_some() || key == "levelPrompts" || key == "reportReasoningEffort",
                "unchecked setting {key}"
            );
        }
        for (key, value) in got.as_object().unwrap() {
            assert_eq!(
                super::json::stringify(value),
                super::json::stringify(&want[key]),
                "{input} {key}"
            );
        }
        let prompts: Vec<serde_json::Value> = config
            .level_prompts
            .iter()
            .map(|p| {
                if p.is_empty() {
                    serde_json::Value::Null
                } else {
                    p.clone().into()
                }
            })
            .collect();
        assert_eq!(
            serde_json::Value::Array(prompts),
            want["levelPrompts"],
            "{input}"
        );
        assert_eq!(
            config.report_reasoning_effort.map(serde_json::Value::from),
            want.get("reportReasoningEffort")
                .filter(|v| !v.is_null())
                .cloned(),
            "{input}"
        );
    }
}

/// tests/rust-port/record-lone-history.spec.ts: 399 ASCII units and an emoji, previewed at 400
/// units, keep the lone high surrogate through history, export, import, digest and tree id.
#[test]
fn a_history_preview_cut_inside_a_pair_keeps_its_lone_surrogate() {
    use super::records::{new_id, sha256_hex};
    use super::tasks::{parse_patches, patch_tasks, record_task_history};
    use crate::experimental::liveshare_protocol::js_json;
    let recorded = js_json::parse(include_str!("test_frames/lone_history.json")).unwrap();
    let details = recorded["details"].as_str().unwrap();
    let patch = |patches: Value| parse_patches(&patches, 500).unwrap();
    let first = patch_tasks(
        &[],
        &patch(serde_json::json!([{"id": "a", "title": "A"}])),
        1000.0,
        500,
        false,
    )
    .unwrap();
    let first = record_task_history(&[], &first, 1000.0);
    let second = patch_tasks(
        &first,
        &patch(serde_json::json!([{"id": "a", "details": details}])),
        2000.0,
        500,
        false,
    )
    .unwrap();
    let second = record_task_history(&first, &second, 2000.0);
    let preview = second[0].history.last().unwrap()["details"]
        .as_str()
        .unwrap();
    assert_eq!(js_string::units(preview).last(), Some(&0xD83D));
    assert_eq!(preview, recorded["preview"].as_str().unwrap());
    let tree = Tree {
        id: "tree-0000000000000001".into(),
        title: "T".into(),
        description: String::new(),
        tasks: second,
        created_at: 0.0,
        last_task_update: None,
    };
    let text = Checkpoint::from_tree(&tree, &[], 3000.0, "s1", None)
        .unwrap()
        .to_text()
        .unwrap();
    assert_eq!(text, recorded["text"].as_str().unwrap());
    let read = Checkpoint::from_string(&text).unwrap();
    let canonical = stringify(&read.to_json());
    assert_eq!(canonical, recorded["canonical"].as_str().unwrap());
    let digest = sha256_hex(&canonical);
    assert_eq!(digest, recorded["digest"].as_str().unwrap());
    assert_eq!(
        new_id("tree", Some(&digest)),
        recorded["tree"].as_str().unwrap()
    );
}

/// Schemastery compares constants with `===`: `1.0` and `3e0` are the numbers 1 and 3.
#[test]
fn config_constants_compare_by_number_value() {
    use super::config::parse_config;
    for (text, want) in [
        (r#"{"progressDecimals": 1.0}"#, 1),
        (r#"{"progressDecimals": 3e0}"#, 3),
    ] {
        let input: Value = serde_json::from_str(text).unwrap();
        assert!(input["progressDecimals"].is_f64());
        assert_eq!(
            parse_config(&input, "en-US").unwrap().progress_decimals,
            want
        );
    }
}

/// Codex a4: Node hashes the UTF-8 of `JSON.stringify(checkpoint.toJson())`, so a literal
/// U+FDD0 U+F0000 title, a U+FFFD title and a lone U+D800 title select three different trees
/// (tests/rust-port/record-marker-titles.spec.ts).
#[test]
fn marker_titles_hash_as_node_does() {
    use super::records::sha256_hex;
    use crate::experimental::liveshare_protocol::js_json;
    let recorded = js_json::parse(include_str!("test_frames/marker_titles.json")).unwrap();
    let mut digests = Vec::new();
    for case in recorded["cases"].as_array().unwrap() {
        // The request's `content` is held text, as the edit route reads it.
        let read = Checkpoint::from_string(case["text"].as_str().unwrap()).unwrap();
        let canonical = stringify(&read.to_json());
        assert_eq!(
            canonical,
            js_string::well_formed(case["canonical"].as_str().unwrap())
        );
        let digest = sha256_hex(&canonical);
        assert_eq!(digest, case["digest"].as_str().unwrap());
        digests.push(digest);
    }
    digests.dedup();
    assert_eq!(digests.len(), 3);
}

/// Codex a4: `1e400` is `Infinity` to the pinned schema, and a `__proto__` metadata member is left
/// out at every level (zod 4.6.6 under Node 26, tests/rust-port probes).
#[test]
fn checkpoint_metadata_follows_the_pinned_schema() {
    let text = |extra: &str| {
        format!(
            r#"{{"format":"dsh-timeline-tree","version":1,"title":"T","tasks":[{{"id":"a","title":"A"}}]{extra}}}"#
        )
    };
    assert_eq!(
        Checkpoint::from_string(&text(r#","metadata":{"a":1e400}"#)).unwrap_err(),
        "Invalid Timeline checkpoint (metadata.a): Invalid input"
    );
    assert_eq!(
        Checkpoint::from_string(&text(r#","elapsedMs":1e400"#)).unwrap_err(),
        "Invalid Timeline checkpoint (elapsedMs): Invalid input: expected number, received Infinity"
    );
    let exported = |metadata: &str| {
        let read = Checkpoint::from_string(&text(&format!(r#","metadata":{metadata}"#))).unwrap();
        let out = crate::experimental::liveshare_protocol::js_json::parse(&read.to_text().unwrap())
            .unwrap();
        stringify(&out["metadata"])
    };
    assert_eq!(exported(r#"{"__proto__":1,"b":2}"#), r#"{"b":2}"#);
    assert_eq!(
        exported(r#"{"b":{"__proto__":1,"c":2}}"#),
        r#"{"b":{"c":2}}"#
    );
    assert_eq!(exported(r#"{"b":[{"__proto__":1}]}"#), r#"{"b":[{}]}"#);
}

/// Codex a4: nesting past the original's stack fails loudly (`RangeError`), never silently. V8's
/// own limit depends on the stack (Node 26: 2,000 passes, 2,050 throws); see `STACK_DEPTH`.
#[test]
fn deep_checkpoint_metadata_fails_loudly() {
    let nest = |levels: usize| {
        format!(
            r#"{{"format":"dsh-timeline-tree","version":1,"title":"T","tasks":[{{"id":"a","title":"A"}}],"metadata":{{"m":{}1{}}}}}"#,
            "[".repeat(levels),
            "]".repeat(levels)
        )
    };
    assert!(Checkpoint::from_string(&nest(1_500)).is_ok());
    assert_eq!(
        Checkpoint::from_string(&nest(2_050)).unwrap_err(),
        "Maximum call stack size exceeded"
    );
    // Codex a5: the strict schema reports a deep unknown key without descending into it (Node 26,
    // 5,000 levels), and the checkpoint size is the UTF-8 length of the JavaScript text.
    let deep = format!("{}1{}", "[".repeat(5_000), "]".repeat(5_000));
    let head =
        r#"{"format":"dsh-timeline-tree","version":1,"title":"T","tasks":[{"id":"a","title":"A""#;
    assert_eq!(
        Checkpoint::from_string(&format!(r#"{head}}}],"x":{deep}}}"#)).unwrap_err(),
        r#"Invalid Timeline checkpoint: Unrecognized key: "x""#
    );
    assert_eq!(
        Checkpoint::from_string(&format!(r#"{head},"x":{deep}}}]}}"#)).unwrap_err(),
        r#"Invalid Timeline checkpoint (tasks.0): Unrecognized key: "x""#
    );
    // `{"__proto__": 1e400}` is left out before validation, at every level.
    let read = Checkpoint::from_string(&format!(
        r#"{head}}}],"metadata":{{"__proto__":1e400,"b":{{"__proto__":1e400,"c":1}}}}}}"#
    ))
    .unwrap();
    assert!(read
        .to_text()
        .unwrap()
        .contains("\"metadata\": {\n    \"b\": {\n      \"c\": 1\n    }\n  }"));
    // A held literal U+FDD0 is three UTF-8 bytes, not six.
    let pad = "\u{FDD0}\u{FDD0}".repeat(400_000);
    let marked = format!(r#"{head},"details":"{pad}"}}]}}"#);
    assert!(marked.len() > super::checkpoint::CHECKPOINT_BYTES);
    assert!(!Checkpoint::from_string(&marked)
        .err()
        .is_some_and(|e| e.contains("2 MiB")));
}
