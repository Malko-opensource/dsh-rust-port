//! Client ingest and RPC: `protocol.host.spec.ts` (frame codecs, registry generations, gaps,
//! malformed carriers), the query router, the Worker-to-Client RPC owners, and the real hub
//! end to end over a raw `/ingest` WebSocket (the `integration.host.spec.ts` Client fixture
//! cases this slice can serve without the CDP client-realm projection).

use super::client_codec::ClientOutcome;
use super::config::InspectorOptions;
use super::frames::{parse_source_frame, parse_worker_source_frame, SourceCapability, SourceToWorkerFrame};
use super::network_store::{IngestedRecord, SourceDescriptor};
use super::query::{QueryRouter, QueryTransport};
use super::rpc::{ClientRuntimeRouter, ClientSourceRouter, RpcReply};
use super::server::{start_inspector_with_options, InspectorHandle};
use super::source::{ConnectionId, RecordConsumer, RegistryOutput, SourceConnection, SourceEvent, SourceRegistry};
use super::tests::hub_lock;
use super::ws::{self, Message};
use super::ClientRpcError;
use base64::Engine;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

// ---- fakes ----

struct FakeConnection {
    id: ConnectionId,
    kind: &'static str,
    sent: Mutex<Vec<Value>>,
    closed: Mutex<Vec<(u16, String)>>,
}

impl FakeConnection {
    fn new(id: ConnectionId, kind: &'static str) -> Arc<Self> {
        Arc::new(Self { id, kind, sent: Mutex::new(Vec::new()), closed: Mutex::new(Vec::new()) })
    }

    fn sent(&self) -> Vec<Value> {
        self.sent.lock().unwrap().clone()
    }

    fn last(&self) -> Value {
        self.sent().last().cloned().unwrap_or(Value::Null)
    }

    fn closes(&self) -> Vec<(u16, String)> {
        self.closed.lock().unwrap().clone()
    }

    fn record_close(&self, code: u16, reason: &str) {
        self.closed.lock().unwrap().push((code, reason.into()));
    }
}

impl SourceConnection for FakeConnection {
    fn id(&self) -> ConnectionId {
        self.id
    }
    fn kind(&self) -> &'static str {
        self.kind
    }
    fn send(&self, frame: Value) {
        self.sent.lock().unwrap().push(frame);
    }
    fn close(&self, code: u16, reason: &str) {
        self.record_close(code, reason);
    }
}

impl QueryTransport for FakeConnection {
    fn send(&self, frame: Value) {
        self.sent.lock().unwrap().push(frame);
    }
    fn close(&self, code: u16, reason: &str) {
        self.record_close(code, reason);
    }
}

#[derive(Default)]
struct FakeConsumer {
    appended: Vec<(String, Vec<IngestedRecord>)>,
    closed: Vec<(String, String)>,
    fail_append: bool,
}

