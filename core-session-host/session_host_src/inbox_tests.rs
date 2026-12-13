//! The native inbox projection unit against values recorded from the original
//! `inboxProjectionDefinition` (core/agent-loop tests/inbox-projection.spec.ts).
use crate::projection_cache::native::{inbox, Unit};
use crate::projection_cache::ProjectionRegistry;
use crate::session_inbox::{Inbox, InboxMessage, InboxTarget};
use serde_json::{json, value::to_raw_value, Value};

fn recorded() -> Value {
    serde_json::from_str(include_str!("testdata/inbox.json")).unwrap()
}

fn messages(list: &Value) -> Vec<InboxMessage> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|message| InboxMessage::from_json(to_raw_value(message).unwrap()).unwrap())
        .collect()
}

/// The original state `{queues, claim}` as a native state.
fn state(value: &Value) -> inbox::InboxState {
    inbox::InboxState {
        inbox: Inbox::from_parts(
            messages(&value["queues"]["next-turn"]),
            messages(&value["queues"]["next-step"]),
            messages(&value["claim"]["pending"]),
            messages(&value["claim"]["interrupted"]),
        ),
    }
}

/// A native state as the original state `{queues, claim}`.
fn encode(state: &inbox::InboxState) -> Value {
    let list = |messages: &[InboxMessage]| serde_json::to_value(messages).unwrap();
    let (pending, interrupted) = state.inbox.claims();
    json!({
        "queues": {
            "next-turn": list(state.inbox.queue(InboxTarget::NextTurn)),
            "next-step": list(state.inbox.queue(InboxTarget::NextStep)),
        },
        "claim": { "pending": list(pending), "interrupted": list(interrupted) },
    })
}

#[test]
fn the_inbox_unit_matches_the_original_definition() {
    let data = recorded();
    let unit = inbox::unit();
    assert_eq!(unit.key(), data["key"]);
    assert_eq!(unit.version(), data["stateVersion"].as_u64().unwrap());
    assert_eq!(unit.summary(), data["summary"].as_bool().unwrap());
    assert_eq!(unit.owner(), "@deepseek-ai/dsh-agent-loop");
    let init = unit.init(&Value::Null, 0);
    assert_eq!(encode(init.downcast_ref().unwrap()), data["init"]);
    assert_eq!(serde_json::from_str::<Value>(unit.view(&init).unwrap().get()).unwrap(), data["init"]["queues"]);

    // Registered after the generated agent-loop unit, and carried by summaries.
    let registry = ProjectionRegistry::configured(|owner| owner == "@deepseek-ai/dsh-agent-loop");
    assert_eq!(registry.summary_keys(), ["modelSelection", "inbox"]);
    assert!(ProjectionRegistry::configured(|_| false).summary_keys().is_empty());
}

#[test]
fn inbox_transitions_replay_the_recorded_original_folds() {
    let data = recorded();
    let unit = inbox::unit();
    let transitions = data["transitions"].as_array().unwrap();
    assert_eq!(transitions.len(), 20);
    for case in transitions {
        let name = case["name"].as_str().unwrap();
        let mut native: Box<dyn std::any::Any + Send + Sync> = Box::new(state(&case["from"]));
        let outcome = unit.apply(&mut native, &case["event"]);
        if case["ok"] == true {
            let changed = outcome.unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(encode(native.downcast_ref().unwrap()), case["to"], "{name}");
            // The original republishes only when the raw view changes by `Object.is`.
            assert_eq!(changed, case["sameView"] == false, "{name}: view change");
            let view: Value = serde_json::from_str(unit.view(&native).unwrap().get()).unwrap();
            assert_eq!(view, case["to"]["queues"], "{name}: view");
        } else {
            let error = outcome.expect_err(name);
            assert!(error.starts_with(case["error"].as_str().unwrap()), "{name}: {error}");
            // A rejected fold leaves the state as it was (`try_apply`); the
            // registry stops folding the unit (see `projection_fold`).
            assert_eq!(encode(native.downcast_ref().unwrap()), case["from"], "{name}: state kept");
        }
    }
}

#[test]
fn inbox_settlement_replays_drive_the_registry_like_the_original() {
    let data = recorded();
    let unit = inbox::unit();
    let registry = ProjectionRegistry::configured(|owner| owner == "@deepseek-ai/dsh-agent-loop");
    let header = super::tests::header("inbox-claim", Some("/w"), 1);
    for case in data["replays"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let events: Vec<_> = case["events"].as_array().unwrap().iter().map(|e| to_raw_value(e).unwrap()).collect();

        // Full fold: the whole state, claims included.
        let mut native = unit.init(&Value::Null, 0);
        for event in case["events"].as_array().unwrap() {
            unit.apply(&mut native, event).unwrap();
        }
        assert_eq!(encode(native.downcast_ref().unwrap()), case["state"], "{name}");

        // Registry replay publishes the queues view.
        let baseline = registry.replay(&header, events.iter().map(|e| e.as_ref())).unwrap();
        let view: Value = serde_json::from_str(baseline.values["inbox"].get()).unwrap();
        assert_eq!(view, case["state"]["queues"], "{name}");

        // Event by event: the inbox key changes exactly on splices.
        let (mut cursor, _) = registry.cursor(&header, std::iter::empty()).unwrap();
        for (event, raw) in case["events"].as_array().unwrap().iter().zip(&events) {
            let changes = registry.advance(&mut cursor, raw).unwrap();
            let inbox = changes.iter().find(|(key, _)| *key == "inbox");
            assert_eq!(inbox.is_some(), event["type"] == "agent/inbox/spliced", "{name}: {}", event["type"]);
        }
    }
}

