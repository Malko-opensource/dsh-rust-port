//! Ports of the session-controller host specs, asserted against values
//! recorded from the pinned original (`recorder/record-history.mjs` →
//! `testdata/history.json`).
use super::{error::HostError, request::PageRequest, SessionHost};
use crate::{
    session_files::{Header, SessionReader, Summary},
    session_history::Snapshot,
    wire::WireText,
};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const RECORDED: &str = include_str!("testdata/history.json");

fn call(host: &SessionHost, endpoint: &str, request: &str) -> Result<String, String> {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(host.call(endpoint, request))
}

fn recorded() -> Value {
    serde_json::from_str(RECORDED).unwrap()
}

fn text(s: &str) -> WireText {
    WireText::from(s)
}

/// A cold store over recorded logs.
#[derive(Default)]
pub(super) struct Store {
    pub sessions: Mutex<Vec<(Header, Vec<Value>)>>,
    pub reads: Mutex<usize>,
}

pub(super) fn header(id: &str, cwd: Option<&str>, created_at: u64) -> Header {
    Header {
        version: 4,
        stored_version: 4,
        id: text(id),
        created_at,
        cwd: cwd.map(text),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: None,
    }
}

impl Store {
    pub fn with(self, header: Header, events: Vec<Value>) -> Self {
        self.sessions.lock().unwrap().push((header, events));
        self
    }
}

pub(super) fn snapshot_of(events: &[Value], seeded: bool) -> Result<Snapshot, String> {
    let mut bytes = Vec::new();
    for event in events {
        bytes.extend_from_slice(event.to_string().as_bytes());
        bytes.push(b'\n');
    }
    crate::session_history::restore(&bytes, 0, None, seeded)
}

impl SessionReader for Store {
    fn workspace_file_session(&self, id: &WireText, _: bool) -> Result<Option<(Header, Option<WireText>)>, String> {
        Ok(self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .find(|(header, _)| &header.id == id)
            .map(|(header, _)| (header.clone(), None)))
    }
    fn headers(&self) -> Result<Vec<Header>, String> {
        Ok(self.sessions.lock().unwrap().iter().map(|(h, _)| h.clone()).collect())
    }
    fn read_history(&self, header: &Header) -> Result<Snapshot, String> {
        *self.reads.lock().unwrap() += 1;
        let sessions = self.sessions.lock().unwrap();
        let (_, events) = sessions.iter().find(|(h, _)| h.id == header.id).ok_or("missing")?;
        snapshot_of(events, header.seeded)
    }
    fn summarize(&self, headers: Vec<Header>) -> Vec<Summary> {
        headers
            .into_iter()
            .filter_map(|header| {
                Some(Summary {
                    session_id: header.id,
                    updated_at: header.created_at as f64,
                    agent_available: false,
                    running: false,
                    format_status: "current",
                    blank: false,
                    cwd: header.cwd?,
                    parent_session_id: header.parent,
                    origin: header.origin,
                    projections: None,
                })
            })
            .collect()
    }
}

fn recorded_host() -> (SessionHost, Value) {
    let data = recorded();
    // Pages and the follow opening were recorded at seq 11; the last two events are the follow increments.
    let events = data["events"].as_array().unwrap()[..12].to_vec();
    let target = header("history-target", Some("/history-test"), data["header"]["createdAt"].as_u64().unwrap());
    let store = Store::default().with(target, events).with(header("no-cwd", None, 1), Vec::new());
    let mut host = SessionHost::new(Arc::new(store));
    // The original served this Session live (its third turn is still open),
    // so its recorded cuts carry no cold-read closers.
    host.cold_closers = false;
    (host, data)
}

fn page_value(host: &SessionHost, request: &Value, negative_zero: bool) -> Value {
    let mut request: PageRequest = serde_json::from_value(request.clone()).unwrap();
    if negative_zero {
        request.through_seq = Some(-0.0);
    }
    match host.page(&request) {
        Ok(page) => json!({"ok": true, "value": serde_json::from_str::<Value>(&page).unwrap()}),
        Err(HostError { code, message, details }) => {
            let details: serde_json::Map<String, Value> = details
                .into_iter()
                .map(|(key, value)| (key.to_owned(), serde_json::to_value(value).unwrap()))
                .collect();
            json!({"ok": false, "error": {"code": code, "message": String::from_utf16(&message.0).unwrap(), "details": details}})
        }
    }
}