impl RecordConsumer for FakeConsumer {
    fn replace(&mut self, _: &SourceDescriptor, _: &[IngestedRecord]) -> Result<(), String> {
        Ok(())
    }
    fn append(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Result<(), String> {
        if self.fail_append {
            return Err("inspector protocol: invalid Cordis tree header".into());
        }
        self.appended.push((source.generation.clone(), records.to_vec()));
        Ok(())
    }
    fn close(&mut self, source: &SourceDescriptor, reason: &str) {
        self.closed.push((source.generation.clone(), reason.into()));
    }
}

fn open_frame(source_id: &str, generation: &str, kind: &str, capabilities: Value, topics: Value) -> Value {
    json!({
        "v": 0, "t": "source/open",
        "source": {
            "sourceId": source_id, "generation": generation, "kind": kind, "label": "Probe",
            "timeOriginMs": 1_000, "capabilities": capabilities,
        },
        "topics": topics,
    })
}

fn append_frame(source_id: &str, generation: &str, first: u64, dropped: u64, records: Value) -> Value {
    json!({
        "v": 0, "t": "source/append", "sourceId": source_id, "generation": generation,
        "firstSequence": first, "droppedBefore": dropped, "records": records,
    })
}

fn all_capabilities() -> Value {
    json!([{ "type": "client-runtime", "origin": "http://localhost:5173" }, { "type": "client-console" }, { "type": "client-sources" }])
}

fn descriptor(source_id: &str, generation: &str) -> SourceDescriptor {
    SourceDescriptor {
        source_id: source_id.into(),
        generation: generation.into(),
        kind: "client".into(),
        label: "Probe".into(),
        time_origin_ms: 0.0,
    }
}

fn receive(registry: &mut SourceRegistry, connection: &Arc<FakeConnection>, consumer: &mut FakeConsumer, value: Value) -> RegistryOutput {
    let carrier: Arc<dyn SourceConnection> = connection.clone();
    let mut out = RegistryOutput::default();
    registry.receive(&carrier, &value, consumer, &mut out);
    out
}

// ---- protocol.host.spec.ts ----

#[test]
fn protocol_rebuilds_a_valid_source_frame_and_rejects_invalid_records() {
    let frame = parse_source_frame(
        &append_frame("host-1", "generation-1", 1, 0, json!([{ "monotonicMs": 12, "topic": "probe", "payload": { "ok": true } }])),
        4,
    )
    .unwrap();
    assert!(matches!(frame, SourceToWorkerFrame::Append(ref f) if f.records.len() == 1 && f.records[0].topic == "probe"));
    let missing_payload = append_frame("host-1", "generation-1", 1, 0, json!([{ "monotonicMs": 12, "topic": "probe" }]));
    assert_eq!(parse_source_frame(&missing_payload, 4).unwrap_err(), "inspector protocol: invalid observation record");
    assert_eq!(parse_source_frame(&json!([]), 4).unwrap_err(), "inspector protocol: source frame must be a lossless JSON object");
    assert_eq!(parse_source_frame(&json!({ "t": "source/open" }), 4).unwrap_err(), "inspector protocol: unsupported version undefined");
    assert_eq!(parse_source_frame(&json!({ "v": 0, "t": "nope" }), 4).unwrap_err(), "inspector protocol: unknown source frame \"nope\"");
    let five = vec![json!({ "monotonicMs": 1, "topic": "a", "payload": 1 }); 5];
    assert_eq!(
        parse_source_frame(&append_frame("s", "g", 1, 0, Value::Array(five)), 4).unwrap_err(),
        "inspector protocol: source batch exceeds 4 records"
    );
    let mut negative = append_frame("s", "g", 1, 0, json!([]));
    negative["droppedBefore"] = json!(-1);
    assert_eq!(parse_source_frame(&negative, 4).unwrap_err(), "inspector protocol: droppedBefore must be a non-negative safe integer");
    let mut whole_float = append_frame("s", "g", 1, 0, json!([]));
    whole_float["firstSequence"] = json!(1.0);
    assert!(parse_source_frame(&whole_float, 4).is_ok());
    let host_caps = open_frame("h", "g", "host", json!([{ "type": "client-console" }]), json!(["*"]));
    assert_eq!(parse_source_frame(&host_caps, 4).unwrap_err(), "inspector protocol: Host sources cannot declare Client capabilities");
    let twice = open_frame("c", "g", "client", json!([{ "type": "client-console" }, { "type": "client-console" }]), json!(["*"]));
    assert_eq!(parse_source_frame(&twice, 4).unwrap_err(), "inspector protocol: source declares client-console more than once");
    let unknown = open_frame("c", "g", "client", json!([{ "type": "client-dom" }]), json!(["*"]));
    assert_eq!(parse_source_frame(&unknown, 4).unwrap_err(), "inspector protocol: unknown source capability \"client-dom\"");
    let SourceToWorkerFrame::Open(open) = parse_source_frame(&open_frame("c", "g", "client", all_capabilities(), json!(["*"])), 4).unwrap() else {
        panic!("open frame");
    };
    assert_eq!(open.capabilities[0], SourceCapability::ClientRuntime { origin: "http://localhost:5173".into() });
    assert_eq!(open.source.time_origin_ms, 1_000.0);
}

#[test]
fn registry_isolates_generations_and_reports_sequence_gaps() {
    let connection = FakeConnection::new(1, "host");
    let mut consumer = FakeConsumer::default();
    let mut registry = SourceRegistry::new(16_384, 4);
    receive(&mut registry, &connection, &mut consumer, open_frame("host-1", "g-1", "host", json!([]), json!(["probe"])));
    assert_eq!(connection.last(), json!({ "v": 0, "t": "source/accepted", "sourceId": "host-1", "generation": "g-1" }));
    receive(
        &mut registry,
        &connection,
        &mut consumer,
        append_frame("host-1", "g-1", 2, 1, json!([{ "monotonicMs": 1, "topic": "probe", "payload": { "value": 1 } }])),
    );
    assert_eq!(consumer.appended.len(), 1);
    assert_eq!(consumer.appended[0].1[0].sequence, 2);
    assert_eq!(
        connection.last(),
        json!({ "v": 0, "t": "source/append-acknowledged", "sourceId": "host-1", "generation": "g-1", "nextSequence": 3 })
    );
    let view = &registry.describe(None)[0];
    assert_eq!((view["expectedSequence"].clone(), view["dropped"].clone(), view["topics"].clone()), (json!(3), json!(1), json!({ "probe": 1 })));

    receive(&mut registry, &connection, &mut consumer, append_frame("host-1", "g-1", 5, 0, json!([])));
    assert_eq!(
        connection.last(),
        json!({
            "v": 0, "t": "source/resnapshot", "sourceId": "host-1", "generation": "g-1", "expectedSequence": 3,
            "reason": "expected sequence 3, received 5",
        })
    );
    assert_eq!(consumer.appended.len(), 1);
    // A replacement re-bases the sequence; the next contiguous append is accepted.
    receive(
        &mut registry,
        &connection,
        &mut consumer,
        json!({ "v": 0, "t": "source/replace", "sourceId": "host-1", "generation": "g-1", "nextSequence": 5, "records": [] }),
    );
    receive(&mut registry, &connection, &mut consumer, append_frame("host-1", "g-1", 5, 0, json!([])));
    assert_eq!(connection.last()["nextSequence"], json!(5));
    assert!(connection.closes().is_empty());
    // Every frame is checked against the declared topics.
    receive(
        &mut registry,
        &connection,
        &mut consumer,
        append_frame("host-1", "g-1", 5, 0, json!([{ "monotonicMs": 1, "topic": "other", "payload": null }])),
    );
    assert_eq!(connection.closes(), vec![(1008, "inspector protocol: source did not declare topic \"other\"".to_string())]);
}

#[test]
fn registry_closes_only_a_malformed_source_connection() {
    let bad = FakeConnection::new(1, "client");
    let good = FakeConnection::new(2, "client");
    let mut consumer = FakeConsumer::default();
    let mut registry = SourceRegistry::new(1_024, 2);
    receive(&mut registry, &good, &mut consumer, open_frame("client-good", "g", "client", json!([]), json!(["*"])));
    receive(&mut registry, &bad, &mut consumer, json!({ "v": 99, "t": "source/open" }));
    assert_eq!(
        bad.sent(),
        vec![json!({ "v": 0, "t": "source/rejected", "code": "invalid-frame", "message": "inspector protocol: unsupported version 99" })]
    );
    assert_eq!(bad.closes(), vec![(1008, "inspector protocol: unsupported version 99".to_string())]);
    assert!(good.closes().is_empty());
    assert_eq!(registry.describe(None).as_array().unwrap().len(), 1);
    // A frame above the byte bound is rejected after parsing.
    let big = open_frame("client-big", "g", "client", json!([]), Value::Array(vec![json!("x".repeat(100)); 10]));
    receive(&mut registry, &bad, &mut consumer, big);
    assert_eq!(bad.closes()[1].1, "inspector protocol: source frame exceeds 1024 bytes");
}

#[test]
fn registry_checks_carrier_kind_capabilities_ownership_and_generation_replacement() {
    let mut consumer = FakeConsumer::default();
    let mut registry = SourceRegistry::new(65_536, 8);
    let impostor = FakeConnection::new(1, "client");
    receive(&mut registry, &impostor, &mut consumer, open_frame("host-x", "g", "host", json!([]), json!(["*"])));
    assert_eq!(impostor.closes()[0].1, "inspector protocol: source kind does not match its carrier");

    let first = FakeConnection::new(2, "client");
    receive(&mut registry, &first, &mut consumer, open_frame("client-1", "g-1", "client", json!([{ "type": "client-console" }]), json!(["*"])));
    let response = json!({
        "v": 0, "t": "client-runtime/response", "sourceId": "client-1", "generation": "g-1", "sessionId": "s",
        "requestId": "r", "outcome": { "ok": true, "result": { "op": "release-object" } },
    });
    receive(&mut registry, &first, &mut consumer, response);
    assert_eq!(first.closes(), vec![(1008, "inspector protocol: source did not declare Client Runtime".to_string())]);

    // A reconnect on a new carrier replaces the generation; the old carrier loses the source.
    let second = FakeConnection::new(3, "client");
    let out = receive(&mut registry, &second, &mut consumer, open_frame("client-1", "g-2", "client", all_capabilities(), json!(["*"])));
    assert_eq!(consumer.closed, vec![("g-1".to_string(), "source generation replaced".to_string())]);
    assert!(matches!(&out.events[0], SourceEvent::Closed { reason, .. } if reason == "source generation replaced"));
    assert!(matches!(&out.events[1], SourceEvent::Opened { connection: 3, .. }));
    receive(&mut registry, &first, &mut consumer, append_frame("client-1", "g-2", 1, 0, json!([])));
    assert_eq!(first.closes()[1].1, "inspector protocol: frame does not belong to the active source generation");
    let mut out = RegistryOutput::default();
    registry.disconnect(2, "Client source disconnected", &mut consumer, &mut out);
    assert!(out.events.is_empty() && out.status_changed);
    assert_eq!(registry.active("client-1").unwrap().descriptor.generation, "g-2");

    // A consumer failure rejects the frame after the sequence advanced, as the original did.
    consumer.fail_append = true;
    receive(&mut registry, &second, &mut consumer, append_frame("client-1", "g-2", 1, 0, json!([])));
    assert_eq!(second.last()["t"], json!("source/rejected"));
    assert_eq!(registry.describe(None)[0]["expectedSequence"], json!(1));
    consumer.fail_append = false;

    receive(&mut registry, &second, &mut consumer, json!({ "v": 0, "t": "source/close", "sourceId": "client-1", "generation": "g-2" }));
    assert_eq!(consumer.closed.last().unwrap(), &("g-2".to_string(), "source closed".to_string()));
    assert!(registry.describe(None).as_array().unwrap().is_empty());
    assert_eq!(registry.send(&descriptor("client-1", "g-2"), json!({})), Ok(false));
}

#[test]
fn worker_frames_decode_runtime_commands_and_reject_undeclared_fields() {
    let request = json!({
        "v": 0, "t": "client-runtime/request", "sourceId": "client-1", "generation": "g-1", "sessionId": "session-1",
        "requestId": "request-1",
        "command": {
            "op": "call-function", "functionDeclaration": "function () { return this.value }", "receiver": "object-1",
            "arguments": [{ "kind": "unserializable", "value": "NaN" }], "returnByValue": true,
        },
    });
    assert_eq!(parse_worker_source_frame(&request), Ok(request.clone()));
    let mut extended = request.clone();
    extended["command"]["unversionedExtension"] = json!(true);
    assert!(parse_worker_source_frame(&extended).unwrap_err().contains("unknown field"));
    let ack = json!({
        "v": 0, "t": "client-runtime/response-acknowledged", "sourceId": "client-1", "generation": "g-1",
        "sessionId": "session-1", "requestId": "request-1",
    });
    assert!(parse_worker_source_frame(&ack).is_ok());
    assert_eq!(parse_worker_source_frame(&json!({ "v": 0 })).unwrap_err(), "inspector protocol: invalid Worker source frame");
    let unknown = json!({ "v": 0, "t": "source/other", "sourceId": "a", "generation": "b" });
    assert_eq!(parse_worker_source_frame(&unknown).unwrap_err(), "inspector protocol: unknown Worker source frame \"source/other\"");
}

#[test]
fn client_runtime_responses_reject_invalid_remote_objects() {
    let response = |descriptor: Value, object: Option<Value>| {
        let mut result = json!({ "descriptor": descriptor });
        if let Some(object) = object {
            result["object"] = object;
        }
        json!({
            "v": 0, "t": "client-runtime/response", "sourceId": "client-1", "generation": "g-1", "sessionId": "session-1",
            "requestId": "request-1", "outcome": { "ok": true, "result": { "op": "evaluate", "completion": { "result": result } } },
        })
    };
    let handle = Some(json!({ "handle": "object-1" }));
    assert_eq!(
        parse_source_frame(&response(json!({ "type": "number", "value": 1 }), handle), 4).unwrap_err(),
        "inspector protocol: invalid number RemoteObject representation"
    );
    assert!(parse_source_frame(&response(json!({ "type": "number", "unserializableValue": "NaN" }), None), 4).is_ok());
    assert!(parse_source_frame(&response(json!({ "type": "bigint", "unserializableValue": "-12n" }), None), 4).is_ok());
    assert!(parse_source_frame(&response(json!({ "type": "bigint", "unserializableValue": "012n" }), None), 4).is_err());
    assert!(parse_source_frame(&response(json!({ "type": "object", "subtype": "null", "value": null }), None), 4).is_ok());
    assert_eq!(
        parse_source_frame(&response(json!({ "type": "string", "subtype": "array", "value": "x" }), None), 4).unwrap_err(),
        "inspector protocol: only object RemoteObjects may have a subtype"
    );
    assert_eq!(
        parse_source_frame(&response(json!({ "type": "object", "className": "Object" }), None), 4).unwrap_err(),
        "inspector protocol: object RemoteObject needs exactly one value or backend object"
    );
    let failed = json!({
        "v": 0, "t": "client-runtime/response", "sourceId": "c", "generation": "g", "sessionId": "s", "requestId": "r",
        "outcome": { "ok": false, "error": { "code": "timeout", "message": "slow" } },
    });
    let SourceToWorkerFrame::RuntimeResponse(frame) = parse_source_frame(&failed, 4).unwrap() else { panic!("response") };
    assert_eq!(frame.outcome, ClientOutcome::Err { code: "timeout".into(), message: "slow".into() });
    let mut bad_code = failed.clone();
    bad_code["outcome"]["error"]["code"] = json!("nope");
    assert_eq!(parse_source_frame(&bad_code, 4).unwrap_err(), "inspector protocol: invalid Client Runtime error");
}

#[test]
fn client_console_frames_decode_exactly() {
    let enable = json!({ "v": 0, "t": "client-console/enable", "sourceId": "client-1", "generation": "g-1", "sessionId": "session-1" });
    assert!(parse_worker_source_frame(&enable).is_ok());
    let event = json!({
        "v": 0, "t": "client-console/event", "sourceId": "client-1", "generation": "g-1", "sessionId": "session-1",
        "event": {
            "type": "console-api",
            "event": {
                "type": "log",
                "arguments": [{ "descriptor": { "type": "object", "className": "Object", "description": "Object" }, "object": { "handle": "object-1" } }],
                "timestamp": 12,
                "stackTrace": { "callFrames": [{ "functionName": "apply", "scriptKey": "client-bundle", "url": "http://client.test/client.js", "lineNumber": 1, "columnNumber": 2 }] },
            },
        },
    });
    let SourceToWorkerFrame::ConsoleEvent(frame) = parse_source_frame(&event, 4).unwrap() else { panic!("console event") };
    assert_eq!(frame.event["event"]["arguments"][0]["object"]["handle"], json!("object-1"));
    let mut disable = enable.clone();
    disable["t"] = json!("client-console/disable");
    disable["extra"] = json!(true);
    assert!(parse_worker_source_frame(&disable).unwrap_err().contains("unknown field"));
    let mut bad = event.clone();
    bad["event"]["event"]["type"] = json!("shout");
    assert_eq!(parse_source_frame(&bad, 4).unwrap_err(), "inspector protocol: invalid Console API event");
}

#[test]
fn client_source_frames_decode_bounded_commands_and_responses() {
    let request = json!({
        "v": 0, "t": "client-sources/request", "sourceId": "client-1", "generation": "g-1", "sessionId": "source-session-1",
        "requestId": "source-request-1",
        "command": { "op": "get-content-chunk", "scriptKey": "bundle", "content": "source", "offset": 0, "maxBytes": 1024 },
    });
    assert!(parse_worker_source_frame(&request).is_ok());
    let mut zero = request.clone();
    zero["command"]["maxBytes"] = json!(0);
    assert_eq!(parse_worker_source_frame(&zero).unwrap_err(), "inspector protocol: maxBytes must be a positive integer");
    let response = |data: &str| {
        json!({
            "v": 0, "t": "client-sources/response", "sourceId": "client-1", "generation": "g-1", "sessionId": "source-session-1",
            "requestId": "source-request-1",
            "outcome": { "ok": true, "result": {
                "op": "get-content-chunk", "scriptKey": "bundle", "content": "source", "available": true,
                "offset": 0, "nextOffset": 3, "data": data, "eof": true,
            } },
        })
    };
    let SourceToWorkerFrame::SourcesResponse(frame) = parse_source_frame(&response("YWJj"), 4).unwrap() else { panic!("response") };
    assert!(matches!(frame.outcome, ClientOutcome::Ok(ref r) if r["data"] == json!("YWJj")));
    assert!(parse_source_frame(&response("not base64"), 4).unwrap_err().contains("chunk data"));
    assert!(parse_source_frame(&response("YQ=="), 4).is_ok());
}

// ---- query-router.ts ----

#[test]
fn query_router_answers_only_the_accepted_generation_of_its_own_carrier() {
    let mut router = QueryRouter::new(65_536);
    let peer = FakeConnection::new(7, "client");
    let other = FakeConnection::new(8, "client");
    router.open(7, peer.clone());
    router.open(8, other.clone());
    let request = |source: &str, generation: &str, id: &str| {
        json!({ "v": 0, "t": "query/request", "sourceId": source, "generation": generation, "requestId": id, "query": { "op": "cordis-tree/get" } })
    };
    assert!(!router.receive(7, &json!({ "t": "source/append" }), || json!(null)));
    assert!(router.receive(7, &request("client-1", "g-1", "q-0"), || json!(null)));
    assert_eq!(peer.last()["outcome"]["error"]["code"], json!("stale-source"));

    router.accept(7, "client-1", "g-1");
    let tree = json!({ "schemaVersion": 0, "host": null, "clients": [] });
    assert!(router.receive(7, &request("client-1", "g-1", "q-1"), || tree.clone()));
    assert_eq!(
        peer.last(),
        json!({
            "v": 0, "t": "query/response", "sourceId": "client-1", "generation": "g-1", "requestId": "q-1",
            "outcome": { "ok": true, "result": { "op": "cordis-tree/get", "tree": tree } },
        })
    );
    // Another carrier cannot query a generation it does not own.
    router.receive(8, &request("client-1", "g-1", "q-2"), || json!(null));
    assert_eq!(other.last()["outcome"]["error"]["code"], json!("stale-source"));
    // Malformed with recoverable ids -> invalid-request; without them the carrier closes.
    let mut unknown_op = request("client-1", "g-1", "q-3");
    unknown_op["query"]["op"] = json!("other");
    router.receive(7, &unknown_op, || json!(null));
    assert_eq!(
        peer.last()["outcome"]["error"],
        json!({ "code": "invalid-request", "message": "inspector protocol: unknown query operation \"other\"" })
    );
    router.receive(7, &json!({ "v": 0, "t": "query/request", "sourceId": "" }), || json!(null));
    assert_eq!(peer.closes(), vec![(1008, "inspector protocol: sourceId must contain 1 to 256 characters".to_string())]);
    // A revoked generation answers stale-source.
    router.accept(8, "client-2", "g-9");
    router.disconnect(&descriptor("client-2", "g-9"));
    router.receive(8, &request("client-2", "g-9", "q"), || json!(null));
    assert_eq!(other.last()["outcome"]["error"]["code"], json!("stale-source"));
}

// ---- runtime-rpc.ts and source-rpc.ts over a registry ----

struct RpcRig {
    registry: SourceRegistry,
    consumer: FakeConsumer,
    connection: Arc<FakeConnection>,
    runtime: ClientRuntimeRouter,
    sources: ClientSourceRouter,
}

impl RpcRig {
    fn new() -> Self {
        let mut rig = Self {
            registry: SourceRegistry::new(131_072, 128),
            consumer: FakeConsumer::default(),
            connection: FakeConnection::new(1, "client"),
            runtime: ClientRuntimeRouter::new(50),
            sources: ClientSourceRouter::new(50, 1_000, 131_072),
        };
        rig.feed(open_frame("client-1", "g-1", "client", all_capabilities(), json!(["*"])));
        rig
    }

