//! Codex a6: every public entry point that takes external JSON, fed 100,000 levels of nesting on
//! a thread with a 256 KiB stack. Each must give the original's outcome (Node 26.13.1, recorded
//! for the checkpoint cases) without recursing: a recursive clone, drop, comparison or walk
//! overflows this stack long before 100,000 levels.

use std::path::Path;

use serde_json::json;

use super::base64_url::base64_url;
use super::bundle_titles::bundle_titles_of;
use super::fork_registry::{ForkRecord, ForkRegistry};
use super::owner_credential_file::{decode_owner_credential, parse_owner_credential};
use super::owner_persistence::{parse_owner_state, write_owner_state};
use super::shared_tools::shared_tool_profile;
use super::wire_json::{json, read_json_body};
use crate::experimental::liveshare_protocol::js_json::{self, JsJson};
use crate::experimental::liveshare_protocol::tunnel_protocol::{
    parse_gateway_frame, parse_relay_frame, parse_tunnel_worker_command, send_frame,
    unsupported_frame_refusal, FrameSocket, SOCKET_OPEN,
};
use crate::experimental::timeline::checkpoint::Checkpoint;
use crate::experimental::timeline::config::{parse_config, Config};
use crate::experimental::timeline::error::TimelineError;
use crate::experimental::timeline::projection::{init, SessionHeader};
use crate::experimental::timeline::storage::{
    SessionEntry, SessionHost, TimelineSession, STACK_OVERFLOW,
};
use crate::experimental::timeline::tools::{execute_tasks, execute_tree};

const LEVELS: usize = 100_000;
const STACK: usize = 256 * 1024;

/// `[[[...1...]]]`, `levels` deep, as JSON text.
fn nest(levels: usize) -> String {
    format!("{}1{}", "[".repeat(levels), "]".repeat(levels))
}