#[test]
fn pages_match_the_recorded_original_windows_cuts_and_failures() {
    let (host, data) = recorded_host();
    let pages = data["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 31);
    for (index, case) in pages.iter().enumerate() {
        // JSON cannot carry the recorded -0 throughSeq request; it is the only `throughSeq: 0` case.
        let negative_zero = case["request"]["throughSeq"] == json!(0);
        assert_eq!(page_value(&host, &case["request"], negative_zero), case["result"], "page case {index}: {}", case["request"]);
    }
}

#[test]
fn the_unary_dispatcher_wraps_page_results_and_reports_failures_as_ipc_json() {
    let (host, data) = recorded_host();
    let request = data["pages"][2]["request"].to_string();
    let packet: Value = serde_json::from_str(&call(&host, "session/page", &request).unwrap()).unwrap();
    assert_eq!(packet, json!({"ok": true, "value": data["pages"][2]["result"]["value"]}));
    let events: Value = serde_json::from_str(&call(&host, "session/events", &request).unwrap()).unwrap();
    assert_eq!(events, packet);
    let failure: Value = serde_json::from_str(&call(&host, "session/page", r#"{"address":{"kind":"session","sessionId":"missing"}}"#).unwrap_err()).unwrap();
    assert_eq!(failure, data["pages"][27]["result"]["error"]);
    let invalid: Value = serde_json::from_str(&call(&host, "session/page", r#"{"address":{"kind":"session"}}"#).unwrap_err()).unwrap();
    assert_eq!(invalid["code"], "gateway/input-invalid");
    assert_eq!(invalid["details"], json!({"endpoint": "session/page", "field": "request"}));
    let unexpected: Value = serde_json::from_str(&call(&host, "session/page", r#"{"address":{"kind":"session","sessionId":"x","childSessionId":"y"}}"#).unwrap_err()).unwrap();
    assert_eq!(unexpected["code"], "gateway/input-invalid");
    let unknown: Value = serde_json::from_str(&call(&host, "session/nope", "{}").unwrap_err()).unwrap();
    assert_eq!(unknown["code"], "gateway/invocation-unavailable");
}

#[test]
fn session_ids_keep_unpaired_utf16_in_not_found_failures() {
    let (host, _) = recorded_host();
    let failure = call(&host, "session/page", r#"{"address":{"kind":"session","sessionId":"\ud800x"}}"#).unwrap_err();
    assert_eq!(
        failure,
        r#"{"code":"session/not-found","message":"session \"\ud800x\" not found","details":{"sessionId":"\ud800x"}}"#
    );
}

#[test]
fn cold_follow_opens_with_the_recorded_snapshot_and_requests_activation() {
    let (mut host, data) = recorded_host();
    let activated = Arc::new(Mutex::new(Vec::new()));
    let sink = activated.clone();
    host.activator = Some(Arc::new(move |header: &crate::session_files::Header| sink.lock().unwrap().push(header.id.clone())));
    // Projections need the registry; without one the opening fails like the original's unprojected read.
    let request = serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "history-target"}, "maxMessages": 2, "activate": true})).unwrap();
    let missing = host.follow(&request).err().unwrap();
    assert_eq!(missing.code, "session/projections-unavailable");
    assert_eq!(missing.message_string(), "Session projections are unavailable");
    host.projections = Some(crate::projection_cache::ProjectionRegistry::configured(|_| true));
    let mut follower = host.follow(&request).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let mut opening: Value = serde_json::from_str(&rt.block_on(follower.next_frame()).unwrap().unwrap()).unwrap();
    let projections = opening.as_object_mut().unwrap().remove("projections").unwrap();
    assert_eq!(projections["asOfSeq"], 11);
    let mut expected = data["follow"]["opening"].clone();
    // A persisted header always records its delegation depth; the recorded in-memory one omits a zero.
    expected["header"]["delegationDepth"] = json!(0);
    assert_eq!(opening, expected);
    // A cold (prepared) observation is promoted; the original's live fixture is not.
    assert_eq!(data["follow"]["promoted"], json!([]));
    assert_eq!(*activated.lock().unwrap(), vec![text("history-target")]);
    let failure = host
        .follow(&serde_json::from_value(json!({"address": data["pages"][28]["request"]["address"]})).unwrap())
        .err()
        .unwrap();
    assert_eq!(failure.code, data["follow"]["missing"]["error"]["code"].as_str().unwrap());
}

#[test]
fn follow_requests_reject_a_false_assistant_stream_flag_and_unknown_fields() {
    let parse = |value: Value| serde_json::from_value::<super::request::FollowRequest>(value);
    assert!(parse(json!({"address": {"kind": "session", "sessionId": "a"}, "assistantStream": true})).is_ok());
    assert!(parse(json!({"address": {"kind": "session", "sessionId": "a"}, "assistantStream": false})).is_err());
    assert!(parse(json!({"address": {"kind": "session", "sessionId": "a"}, "cursor": 3})).is_err());
}

#[test]
fn list_orders_cold_rows_by_activity_and_skips_rows_without_cwd() {
    let store = Store::default()
        .with(header("old", Some("/w"), 10), Vec::new())
        .with(header("no-cwd", None, 99), Vec::new())
        .with(header("new", Some("/w"), 20), Vec::new());
    let host = SessionHost::new(Arc::new(store));
    let list: Value = serde_json::from_str(&call(&host, "session/list", "{}").unwrap()).unwrap();
    assert_eq!(
        list,
        json!({"ok": true, "value": {"items": [
            {"sessionId": "new", "updatedAt": 20.0, "agentAvailable": false, "formatStatus": "current", "running": false, "blank": false, "cwd": "/w"},
            {"sessionId": "old", "updatedAt": 10.0, "agentAvailable": false, "formatStatus": "current", "running": false, "blank": false, "cwd": "/w"},
        ]}})
    );
}

fn origin_host() -> (SessionHost, Value) {
    let data: Value = serde_json::from_str(include_str!("testdata/origin.json")).unwrap();
    let mut store = Store::default();
    for recorded in data["headers"].as_array().unwrap() {
        let id = recorded["id"].as_str().unwrap();
        let mut target = header(id, recorded["cwd"].as_str(), recorded["createdAt"].as_u64().unwrap());
        target.origin = recorded["origin"].as_str().map(str::to_owned);
        target.parent = recorded["parentSession"].as_str().map(text);
        target.seeded = recorded["isSeeded"] == json!(true);
        store = store.with(target, data["events"][id].as_array().unwrap().clone());
    }
    let mut host = SessionHost::new(Arc::new(store));
    // The deployed Host mounts dsh-subagent, so the identity unit is registered.
    host.projections = Some(super::with_subagent_unit(crate::projection_cache::ProjectionRegistry::configured(|_| true)));
    (host, data)
}

/// Side and subagent children (`testdata/origin.json`, `recorder/record-origin.mjs`, recorded
/// with the subagent identity unit registered as the deployed Host has it):
/// an ordinary address opens a side Session; a subagent child needs its parent address.
#[test]
fn origin_sessions_open_as_the_original_admits_them() {
    let (host, data) = origin_host();
    let pages = data["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 10);
    for (index, case) in pages.iter().enumerate() {
        assert_eq!(page_value(&host, &case["request"], false), case["result"], "origin case {index}: {}", case["request"]);
    }
}

/// Codex sesshost1 blocker 7: a Host without the identity unit reports a
/// valid descriptor as `unsupported` (recorded with dsh-subagent unmounted);
/// an inherited descriptor (seq below the fork cut) is `unsupported` too
/// (origin case 9).
#[test]
fn subagent_addresses_without_the_identity_unit_are_unsupported() {
    let (mut host, data) = origin_host();
    host.projections = Some(crate::projection_cache::ProjectionRegistry::configured(|_| true));
    let cases = data["withoutUnit"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(page_value(&host, &case["request"], false), case["result"], "without-unit case {index}");
    }
}

/// A stand-in `subagent` unit whose view disagrees with the log's descriptor,
/// so the test shows which source the address check reads.
struct StandIn(Option<&'static str>);
impl crate::plugin_host::registries::projections::ProjectionDefinition for StandIn {
    type State = Option<Value>;
    fn key(&self) -> &'static str {
        "subagent"
    }
    fn state_version(&self) -> u32 {
        2
    }
    fn init(&self, _: &Value, _: u64) -> Option<Value> {
        None
    }
    fn apply(&self, state: &mut Option<Value>, event: &Value) {
        if event["type"] == "subagent/descriptor" {
            *state = self.0.map(|mode| json!({"mode": mode, "seq": event["seq"]}));
        }
    }
}

fn with_stand_in(host: &mut SessionHost, mode: Option<&'static str>) {
    use crate::projection_cache::{native::NativeUnit, ProjectionRegistry};
    let unit = NativeUnit {
        definition: StandIn(mode),
        owner: "@deepseek-ai/dsh-subagent",
        summary: false,
        view: |state: &Option<Value>| state.clone().unwrap_or(Value::Null),
        view_changed: |before, after, _| before != after,
        failure: |_| None,
        cached_view: |value| Some(value.clone()),
        reads: |name| name == "subagent/descriptor",
    };
    host.projections = Some(ProjectionRegistry::configured(|_| false).with_native(Arc::new(unit)));
}

/// With a registered `subagent` unit the address check reads its view
/// (`projections.values.subagent`) instead of folding the log itself.
#[test]
fn subagent_addresses_read_the_registered_identity_projection() {
    let (mut host, _) = origin_host();
    let address = |mode: &str| json!({"address": {"kind": "subagent", "parentSessionId": "origin-parent", "childSessionId": "origin-described", "mode": mode}});
    let code = |host: &SessionHost, mode: &str| {
        let result = page_value(host, &address(mode), false);
        if result["ok"] == true { "ok".to_owned() } else { result["error"]["code"].as_str().unwrap().to_owned() }
    };
    // The log says one-shot; the local fold agrees.
    assert_eq!((code(&host, "one-shot"), code(&host, "continuable")), ("ok".into(), "subagent/unauthorized".into()));
    // The registered unit says continuable, and wins.
    with_stand_in(&mut host, Some("continuable"));
    assert_eq!((code(&host, "continuable"), code(&host, "one-shot")), ("ok".into(), "subagent/unauthorized".into()));
    // A `null` view is the corrupt sentinel.
    with_stand_in(&mut host, None);
    let corrupt = page_value(&host, &address("unknown"), false);
    assert_eq!(corrupt["error"]["details"]["reason"], "corrupt");
}