    /// Receive one frame and deliver its events the way the hub does; runs deferred work.
    fn feed(&mut self, value: Value) {
        let carrier: Arc<dyn SourceConnection> = self.connection.clone();
        let mut out = RegistryOutput::default();
        self.registry.receive(&carrier, &value, &mut self.consumer, &mut out);
        let mut deferred = Vec::new();
        for event in out.events {
            match event {
                SourceEvent::Opened { source, .. } => deferred.extend(self.runtime.open(&source)),
                SourceEvent::Closed { source, reason } => {
                    deferred.extend(self.runtime.remove(&source, &reason));
                    deferred.extend(self.sources.source_closed(&source, &reason));
                }
                SourceEvent::RuntimeResponse { source, frame } => deferred.extend(self.runtime.settle(&self.registry, &source, frame)),
                SourceEvent::ConsoleEvent { source, frame } => deferred.extend(self.runtime.console_event(&source, &frame)),
                SourceEvent::SourcesResponse { source, frame } => deferred.extend(self.sources.settle(&source, frame)),
            }
        }
        deferred.into_iter().for_each(|work| work());
    }
}

fn reply_channel() -> (RpcReply, mpsc::Receiver<Result<Value, ClientRpcError>>) {
    let (tx, rx) = mpsc::channel();
    (
        Box::new(move |result| {
            let _ = tx.send(result);
        }),
        rx,
    )
}

fn runtime_response(request: &Value, outcome: Value) -> Value {
    json!({
        "v": 0, "t": "client-runtime/response", "sourceId": request["sourceId"], "generation": request["generation"],
        "sessionId": request["sessionId"], "requestId": request["requestId"], "outcome": outcome,
    })
}

fn run_all(deferred: Vec<Box<dyn FnOnce() + Send>>) {
    deferred.into_iter().for_each(|work| work());
}

#[test]
fn runtime_router_correlates_acknowledges_cancels_and_times_out() {
    let mut rig = RpcRig::new();
    let target = rig.runtime.targets().pop().expect("client-runtime target");
    assert_eq!((target.context_id, target.unique_context_id.as_str()), (-1, "dsh-client:client-1:g-1"));
    let now = Instant::now();

    let (reply, rx) = reply_channel();
    let command = json!({ "op": "evaluate", "expression": "1 + 1", "returnByValue": true });
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", command, reply, now));
    let request = rig.connection.last();
    assert_eq!(request["t"], json!("client-runtime/request"));
    assert!(parse_worker_source_frame(&request).is_ok());
    let result = json!({ "op": "evaluate", "completion": { "result": { "descriptor": { "type": "number", "value": 2 } } } });
    rig.feed(runtime_response(&request, json!({ "ok": true, "result": result })));
    assert_eq!(rx.try_recv().unwrap(), Ok(result));
    assert_eq!(rig.connection.last()["t"], json!("client-runtime/response-acknowledged"));
    assert_eq!(rig.connection.last()["requestId"], request["requestId"]);

    // A late or unknown response is cancelled in the Client.
    rig.feed(runtime_response(&request, json!({ "ok": true, "result": { "op": "release-object" } })));
    assert_eq!(rig.connection.last()["t"], json!("client-runtime/cancel"));

    // A mismatched op cancels and rejects; a remote error is acknowledged and keeps its code.
    let (reply, rx) = reply_channel();
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", json!({ "op": "global-lexical-scope-names" }), reply, now));
    let request = rig.connection.last();
    rig.feed(runtime_response(&request, json!({ "ok": true, "result": { "op": "release-object" } })));
    assert_eq!(
        rx.try_recv().unwrap().unwrap_err().message,
        "Client Runtime response op release-object does not match global-lexical-scope-names"
    );
    assert_eq!(rig.connection.last()["t"], json!("client-runtime/cancel"));
    let (reply, rx) = reply_channel();
    let release = json!({ "op": "release-object-group", "objectGroup": "console" });
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", release, reply, now));
    let request = rig.connection.last();
    rig.feed(runtime_response(&request, json!({ "ok": false, "error": { "code": "object-not-found", "message": "gone" } })));
    assert_eq!(rx.try_recv().unwrap().unwrap_err(), ClientRpcError { code: Some("object-not-found".into()), message: "gone".into() });
    assert_eq!(rig.connection.last()["t"], json!("client-runtime/response-acknowledged"));

    // An invalid command never reaches the Client.
    let (reply, rx) = reply_channel();
    let sent = rig.connection.sent().len();
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", json!({ "op": "evaluate" }), reply, now));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "inspector protocol: evaluate expression must be a string");
    assert_eq!(rig.connection.sent().len(), sent);

    // Timeout: the Client is told to cancel, the caller gets the original message.
    let (reply, rx) = reply_channel();
    let pending = json!({ "op": "evaluate", "expression": "new Promise(() => {})", "awaitPromise": true });
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", pending, reply, now));
    let request = rig.connection.last();
    assert!(rig.runtime.expire(&rig.registry, now + Duration::from_millis(49)).is_empty());
    run_all(rig.runtime.expire(&rig.registry, now + Duration::from_millis(50)));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "Client Runtime evaluate timed out after 50ms");
    assert_eq!(rig.connection.last()["t"], json!("client-runtime/cancel"));
    assert_eq!(rig.connection.last()["requestId"], request["requestId"]);