/// `{"0":{"0":...1...}}`, `levels` deep: objects with an element key, which send V8's
/// `JSON.stringify` down its recursive path.
fn nest_elements(levels: usize) -> String {
    format!("{}1{}", r#"{"0":"#.repeat(levels), "}".repeat(levels))
}

/// Deep values around which V8's compact `JSON.stringify` (Node 26.13.1) leaves its iterative
/// fast path and overflows (Codex a8's two counterexamples first, then a9's `get`), and their near
/// misses, which it writes. `d` is the deep JSON text.
fn compact_bailouts(d: &str) -> (Vec<String>, Vec<String>) {
    let members = |count: usize| {
        (0..count)
            .map(|i| format!(r#""k{i}":0,"#))
            .collect::<String>()
    };
    let api = |method: &str| {
        format!(r#"{{"paths":{{"/pets":{{"{method}":{{"responses":{{"default":{d}}}}}}}}}}}"#)
    };
    let overflow = vec![
        format!(r#"{{"toJSON":null,"x":{d}}}"#),
        format!(r#"{{"get":null,"x":{d}}}"#),
        api("get"),
        format!(r#"{{{}"x":{d}}}"#, members(2_000)),
        format!(r#"{{{}"x":{d}}}"#, members(127)),
        format!(r#"{{"\u0100":{d}}}"#),
        nest_elements(LEVELS),
    ];
    let written = vec![
        d.to_owned(),
        format!(r#"{{"ToJSON":null,"x":{d}}}"#),
        format!(r#"{{"Get":null,"x":{d}}}"#),
        api("post"),
        format!(r#"{{{}"x":{d}}}"#, members(126)),
        format!(r#"{{"\u0100":{{"a":{d}}}}}"#),
        format!(r#"{{"b":"\u0100","\u0100":{d}}}"#),
    ];
    (overflow, written)
}

/// Run `work` on a fresh thread with a 256 KiB stack.
fn on_small_stack(name: &str, work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .name(name.into())
        .stack_size(STACK)
        .spawn(work)
        .expect("thread")
        .join()
        .unwrap_or_else(|_| panic!("{name} failed"));
}

#[derive(Default)]
struct Host {
    persisted: Vec<SessionEntry>,
}

impl SessionHost for Host {
    /// As the SQLite writer: `JSON.stringify(event.data)` per entry (row.ts:59), which throws
    /// before the rows are written.
    fn flush(&mut self, pending: &[SessionEntry]) -> Result<bool, String> {
        if pending
            .iter()
            .any(|entry| js_json::stringify_overflows(&entry.data, false))
        {
            return Err(format!("RangeError: {STACK_OVERFLOW}"));
        }
        self.persisted.extend(pending.iter().cloned());
        Ok(true)
    }
    fn now(&self) -> f64 {
        1_000.0
    }
    fn continuation_failed(&mut self, _cause: &str) {}
    fn run_maintenance(
        &mut self,
        work: &mut dyn FnMut(&mut dyn SessionHost) -> Result<(), TimelineError>,
    ) -> Result<(), TimelineError> {
        work(self)
    }
    fn followup(&mut self, _id: &str, _text: &str) -> Result<Vec<SessionEntry>, String> {
        Ok(Vec::new())
    }
    fn next_turn(&self) -> Vec<String> {
        Vec::new()
    }
}

fn header() -> SessionHeader {
    SessionHeader {
        id: "s1".into(),
        created_at: 0.0,
        is_seeded: false,
    }
}

fn entry(seq: f64, kind: &str, data: JsJson) -> SessionEntry {
    SessionEntry {
        seq,
        time: 10.0,
        kind: kind.into(),
        data,
        ignorable: true,
    }
}

fn deep() -> JsJson {
    js_json::parse(&nest(LEVELS)).expect("JSON.parse has no nesting limit")
}

fn write(dir: &Path, name: &str, text: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn deep_external_json_takes_the_original_path_on_a_small_stack() {
    // `JSON.parse` is iterative in V8: any depth reads.
    on_small_stack("parse", || {
        assert!(js_json::parse(&nest(LEVELS)).is_some());
        assert!(js_json::parse_plain(&nest(LEVELS)).is_some());
        assert!(js_json::parse(&format!("{}x", nest(LEVELS))).is_none());
    });

    // `append`: the original's recursive `JSON.stringify` overflows; nothing is saved.
    on_small_stack("append", || {
        let mut s = TimelineSession::new("s1", init(&header(), 0.0));
        let mut host = Host::default();
        let error = s
            .append(&mut host, "plugin:timeline/request", |_| {
                let mut record = json!({"version": 1, "sessionId": "s1", "id": "r",
                    "contextSeq": 0, "prefixLength": 0, "request": {}});
                record["request"]["messages"] = deep().into_held();
                Ok(Some(record))
            })
            .unwrap_err();
        assert_eq!(error.message, STACK_OVERFLOW);
        // A rejected record of another session is dropped before any check.
        let error = s
            .append(&mut host, "plugin:timeline/request", |_| {
                // Assigned, not `json!`-serialized: `json!` would copy it recursively.
                let mut record = json!({"sessionId": "s2"});
                record["deep"] = deep().into_held();
                Ok(Some(record))
            })
            .unwrap_err();
        assert_eq!(error.message, "Timeline update belongs to another session");
        assert!(host.persisted.is_empty() && s.log.is_empty());
    });

    // Codex a8: each compact fast-path bailout fails where Node fails, before anything is sent,
    // answered, appended or written; the near misses go through.
    on_small_stack("compact bailouts", || {
        struct Socket(Vec<String>);
        impl FrameSocket for Socket {
            fn ready_state(&self) -> u16 {
                SOCKET_OPEN
            }
            fn send(&mut self, data: String) {
                self.0.push(data);
            }
        }
        let overflow_error = format!("RangeError: {STACK_OVERFLOW}");
        let response =
            |body: &str| format!(r#"{{"type":"share-rpc-res","id":7,"status":200,"body":{body}}}"#);
        let (overflow, written) = compact_bailouts(&nest(LEVELS));
        for (text, overflows) in overflow
            .iter()
            .map(|t| (t, true))
            .chain(written.iter().map(|t| (t, false)))
        {
            let shape = &text[..text.len().min(24)];
            // Tunnel frame (tunnel-protocol.ts:285).
            let mut socket = Socket(Vec::new());
            let frame = parse_gateway_frame(&response(text)).unwrap();
            let sent = send_frame(&mut socket, &frame);
            assert_eq!(sent.is_err(), overflows, "{shape}");
            assert_eq!(socket.0.len(), usize::from(!overflows), "{shape}");
            if let Err(error) = sent {
                assert_eq!(error, overflow_error);
            }
            // HTTP response (wire-json.ts:13), before the status check.
            let body = read_json_body(Some(text.as_bytes())).unwrap();
            let answered = json(&body, 99);
            if overflows {
                assert_eq!(answered.unwrap_err(), overflow_error, "{shape}");
            } else {
                assert!(answered.is_err_and(|e| e != overflow_error), "{shape}");
                assert!(json(&body, 200).is_ok(), "{shape}");
            }
            // Timeline append: the stringify comes before the schema.
            let mut s = TimelineSession::new("s1", init(&header(), 0.0));
            let mut host = Host::default();
            let appended = s.append(&mut host, "plugin:timeline/request", |_| {
                let mut record = json!({"version": 1, "sessionId": "s1", "id": "r",
                    "contextSeq": 0, "prefixLength": 0, "request": {}});
                record["x"] = body.clone().into_held();
                Ok(Some(record))
            });
            if overflows {
                assert_eq!(appended.unwrap_err().message, STACK_OVERFLOW, "{shape}");
                assert!(host.persisted.is_empty() && s.log.is_empty(), "{shape}");
            } else {
                // `requestRecordSchema` strips the unknown `x`: the record is saved.
                appended.unwrap();
                assert_eq!(host.persisted.len(), 1, "{shape}");
                assert_eq!(s.log.len(), 1, "{shape}");
            }
            // The host's writer (row.ts:59).
            let mut s = TimelineSession::new("s1", init(&header(), 0.0));
            let mut host = Host::default();
            s.record_events(vec![entry(1.0, "plugin:other/record", body)]);
            assert_eq!(s.flush_raw(&mut host, "x").is_err(), overflows, "{shape}");
            assert_eq!(host.persisted.len(), usize::from(!overflows), "{shape}");
        }
    });

    // `record_events`, flush and `reopen`. A valid tree record (as Timeline writes it) with a deep
    // extra member folds as without it: the record schema strips unknown keys unvisited; an
    // inherited record's deep `sessionId` is replaced; an unrelated plugin's record is ignored.
    // The host writer stringifies each entry (row.ts:59, compact): V8's fast path takes deep
    // arrays, and an element-keyed nest overflows before anything is written.
    on_small_stack("replay", || {
        let config = Config::defaults("en");
        let mut host = Host::default();
        let mut source = TimelineSession::new("s1", init(&header(), 0.0));
        let start = JsJson::from_plain(json!({"action": "start", "title": "T"}));
        execute_tree(&mut source, &mut host, &config, &start, "c1", 1.0).unwrap();
        let record = source
            .log
            .iter()
            .find(|e| e.kind == "plugin:timeline/tree")
            .unwrap()
            .data
            .clone();
        let tree_id = source.state.view.trees[0].id.clone();
        let with = |key: &str| {
            let mut record = record.clone();
            record.held_mut()[key] = deep().into_held();
            record
        };
        let trees = |s: &TimelineSession| -> Vec<String> {
            s.state.view.trees.iter().map(|t| t.id.clone()).collect()
        };

        let mut live = TimelineSession::new("s1", init(&header(), 0.0));
        live.record_events(vec![
            entry(1.0, "plugin:timeline/tree", with("x")),
            entry(2.0, "plugin:other/record", deep()),
        ]);
        assert_eq!(trees(&live), [tree_id.clone()]);
        let mut host = Host::default();
        live.flush_raw(&mut host, "x").unwrap();
        assert_eq!(host.persisted.len(), 2);
        assert_eq!(trees(&live.reopen(init(&header(), 0.0))), [tree_id.clone()]);
        live.record_events(vec![entry(
            3.0,
            "plugin:other/record",
            js_json::parse(&nest_elements(LEVELS)).unwrap(),
        )]);
        let refused = live.flush_raw(&mut host, "x").unwrap_err();
        assert!(
            refused.message.contains(STACK_OVERFLOW),
            "{}",
            refused.message
        );
        assert_eq!(host.persisted.len(), 2);

        let mut inherited = TimelineSession::new("s1", init(&header(), 2.0));
        inherited.record_events(vec![entry(1.0, "plugin:timeline/tree", with("sessionId"))]);
        assert_eq!(trees(&inherited), [tree_id]);
    });

    // Tool arguments: the renamed copy is held; the strict patch schema refuses a deep member,
    // and `weight` replaces a deep `timeShare` (`{ ...rest, timeShare: weight }`).
    on_small_stack("tool arguments", || {
        let mut host = Host::default();
        let mut s = TimelineSession::new("s1", init(&header(), 0.0));
        let config = Config::defaults("en");
        let start = JsJson::from_plain(json!({"action": "start", "title": "T"}));
        execute_tree(&mut s, &mut host, &config, &start, "c1", 1.0).unwrap();
        let mut args = json!({"tasks": [{"id": "a", "title": "A"}]});
        args["tasks"][0]["x"] = deep().into_held();
        let error = execute_tasks(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_held(args),
            "c2",
            2.0,
        )
        .unwrap_err();
        assert!(
            error.message.contains("Unrecognized key"),
            "{}",
            error.message
        );
        let mut args = json!({"tasks": [{"id": "a", "title": "A", "weight": 1}]});
        args["tasks"][0]["timeShare"] = deep().into_held();
        execute_tasks(
            &mut s,
            &mut host,
            &config,
            &JsJson::from_held(args),
            "c3",
            3.0,
        )
        .unwrap();
    });

    // Checkpoints (recorded, Node 26.13.1): deep metadata overflows the recursive `z.json()`;
    // another type is refused at once; `__proto__` members are left out unvisited (Node gives
    // exactly `{"b":{"c":1}}`); an unknown key is reported without descending.
    on_small_stack("checkpoint", || {
        let head = r#"{"format":"dsh-timeline-tree","version":1,"title":"T","tasks":[{"id":"a","title":"A"}]"#;
        let d = nest(LEVELS);
        let deep_metadata = format!(r#"{head},"metadata":{{"m":{d}}}}}"#);
        assert_eq!(
            Checkpoint::from_string(&deep_metadata).unwrap_err(),
            STACK_OVERFLOW
        );
        let parsed = js_json::parse(&deep_metadata).unwrap();
        assert_eq!(Checkpoint::from_json(&parsed).unwrap_err(), STACK_OVERFLOW);
        assert_eq!(
            Checkpoint::from_string(&format!(r#"{head},"metadata":{d}}}"#)).unwrap_err(),
            "Invalid Timeline checkpoint (metadata): Invalid input: expected record, received array"
        );
        let proto =
            format!(r#"{head},"metadata":{{"__proto__":{d},"b":{{"__proto__":{d},"c":1}}}}}}"#);
        let read = Checkpoint::from_string(&proto).unwrap();
        assert_eq!(
            js_json::stringify(read.metadata.as_ref().unwrap()),
            r#"{"b":{"c":1}}"#
        );
        assert!(read.to_text().is_ok());
        assert_eq!(
            Checkpoint::from_string(&format!(r#"{head},"x":{d}}}"#)).unwrap_err(),
            r#"Invalid Timeline checkpoint: Unrecognized key: "x""#
        );
    });

    // Owner state, fork registry and credential files keep unknown members as `JSON.parse`
    // made them. Writing them back fails where `JSON.stringify(_, null, 2)` overflows, before
    // any file or directory changes.
    on_small_stack("owner files", || {
        let d = nest(LEVELS);
        let state = format!(
            r#"{{"shares":[{{"shareId":"share-one","sessionId":"s","sessionTitle":"t","accessMode":"selected","relay":"https://relay.example/","gatewayToken":"g","allowedSubjectIds":[],"createdAt":"now","access":{{"mode":"selected","selected":[],"deploymentAllowedSubjectIds":[],"shareAllowedSubjectIds":[],"broadenedByDeploymentSubjects":false,"identityKeyAcl":true,"x":{d}}},"viewerPlugins":[{{"plugin":"p","mode":"all","x":{d}}}]}}]}}"#
        );
        let loaded = parse_owner_state(&state, Path::new("owner.json")).unwrap();
        let share = &loaded.shares["share-one"];
        assert_eq!(js_json::depth(&share.access.as_ref().unwrap()["x"]), LEVELS);
        assert_eq!(
            js_json::depth(&share.viewer_plugins.as_ref().unwrap()[0]["x"]),
            LEVELS
        );
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("new").join("owner.json");
        let refused = write_owner_state(&target, None, "i", [share], []).unwrap_err();
        assert!(refused.to_string().contains(STACK_OVERFLOW), "{refused}");
        assert!(!dir.path().join("new").exists());

        let registry_text = format!(
            r#"{{"version":1,"forks":[{{"childSessionId":"child","shareId":"share","sourceSessionId":"s","boundary":1,"creator":{{"providerId":"p","tenantId":"t","subjectId":"u"}},"createdAt":"now","x":{d}}}],"operations":[{{"key":"k","childSessionId":"child","boundary":1,"ready":true,"status":200,"body":{d}}}]}}"#
        );
        let forks = write(dir.path(), "forks.json", &registry_text);
        let mut registry = ForkRegistry::new(&forks);
        assert_eq!(
            js_json::depth(&registry.find("child").unwrap().value()["x"]),
            LEVELS
        );
        assert_eq!(
            js_json::depth(registry.operation_of("k").unwrap().body.as_ref().unwrap()),
            LEVELS
        );
        let creator = registry.find("child").unwrap().creator();
        let refused = registry
            .record(ForkRecord::new("other", "share", "s", 1.0, &creator, "now"))
            .unwrap_err();
        assert!(refused.contains(STACK_OVERFLOW), "{refused}");
        assert_eq!(std::fs::read_to_string(&forks).unwrap(), registry_text);

        let credential = format!(r#"{{"relay":"https://relay.example","credential":"c","x":{d}}}"#);
        assert_eq!(parse_owner_credential(&credential).unwrap().credential, "c");
        let token = format!(
            "{}.signature",
            base64_url(format!(r#"{{"subjectId":"u","x":{d}}}"#).as_bytes())
        );
        let facts = decode_owner_credential(&token).unwrap().unwrap();
        assert_eq!(facts.subject_id.as_deref(), Some("u"));
    });

    // Frames and bodies: kept whole, as `JSON.parse` made them. A compact `JSON.stringify` of a
    // deep array takes V8's iterative fast path, so it is sent; an element-keyed nest takes the
    // recursive path and overflows before the send or the response.
    on_small_stack("frames", || {
        struct Socket(Vec<String>);
        impl FrameSocket for Socket {
            fn ready_state(&self) -> u16 {
                SOCKET_OPEN
            }
            fn send(&mut self, data: String) {
                self.0.push(data);
            }
        }
        let d = nest(LEVELS);
        let e = nest_elements(LEVELS);
        let response =
            |body: &str| format!(r#"{{"type":"share-rpc-res","id":7,"status":200,"body":{body}}}"#);
        let mut socket = Socket(Vec::new());
        let frame = parse_gateway_frame(&response(&d)).unwrap();
        send_frame(&mut socket, &frame).unwrap();
        assert_eq!(socket.0, [response(&d)]);
        let frame = parse_gateway_frame(&response(&e)).unwrap();
        assert_eq!(
            send_frame(&mut socket, &frame).unwrap_err(),
            format!("RangeError: {STACK_OVERFLOW}")
        );
        assert_eq!(socket.0.len(), 1);
        assert!(parse_gateway_frame(&format!(
            r#"{{"type":"share-rpc-res","id":7,"status":99,"body":{d}}}"#
        ))
        .is_none());
        let request =
            |actor: &str| format!(r#"{{"type":"share-rpc","id":1,"body":{d},"actor":{actor}}}"#);
        let actor = r#"{"providerId":"example","tenantId":"tenant-a","subjectId":"user-one","credential":"token"}"#;
        assert!(parse_relay_frame(&request(actor)).is_some());
        let refusal = unsupported_frame_refusal(&request("{}")).unwrap();
        assert_eq!(
            js_json::stringify(&refusal),
            r#"{"type":"share-rpc-res","id":1,"status":400,"body":{"error":"invalid-request"}}"#
        );
        let mut command = json!({"type": "share-rpc-response",
            "registrationToken": "12345678-1234-4123-8123-123456789abc",
            "token": "t", "id": 3, "shareId": "s", "status": 200});
        command["body"] = deep().into_held();
        assert!(parse_tunnel_worker_command(&JsJson::from_held(command)).is_some());
        let body = read_json_body(Some(d.as_bytes())).unwrap();
        assert_eq!(json(&body, 200).unwrap().body, d);
        let body = read_json_body(Some(e.as_bytes())).unwrap();
        assert_eq!(
            json(&body, 200).unwrap_err(),
            format!("RangeError: {STACK_OVERFLOW}")
        );
    });

    // Host-supplied JSON: a presented file's other fields survive the rewrite; a bundle catalog
    // is read and dropped; a deep config value meets `String(value)`'s recursive `join`
    // (`RangeError` in the original).
    on_small_stack("host values", || {
        let mut args = json!({"files": [{"path": "a", "title": "A"}]});
        args["files"][0]["x"] = deep().into_held();
        let args = JsJson::from_held(args);
        let call = shared_tool_profile("present")
            .unwrap()
            .call(args.as_object().unwrap())
            .unwrap();
        let rewritten = call.rewrite(&["/ws/a".into()]);
        assert_eq!(rewritten["files"][0]["path"], "/ws/a");
        assert_eq!(js_json::depth(&rewritten["files"][0]["x"]), LEVELS);

        let titles = bundle_titles_of(|| {
            let mut bundle = json!({"name": "@fixture/bundle", "meta": {"title": "B"},
                "rows": [{"moduleName": "@fixture/component"}]});
            bundle["x"] = deep().into_held();
            Ok(vec![bundle])
        });
        assert_eq!(titles["@fixture/component"].name, "@fixture/bundle");

        let mut config = json!({});
        config["reportsEnabled"] = deep().into_held();
        let config = JsJson::from_held(config);
        let issue = parse_config(&config, "en").unwrap_err();
        assert_eq!(issue.message, STACK_OVERFLOW);
    });
}