#[test]
fn inbox_checkpoints_read_the_queues_of_the_current_version_only() {
    let unit = inbox::unit();
    let queues = json!({"next-turn": [{"id": "m", "role": "user"}], "next-step": []});
    // stateVersion 3 rows hold `{queues, claim}`; the reader serves the queues view.
    let row = to_raw_value(&json!({"queues": queues, "claim": {"pending": [], "interrupted": []}})).unwrap();
    assert_eq!(serde_json::from_str::<Value>(unit.read(&row).unwrap().get()).unwrap(), queues);
    // Version 1 rows were the bare queues; their shape is refused, and the
    // checkpoint reader skips any row whose `ver` is not 3 before reading.
    assert!(unit.read(&to_raw_value(&queues).unwrap()).is_none());
    assert_eq!(unit.version(), 3);
}

/// Counts every event; registered after the inbox unit.
struct Counter;
impl crate::plugin_host::registries::projections::ProjectionDefinition for Counter {
    type State = u64;
    fn key(&self) -> &'static str {
        "counter"
    }
    fn state_version(&self) -> u32 {
        1
    }
    fn init(&self, _header: &Value, _inherited_event_count: u64) -> u64 {
        0
    }
    fn apply(&self, state: &mut u64, _event: &Value) {
        *state += 1;
    }
}

/// Integrator (sesshost1 follow-up): a fold failure stops that event at the
/// failing unit, as the original's throw does. Units before it publish this
/// event's changes and keep folding later events (the sidebar title still
/// updates); the failing unit and every unit after it stay at their last good
/// state, because the original's catch-up re-throws on every later event.
#[test]
fn a_fold_failure_freezes_the_failing_unit_and_later_ones_only() {
    use crate::projection_cache::native::NativeUnit;
    let counter = NativeUnit {
        definition: Counter,
        owner: "test",
        summary: false,
        view: |count: &u64| json!(count),
        view_changed: |before, after, _| before != after,
        cached_view: |_| None,
        reads: |_| true,
    };
    let registry = ProjectionRegistry::configured(|_| true).with_native(std::sync::Arc::new(counter));
    let header = super::tests::header("fold-failure", Some("/w"), 1);
    let (mut cursor, _) = registry.cursor(&header, std::iter::empty()).unwrap();
    let message = json!({"content": [{"type": "text", "text": "queued"}], "source": {"kind": "user"}, "role": "user", "id": "msg-queued", "time": 1});
    let splice = |seq: u64| {
        to_raw_value(&json!({"type": "agent/inbox/spliced", "seq": seq, "time": 1, "data": {"target": "next-turn", "start": 0, "inserted": [message]}}))
            .unwrap()
    };
    let title = |seq: u64, text: &str| {
        to_raw_value(&json!({"type": "session/title", "seq": seq, "time": 1, "data": {"title": text, "messageSeqs": [], "source": {"kind": "user"}}}))
            .unwrap()
    };
    let keys = |changes: &[(&'static str, Box<serde_json::value::RawValue>)]| {
        changes.iter().map(|(key, value)| format!("{key}={}", value.get())).collect::<Vec<_>>()
    };
    let mut advance = |raw: &serde_json::value::RawValue| {
        let changes = registry.advance(&mut cursor, raw).unwrap();
        (keys(&changes), cursor.take_failure())
    };
    let (changes, failure) = advance(&splice(0));
    assert!(failure.is_none());
    assert!(changes.iter().any(|c| c.starts_with("inbox=")) && changes.contains(&"counter=1".to_owned()), "{changes:?}");
    // The same message spliced again: the inbox fold throws.
    let (changes, failure) = advance(&splice(1));
    assert!(failure.unwrap().starts_with("inbox at seq 1: "));
    assert!(changes.is_empty(), "{changes:?}");
    // Later events: the title (before the inbox) still publishes; the inbox and
    // the counter after it stay frozen, and the failure is reported once.
    let (changes, failure) = advance(&title(2, "Renamed"));
    assert_eq!(failure, None);
    assert!(changes.iter().any(|c| c.starts_with("title=")), "{changes:?}");
    assert!(!changes.iter().any(|c| c.starts_with("inbox=") || c.starts_with("counter=")), "{changes:?}");
    assert_eq!(cursor.seq(), 2);
}