    // Session close rejects that session's work and notifies the Client; source close the rest.
    let (reply, rx) = reply_channel();
    run_all(rig.runtime.request(&rig.registry, &target, "session-2", json!({ "op": "global-lexical-scope-names" }), reply, now));
    run_all(rig.runtime.close_target_session(&rig.registry, &target, "session-2"));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "DevTools Runtime session closed");
    assert_eq!(rig.connection.last()["t"], json!("client-runtime/session-closed"));
    let (reply, rx) = reply_channel();
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", json!({ "op": "global-lexical-scope-names" }), reply, now));
    rig.feed(json!({ "v": 0, "t": "source/close", "sourceId": "client-1", "generation": "g-1" }));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "Client execution context closed: source closed");
    assert!(rig.runtime.targets().is_empty());
    let (reply, rx) = reply_channel();
    run_all(rig.runtime.request(&rig.registry, &target, "session-1", json!({ "op": "global-lexical-scope-names" }), reply, now));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "Client execution context is no longer available");
}

#[test]
fn runtime_router_forwards_console_events_to_their_session() {
    let mut rig = RpcRig::new();
    let target = rig.runtime.targets().pop().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    let listener = Arc::new(move |event: Value| sink.lock().unwrap().push(event));
    let id = rig.runtime.subscribe_console(&rig.registry, &target, "session-1", listener).unwrap();
    assert_eq!(rig.connection.last()["t"], json!("client-console/enable"));
    let event = |session: &str| {
        json!({
            "v": 0, "t": "client-console/event", "sourceId": "client-1", "generation": "g-1", "sessionId": session,
            "event": { "type": "console-api", "event": { "type": "log", "arguments": [], "timestamp": 1 } },
        })
    };
    rig.feed(event("session-1"));
    rig.feed(event("session-2"));
    assert_eq!(seen.lock().unwrap().len(), 1);
    rig.runtime.unsubscribe_console(&rig.registry, id);
    assert_eq!(rig.connection.last()["t"], json!("client-console/disable"));
    rig.feed(event("session-1"));
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn source_router_matches_chunks_and_rejects_on_close() {
    let mut rig = RpcRig::new();
    let source = rig.registry.active("client-1").unwrap().descriptor.clone();
    assert_eq!(rig.sources.chunk_bytes, (131_072 - 4_096) * 3 / 4);
    let now = Instant::now();
    let respond = |request: &Value, result: Value| {
        json!({
            "v": 0, "t": "client-sources/response", "sourceId": "client-1", "generation": "g-1",
            "sessionId": request["sessionId"], "requestId": request["requestId"], "outcome": { "ok": true, "result": result },
        })
    };
    let (reply, rx) = reply_channel();
    let command = json!({ "op": "get-content-chunk", "scriptKey": "bundle", "content": "source", "offset": 3, "maxBytes": 3 });
    run_all(rig.sources.request(&rig.registry, &source, "sources-1", command, reply, now));
    let request = rig.connection.last();
    assert!(parse_worker_source_frame(&request).is_ok());
    let chunk = json!({ "op": "get-content-chunk", "scriptKey": "bundle", "content": "source", "available": true, "offset": 0, "nextOffset": 3, "data": "YWJj", "eof": true });
    rig.feed(respond(&request, chunk));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "Client source response does not match its request");

    let (reply, rx) = reply_channel();
    run_all(rig.sources.request(&rig.registry, &source, "sources-1", json!({ "op": "list-scripts" }), reply, now));
    let request = rig.connection.last();
    let scripts = json!({ "op": "list-scripts", "scripts": [{ "scriptKey": "bundle", "url": "http://client.test/app.js", "hash": "h", "startLine": 0, "startColumn": 0, "endLine": 9, "endColumn": 0 }] });
    rig.feed(respond(&request, scripts.clone()));
    assert_eq!(rx.try_recv().unwrap(), Ok(scripts));

    let (reply, rx) = reply_channel();
    run_all(rig.sources.request(&rig.registry, &source, "sources-1", json!({ "op": "list-scripts" }), reply, now));
    run_all(rig.sources.expire(now + Duration::from_millis(50)));
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "Client source list-scripts timed out after 50ms");

    let (reply, rx) = reply_channel();
    run_all(rig.sources.request(&rig.registry, &source, "sources-1", json!({ "op": "list-scripts" }), reply, now));
    let mut out = RegistryOutput::default();
    rig.registry.disconnect(1, "Client source disconnected", &mut rig.consumer, &mut out);
    for event in out.events {
        if let SourceEvent::Closed { source, reason } = event {
            run_all(rig.sources.source_closed(&source, &reason));
        }
    }
    assert_eq!(rx.try_recv().unwrap().unwrap_err().message, "Client source closed: Client source disconnected");
}

// ---- the real hub over /ingest ----

struct Peer {
    stream: TcpStream,
}

impl Peer {
    /// WebSocket handshake; `Ok` carries the 101 head, `Err` the refusal head.
    fn connect(url: &str, extra: &str) -> Result<(Peer, String), String> {
        let parsed = url::Url::parse(url).unwrap();
        let mut stream = TcpStream::connect((parsed.host_str().unwrap(), parsed.port().unwrap())).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let request = format!(
            "GET {}{} HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\n{extra}\r\n",
            parsed.path(),
            parsed.query().map(|q| format!("?{q}")).unwrap_or_default(),
            ws::client_key()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            if stream.read(&mut byte).unwrap_or(0) == 0 {
                break;
            }
            head.push(byte[0]);
        }
        let head = String::from_utf8_lossy(&head).to_string();
        if head.starts_with("HTTP/1.1 101") {
            Ok((Peer { stream }, head))
        } else {
            Err(head)
        }
    }

    fn ingest(handle: &InspectorHandle) -> Peer {
        let extra = format!("Sec-WebSocket-Protocol: {}\r\nOrigin: http://127.0.0.1:5173\r\n", handle.client_token());
        Peer::connect(handle.endpoint.client["endpoint"].as_str().unwrap(), &extra).unwrap().0
    }

    fn send(&mut self, value: &Value) {
        ws::write_masked_text(&mut self.stream, &value.to_string()).unwrap();
    }

    fn next(&mut self) -> Message {
        ws::read_message(&mut self.stream, 1 << 26, false).unwrap()
    }

    fn json(&mut self) -> Value {
        match self.next() {
            Message::Text(text) => serde_json::from_str(&text).unwrap(),
            other => panic!("expected text, got {other:?}"),
        }
    }

    fn call(&mut self, id: u64, method: &str, params: Value) -> (Value, Vec<Value>) {
        self.request(id, method, params);
        self.response(id)
    }

    fn request(&mut self, id: u64, method: &str, params: Value) {
        self.send(&json!({ "id": id, "method": method, "params": params }));
    }

    /// Read until the response `id`, returning it and the events before it.
    fn response(&mut self, id: u64) -> (Value, Vec<Value>) {
        let mut events = Vec::new();
        loop {
            let message = self.json();
            if message.get("id") == Some(&json!(id)) {
                return (message, events);
            }
            events.push(message);
        }
    }

    fn until(&mut self, method: &str, mut accept: impl FnMut(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            let message = self.json();
            if message["method"] == json!(method) && accept(&message["params"]) {
                return message["params"].clone();
            }
        }
        panic!("no {method} event");
    }
}

fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(Instant::now() < deadline, "condition not reached");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn b64(text: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(text)
}

fn client_open(generation: &str) -> Value {
    json!({
        "v": 0, "t": "source/open",
        "source": {
            "sourceId": "client-e2e", "generation": generation, "kind": "client", "label": "E2E Client",
            "timeOriginMs": 1_000, "capabilities": all_capabilities(),
        },
        "topics": ["*", "fetch/start"],
    })
}

/// The announced `Runtime.executionContextCreated` context of one Client source.
fn client_context(events: &[Value], source_id: &str) -> Value {
    events
        .iter()
        .filter(|e| e["method"] == json!("Runtime.executionContextCreated"))
        .map(|e| e["params"]["context"].clone())
        .find(|c| c["auxData"]["sourceId"] == json!(source_id))
        .unwrap_or_else(|| panic!("no context for {source_id} in {events:?}"))
}

fn clients(sources: &Value) -> Vec<Value> {
    sources.as_array().unwrap().iter().filter(|s| s["kind"] == json!("client")).cloned().collect()
}

#[test]
fn ingest_admits_a_client_and_feeds_network_sources_queries_and_rpc_end_to_end() {
    let _lock = hub_lock();
    let handle = start_inspector_with_options(&InspectorOptions { capture_fetch: Some(false), ..Default::default() }).unwrap();
    let endpoint = handle.endpoint.client["endpoint"].as_str().unwrap().to_string();
    let wrong = Peer::connect(&endpoint, "Sec-WebSocket-Protocol: dsh-inspector-v0-wrong\r\n");
    assert!(wrong.err().unwrap().starts_with("HTTP/1.1 403"));
    let foreign = format!("Sec-WebSocket-Protocol: {}\r\nOrigin: https://evil.test\r\n", handle.client_token());
    assert!(Peer::connect(&endpoint, &foreign).err().unwrap().starts_with("HTTP/1.1 403"));
    let accepted = format!("Sec-WebSocket-Protocol: {}\r\n", handle.client_token());
    let (mut client, head) = Peer::connect(&endpoint, &accepted).unwrap();
    assert!(head.contains(&format!("Sec-WebSocket-Protocol: {}\r\n", handle.client_token())), "{head}");

    let mut cdp = Peer::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap().0;
    let (enabled, _) = cdp.call(1, "DSHInspector.enable", json!({}));
    assert!(clients(&enabled["result"]["sources"]).is_empty());
    cdp.call(2, "Network.enable", json!({}));

    client.send(&client_open("g-1"));
    assert_eq!(client.json(), json!({ "v": 0, "t": "source/accepted", "sourceId": "client-e2e", "generation": "g-1" }));
    client.send(&json!({ "v": 0, "t": "source/replace", "sourceId": "client-e2e", "generation": "g-1", "nextSequence": 1, "records": [] }));
    let records = json!([
        { "monotonicMs": 10, "topic": "fetch/start", "payload": { "requestId": "r1", "url": "https://api.test/v1", "method": "GET", "headers": [], "hasBody": false, "wallTimeMs": 1 } },
        { "monotonicMs": 11, "topic": "fetch/response", "payload": { "requestId": "r1", "url": "https://api.test/v1", "status": 200, "statusText": "OK", "headers": [["content-type", "text/plain"]], "mimeType": "text/plain" } },
        { "monotonicMs": 12, "topic": "fetch/response-body-chunk", "payload": { "requestId": "r1", "data": b64("hello") } },
        { "monotonicMs": 13, "topic": "fetch/end", "payload": { "requestId": "r1", "capturedBytes": 5, "responseBodyTruncated": false } },
    ]);
    client.send(&append_frame("client-e2e", "g-1", 1, 0, records));
    assert_eq!(
        client.json(),
        json!({ "v": 0, "t": "source/append-acknowledged", "sourceId": "client-e2e", "generation": "g-1", "nextSequence": 5 })
    );
    let started = cdp.until("Network.requestWillBeSent", |_| true);
    assert_eq!(started["requestId"], json!("client-e2e:g-1:r1"));
    assert_eq!(started["request"]["url"], json!("https://api.test/v1"));
    cdp.until("Network.loadingFinished", |_| true);
    // Store events are published while the batch is applied; the status change follows.
    let changed = cdp.until("DSHInspector.sourcesChanged", |p| clients(&p["sources"]).first().is_some_and(|c| c["expectedSequence"] == json!(5)));
    assert_eq!(clients(&changed["sources"])[0]["label"], json!("E2E Client"));
    let (body, _) = cdp.call(3, "Network.getResponseBody", json!({ "requestId": "client-e2e:g-1:r1" }));
    assert_eq!(body["result"]["body"], json!(b64("hello")));
    let (sources, _) = cdp.call(4, "DSHInspector.getSources", json!({}));
    let client_view = &clients(&sources["result"]["sources"])[0];
    assert_eq!(client_view["capabilities"], json!(["client-runtime", "client-console", "client-sources"]));
    assert_eq!(client_view["topics"]["fetch/start"], json!(1));

    // The Worker answers the Client's Cordis tree query on the same socket.
    client.send(&json!({ "v": 0, "t": "query/request", "sourceId": "client-e2e", "generation": "g-1", "requestId": "query-1", "query": { "op": "cordis-tree/get" } }));
    let reply = client.json();
    assert_eq!((reply["t"].clone(), reply["requestId"].clone()), (json!("query/response"), json!("query-1")));
    assert_eq!(reply["outcome"]["result"]["op"], json!("cordis-tree/get"));
    assert_eq!(reply["outcome"]["result"]["tree"]["schemaVersion"], json!(0));

    // A gap asks for a replacement and is not applied.
    client.send(&append_frame("client-e2e", "g-1", 9, 0, json!([])));
    assert_eq!(
        client.json(),
        json!({
            "v": 0, "t": "source/resnapshot", "sourceId": "client-e2e", "generation": "g-1", "expectedSequence": 5,
            "reason": "expected sequence 5, received 9",
        })
    );

    // Worker -> Client Runtime round trip through the Host target's CDP session: the Client
    // context is announced on Runtime.enable and evaluation is routed to the Client.
    let (_, events) = cdp.call(6, "Runtime.enable", json!({}));
    let context = client_context(&events, "client-e2e");
    assert_eq!(context["uniqueId"], json!("dsh-client:client-e2e:g-1"));
    assert_eq!(context["origin"], json!("http://localhost:5173"));
    let console = client.json();
    assert_eq!(console["t"], json!("client-console/enable"));
    cdp.request(7, "Runtime.evaluate", json!({ "expression": "1 + 1", "contextId": context["id"], "returnByValue": true }));
    let request = client.json();
    assert!(parse_worker_source_frame(&request).is_ok());
    assert_eq!(request["t"], json!("client-runtime/request"));
    assert_eq!(request["sessionId"], console["sessionId"]);
    assert_eq!(request["command"], json!({ "op": "evaluate", "expression": "1 + 1", "returnByValue": true }));
    let result = json!({ "op": "evaluate", "completion": { "result": { "descriptor": { "type": "number", "value": 2, "description": "2" } } } });
    client.send(&runtime_response(&request, json!({ "ok": true, "result": result })));
    let ack = client.json();
    assert_eq!((ack["t"].clone(), ack["requestId"].clone()), (json!("client-runtime/response-acknowledged"), request["requestId"].clone()));
    let (evaluated, _) = cdp.response(7);
    assert_eq!(evaluated["result"], json!({ "result": { "type": "number", "value": 2, "description": "2" } }));

    // A malformed frame is rejected and closes the socket with 1008.
    let mut malformed = append_frame("client-e2e", "g-1", 5, 0, json!([]));
    malformed["extra"] = json!(true);
    client.send(&malformed);
    let message = "inspector protocol: source/append frame has unknown field \"extra\"";
    assert_eq!(client.json(), json!({ "v": 0, "t": "source/rejected", "code": "invalid-frame", "message": message }));
    match client.next() {
        Message::Close(code, reason) => assert_eq!((code, reason.as_str()), (Some(1008), message)),
        other => panic!("expected close, got {other:?}"),
    }
    // Disconnect removes the source everywhere, the Client context included.
    let destroyed = cdp.until("Runtime.executionContextDestroyed", |_| true);
    assert_eq!(destroyed["executionContextId"], context["id"]);
    cdp.until("DSHInspector.sourcesChanged", |p| clients(&p["sources"]).is_empty());
    let (sources, _) = cdp.call(5, "DSHInspector.getSources", json!({}));
    assert!(clients(&sources["result"]["sources"]).is_empty());
    let (gone, _) = cdp.call(8, "Runtime.evaluate", json!({ "expression": "1", "contextId": context["id"] }));
    assert_eq!(gone["error"]["message"], json!("Client execution context is no longer available"));
    handle.close().unwrap();
}

#[test]
fn ingest_rejects_non_json_and_times_out_then_releases_client_requests() {
    let _lock = hub_lock();
    let options = InspectorOptions { capture_fetch: Some(false), client_runtime_timeout_ms: Some(200), ..Default::default() };
    let handle = start_inspector_with_options(&options).unwrap();
    // A JSON value that is not an object is a rejected frame; text that is not JSON closes.
    let mut junk = Peer::ingest(&handle);
    junk.send(&json!("placeholder"));
    assert_eq!(junk.json()["t"], json!("source/rejected"));
    match junk.next() {
        Message::Close(code, reason) => {
            assert_eq!((code, reason.as_str()), (Some(1008), "inspector protocol: source frame must be a lossless JSON object"))
        }
        other => panic!("expected close, got {other:?}"),
    }
    let mut junk = Peer::ingest(&handle);
    ws::write_masked_text(&mut junk.stream, "{not json").unwrap();
    match junk.next() {
        Message::Close(code, reason) => assert_eq!((code, reason.as_str()), (Some(1008), "source frame must be JSON")),
        other => panic!("expected close, got {other:?}"),
    }

    let mut client = Peer::ingest(&handle);
    client.send(&client_open("g-1"));
    assert_eq!(client.json()["t"], json!("source/accepted"));
    let realms = handle.client_realms();
    wait_for(|| !realms.runtime_targets().is_empty());
    let target = realms.runtime_targets().pop().unwrap();
    let started = Instant::now();
    let caller = {
        let (realms, target) = (realms.clone(), target.clone());
        std::thread::spawn(move || {
            let command = json!({ "op": "evaluate", "expression": "new Promise(() => {})", "awaitPromise": true });
            realms.runtime_request_blocking(&target, "session-1", command)
        })
    };
    let request = client.json();
    assert_eq!(request["t"], json!("client-runtime/request"));
    let cancel = client.json();
    assert_eq!((cancel["t"].clone(), cancel["requestId"].clone()), (json!("client-runtime/cancel"), request["requestId"].clone()));
    assert_eq!(caller.join().unwrap().unwrap_err().message, "Client Runtime evaluate timed out after 200ms");
    assert!(started.elapsed() >= Duration::from_millis(200));

    // A pending catalog request is released with the endpoint's stop reason.
    let source = target.source.descriptor.clone();
    let pending = {
        let realms = realms.clone();
        std::thread::spawn(move || realms.source_request_blocking(&source, "sources-1", json!({ "op": "list-scripts" })))
    };
    assert_eq!(client.json()["t"], json!("client-sources/request"));
    handle.close().unwrap();
    assert_eq!(pending.join().unwrap().unwrap_err().message, "Client source closed: Client ingest endpoint stopped");
}

// ---- the Client realm through the Host page target (realm-sessions.ts, runtime, debugger, dom) ----

/// A Client Cordis tree: root Context `c0` owning one Fiber (`f<uid>` > Context `c<uid>`) per uid.
fn cordis_tree(source_id: &str, revision: u64, fibers: &[u64]) -> Value {
    let children: Vec<Value> = fibers
        .iter()
        .map(|uid| {
            json!({ "kind": "fiber", "objectHandle": format!("f{uid}"), "uid": uid,
                "children": [{ "kind": "context", "objectHandle": format!("c{uid}"), "children": [] }] })
        })
        .collect();
    json!({
        "schemaVersion": 0, "revision": revision, "objectRegistryId": format!("reg-{source_id}"), "truncated": false,
        "root": { "kind": "context", "objectHandle": "c0", "children": children },
    })
}

/// Admit one Client with every capability and publish its Cordis tree as retained state.
fn open_client(handle: &InspectorHandle, source_id: &str, tree: Value) -> Peer {
    let mut client = Peer::ingest(handle);
    client.send(&json!({
        "v": 0, "t": "source/open",
        "source": {
            "sourceId": source_id, "generation": "g-1", "kind": "client", "label": source_id,
            "timeOriginMs": 1_000, "capabilities": all_capabilities(),
        },
        "topics": ["*"],
    }));
    assert_eq!(client.json()["t"], json!("source/accepted"));
    let records = json!([{ "monotonicMs": 1, "topic": "cordis/tree", "payload": tree }]);
    client.send(&json!({ "v": 0, "t": "source/replace", "sourceId": source_id, "generation": "g-1", "nextSequence": 1, "records": records }));
    client
}

fn source_response(request: &Value, result: Value) -> Value {
    json!({
        "v": 0, "t": "client-sources/response", "sourceId": request["sourceId"], "generation": request["generation"],
        "sessionId": request["sessionId"], "requestId": request["requestId"], "outcome": { "ok": true, "result": result },
    })
}

/// Answer one `client-runtime/request` and consume its acknowledgement.
fn answer_runtime(client: &mut Peer, request: &Value, result: Value) {
    client.send(&runtime_response(request, json!({ "ok": true, "result": result })));
    let ack = client.json();
    assert_eq!((ack["t"].clone(), ack["requestId"].clone()), (json!("client-runtime/response-acknowledged"), request["requestId"].clone()));
}

fn retained_clients(handle: &InspectorHandle) -> usize {
    handle.service().cordis_tree()["clients"].as_array().map_or(0, Vec::len)
}

#[test]
fn host_target_routes_runtime_console_sources_and_cleanup_to_the_selected_client() {
    let _lock = hub_lock();
    let handle = start_inspector_with_options(&InspectorOptions { capture_fetch: Some(false), ..Default::default() }).unwrap();
    let mut a = open_client(&handle, "client-a", cordis_tree("client-a", 1, &[1]));
    let mut b = open_client(&handle, "client-b", cordis_tree("client-b", 1, &[]));
    wait_for(|| retained_clients(&handle) == 2);
    let url = format!("{}?clientSourceId=client-a", handle.endpoint.web_socket_debugger_url);
    let mut cdp = Peer::connect(&url, "").unwrap().0;

    // Runtime.enable announces the Host context and the selected Client only.
    let (enabled, events) = cdp.call(1, "Runtime.enable", json!({}));
    assert_eq!(enabled["result"], json!({}));
    assert_eq!(events[0]["params"]["context"]["auxData"]["isDefault"], json!(true));
    let created = events.iter().filter(|e| e["method"] == json!("Runtime.executionContextCreated")).count();
    assert_eq!(created, 2, "{events:?}");
    let context = client_context(&events, "client-a");
    assert_eq!(context["name"], json!("Client \u{2014} client-a"));
    assert_eq!(context["auxData"]["type"], json!("dsh-client"));
    let context_id = context["id"].clone();
    let console = a.json();
    assert_eq!(console["t"], json!("client-console/enable"));
    let runtime_session = console["sessionId"].clone();

    // Client Console reaches this connection in the Client context.
    a.send(&json!({
        "v": 0, "t": "client-console/event", "sourceId": "client-a", "generation": "g-1", "sessionId": runtime_session,
        "event": { "type": "console-api", "event": { "type": "log", "arguments": [{ "descriptor": { "type": "string", "value": "from client" } }], "timestamp": 5 } },
    }));
    let logged = cdp.until("Runtime.consoleAPICalled", |p| p["executionContextId"] == context_id);
    assert_eq!(logged["args"], json!([{ "type": "string", "value": "from client" }]));

    // Evaluation round-trips through /ingest; a semantic reference is presented as its node.
    cdp.request(2, "Runtime.evaluate", json!({ "expression": "probe", "contextId": context_id, "objectGroup": "console" }));
    let request = a.json();
    assert_eq!(request["sessionId"], runtime_session);
    assert_eq!(request["command"], json!({ "op": "evaluate", "expression": "probe", "objectGroup": "console" }));
    let object = json!({
        "descriptor": { "type": "object", "className": "Object", "description": "Object" }, "object": { "handle": "h-1" },
        "semanticReference": { "registryId": "reg-client-a", "handle": "f1" },
    });
    answer_runtime(&mut a, &request, json!({ "op": "evaluate", "completion": { "result": object } }));
    let (evaluated, _) = cdp.response(2);
    let remote = evaluated["result"]["result"].clone();
    let object_id = remote["objectId"].as_str().unwrap().to_string();
    assert!(object_id.starts_with("runtime:"), "{remote}");
    assert_eq!(
        (remote["subtype"].clone(), remote["className"].clone(), remote["description"].clone()),
        (json!("node"), json!("Fiber"), json!("<fiber uid=\"1\">"))
    );

    // Object methods route by the connection-scoped object id.
    cdp.request(3, "Runtime.getProperties", json!({ "objectId": object_id, "ownProperties": true }));
    let request = a.json();
    assert_eq!(request["command"], json!({ "op": "get-properties", "ownProperties": true, "handle": "h-1" }));
    let property = json!({ "name": "uid", "value": { "descriptor": { "type": "number", "value": 1, "description": "1" } }, "configurable": true, "enumerable": true });
    answer_runtime(&mut a, &request, json!({ "op": "get-properties", "properties": [property] }));
    let (properties, _) = cdp.response(3);
    assert_eq!(properties["result"]["result"][0]["value"], json!({ "type": "number", "value": 1, "description": "1" }));
    let (node, _) = cdp.call(4, "DOM.requestNode", json!({ "objectId": object_id }));
    assert!(node["result"]["nodeId"].as_u64().is_some_and(|id| id > 0), "{node}");

    // The native Host context keeps its explicit error.
    let (host, _) = cdp.call(5, "Runtime.evaluate", json!({ "expression": "1" }));
    assert!(host["error"]["message"].as_str().unwrap().contains("native Rust"), "{host}");

    // Read-only Sources: the catalog on Debugger.enable, content in bounded chunks.
    cdp.request(6, "Debugger.enable", json!({}));
    let list = a.json();
    assert_eq!((list["t"].clone(), list["command"].clone()), (json!("client-sources/request"), json!({ "op": "list-scripts" })));
    let source_session = list["sessionId"].clone();
    assert_ne!(source_session, runtime_session);
    let script = json!({ "scriptKey": "app", "url": "http://localhost:5173/app.js", "hash": "h1", "startLine": 0, "startColumn": 0, "endLine": 2, "endColumn": 0 });
    a.send(&source_response(&list, json!({ "op": "list-scripts", "scripts": [script] })));
    let (debugger, events) = cdp.response(6);
    assert_eq!(debugger["result"], json!({}));
    let parsed = events.iter().find(|e| e["method"] == json!("Debugger.scriptParsed")).expect("scriptParsed")["params"].clone();
    assert_eq!(parsed["scriptId"], json!(format!("client:{}:1", context_id.as_i64().unwrap().unsigned_abs())));
    assert_eq!((parsed["url"].clone(), parsed["executionContextId"].clone()), (json!("http://localhost:5173/app.js"), context_id.clone()));
    cdp.request(7, "Debugger.getScriptSource", json!({ "scriptId": parsed["scriptId"] }));
    let chunk = a.json();
    let (chunk_bytes, _) = handle.client_realms().source_chunk_limits();
    assert_eq!(
        chunk["command"],
        json!({ "op": "get-content-chunk", "scriptKey": "app", "content": "source", "offset": 0, "maxBytes": chunk_bytes })
    );
    let text = "console.log('app')\n";
    a.send(&source_response(&chunk, json!({
        "op": "get-content-chunk", "scriptKey": "app", "content": "source", "available": true, "offset": 0,
        "nextOffset": text.len(), "data": b64(text), "eof": true,
    })));
    let (source, _) = cdp.response(7);
    assert_eq!(source["result"]["scriptSource"], json!(text));
    let (breakpoint, _) = cdp.call(8, "Debugger.setBreakpointByUrl", json!({ "url": "http://localhost:5173/app.js", "lineNumber": 0 }));
    assert_eq!(breakpoint["error"]["message"], json!("Client native debugging is unavailable"));
    let (paused, _) = cdp.call(9, "Debugger.pause", json!({}));
    assert_eq!(paused["error"]["message"], json!("Debugger.pause is unsupported by every active realm"));

    // Closing the connection closes its Client sessions and drops its subscriptions.
    let realms = handle.client_realms();
    assert_eq!(realms.console_subscription_count(), 1);
    ws::write_close(&mut cdp.stream, Some(1000), "", true).unwrap();
    let closed: Vec<(Value, Value)> = (0..3).map(|_| a.json()).map(|f| (f["t"].clone(), f["sessionId"].clone())).collect();
    assert_eq!(
        closed,
        vec![
            (json!("client-console/disable"), runtime_session.clone()),
            (json!("client-sources/session-closed"), source_session),
            (json!("client-runtime/session-closed"), runtime_session),
        ]
    );
    wait_for(|| handle.hub().session_count() == 0);
    assert_eq!(realms.console_subscription_count(), 0);
    handle.close().unwrap();
    // The unselected Client never heard from this connection.
    while let Ok(message) = ws::read_message(&mut b.stream, 1 << 26, false) {
        match message {
            Message::Text(text) => assert!(!text.contains("\"client-"), "{text}"),
            Message::Close(..) => break,
            _ => {}
        }
    }
}

#[test]
fn host_target_follows_client_admission_and_projects_the_cordis_elements_tree() {
    let _lock = hub_lock();
    let handle = start_inspector_with_options(&InspectorOptions { capture_fetch: Some(false), ..Default::default() }).unwrap();
    let mut a = open_client(&handle, "client-a", cordis_tree("client-a", 1, &[1]));
    wait_for(|| retained_clients(&handle) == 1);
    let mut cdp = Peer::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap().0;
    let (_, events) = cdp.call(1, "Runtime.enable", json!({}));
    client_context(&events, "client-a");
    assert_eq!(a.json()["t"], json!("client-console/enable"));

    // #document > host, clients > client > Context, three levels deep.
    let (document, _) = cdp.call(2, "DOM.getDocument", json!({}));
    let root = document["result"]["root"].clone();
    assert_eq!((root["nodeName"].clone(), root["documentURL"].clone()), (json!("#document"), json!("dsh://cordis")));
    let clients_node = root["children"][1].clone();
    assert_eq!(clients_node["localName"], json!("clients"));
    let client_node = clients_node["children"][0].clone();
    assert_eq!((client_node["nodeName"].clone(), client_node["attributes"].clone()), (json!("CLIENT"), json!([])));
    let context_node = client_node["children"][0].clone();
    assert_eq!((context_node["localName"].clone(), context_node["childNodeCount"].clone()), (json!("context"), json!(1)));
    assert!(context_node.get("children").is_none(), "{context_node}");

    // A Client admitted later is announced live, and its tree is inserted.
    let mut b = open_client(&handle, "client-b", cordis_tree("client-b", 1, &[]));
    let created = cdp.until("Runtime.executionContextCreated", |p| p["context"]["auxData"]["sourceId"] == json!("client-b"));
    let context_b = created["context"]["id"].clone();
    assert_eq!(b.json()["t"], json!("client-console/enable"));
    let inserted = cdp.until("DOM.childNodeInserted", |_| true);
    assert_eq!((inserted["parentNodeId"].clone(), inserted["previousNodeId"].clone()), (clients_node["nodeId"].clone(), client_node["nodeId"].clone()));
    assert_eq!(inserted["node"]["nodeName"], json!("CLIENT"));
    let client_b_node = inserted["node"]["nodeId"].clone();

    // A new revision below a collapsed Context only updates its child count; expanding it
    // delivers the children.
    let records = json!([{ "monotonicMs": 2, "topic": "cordis/tree", "payload": cordis_tree("client-a", 2, &[1, 2]) }]);
    a.send(&append_frame("client-a", "g-1", 1, 0, records));
    assert_eq!(a.json()["t"], json!("source/append-acknowledged"));
    let counted = cdp.until("DOM.childNodeCountUpdated", |_| true);
    assert_eq!(counted, json!({ "nodeId": context_node["nodeId"], "childNodeCount": 2 }));
    let (_, events) = cdp.call(3, "DOM.requestChildNodes", json!({ "nodeId": context_node["nodeId"] }));
    let set = events.iter().find(|e| e["method"] == json!("DOM.setChildNodes")).expect("setChildNodes");
    let fibers = set["params"]["nodes"].as_array().unwrap().clone();
    assert_eq!(fibers.len(), 2);
    assert_eq!((fibers[1]["localName"].clone(), fibers[1]["attributes"].clone()), (json!("fiber"), json!(["uid", "2"])));
    let fiber_id = fibers[1]["nodeId"].clone();

    // DOM.resolveNode evaluates the realm-registry lookup in the owning Client.
    cdp.request(4, "DOM.resolveNode", json!({ "nodeId": fiber_id, "objectGroup": "dom" }));
    let request = a.json();
    let expression = "globalThis[Symbol.for(\"dsh.inspector.realm-object-registries\")]?.get(\"reg-client-a\")?.resolve(\"f2\")";
    assert_eq!(request["command"], json!({ "op": "evaluate", "expression": expression, "generatePreview": true, "objectGroup": "dom" }));
    let object = json!({ "descriptor": { "type": "object", "className": "Object", "description": "Object" }, "object": { "handle": "h-f2" } });
    answer_runtime(&mut a, &request, json!({ "op": "evaluate", "completion": { "result": object } }));
    let (resolved, _) = cdp.response(4);
    let resolved = resolved["result"]["object"].clone();
    assert_eq!(
        (resolved["subtype"].clone(), resolved["className"].clone(), resolved["description"].clone()),
        (json!("node"), json!("Fiber"), json!("<fiber uid=\"2\">"))
    );
    let (node, _) = cdp.call(5, "DOM.requestNode", json!({ "objectId": resolved["objectId"] }));
    assert_eq!(node["result"]["nodeId"], fiber_id);

    // Releasing the group forwards to the Client and unbinds the node.
    cdp.request(6, "Runtime.releaseObjectGroup", json!({ "objectGroup": "dom" }));
    let release = a.json();
    assert_eq!(release["command"], json!({ "op": "release-object-group", "objectGroup": "dom" }));
    answer_runtime(&mut a, &release, json!({ "op": "release-object-group" }));
    let (released, _) = cdp.response(6);
    assert_eq!(released["result"], json!({}));
    let (unbound, _) = cdp.call(7, "DOM.requestNode", json!({ "objectId": resolved["objectId"] }));
    assert_eq!(unbound["error"]["message"], json!("RemoteObject is not a current Cordis node"));
    let (read_only, _) = cdp.call(8, "DOM.removeNode", json!({ "nodeId": fiber_id }));
    assert_eq!(read_only["error"]["message"], json!("Cordis DOM projection is read-only"));

    // A disconnected Client keeps its tree as disconnected and loses its context.
    drop(b);
    let marked = cdp.until("DOM.attributeModified", |_| true);
    assert_eq!(marked, json!({ "nodeId": client_b_node, "name": "disconnected", "value": "" }));
    let destroyed = cdp.until("Runtime.executionContextDestroyed", |_| true);
    assert_eq!(destroyed["executionContextId"], context_b);
    let (gone, _) = cdp.call(9, "Runtime.evaluate", json!({ "expression": "1", "contextId": context_b }));
    assert_eq!(gone["error"]["message"], json!("Client execution context is no longer available"));

    // Runtime.disable unsubscribes Console and closes the Client Runtime session.
    cdp.call(10, "Runtime.disable", json!({}));
    assert_eq!(a.json()["t"], json!("client-console/disable"));
    assert_eq!(a.json()["t"], json!("client-runtime/session-closed"));
    handle.close().unwrap();
}
