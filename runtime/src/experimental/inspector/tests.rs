//! Translations of `shared-validation`, `source-buffer`, `event-source`, `network`,
//! `worker-lifecycle` and `port-selection` host specs, plus hub tests driven by a CDP client.

use super::admission::{Admission, AdmissionRequest, InspectorAdmission, InspectorPeer, Transport};
use super::buffer::*;
use super::capture::{self, observe_request_on, CaptureLimits, RequestStart};
use super::client_bridge::{ClientAttachment, ClientCdpBridge, ClientTarget, EventSink, Reply};
use super::config::*;
use super::console::{console_api, ConsoleLevel};
use super::cordis::parse_cordis_tree_snapshot;
use super::event_source::{EventSourceMessage, EventSourceParser};
use super::json::*;
use super::network_domain::{NetworkDomain, NetworkSink};
use super::network_store::*;
use super::server::{
    asset_path, read_client_selection, read_head_for_test, start_inspector_with_options, InspectorHandle, Outbound, SessionSink,
    MAX_CONNECTIONS,
};
use super::source::HostSource;
use super::ws::{self, Message};
use base64::Engine;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicUsize;
use std::sync::{mpsc, Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

fn b64(text: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(text)
}

// ---- shared-validation.host.spec.ts ----

#[test]
fn json_values_accept_lossless_categories_and_measure_utf8() {
    for value in [json!(null), json!("text"), json!(true), json!(1), json!([1, "two"]), json!({ "nested": [false] })] {
        assert!(is_json_value(&value));
    }
    assert_eq!(json_byte_length(&json!({ "value": "好" })), "{\"value\":\"好\"}".len());
    assert!(require_json_object(&json!({ "value": 1 }), "payload").is_ok());
}

#[test]
fn json_values_reject_negative_zero_and_non_objects() {
    assert!(!is_json_value(&json!(-0.0)));
    assert!(!is_json_value(&json!({ "nested": [-0.0] })));
    assert_eq!(require_json_object(&json!([]), "payload").unwrap_err(), "inspector protocol: payload must be a JSON object");
}

#[test]
fn exact_field_readers_accept_declared_and_reject_others() {
    let record = json!({ "text": "value", "enabled": true, "timeout": 0 });
    let map = exact_object(&record, &["text", "enabled", "timeout"], "record").unwrap();
    assert_eq!(optional_string(map, "text").unwrap(), Some("value".into()));
    assert_eq!(optional_boolean(map, "enabled").unwrap(), Some(true));
    assert_eq!(optional_non_negative_number(map, "timeout").unwrap(), Some(0.0));
    let empty = serde_json::Map::new();
    assert_eq!(optional_string(&empty, "text").unwrap(), None);
    assert_eq!(wire_id(&json!("probe"), "probeId").unwrap(), "probe");

    assert!(exact_object(&json!([]), &[], "record").unwrap_err().contains("record must be an object"));
    assert!(exact_object(&json!({ "extra": true }), &[], "record").unwrap_err().contains("unknown field"));
    assert!(wire_id(&json!(1), "probeId").unwrap_err().contains("probeId must be a string"));
    assert!(inspector_id("", "probeId").unwrap_err().contains("1 to 256 characters"));
    assert!(inspector_id(&"x".repeat(257), "probeId").unwrap_err().contains("1 to 256 characters"));
    let wrong = json!({ "text": 1, "enabled": 1 });
    assert!(optional_string(wrong.as_object().unwrap(), "text").unwrap_err().contains("text must be a string"));
    assert!(optional_boolean(wrong.as_object().unwrap(), "enabled").unwrap_err().contains("enabled must be a boolean"));
    for timeout in [json!("1"), json!(-1)] {
        let value = json!({ "timeout": timeout });
        assert!(optional_non_negative_number(value.as_object().unwrap(), "timeout").unwrap_err().contains("non-negative finite number"));
    }
}

// ---- source-buffer.host.spec.ts ----

fn buffer(max_queued_records: usize, max_queued_bytes: usize, max_records_per_frame: usize, max_frame_bytes: usize) -> InspectorSourceBuffer {
    InspectorSourceBuffer::new(InspectorSourceBufferOptions {
        topics: vec!["*".into()],
        max_queued_records,
        max_queued_bytes,
        max_records_per_frame,
        max_frame_bytes,
    })
}

#[test]
fn buffer_absorbs_pre_replacement_queue_loss_exactly_once() {
    let mut records = buffer(1, 32_768, 8, 32_768);
    assert_eq!(records.replacement("s", "g").next_sequence, 1);
    records.publish("test/event", json!({ "ordinal": 1 }), 1.0).unwrap();
    records.publish("test/event", json!({ "ordinal": 2 }), 2.0).unwrap();
    let replacement = records.replacement("s", "g");
    assert_eq!((replacement.next_sequence, replacement.records.len()), (2, 0));
    let batch = records.take_batch("s", "g").unwrap();
    assert_eq!((batch.first_sequence, batch.dropped_before), (2, 0));
    assert_eq!(batch.records[0].payload, json!({ "ordinal": 2 }));
}

#[test]
fn buffer_validates_records_before_enqueueing() {
    let mut records = buffer(2, 32_768, 8, 32_768);
    assert!(records.publish("", json!({}), 1.0).unwrap_err().contains("topic must contain 1 to 128 characters"));
    assert!(records.publish(&"x".repeat(129), json!({}), 1.0).unwrap_err().contains("1 to 128"));
    let mut declared = InspectorSourceBuffer::new(InspectorSourceBufferOptions {
        topics: vec!["declared".into()],
        max_queued_records: 2,
        max_queued_bytes: 32_768,
        max_records_per_frame: 8,
        max_frame_bytes: 32_768,
    });
    assert!(declared.publish("undeclared", json!({}), 1.0).unwrap_err().contains("source does not declare topic"));
    assert!(records.publish("test/event", json!({}), f64::NAN).unwrap_err().contains("monotonicMs must be finite"));
    assert!(records.publish("test/event", json!(-0.0), 1.0).unwrap_err().contains("lossless JSON data"));
}

#[test]
fn buffer_rejects_oversized_state_without_replacing_the_previous_value() {
    let mut records = buffer(4, 32_768, 8, 4_300);
    records.set_state("state", json!({ "value": "kept" }), 1.0).unwrap();
    let big = json!({ "value": "x".repeat(1_000) });
    assert!(records.set_state("state", big.clone(), 2.0).unwrap_err().contains("exceeds the source-frame byte limit"));
    assert!(records.set_state("other", big, 3.0).unwrap_err().contains("exceeds the source-frame byte limit"));
    let replacement = records.replacement("s", "g");
    assert_eq!(replacement.records, vec![InspectorRecordInput {
        monotonic_ms: 1.0,
        topic: "state".into(),
        payload: json!({ "value": "kept" }),
    }]);
}

#[test]
fn buffer_accepts_a_state_payload_at_its_budget_with_the_largest_envelope() {
    let max_frame_bytes = 8_192;
    let budget = max_state_payload_bytes(max_frame_bytes as u64) as usize;
    let topic = "\u{0001}".repeat(128);
    let payload = Value::String("x".repeat(budget - 2));
    assert_eq!(json_byte_length(&payload), budget);
    let mut records = buffer(4, 32_768, 8, max_frame_bytes);
    records.set_state(&topic, payload, -f64::MAX).unwrap();
    let frame = records.replacement("source-buffer-test", "generation-buffer-test").to_json();
    assert!(json_byte_length(&frame) <= max_frame_bytes);
}

#[test]
fn resolver_rejects_a_frame_limit_without_state_budget() {
    assert_eq!(max_state_payload_bytes(5_121), 1);
    let ok = InspectorOptions { max_source_frame_bytes: Some(5_121), max_body_chunk_bytes: Some(1), ..Default::default() };
    assert_eq!(resolve_inspector_options(&ok).unwrap().max_source_frame_bytes, 5_121);
    let small = InspectorOptions { max_source_frame_bytes: Some(5_120), max_body_chunk_bytes: Some(1), ..Default::default() };
    assert_eq!(resolve_inspector_options(&small).unwrap_err(), "inspector: maxSourceFrameBytes cannot carry a Cordis tree snapshot");
}

#[test]
fn buffer_splits_frames_at_record_byte_and_sequence_gaps() {
    let mut records = buffer(10, 32_768, 2, 4_300);
    assert!(!records.has_pending());
    records.publish("test/event", json!({ "value": "a".repeat(40) }), 1.0).unwrap();
    records.publish("test/event", json!({ "value": "x".repeat(1_000) }), 2.0).unwrap();
    records.publish("test/event", json!({ "value": "b".repeat(40) }), 3.0).unwrap();
    assert!(records.has_pending());
    let first = records.take_batch("s", "g").unwrap();
    assert_eq!((first.first_sequence, first.records.len(), first.records[0].monotonic_ms), (1, 1, 1.0));
    let second = records.take_batch("s", "g").unwrap();
    assert_eq!((second.first_sequence, second.dropped_before, second.records[0].monotonic_ms), (3, 1, 3.0));
    assert!(records.take_batch("s", "g").is_none());
    records.publish("test/event", json!({ "ordinal": 4 }), 4.0).unwrap();
    records.discard_pending();
    assert!(!records.has_pending());

    let mut byte_split = buffer(10, 32_768, 8, 4_300);
    byte_split.publish("test/event", json!({ "value": "a".repeat(100) }), 1.0).unwrap();
    byte_split.publish("test/event", json!({ "value": "b".repeat(100) }), 2.0).unwrap();
    assert_eq!(byte_split.take_batch("s", "g").unwrap().records.len(), 1);
    assert_eq!(byte_split.take_batch("s", "g").unwrap().records.len(), 1);
}

#[test]
fn buffer_drops_queued_records_against_the_byte_limit() {
    let mut records = buffer(10, 120, 8, 32_768);
    records.publish("test/event", json!({ "value": "a".repeat(40) }), 1.0).unwrap();
    records.publish("test/event", json!({ "value": "b".repeat(40) }), 2.0).unwrap();
    let batch = records.take_batch("s", "g").unwrap();
    assert_eq!((batch.first_sequence, batch.dropped_before, batch.records[0].monotonic_ms), (2, 1, 2.0));
}

// ---- configuration (controller.ts + index.ts Config) ----

#[test]
fn configuration_keeps_the_original_defaults_and_checks() {
    let library = resolve_inspector_options(&InspectorOptions::default()).unwrap();
    assert_eq!((library.host.as_str(), library.port, library.capture_fetch), ("127.0.0.1", 0, true));
    assert_eq!(library.max_request_body_bytes, 8 * 1024 * 1024);
    assert_eq!(library.max_response_body_bytes, 32 * 1024 * 1024);
    assert_eq!(library.max_body_chunk_bytes, 48 * 1024);
    assert_eq!(library.max_journal_bytes, 256 * 1024 * 1024);
    assert_eq!((library.max_retained_requests, library.max_source_frame_bytes), (2_000, 128 * 1024));
    assert_eq!((library.startup_timeout_ms, library.stop_timeout_ms), (10_000, 5_000));
    assert_eq!((library.max_cordis_nodes, library.max_disconnected_cordis_trees), (2_048, 8));
    let plugin = parse_plugin_config(&json!({})).unwrap();
    assert_eq!(plugin.port, PLUGIN_DEFAULT_PORT);
    assert!(parse_plugin_config(&json!({ "host": "0.0.0.0" })).is_err());
    assert!(parse_plugin_config(&json!({ "port": 65_536 })).is_err());
    assert!(parse_plugin_config(&json!({ "maxJournalBytes": 0 })).is_err());
    assert_eq!(parse_plugin_config(&json!({ "maxDisconnectedCordisTrees": 0 })).unwrap().max_disconnected_cordis_trees, 0);
    let chunk = InspectorOptions { max_body_chunk_bytes: Some(128 * 1024), ..Default::default() };
    assert_eq!(resolve_inspector_options(&chunk).unwrap_err(), "inspector: maxSourceFrameBytes cannot carry one base64 body chunk");
    let reconnect = InspectorOptions { client_reconnect_base_ms: Some(10), client_reconnect_max_ms: Some(5), ..Default::default() };
    assert!(resolve_inspector_options(&reconnect).unwrap_err().contains("clientReconnectMaxMs"));
    let origin = InspectorOptions { client_origins: Some(vec!["https://example.test/".into()]), ..Default::default() };
    assert!(resolve_inspector_options(&origin).unwrap_err().contains("client origin must be canonical"));
    let zero = InspectorOptions { max_queued_records: Some(0), ..Default::default() };
    assert_eq!(resolve_inspector_options(&zero).unwrap_err(), "inspector: maxQueuedRecords must be a positive safe integer");
}

// ---- event-source.host.spec.ts ----

#[test]
fn event_source_preserves_state_across_chunks_crlf_and_utf8_boundaries() {
    let mut parser = EventSourceParser::new();
    assert!(parser.push(b": ignored\rid:first\revent: update\rdata: one\r").is_empty());
    let unicode = "\ndata: two 你\r\n\r\n".as_bytes();
    let split = unicode.iter().position(|b| *b == 0xe4).unwrap() + 1;
    assert!(parser.push(&unicode[..split]).is_empty());
    assert_eq!(parser.push(&unicode[split..]), vec![EventSourceMessage {
        event_name: "update".into(),
        event_id: "first".into(),
        data: "one\ntwo 你".into(),
    }]);
}

#[test]
fn event_source_retains_valid_ids_and_emits_empty_data() {
    let mut parser = EventSourceParser::new();
    assert!(parser.push(b"retry: 1000\nunknown\n\n").is_empty());
    let messages = parser.push(b"id: stable\ndata: value\n\nid: bad\0id\ndata:\n\n");
    let ids: Vec<(&str, &str, &str)> = messages.iter().map(|m| (m.event_name.as_str(), m.event_id.as_str(), m.data.as_str())).collect();
    assert_eq!(ids, vec![("message", "stable", "value"), ("message", "stable", "")]);
}

#[test]
fn event_source_consumes_one_leading_bom_even_split_across_chunks() {
    let mut whole = EventSourceParser::new();
    let messages = whole.push("\u{FEFF}data: first\n\n".as_bytes());
    assert_eq!(messages.iter().map(|m| m.data.as_str()).collect::<Vec<_>>(), vec!["first"]);
    let mut split = EventSourceParser::new();
    assert!(split.push(&[0xef]).is_empty());
    assert!(split.push(&[0xbb]).is_empty());
    let messages = split.push(b"\xbfdata: first\n\n");
    assert_eq!(messages.iter().map(|m| m.data.as_str()).collect::<Vec<_>>(), vec!["first"]);
    // Only the stream's first code point is a BOM; a later one is part of the field name.
    assert!(split.push("\u{FEFF}data: second\n\n".as_bytes()).is_empty());
}

// ---- network.host.spec.ts ----

#[derive(Default)]
struct Recorder(Mutex<Vec<(String, Value)>>);
impl NetworkSink for Recorder {
    fn send_event(&self, method: &str, params: Value) {
        self.0.lock().unwrap().push((method.into(), params));
    }
}
impl Recorder {
    fn methods(&self) -> Vec<String> {
        self.0.lock().unwrap().iter().map(|(m, _)| m.clone()).collect()
    }
    fn last(&self, method: &str) -> Option<Value> {
        self.0.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
    }
}

fn source() -> SourceDescriptor {
    SourceDescriptor {
        source_id: "host-network".into(),
        generation: "network-generation".into(),
        kind: "host".into(),
        label: "Host".into(),
        time_origin_ms: 0.0,
    }
}

fn rec(sequence: u64, topic: &str, payload: Value) -> IngestedRecord {
    IngestedRecord { sequence, monotonic_ms: sequence as f64, topic: topic.into(), payload }
}

fn request_records(local: &str, body: &str) -> Vec<IngestedRecord> {
    vec![
        rec(1, "fetch/start", json!({ "requestId": local, "url": "https://example.test/", "method": "GET", "headers": [], "hasBody": false, "wallTimeMs": 1 })),
        rec(2, "fetch/response", json!({ "requestId": local, "url": "https://example.test/", "status": 200, "statusText": "OK", "headers": [], "mimeType": "text/plain" })),
        rec(3, "fetch/response-body-chunk", json!({ "requestId": local, "data": b64(body) })),
        rec(4, "fetch/end", json!({ "requestId": local, "capturedBytes": body.len(), "responseBodyTruncated": false })),
    ]
}

fn request_id(local: &str) -> Value {
    json!(format!("host-network:network-generation:{local}"))
}

fn params(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().cloned().unwrap()
}

#[test]
fn network_bounds_incomplete_bodies_and_marks_the_prefix_truncated() {
    let sink = Arc::new(Recorder::default());
    let mut network = NetworkDomain::new(NetworkStore::new(10, 4));
    network.enable(1, sink.clone());
    network.append(&source(), &request_records("first", "abcdef"));
    let response = network.handle("Network.getResponseBody", &params(json!({ "requestId": request_id("first") })), 1, sink.clone()).unwrap();
    assert_eq!(response, json!({ "body": b64("abcd"), "base64Encoded": true, "dshInspectorTruncated": true }));
    let data = sink.last("Network.dataReceived").unwrap();
    assert_eq!((data["dataLength"].clone(), data["encodedDataLength"].clone()), (json!(6), json!(6)));
    assert!(data.get("data").is_none());

    // A body still streaming (no fetch/end) is bounded the same way and stays active.
    let mut open = NetworkDomain::new(NetworkStore::new(10, 4));
    open.enable(1, sink.clone());
    open.append(&source(), &request_records("open", "uvwxyz")[..3]);
    let partial = open.handle("Network.getResponseBody", &params(json!({ "requestId": request_id("open") })), 1, sink.clone()).unwrap();
    assert_eq!(partial, json!({ "body": b64("uvwx"), "base64Encoded": true, "dshInspectorTruncated": true }));
    let finished = sink.0.lock().unwrap().iter().filter(|(m, _)| m == "Network.loadingFinished").count();
    assert_eq!(finished, 1, "only the completed fixture finished");
}

#[test]
fn network_evicts_completed_requests_before_retaining_a_later_body() {
    let sink: Arc<dyn NetworkSink> = Arc::new(Recorder::default());
    let mut network = NetworkDomain::new(NetworkStore::new(10, 4));
    network.append(&source(), &request_records("first", "aaaa"));
    network.append(&source(), &request_records("second", "bbbb"));
    let missing = network.handle("Network.getResponseBody", &params(json!({ "requestId": request_id("first") })), 1, sink.clone());
    assert!(missing.unwrap_err().contains("No resource with given identifier"));
    let second = network.handle("Network.getResponseBody", &params(json!({ "requestId": request_id("second") })), 1, sink).unwrap();
    assert_eq!(second, json!({ "body": b64("bbbb"), "base64Encoded": true, "dshInspectorTruncated": false }));
}

#[test]
fn network_streams_later_chunks_only_to_sessions_that_opted_in() {
    let first = Arc::new(Recorder::default());
    let second = Arc::new(Recorder::default());
    let mut network = NetworkDomain::new(NetworkStore::new(10, 1_024));
    network.enable(1, first.clone());
    network.enable(2, second.clone());
    let records = request_records("stream", "data: first\n\n");
    network.append(&source(), &records[..2]);
    let id = params(json!({ "requestId": request_id("stream") }));
    assert_eq!(network.handle("Network.streamResourceContent", &id, 1, first.clone()).unwrap(), json!({ "bufferedData": "" }));
    network.append(&source(), &records[2..3]);
    assert_eq!(first.last("Network.dataReceived").unwrap()["data"], json!(b64("data: first\n\n")));
    assert!(second.last("Network.dataReceived").unwrap().get("data").is_none());
    assert_eq!(network.handle("Network.streamResourceContent", &id, 2, second.clone()).unwrap(), json!({ "bufferedData": b64("data: first\n\n") }));
    let later = b64("data: second\n\n");
    network.append(&source(), &[rec(4, "fetch/response-body-chunk", json!({ "requestId": "stream", "data": later }))]);
    assert_eq!(first.last("Network.dataReceived").unwrap()["data"], json!(later));
    assert_eq!(second.last("Network.dataReceived").unwrap()["data"], json!(later));
}

#[test]
fn network_projects_and_replays_server_sent_events() {
    // Source ids differ from the synthetic per-request ids ("1", "2") the projection emits.
    let first = "id: alpha\ndata: first\n\n";
    let second = "id: beta\nevent: update\ndata: second\ndata: line\n\n";
    let records = vec![
        rec(1, "fetch/start", json!({ "requestId": "events", "url": "https://example.test/events", "method": "GET", "headers": [], "hasBody": false, "wallTimeMs": 1 })),
        rec(2, "fetch/response", json!({ "requestId": "events", "url": "https://example.test/events", "status": 200, "statusText": "OK", "headers": [["content-type", "text/event-stream; charset=utf-8"]], "mimeType": "TEXT/EVENT-STREAM" })),
        rec(3, "fetch/response-body-chunk", json!({ "requestId": "events", "data": b64(first) })),
        rec(4, "fetch/response-body-chunk", json!({ "requestId": "events", "data": b64(second) })),
        rec(5, "fetch/end", json!({ "requestId": "events", "capturedBytes": first.len() + second.len(), "responseBodyTruncated": false })),
    ];
    let live = Arc::new(Recorder::default());
    let mut network = NetworkDomain::new(NetworkStore::new(10, 1_024));
    network.enable(1, live.clone());
    network.append(&source(), &records);
    assert_eq!(live.methods(), vec![
        "Network.requestWillBeSent", "Network.responseReceived", "Network.eventSourceMessageReceived",
        "Network.dataReceived", "Network.eventSourceMessageReceived", "Network.dataReceived", "Network.loadingFinished",
    ]);
    assert_eq!(live.0.lock().unwrap()[0].1["type"], json!("EventSource"));
    let replay = Arc::new(Recorder::default());
    network.enable(2, replay.clone());
    assert_eq!(replay.methods(), vec![
        "Network.requestWillBeSent", "Network.responseReceived", "Network.eventSourceMessageReceived",
        "Network.eventSourceMessageReceived", "Network.loadingFinished",
    ]);
    let messages: Vec<Value> = replay.0.lock().unwrap().iter().filter(|(m, _)| m == "Network.eventSourceMessageReceived").map(|(_, p)| p.clone()).collect();
    assert_eq!((messages[0]["timestamp"].clone(), messages[0]["eventName"].clone(), messages[0]["eventId"].clone(), messages[0]["data"].clone()), (json!(0.003), json!("message"), json!("1"), json!("first")));
    assert_eq!((messages[1]["timestamp"].clone(), messages[1]["eventName"].clone(), messages[1]["eventId"].clone(), messages[1]["data"].clone()), (json!(0.004), json!("update"), json!("2"), json!("second\nline")));
}

#[test]
fn network_bounds_active_metadata_and_does_not_replay_chunks() {
    let first = Arc::new(Recorder::default());
    let mut network = NetworkDomain::new(NetworkStore::new(1, 1_024));
    network.enable(1, first.clone());
    network.append(&source(), &request_records("active-first", "first")[..1]);
    network.append(&source(), &request_records("active-second", "second")[..1]);
    let failed = first.last("Network.loadingFailed").unwrap();
    assert_eq!((failed["requestId"].clone(), failed["canceled"].clone()), (request_id("active-first"), json!(true)));
    let gone = network.handle("Network.getRequestPostData", &params(json!({ "requestId": request_id("active-first") })), 9, Arc::new(Recorder::default()));
    assert!(gone.unwrap_err().contains("No resource with given identifier"));
    network.append(&source(), &request_records("active-first", "first")[1..]);
    network.append(&source(), &request_records("active-second", "second")[1..]);
    let replay = Arc::new(Recorder::default());
    network.enable(2, replay.clone());
    assert_eq!(replay.methods(), vec!["Network.requestWillBeSent", "Network.responseReceived", "Network.loadingFinished"]);
}

#[test]
fn network_finishes_a_response_whose_capture_ended_with_an_error() {
    let sink = Arc::new(Recorder::default());
    let mut network = NetworkDomain::new(NetworkStore::new(10, 1_024));
    network.enable(1, sink.clone());
    let mut records = request_records("capture-error", "partial")[..3].to_vec();
    records.push(rec(4, "fetch/end", json!({ "requestId": "capture-error", "capturedBytes": 7, "responseBodyTruncated": true, "responseCaptureError": "AbortError: aborted" })));
    network.append(&source(), &records);
    let finished = sink.last("Network.loadingFinished").unwrap();
    assert_eq!((finished["encodedDataLength"].clone(), finished["dshInspectorTruncated"].clone()), (json!(7), json!(true)));
    assert!(sink.last("Network.loadingFailed").is_none());
    let body = network.handle("Network.getResponseBody", &params(json!({ "requestId": request_id("capture-error") })), 1, sink).unwrap();
    assert_eq!(body["dshInspectorCaptureError"], json!("AbortError: aborted"));
    assert_eq!(body["body"], json!(b64("partial")));
}

#[test]
fn network_marks_a_failure_after_headers_truncated() {
    let mut store = NetworkStore::new(10, 1_024);
    let mut records = request_records("midstream", "partial")[..3].to_vec();
    records.push(rec(4, "fetch/error", json!({ "requestId": "midstream", "message": "socket reset", "canceled": false })));
    let events = store.append(&source(), &records);
    assert_eq!(store.response_body(&request_id("midstream")).unwrap(), CapturedBody {
        bytes: b"partial".to_vec(),
        truncated: true,
        capture_error: Some("socket reset".into()),
        complete: true,
    });
    assert!(matches!(events.last(), Some(NetworkEvent::RequestFailed { error_text, canceled: false, .. }) if error_text == "socket reset"));
}

#[test]
fn network_retains_request_metadata_and_isolates_malformed_observations() {
    let mut store = NetworkStore::new(10, 1_024);
    let start = request_records("metadata", "response")[0].clone();
    let mut ignored = start.clone();
    ignored.topic = "ignored/topic".into();
    let mut null = start.clone();
    null.payload = Value::Null;
    let mut events = store.append(&source(), &[ignored, null, start.clone(), start,
        rec(2, "fetch/request-body-chunk", json!({ "requestId": "metadata", "data": b64("body") })),
        rec(3, "fetch/request-body-end", json!({ "requestId": "metadata", "truncated": true, "captureError": "request capture failed" })),
    ]);
    assert_eq!(store.request_body(&request_id("metadata")).unwrap(), CapturedBody {
        bytes: b"body".to_vec(), truncated: true, capture_error: Some("request capture failed".into()), complete: false,
    });
    assert_eq!(store.response_body(&request_id("metadata")).unwrap_err(), "response headers have not arrived");
    let rest = request_records("metadata", "response");
    events.extend(store.append(&source(), &[rest[1].clone(), rest[2].clone(),
        rec(4, "fetch/end", json!({ "requestId": "metadata", "capturedBytes": 8, "responseBodyTruncated": true, "responseCaptureError": "response capture failed" })),
        rec(5, "fetch/error", json!({ "requestId": "metadata", "message": "late failure", "canceled": false })),
    ]));
    let body = store.response_body(&request_id("metadata")).unwrap();
    assert_eq!((body.bytes.as_slice(), body.truncated, body.capture_error.as_deref(), body.complete), (&b"response"[..], true, Some("response capture failed"), true));
    assert_eq!(events.len(), 4);
    store.dispose();
    assert!(store.request_body(&request_id("metadata")).unwrap_err().contains("No resource with given identifier"));
    assert_eq!(store.request_body(&json!(1)).unwrap_err(), "Network requestId must be a string");
}

#[test]
fn network_closes_only_active_requests_from_the_selected_source() {
    let mut store = NetworkStore::new(10, 1_024);
    let client = SourceDescriptor { source_id: "other-network".into(), generation: "other-generation".into(), kind: "client".into(), ..source() };
    store.append(&source(), &request_records("complete", "done"));
    store.append(&source(), &request_records("active", "partial")[..3]);
    store.append(&client, &request_records("other", "partial")[..3]);
    let closed = store.close(&source(), "source closed");
    let failed: Vec<&NetworkEvent> = closed.iter().filter(|e| matches!(e, NetworkEvent::RequestFailed { .. })).collect();
    assert_eq!(failed.len(), 1);
    assert_eq!(json!(failed[0].key()), request_id("active"));
    assert!(store.close(&source(), "source closed again").is_empty());
    let replaced = store.replace(&client, &[]);
    assert_eq!(replaced.iter().filter(|e| matches!(e, NetworkEvent::RequestFailed { .. })).count(), 1);
}

#[test]
fn network_rejects_malformed_fields_without_losing_later_valid_records() {
    let mut store = NetworkStore::new(20, 1_024);
    let valid = request_records("valid", "ok");
    let start = valid[0].clone();
    let with = |key: &str, value: Value| {
        let mut record = start.clone();
        record.payload[key] = value;
        record
    };
    let mut null = start.clone();
    null.payload = Value::Null;
    store.append(&source(), &[null, with("requestId", json!(1)), with("headers", json!({})), with("headers", json!([[1, "value"]])), with("hasBody", json!("yes")), start.clone()]);
    let bad_chunks: Vec<IngestedRecord> = ["", "abc", "!!!!", "ZE=="].iter().enumerate()
        .map(|(i, data)| rec(i as u64 + 2, "fetch/request-body-chunk", json!({ "requestId": "valid", "data": data }))).collect();
    store.append(&source(), &bad_chunks);
    store.append(&source(), &[
        rec(10, "fetch/request-body-end", json!({ "requestId": "valid", "truncated": "yes" })),
        rec(12, "fetch/response", json!({ "requestId": "valid", "url": "https://example.test", "status": "200", "statusText": "OK", "headers": [], "mimeType": "text/plain" })),
        rec(13, "fetch/response", json!({ "requestId": "valid", "url": "https://example.test", "status": 200, "statusText": "OK", "headers": [["bad"]], "mimeType": "text/plain" })),
        valid[1].clone(), valid[2].clone(), valid[3].clone(), valid[3].clone(),
    ]);
    assert_eq!(store.response_body(&request_id("valid")).unwrap().bytes, b"ok".to_vec());
    assert!(store.request_body(&request_id("valid")).unwrap().bytes.is_empty());
}

#[test]
fn network_tracks_zero_byte_truncation_and_evicts_completed_first() {
    let mut store = NetworkStore::new(1, 1);
    store.append(&source(), &request_records("completed", "a"));
    let active = request_records("active", "bc");
    store.append(&source(), &[active[0].clone(), rec(2, "fetch/request-body-chunk", json!({ "requestId": "active", "data": b64("x") })), active[1].clone(), active[2].clone()]);
    assert!(store.request_body(&request_id("completed")).unwrap_err().contains("No resource with given identifier"));
    let response = store.response_body(&request_id("active")).unwrap();
    assert_eq!((response.bytes.len(), response.truncated, response.complete), (0, true, false));
    store.append(&source(), &[rec(4, "fetch/request-body-chunk", json!({ "requestId": "active", "data": b64("d") }))]);
    let request = store.request_body(&request_id("active")).unwrap();
    assert_eq!((request.bytes.as_slice(), request.truncated), (&b"x"[..], true));
}

// ---- capture chokepoint (replaces fetch-observer.host.spec.ts) ----

fn drain(source: &HostSource) -> Vec<IngestedRecord> {
    let mut out = Vec::new();
    while let Ok(Some(frame)) = source.next_batch(Duration::from_millis(1)) {
        for (i, record) in frame.records.into_iter().enumerate() {
            out.push(IngestedRecord { sequence: frame.first_sequence + i as u64, monotonic_ms: record.monotonic_ms, topic: record.topic, payload: record.payload });
        }
    }
    out
}

fn test_source() -> Arc<HostSource> {
    Arc::new(HostSource::new(source(), InspectorSourceBufferOptions {
        topics: vec!["*".into()],
        max_queued_records: 2_048,
        max_queued_bytes: 1 << 24,
        max_records_per_frame: 128,
        max_frame_bytes: 128 * 1024,
    }))
}

#[test]
fn capture_records_full_requests_with_prefix_limits_and_chunking() {
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 5, max_response_body_bytes: 4, max_chunk_bytes: 2 };
    let headers = vec![("authorization".to_string(), "Bearer secret".to_string())];
    let mut observed = observe_request_on(host.clone(), limits, RequestStart { url: "https://example.test/v1?key=1", method: "POST", headers, has_body: true });
    observed.request_body(b"abcdefg");
    observed.request_body_end(None);
    observed.response("https://example.test/v1?key=1", 200, "OK", vec![("Content-Type".into(), "Text/Event-Stream; charset=utf-8".into())]);
    observed.response_body(b"data");
    observed.response_body(b"more");
    observed.finish(None);
    let records = drain(&host);
    let topics: Vec<&str> = records.iter().map(|r| r.topic.as_str()).collect();
    assert_eq!(topics, vec!["fetch/start", "fetch/request-body-chunk", "fetch/request-body-chunk", "fetch/request-body-chunk",
        "fetch/request-body-end", "fetch/response", "fetch/response-body-chunk", "fetch/response-body-chunk", "fetch/end"]);
    // Nothing is redacted, exactly like the original full capture.
    assert_eq!(records[0].payload["headers"], json!([["authorization", "Bearer secret"]]));
    assert_eq!(records[4].payload["truncated"], json!(true));
    assert_eq!(records[4].payload["capturedBytes"], json!(5));
    assert_eq!(records[5].payload["mimeType"], json!("text/event-stream"));
    assert_eq!(records[8].payload, json!({ "requestId": records[0].payload["requestId"], "capturedBytes": 4, "responseBodyTruncated": true }));
    let mut store = NetworkStore::new(10, 1_024);
    store.append(&source(), &records);
    let key = json!(format!("host-network:network-generation:{}", records[0].payload["requestId"].as_str().unwrap()));
    assert_eq!(store.request_body(&key).unwrap().bytes, b"abcde".to_vec());
    assert_eq!(store.response_body(&key).unwrap().bytes, b"data".to_vec());
}

#[test]
fn capture_keeps_request_body_open_after_an_early_response() {
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 64, max_response_body_bytes: 64, max_chunk_bytes: 64 };
    let start = |url| RequestStart { url, method: "PUT", headers: vec![], has_body: true };
    let mut upload = observe_request_on(host.clone(), limits, start("https://a.test/"));
    upload.request_body(b"head");
    upload.response("https://a.test/", 100, "Continue", vec![]);
    upload.request_body(b"tail");
    upload.request_body_end(None);
    upload.finish(None);
    // Ending the observation with the request body still open reports it truncated by the abort.
    let mut cut = observe_request_on(host.clone(), limits, start("https://b.test/"));
    cut.request_body(b"part");
    cut.response("https://b.test/", 200, "OK", vec![]);
    cut.finish(None);
    let records = drain(&host);
    let mut store = NetworkStore::new(10, 1_024);
    store.append(&source(), &records);
    let key = |r: &IngestedRecord| json!(format!("host-network:network-generation:{}", r.payload["requestId"].as_str().unwrap()));
    let starts: Vec<&IngestedRecord> = records.iter().filter(|r| r.topic == "fetch/start").collect();
    let full = store.request_body(&key(starts[0])).unwrap();
    assert_eq!((full.bytes, full.truncated), (b"headtail".to_vec(), false));
    let ends: Vec<&Value> = records.iter().filter(|r| r.topic == "fetch/request-body-end").map(|r| &r.payload).collect();
    assert_eq!(ends.len(), 2);
    assert_eq!((ends[1]["truncated"].clone(), ends[1]["captureError"].clone()), (json!(true), json!("AbortError: This operation was aborted")));
    let cut_body = store.request_body(&key(starts[1])).unwrap();
    assert_eq!((cut_body.bytes, cut_body.truncated), (b"part".to_vec(), true));
}

#[test]
fn capture_reports_dropped_observations_as_aborts() {
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 8, max_response_body_bytes: 8, max_chunk_bytes: 8 };
    drop(observe_request_on(host.clone(), limits, RequestStart { url: "https://a.test/", method: "GET", headers: vec![], has_body: false }));
    let mut midstream = observe_request_on(host.clone(), limits, RequestStart { url: "https://b.test/", method: "GET", headers: vec![], has_body: false });
    midstream.response("https://b.test/", 200, "OK", vec![]);
    drop(midstream);
    observe_request_on(host.clone(), limits, RequestStart { url: "https://c.test/", method: "GET", headers: vec![], has_body: false }).fail("TypeError: fetch failed", false);
    let records = drain(&host);
    let errors: Vec<&Value> = records.iter().filter(|r| r.topic == "fetch/error").map(|r| &r.payload).collect();
    assert_eq!(errors.len(), 2);
    assert_eq!((errors[0]["message"].clone(), errors[0]["canceled"].clone()), (json!("AbortError: This operation was aborted"), json!(true)));
    assert_eq!(errors[1]["canceled"], json!(false));
    let end = records.iter().find(|r| r.topic == "fetch/end").unwrap();
    assert_eq!((end.payload["responseBodyTruncated"].clone(), end.payload["responseCaptureError"].clone()), (json!(true), json!("AbortError: This operation was aborted")));
}

#[test]
fn cordis_snapshots_follow_the_original_schema_rules() {
    let tree = json!({ "schemaVersion": 0, "revision": 1, "objectRegistryId": "r", "truncated": false,
        "root": { "kind": "context", "objectHandle": "c0", "children": [
            { "kind": "fiber", "objectHandle": "f1", "uid": 1, "children": [{ "kind": "context", "objectHandle": "c1", "children": [] }] },
        ] } });
    assert!(parse_cordis_tree_snapshot(&tree, 10).is_ok());
    assert!(parse_cordis_tree_snapshot(&tree, 2).unwrap_err().contains("exceeds 2 nodes"));
    let mut repeated = tree.clone();
    repeated["root"]["children"][0]["children"][0]["objectHandle"] = json!("c0");
    assert!(parse_cordis_tree_snapshot(&repeated, 10).unwrap_err().contains("repeats an object handle"));
    let mut fiber_root = tree.clone();
    fiber_root["root"] = tree["root"]["children"][0].clone();
    assert!(parse_cordis_tree_snapshot(&fiber_root, 10).unwrap_err().contains("root must be a Context"));
    let mut extra = tree;
    extra["extra"] = json!(1);
    assert!(parse_cordis_tree_snapshot(&extra, 10).unwrap_err().contains("unknown field"));
}

#[test]
fn devtools_asset_paths_stay_inside_the_frontend_directory() {
    // A real sentinel outside the asset root: every escape below would reach an existing file.
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("devtools");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("devtools_app.html"), "<html>").unwrap();
    std::fs::write(parent.path().join("sentinel.txt"), "outside").unwrap();
    let root = root.as_path();
    assert!(asset_path(root, "/devtools_app.html").is_some());
    assert!(root.join("../sentinel.txt").is_file());
    assert!(asset_path(root, "/../sentinel.txt").is_none());
    assert!(asset_path(root, "/%2e%2e/sentinel.txt").is_none());
    assert!(asset_path(root, "/%2E%2E%2Fsentinel.txt").is_none());
    assert!(asset_path(root, "/..%5csentinel.txt").is_none());
    assert!(asset_path(root, "/missing.js").is_none());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(parent.path().join("sentinel.txt"), root.join("linked.txt")).unwrap();
        std::os::unix::fs::symlink(parent.path(), root.join("up")).unwrap();
        assert!(root.join("linked.txt").is_file() && root.join("up/sentinel.txt").is_file());
        assert!(asset_path(root, "/linked.txt").is_none());
        assert!(asset_path(root, "/up/sentinel.txt").is_none());
    }
    let selection = |q: &str| read_client_selection(&url::Url::parse(&format!("http://x/cdp{q}")).unwrap());
    assert_eq!(selection("").unwrap(), None);
    assert_eq!(selection("?clientSourceId=a").unwrap(), Some("a".into()));
    assert!(selection("?clientSourceId=").is_err());
    assert!(selection("?clientSourceId=a&clientSourceId=b").is_err());
}

// ---- hub: worker-lifecycle, port-selection, and a CDP client ----

/// The capture and console hooks are process-wide, like the original `globalThis.fetch` wrapper.
pub(super) fn hub_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|p| p.into_inner())
}

fn start(options: InspectorOptions) -> InspectorHandle {
    start_inspector_with_options(&options).expect("inspector starts")
}

fn http(handle: &InspectorHandle, request: &str) -> String {
    let address = handle.endpoint.http_url.trim_start_matches("http://").trim_end_matches('/').to_string();
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut out = String::new();
    let _ = stream.read_to_string(&mut out);
    out
}

struct Cdp {
    stream: TcpStream,
}

impl Cdp {
    fn connect(url: &str, query: &str) -> Result<Cdp, String> {
        Self::connect_with(url, query, "")
    }

    /// Handshake with extra header lines; a 101 must carry the RFC 6455 accept value.
    fn connect_with(url: &str, query: &str, extra: &str) -> Result<Cdp, String> {
        let parsed = url::Url::parse(url).unwrap();
        let mut stream = TcpStream::connect((parsed.host_str().unwrap(), parsed.port().unwrap())).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let key = ws::client_key();
        let request = format!(
            "GET {}{query} HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: keep-alive, Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n{extra}\r\n",
            parsed.path(),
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
            // Independent of the server's helper: SHA-1 of key + GUID, base64 (RFC 6455 4.2.2).
            let mut sha = sha1_smol::Sha1::new();
            sha.update(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes());
            let expected = base64::engine::general_purpose::STANDARD.encode(sha.digest().bytes());
            assert!(head.contains(&format!("Sec-WebSocket-Accept: {expected}\r\n")), "{head}");
            Ok(Cdp { stream })
        } else {
            Err(head)
        }
    }

    fn send(&mut self, value: Value) {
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

    /// Call and collect events until the reply arrives.
    fn call(&mut self, id: u64, method: &str, params: Value) -> (Value, Vec<Value>) {
        self.send(json!({ "id": id, "method": method, "params": params }));
        let mut events = Vec::new();
        loop {
            let message = self.json();
            if message.get("id") == Some(&json!(id)) {
                return (message, events);
            }
            events.push(message);
        }
    }

    fn until(&mut self, method: &str) -> Value {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            let message = self.json();
            if message["method"] == json!(method) {
                return message["params"].clone();
            }
        }
        panic!("no {method} event");
    }
}

#[test]
fn hub_lifecycle_reports_readiness_and_stops_idempotently() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions { stop_timeout_ms: Some(2_000), ..Default::default() });
    let port = url::Url::parse(&handle.endpoint.http_url).unwrap().port().unwrap();
    assert!(port > 0);
    assert!(handle.endpoint.web_socket_debugger_url.starts_with(&format!("ws://127.0.0.1:{port}/devtools/page/")));
    assert!(handle.endpoint.devtools_frontend_url.contains("&panel=elements&noJavaScriptCompletion=true"));
    assert_eq!(handle.endpoint.client["endpoint"], json!(format!("ws://127.0.0.1:{port}/ingest")));
    assert!(handle.endpoint.client["protocol"].as_str().unwrap().starts_with("dsh-inspector-v0-"));
    // `parseInspectorClientBootstrap` (shared/bridge/control-codec.ts) accepts exactly these fields.
    let mut keys: Vec<&str> = handle.endpoint.client.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    let mut codec = vec![
        "endpoint", "protocol", "maxQueuedRecords", "maxQueuedBytes", "maxRecordsPerFrame", "maxFrameBytes",
        "reconnectBaseMs", "reconnectMaxMs", "queryTimeoutMs", "maxRuntimeObjectsPerSession",
        "maxRuntimePropertiesPerResult", "maxCordisNodes", "maxClientSourceBytes",
    ];
    codec.sort_unstable();
    assert_eq!(keys, codec);
    let protocol_units = handle.endpoint.client["protocol"].as_str().unwrap().encode_utf16().count();
    assert!((1..=256).contains(&protocol_units));
    for key in codec.iter().filter(|k| k.starts_with("max") || k.ends_with("Ms")) {
        assert!(handle.endpoint.client[*key].as_u64().is_some_and(|n| n >= 1), "{key}");
    }
    assert!(capture::observe_request(RequestStart { url: "u", method: "GET", headers: vec![], has_body: false }).is_some());
    assert_eq!(handle.close(), Ok(()));
    assert_eq!(handle.close(), Ok(()));
    // The listener is gone once close() returns: the port refuses connections. Windows
    // retries a refused loopback SYN for about two seconds before it reports the refusal.
    let refused = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(10));
    assert_eq!(refused.map(|_| ()).unwrap_err().kind(), std::io::ErrorKind::ConnectionRefused);
    assert!(capture::observe_request(RequestStart { url: "u", method: "GET", headers: vec![], has_body: false }).is_none());
}

#[test]
fn hub_advances_from_an_occupied_starting_port() {
    let _lock = hub_lock();
    // `bindWithAvailableSuccessor`: an occupied port below 65535 whose successor is free.
    let (blocker, occupied) = (0..32)
        .find_map(|_| {
            let candidate = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let port = candidate.local_addr().unwrap().port();
            (port < 65_535 && TcpListener::bind(("127.0.0.1", port + 1)).is_ok()).then_some((candidate, port))
        })
        .expect("an occupied port with a bindable successor");
    let handle = start(InspectorOptions { port: Some(u64::from(occupied)), capture_fetch: Some(false), ..Default::default() });
    let selected = url::Url::parse(&handle.endpoint.http_url).unwrap().port().unwrap();
    assert_eq!(selected, occupied + 1);
    drop(blocker);
    assert!(http(&handle, "GET /json HTTP/1.1\r\nHost: x\r\n\r\n").starts_with("HTTP/1.1 200 OK"));
    assert!(capture::observe_request(RequestStart { url: "u", method: "GET", headers: vec![], has_body: false }).is_none());
    // The search stops at 65535 with the original message.
    if let Ok(last) = TcpListener::bind(("127.0.0.1", 65_535)) {
        let error = start_inspector_with_options(&InspectorOptions { port: Some(65_535), ..Default::default() }).err().unwrap();
        assert_eq!(error, "inspector: no available port from 65535 through 65535");
        drop(last);
    }
}

#[test]
fn hub_serves_discovery_and_rejects_non_loopback_hosts() {
    let _lock = hub_lock();
    assert!(start_inspector_with_options(&InspectorOptions { host: Some("0.0.0.0".into()), ..Default::default() }).is_err());
    let handle = start(InspectorOptions::default());
    let list = http(&handle, "GET /json/list HTTP/1.1\r\n\r\n");
    let body: Value = serde_json::from_str(list.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body[0]["title"], json!("DeepSeek Harness Host"));
    assert_eq!(body[0]["webSocketDebuggerUrl"], json!(handle.endpoint.web_socket_debugger_url));
    let version = http(&handle, "GET /json/version HTTP/1.1\r\n\r\n");
    assert!(version.contains("\"Browser\":\"dsh-experimental-inspector/0\""));
    assert!(http(&handle, "GET /other HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
    let repeated = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "?clientSourceId=a&clientSourceId=a");
    assert!(repeated.err().unwrap().starts_with("HTTP/1.1 400"));
    let ingest = |protocol: &str, origin: &str| {
        http(&handle, &format!(
            "GET /ingest HTTP/1.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Protocol: {protocol}\r\nOrigin: {origin}\r\n\r\n",
            ws::client_key()
        ))
    };
    assert!(ingest("wrong", "http://127.0.0.1").starts_with("HTTP/1.1 403"));
    assert!(ingest(handle.client_token(), "https://evil.test").starts_with("HTTP/1.1 403"));
    let extra = format!("Sec-WebSocket-Protocol: {}\r\nOrigin: http://localhost:5173\r\n", handle.client_token());
    assert!(Cdp::connect_with(handle.endpoint.client["endpoint"].as_str().unwrap(), "", &extra).is_ok());
}

#[test]
fn hub_projects_captured_requests_to_a_cdp_client() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions::default());
    let mut cdp = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap();
    let (reply, _) = cdp.call(1, "Network.enable", json!({}));
    assert_eq!(reply["result"], json!({}));

    let mut observed = capture::observe_request(RequestStart {
        url: "https://api.example.test/anthropic/v1/messages",
        method: "POST",
        headers: vec![("content-type".into(), "application/json".into())],
        has_body: true,
    })
    .expect("capture installed");
    observed.request_body(br#"{"model":"m"}"#);
    observed.request_body_end(None);
    observed.response("https://api.example.test/anthropic/v1/messages", 200, "OK", vec![("content-type".into(), "application/json".into())]);
    observed.response_body(br#"{"ok":true}"#);
    observed.finish(None);

    let started = cdp.until("Network.requestWillBeSent");
    assert_eq!(started["request"]["method"], json!("POST"));
    assert_eq!(started["request"]["hasPostData"], json!(true));
    let finished = cdp.until("Network.loadingFinished");
    let id = finished["requestId"].clone();
    let (body, _) = cdp.call(2, "Network.getResponseBody", json!({ "requestId": id }));
    assert_eq!(body["result"]["body"], json!(b64(r#"{"ok":true}"#)));
    let (post, _) = cdp.call(3, "Network.getRequestPostData", json!({ "requestId": id }));
    assert_eq!(post["result"]["postData"], json!(r#"{"model":"m"}"#));

    // A second connection receives the retained lifecycle on enable.
    let mut late = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap();
    let (_, replay) = late.call(1, "Network.enable", json!({}));
    let methods: Vec<Value> = replay.iter().map(|e| e["method"].clone()).collect();
    assert_eq!(methods, vec![json!("Network.requestWillBeSent"), json!("Network.responseReceived"), json!("Network.loadingFinished")]);
}

#[test]
fn hub_serves_console_runtime_and_the_dshinspector_domain() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions::default());
    console_api(ConsoleLevel::Warning, &["provider retry", "429"]);
    let mut cdp = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap();
    // The line published before Runtime.enable is replayed once the pump has stored it.
    let deadline = Instant::now() + Duration::from_secs(5);
    let events = loop {
        let (reply, events) = cdp.call(1, "Runtime.enable", json!({}));
        assert_eq!(reply["result"], json!({}));
        if events.len() == 2 || Instant::now() > deadline {
            break events;
        }
        cdp.call(2, "Runtime.disable", json!({}));
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(events[0]["method"], json!("Runtime.executionContextCreated"));
    assert_eq!(events[0]["params"]["context"]["auxData"]["isDefault"], json!(true));
    assert_eq!(events[1]["params"]["type"], json!("warning"));
    assert_eq!(events[1]["params"]["args"], json!([{ "type": "string", "value": "provider retry" }, { "type": "string", "value": "429" }]));
    console_api(ConsoleLevel::Error, &["live"]);
    assert_eq!(cdp.until("Runtime.consoleAPICalled")["args"][0]["value"], json!("live"));

    let (evaluate, _) = cdp.call(3, "Runtime.evaluate", json!({ "expression": "1" }));
    assert!(evaluate["error"]["message"].as_str().unwrap().contains("native Rust"));
    // Debugger serves the read-only Client Sources (none here); Host debugging stays native-only.
    let (debugger, _) = cdp.call(4, "Debugger.enable", json!({}));
    assert_eq!(debugger["result"], json!({}));
    let (breakpoint, _) = cdp.call(41, "Debugger.setBreakpointByUrl", json!({ "url": "dsh://host", "lineNumber": 0 }));
    assert_eq!(breakpoint["error"]["code"], json!(-32000));
    assert!(breakpoint["error"]["message"].as_str().unwrap().contains("native Rust"));
    let (missing, _) = cdp.call(5, "Nope.method", json!({}));
    assert_eq!(missing["error"], json!({ "code": -32601, "message": "Method not found: Nope.method" }));
    let (frame, _) = cdp.call(6, "Page.getFrameTree", json!({}));
    assert_eq!(frame["result"]["frameTree"]["frame"]["url"], json!("dsh://host"));

    let (sources, _) = cdp.call(7, "DSHInspector.enable", json!({}));
    assert_eq!(sources["result"]["sources"][0]["kind"], json!("host"));
    let service = handle.service();
    service.publish("custom/topic", json!({ "n": 1 }), None).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let changed = cdp.until("DSHInspector.sourcesChanged");
        if changed["sources"][0]["topics"]["custom/topic"] == json!(1) || Instant::now() > deadline {
            assert_eq!(changed["sources"][0]["topics"]["custom/topic"], json!(1));
            break;
        }
    }
    service.set_host_tree(json!({ "schemaVersion": 0, "revision": 1, "objectRegistryId": "r", "truncated": false,
        "root": { "kind": "context", "objectHandle": "c0", "children": [] } })).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while service.cordis_tree()["host"].is_null() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    let (tree, _) = cdp.call(8, "DSHInspector.getCordisTree", json!({}));
    assert_eq!(tree["result"]["tree"]["host"]["root"], json!({ "kind": "context", "children": [] }));
    assert_eq!(tree["result"]["tree"]["host"]["source"]["label"], json!("Host"));
    assert!(service.publish("", json!({}), None).is_err());

    cdp.send(json!({ "method": "missing id" }));
    loop {
        match cdp.next() {
            Message::Close(code, _) => {
                assert_eq!(code, Some(1008));
                break;
            }
            Message::Text(_) => continue,
            other => panic!("unexpected {other:?}"),
        }
    }
}

struct FakeBridge {
    calls: Arc<Mutex<Vec<String>>>,
    sinks: Arc<Mutex<Vec<EventSink>>>,
}

struct FakeAttachment {
    calls: Arc<Mutex<Vec<String>>>,
}

impl ClientAttachment for FakeAttachment {
    fn call(&self, session_id: Option<&str>, method: &str, params: &str, reply: Reply) {
        self.calls.lock().unwrap().push(format!("{session_id:?} {method} {params}"));
        if method == "Runtime.evaluate" {
            reply(Ok(r#"{"result":{"type":"number","value":2}}"#.into()));
        } else {
            reply(Err("unsupported".into()));
        }
    }
    fn detach(&self) {
        self.calls.lock().unwrap().push("detach".into());
    }
}

impl ClientCdpBridge for FakeBridge {
    fn targets(&self) -> Vec<ClientTarget> {
        vec![ClientTarget { id: "client-main".into(), title: "dsh".into(), url: "tauri://localhost/".into() }]
    }
    fn attach(&self, target_id: &str, events: EventSink) -> Result<Arc<dyn ClientAttachment>, String> {
        assert_eq!(target_id, "client-main");
        self.sinks.lock().unwrap().push(events);
        Ok(Arc::new(FakeAttachment { calls: self.calls.clone() }))
    }
}

#[test]
fn hub_lists_and_proxies_bridged_client_targets() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions::default());
    let calls = Arc::new(Mutex::new(Vec::new()));
    let sinks = Arc::new(Mutex::new(Vec::new()));
    handle.set_client_bridge(Some(Arc::new(FakeBridge { calls: calls.clone(), sinks: sinks.clone() })));
    let list = http(&handle, "GET /json HTTP/1.1\r\n\r\n");
    let body: Value = serde_json::from_str(list.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body[1]["id"], json!("client-main"));
    let url = body[1]["webSocketDebuggerUrl"].as_str().unwrap().to_string();
    let mut client = Cdp::connect(&url, "").unwrap();
    let (reply, _) = client.call(1, "Runtime.evaluate", json!({ "expression": "1+1" }));
    assert_eq!(reply["result"]["result"]["value"], json!(2));
    client.send(json!({ "id": 2, "method": "DOM.getDocument", "sessionId": "s1" }));
    let failed = client.json();
    assert_eq!((failed["error"]["message"].clone(), failed["sessionId"].clone()), (json!("unsupported"), json!("s1")));
    let sink = sinks.lock().unwrap()[0].clone();
    sink(r#"{"method":"Runtime.consoleAPICalled","params":{"type":"log"}}"#.into());
    assert_eq!(client.until("Runtime.consoleAPICalled")["type"], json!("log"));
    assert_eq!(calls.lock().unwrap()[1], "Some(\"s1\") DOM.getDocument {}");
    drop(client);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !calls.lock().unwrap().iter().any(|c| c == "detach") && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(calls.lock().unwrap().iter().any(|c| c == "detach"));
}

#[test]
fn hub_serves_the_devtools_frontend_with_the_original_route_rules() {
    let _lock = hub_lock();
    let assets = tempfile::tempdir().unwrap();
    std::fs::write(assets.path().join("devtools_app.html"), "<!doctype html>").unwrap();
    let handle = start(InspectorOptions { devtools_assets_dir: Some(assets.path().to_path_buf()), ..Default::default() });
    handle.set_admission(Some(Arc::new(Fixed::new(owner()))));
    let redirect = http(&handle, "GET /inspector/devtools?x=1 HTTP/1.1\r\n\r\n");
    assert!(redirect.starts_with("HTTP/1.1 302") && redirect.contains("Location: devtools/devtools_app.html?x=1"));
    assert!(http(&handle, "GET /inspector/devtools/ HTTP/1.1\r\n\r\n").contains("Location: devtools_app.html"));
    let page = http(&handle, "GET /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 200") && page.contains("X-Content-Type-Options: nosniff") && page.ends_with("<!doctype html>"));
    let head = http(&handle, "HEAD /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 200") && head.ends_with("\r\n\r\n"));
    assert!(http(&handle, "POST /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405"));
    assert!(http(&handle, "GET /inspector/devtools/missing.js HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
    let base = handle.endpoint.http_url.replace("http://", "ws://");
    let mut relay = Cdp::connect(&format!("{base}inspector/devtools/cdp"), "?clientSourceId=client-1").unwrap();
    let (version, _) = relay.call(1, "Browser.getVersion", json!({}));
    assert_eq!(version["result"]["product"], json!("dsh-experimental-inspector/0"));
    let (sources, _) = relay.call(2, "DSHInspector.getSources", json!({}));
    assert_eq!(sources["result"]["sources"].as_array().unwrap().len(), 1);
}

// ---- plugin-routes.host.spec.ts: application admission on the DevTools routes ----

/// Fixed authorizer that records what it was asked (`webserver/authorize` fixture).
struct Fixed {
    answer: Admission,
    seen: Mutex<Vec<(String, String, Transport)>>,
}

impl Fixed {
    fn new(answer: Admission) -> Self {
        Self { answer, seen: Mutex::new(Vec::new()) }
    }
}

impl InspectorAdmission for Fixed {
    fn authorize(&self, request: &AdmissionRequest<'_>) -> Admission {
        self.seen.lock().unwrap().push((request.method.into(), request.target.into(), request.transport));
        self.answer.clone()
    }
}

fn owner() -> Admission {
    Admission::Allow(InspectorPeer { principal_kind: "owner".into() })
}

/// Send `request` and read only the response head (a 101 keeps the socket open).
fn response_head(handle: &InspectorHandle, request: &str) -> String {
    let address = handle.endpoint.http_url.trim_start_matches("http://").trim_end_matches('/').to_string();
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap_or(0) == 1 {
        head.push(byte[0]);
    }
    String::from_utf8_lossy(&head).into_owned()
}

fn upgrade_request(path: &str) -> String {
    format!(
        "GET {path} HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\n\r\n",
        ws::client_key()
    )
}

#[test]
fn devtools_routes_refuse_without_admission_and_unauthenticated_peers() {
    let _lock = hub_lock();
    let assets = tempfile::tempdir().unwrap();
    std::fs::write(assets.path().join("devtools_app.html"), "<!doctype html>").unwrap();
    let handle = start(InspectorOptions { devtools_assets_dir: Some(assets.path().to_path_buf()), ..Default::default() });
    // Default-deny: no authorizer installed answers 503 for files, redirects and the relay,
    // in the WebServer's denial format.
    let page = http(&handle, "GET /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 503") && page.contains("Cache-Control: no-store") && page.ends_with("\r\n\r\nauthentication unavailable"), "{page}");
    assert!(http(&handle, "GET /inspector/devtools HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 503"));
    let head = http(&handle, "HEAD /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 503") && head.ends_with("\r\n\r\n"), "{head}");
    let relay = http(&handle, &upgrade_request("/inspector/devtools/cdp"));
    assert!(relay.starts_with("HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nCache-Control: no-store\r\nContent-Type: text/plain; charset=utf-8\r\n"), "{relay}");
    assert!(relay.ends_with("\r\n\r\nservice unavailable"), "{relay}");

    let anonymous = Arc::new(Fixed::new(Admission::Deny(401)));
    handle.set_admission(Some(anonymous.clone()));
    let unauthorized = http(&handle, "GET /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(unauthorized.starts_with("HTTP/1.1 401") && unauthorized.ends_with("unauthorized"));
    // Admission precedes the method check: POST is 401, not 405.
    assert!(http(&handle, "POST /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 401"));
    // ... and selector parsing: an invalid selector is 401, not 400.
    let refused = http(&handle, &upgrade_request("/inspector/devtools/cdp?clientSourceId="));
    assert!(refused.starts_with("HTTP/1.1 401 Unauthorized\r\n") && refused.ends_with("unauthorized"), "{refused}");
    let seen = anonymous.seen.lock().unwrap().clone();
    assert_eq!(seen.iter().map(|(_, _, t)| *t).collect::<Vec<_>>(), vec![Transport::Http, Transport::Http, Transport::Upgrade]);
    assert_eq!(seen[1].0, "POST");

    // An untrusted Origin is the carrier's 403, decided by the authorizer.
    handle.set_admission(Some(Arc::new(Fixed::new(Admission::Deny(403)))));
    assert!(http(&handle, "GET /inspector/devtools/devtools_app.html HTTP/1.1\r\nOrigin: http://untrusted.invalid\r\n\r\n").starts_with("HTTP/1.1 403"));
    // Discovery and the Worker's page target keep the original loopback-only rule.
    assert!(http(&handle, "GET /json HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 200"));
    assert!(Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").is_ok());
}

#[test]
fn devtools_routes_refuse_an_authenticated_non_owner_before_serving_or_upgrading() {
    let _lock = hub_lock();
    let assets = tempfile::tempdir().unwrap();
    std::fs::write(assets.path().join("devtools_app.html"), "<!doctype html>").unwrap();
    let handle = start(InspectorOptions { devtools_assets_dir: Some(assets.path().to_path_buf()), ..Default::default() });
    let guest = Arc::new(Fixed::new(Admission::Allow(InspectorPeer { principal_kind: "inspector-authorization-test".into() })));
    handle.set_admission(Some(guest.clone()));
    let page = http(&handle, "GET /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 403") && page.contains("Cache-Control: no-store") && page.ends_with("forbidden"), "{page}");
    assert!(!page.contains("<!doctype html>"));
    let head = http(&handle, "HEAD /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 403") && head.ends_with("\r\n\r\n"), "{head}");
    // Before the redirect too.
    let redirect = http(&handle, "GET /inspector/devtools HTTP/1.1\r\n\r\n");
    assert!(redirect.starts_with("HTTP/1.1 403") && !redirect.contains("Location"));
    let relay = http(&handle, &upgrade_request("/inspector/devtools/cdp"));
    assert!(relay.starts_with("HTTP/1.1 403 Forbidden\r\n"), "{relay}");
    assert!(relay.to_lowercase().contains("cache-control: no-store"));
    assert_eq!(handle.hub().session_count(), 0);
    assert_eq!(guest.seen.lock().unwrap().len(), 4);
}

#[test]
fn devtools_routes_serve_an_owner_and_validate_the_upgrade() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions::default());
    handle.set_admission(Some(Arc::new(Fixed::new(owner()))));
    let base = handle.endpoint.http_url.replace("http://", "ws://");
    let mut relay = Cdp::connect(&format!("{base}inspector/devtools/cdp"), "?clientSourceId=client-fixture").unwrap();
    let (sources, _) = relay.call(1, "DSHInspector.getSources", json!({}));
    assert!(sources["result"]["sources"].is_array());
    let selector = http(&handle, &upgrade_request("/inspector/devtools/cdp?clientSourceId=a&clientSourceId=b"));
    assert!(selector.starts_with("HTTP/1.1 400"));
    let key = ws::client_key();
    let upgrade = |method: &str, version: &str, connection: &str, ws_version: &str| {
        http(&handle, &format!(
            "{method} /inspector/devtools/cdp {version}\r\nUpgrade: websocket\r\nConnection: {connection}\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: {ws_version}\r\n\r\n"
        ))
    };
    assert!(upgrade("POST", "HTTP/1.1", "Upgrade", "13").starts_with("HTTP/1.1 405"));
    assert!(upgrade("GET", "HTTP/1.0", "Upgrade", "13").starts_with("HTTP/1.1 400"));
    assert!(upgrade("GET", "HTTP/1.1", "keep-alive", "13").starts_with("HTTP/1.1 400"));
    let version = upgrade("GET", "HTTP/1.1", "Upgrade", "12");
    assert!(version.starts_with("HTTP/1.1 400") && version.contains("Sec-WebSocket-Version: 13, 8"));
    let bad_key = http(&handle, "GET /inspector/devtools/cdp HTTP/1.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: short\r\nSec-WebSocket-Version: 13\r\n\r\n");
    assert!(bad_key.starts_with("HTTP/1.1 400"));
    // Any other upgrade under the prefix is not a route: closed before admission, no answer.
    assert_eq!(http(&handle, &upgrade_request("/inspector/devtools/other")), "");
    // `ws` selects the first offered subprotocol; a malformed offer is refused.
    let offered = Cdp::connect_with(&format!("{base}inspector/devtools/cdp"), "", "Sec-WebSocket-Protocol: dsh-fixture, dsh-other\r\n");
    assert!(offered.is_ok());
    let raw = response_head(&handle, &format!(
        "GET /inspector/devtools/cdp HTTP/1.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Protocol: dsh-fixture, dsh-other\r\n\r\n"
    ));
    assert!(raw.contains("Sec-WebSocket-Protocol: dsh-fixture\r\n"), "{raw}");
    let duplicate = http(&handle, &format!(
        "GET /inspector/devtools/cdp HTTP/1.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Protocol: a, a\r\n\r\n"
    ));
    assert!(duplicate.starts_with("HTTP/1.1 400"));
    // The peer's close code and reason are echoed, an empty close stays empty.
    let mut closing = Cdp::connect(&format!("{base}inspector/devtools/cdp"), "").unwrap();
    let mut frame = vec![0x88, 0x80 | 5, 0, 0, 0, 0];
    frame.extend_from_slice(&[0x0f, 0xa1, b'b', b'y', b'e']);
    closing.stream.write_all(&frame).unwrap();
    assert_eq!(closing.next(), Message::Close(Some(4001), "bye".into()));
    let mut empty = Cdp::connect(&format!("{base}inspector/devtools/cdp"), "").unwrap();
    empty.stream.write_all(&[0x88, 0x80, 0, 0, 0, 0]).unwrap();
    assert_eq!(empty.next(), Message::Close(None, String::new()));
}

// ---- WebSocket framing ----

fn client_frame(fin: bool, opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![(if fin { 0x80 } else { 0 }) | opcode, 0x80 | payload.len() as u8];
    let mask = [1u8, 2, 3, 4];
    out.extend_from_slice(&mask);
    out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    out
}

#[test]
fn websocket_reader_keeps_a_fragmented_message_across_control_frames() {
    let mut bytes = client_frame(false, 0x1, b"{\"id\":");
    bytes.extend(client_frame(true, 0x9, b"ping"));
    bytes.extend(client_frame(true, 0xA, b""));
    bytes.extend(client_frame(true, 0x0, b"1}"));
    let mut input = std::io::Cursor::new(bytes);
    let mut reader = ws::MessageReader::new(1024, true);
    assert_eq!(reader.next(&mut input).unwrap(), Message::Ping(b"ping".to_vec()));
    assert_eq!(reader.next(&mut input).unwrap(), Message::Pong);
    assert_eq!(reader.next(&mut input).unwrap(), Message::Text("{\"id\":1}".into()));
}

#[test]
fn websocket_reader_validates_close_codes_and_reasons() {
    let close = |payload: &[u8]| ws::read_message(&mut std::io::Cursor::new(client_frame(true, 0x8, payload)), 1024, true);
    assert_eq!(close(b"").unwrap(), Message::Close(None, String::new()));
    assert_eq!(close(&[0x03, 0xe8, b'o', b'k']).unwrap(), Message::Close(Some(1000), "ok".into()));
    assert_eq!(close(&[0x0f, 0xa0]).unwrap(), Message::Close(Some(4000), String::new()));
    for code in [999u16, 1004, 1005, 1006, 1015, 2999, 5000] {
        assert!(matches!(close(&code.to_be_bytes()), Err(ws::ReadError::Protocol(1002, _))), "{code}");
    }
    assert!(matches!(close(&[0x03]), Err(ws::ReadError::Protocol(1002, _))));
    assert!(matches!(close(&[0x03, 0xe8, 0xff]), Err(ws::ReadError::Protocol(1007, _))));
}

// ---- connection bounds ----

fn socket_pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    (server, client)
}

#[test]
fn session_sink_disconnects_an_over_budget_reader_without_blocking() {
    let (server, mut client) = socket_pair();
    // No writer drains this queue: the reader is as slow as it gets.
    let (tx, rx) = mpsc::channel::<Outbound>();
    let sink = SessionSink::new(tx, Arc::new(AtomicUsize::new(0)), 1_000, server.try_clone().unwrap());
    let started = Instant::now();
    for _ in 0..3 {
        sink.send(Outbound::Text("x".repeat(400)));
    }
    assert!(sink.overflowed());
    // Two texts plus the queued Abort, each with the per-entry charge.
    let charged = 2 * (400 + super::server::OUTBOUND_ENTRY_COST) + super::server::OUTBOUND_ENTRY_COST;
    assert_eq!(sink.queued(), charged);
    for _ in 0..1_000 {
        sink.send(Outbound::Text("x".repeat(400)));
    }
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(sink.queued(), charged);
    assert_eq!(rx.try_iter().filter(|m| matches!(m, Outbound::Abort)).count(), 1);
    client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut buf = [0u8; 1];
    assert_eq!(client.read(&mut buf).unwrap_or(0), 0, "the socket was cut");
}

#[test]
fn hub_disconnects_a_slow_cdp_reader_and_keeps_serving_others() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions {
        max_request_body_bytes: Some(1_024),
        max_response_body_bytes: Some(1_024),
        max_body_chunk_bytes: Some(1_024),
        max_source_frame_bytes: Some(16 * 1024),
        max_session_outbound_bytes: Some(64 * 1024),
        ..Default::default()
    });
    let mut slow = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap();
    slow.call(1, "Network.enable", json!({}));
    let padding = "p".repeat(2_048);
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut sent = 0;
    // The slow client never reads again; the capture side keeps publishing without waiting.
    while handle.hub().session_count() > 0 && Instant::now() < deadline {
        for _ in 0..50 {
            let observed = capture::observe_request(RequestStart {
                url: "https://example.test/", method: "GET", headers: vec![("x-padding".into(), padding.clone())], has_body: false,
            });
            if let Some(observed) = observed {
                observed.fail("TypeError: fetch failed", false);
            }
            sent += 1;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(handle.hub().session_count(), 0, "slow reader still attached after {sent} requests");
    let mut fresh = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap();
    let (reply, _) = fresh.call(1, "DSHInspector.getSources", json!({}));
    assert!(reply["result"]["sources"].is_array());
    drop(slow);
}

#[test]
fn hub_refuses_connections_past_the_limit_and_slow_heads_past_the_deadline() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions::default());
    let address = handle.endpoint.http_url.trim_start_matches("http://").trim_end_matches('/').to_string();
    let idle: Vec<TcpStream> = (0..MAX_CONNECTIONS).map(|_| TcpStream::connect(&address).unwrap()).collect();
    let deadline = Instant::now() + Duration::from_secs(5);
    while handle.hub().connection_count() < MAX_CONNECTIONS && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(handle.hub().connection_count(), MAX_CONNECTIONS);
    let mut over = TcpStream::connect(&address).unwrap();
    over.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut out = String::new();
    let _ = over.read_to_string(&mut out);
    assert!(out.starts_with("HTTP/1.1 503"), "{out}");
    drop(idle);
    let deadline = Instant::now() + Duration::from_secs(5);
    while handle.hub().connection_count() > 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(http(&handle, "GET /json HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 200"));

    // A head that keeps trickling in still ends at the absolute deadline.
    let (mut server, mut client) = socket_pair();
    let trickle = std::thread::spawn(move || {
        for byte in b"GET /json HTTP/1.1\r\nX-Slow: ".iter().chain(std::iter::repeat(&b'a').take(200)) {
            if client.write_all(&[*byte]).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let started = Instant::now();
    assert!(read_head_for_test(&mut server, started + Duration::from_millis(300)).is_none());
    assert!(started.elapsed() < Duration::from_secs(2));
    drop(server);
    let _ = trickle.join();
}

#[test]
fn session_sink_charges_zero_length_entries() {
    let (server, mut client) = socket_pair();
    let (tx, rx) = mpsc::channel::<Outbound>();
    let sink = SessionSink::new(tx, Arc::new(AtomicUsize::new(0)), 1_000, server.try_clone().unwrap());
    // A ping flood answered with empty Pongs while the writer is stalled.
    for _ in 0..100_000 {
        sink.send(Outbound::Pong(Vec::new()));
    }
    assert!(sink.overflowed());
    let queued = rx.try_iter().filter(|m| matches!(m, Outbound::Pong(_))).count();
    assert_eq!(queued, 1_000 / super::server::OUTBOUND_ENTRY_COST);
    client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut buf = [0u8; 1];
    assert_eq!(client.read(&mut buf).unwrap_or(0), 0);
}

#[test]
fn session_budget_minimum_covers_an_escaped_post_data_reply() {
    let small = |budget, frame| InspectorOptions {
        max_request_body_bytes: Some(1_000),
        max_response_body_bytes: Some(30),
        max_body_chunk_bytes: Some(1_024),
        max_source_frame_bytes: Some(frame),
        max_session_outbound_bytes: Some(budget),
        ..Default::default()
    };
    // 6 bytes per retained byte (`\u0000`) plus envelope room plus the entry charge.
    assert!(resolve_inspector_options(&small(6_000 + 4_096 + 64, 8_192)).is_ok());
    assert_eq!(resolve_inspector_options(&small(6_000 + 4_095 + 64, 8_192)).unwrap_err(), "inspector: maxSessionOutboundBytes cannot carry one body reply");
    // An ingest client's query reply may be one whole source frame.
    assert!(resolve_inspector_options(&small(20_000 + 64, 20_000)).is_ok());
    assert_eq!(resolve_inspector_options(&small(20_000 + 63, 20_000)).unwrap_err(), "inspector: maxSessionOutboundBytes cannot carry one source frame");
    let spec = resolve_inspector_options(&InspectorOptions::default()).unwrap();
    assert_eq!(encoded_body_reply_bytes(&spec), 6 * 8 * 1024 * 1024 + 4_096);
}

#[test]
fn capture_completes_a_taken_upload_after_the_response_and_marks_read_errors() {
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 64, max_response_body_bytes: 64, max_chunk_bytes: 64 };
    let mut observed = observe_request_on(host.clone(), limits, RequestStart { url: "https://a.test/", method: "POST", headers: vec![], has_body: true });
    let mut upload = observed.take_request_body().unwrap();
    upload.chunk(b"early");
    observed.response("https://a.test/", 200, "OK", vec![]);
    observed.finish(None);
    upload.chunk(b"-late");
    upload.end(None);
    let mut failing = observe_request_on(host.clone(), limits, RequestStart { url: "https://b.test/", method: "POST", headers: vec![], has_body: true });
    failing.request_body(b"x");
    failing.request_body_end(Some("TypeError: body stream errored"));
    failing.fail("TypeError: fetch failed", false);
    let records = drain(&host);
    let topics: Vec<&str> = records.iter().take(6).map(|r| r.topic.as_str()).collect();
    assert_eq!(topics, vec!["fetch/start", "fetch/request-body-chunk", "fetch/response", "fetch/end", "fetch/request-body-chunk", "fetch/request-body-end"]);
    assert_eq!((records[5].payload["capturedBytes"].clone(), records[5].payload["truncated"].clone()), (json!(10), json!(false)));
    let failed = records.iter().filter(|r| r.topic == "fetch/request-body-end").nth(1).unwrap();
    assert_eq!((failed.payload["truncated"].clone(), failed.payload["captureError"].clone()), (json!(true), json!("TypeError: body stream errored")));
}

#[test]
fn cordis_producer_projects_fibers_and_truncates_like_the_collector() {
    use super::cordis::{CordisTreeProducer, FiberRecord};
    let fibers = [FiberRecord { uid: 3, parent: None }, FiberRecord { uid: 1, parent: None }, FiberRecord { uid: 2, parent: Some(1) }];
    let mut producer = CordisTreeProducer::new(100, 1 << 20);
    let tree = producer.snapshot(&fibers).unwrap();
    assert!(parse_cordis_tree_snapshot(&tree, 100).is_ok());
    assert_eq!(tree["revision"], json!(1));
    let top: Vec<Value> = tree["root"]["children"].as_array().unwrap().iter().map(|f| f["uid"].clone()).collect();
    assert_eq!(top, vec![json!(1), json!(3)]);
    assert_eq!(tree["root"]["children"][0]["children"][0]["children"][0]["uid"], json!(2));
    assert_eq!(tree["truncated"], json!(false));
    // Root + two fibers with their contexts = 5 nodes: the third fiber does not fit.
    let mut small = CordisTreeProducer::new(5, 1 << 20);
    let cut = small.snapshot(&fibers).unwrap();
    assert_eq!(cut["truncated"], json!(true));
    assert!(parse_cordis_tree_snapshot(&cut, 5).is_ok());
    assert_eq!(producer.snapshot(&[]).unwrap()["revision"], json!(2));
}

struct FakeHost {
    assets: std::path::PathBuf,
}

impl super::host::InspectorHost for FakeHost {
    fn config(&self) -> Value {
        json!({ "port": 0, "captureFetch": false })
    }
    fn devtools_assets_dir(&self) -> Option<std::path::PathBuf> {
        Some(self.assets.clone())
    }
    fn admission(&self) -> Option<Arc<dyn InspectorAdmission>> {
        Some(Arc::new(Fixed::new(owner())))
    }
    fn ready(&self, _: &super::InspectorEndpoint) {}
}

#[test]
fn host_entry_installs_admission_assets_and_the_host_tree() {
    let _lock = hub_lock();
    let assets = tempfile::tempdir().unwrap();
    std::fs::write(assets.path().join("devtools_app.html"), "<!doctype html>").unwrap();
    let handle = super::start_inspector(&FakeHost { assets: assets.path().to_path_buf() }).unwrap();
    let page = http(&handle, "GET /inspector/devtools/devtools_app.html HTTP/1.1\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 200") && page.ends_with("<!doctype html>"), "{page}");
    assert!(capture::observe_request(RequestStart { url: "u", method: "GET", headers: vec![], has_body: false }).is_none());
    let service = handle.service();
    let deadline = Instant::now() + Duration::from_secs(5);
    while service.cordis_tree()["host"].is_null() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    // No inspected root: the Host tree is the bare root Context.
    assert_eq!(service.cordis_tree()["host"]["root"]["children"], json!([]));
    assert_eq!(handle.close(), Ok(()));
}

#[test]
fn capture_observes_a_built_reqwest_request_and_its_response_head() {
    let _lock = hub_lock();
    let handle = start(InspectorOptions::default());
    let mut request = reqwest::Request::new(reqwest::Method::POST, "https://api.example.test/v1?key=1".parse().unwrap());
    request.headers_mut().insert("authorization", "Bearer secret".parse().unwrap());
    *request.body_mut() = Some(reqwest::Body::from("{\"a\":1}"));
    let observed = capture::observe_built(&request).expect("capture installed");
    observed.fail(capture::FETCH_FAILED, false);
    let mut cdp = Cdp::connect(&handle.endpoint.web_socket_debugger_url, "").unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let replay = loop {
        let (_, replay) = cdp.call(1, "Network.enable", json!({}));
        if replay.len() >= 2 || Instant::now() > deadline {
            break replay;
        }
        cdp.call(2, "Network.disable", json!({}));
        std::thread::sleep(Duration::from_millis(10));
    };
    let sent = &replay[0]["params"]["request"];
    assert_eq!((sent["method"].clone(), sent["headers"]["authorization"].clone()), (json!("POST"), json!("Bearer secret")));
    assert_eq!(replay[1]["params"]["errorText"], json!("TypeError: fetch failed"));
    let id = replay[0]["params"]["requestId"].clone();
    let (post, _) = cdp.call(3, "Network.getRequestPostData", json!({ "requestId": id }));
    assert_eq!(post["result"]["postData"], json!("{\"a\":1}"));
}

#[test]
fn repeated_header_lines_combine_like_node() {
    let combined = super::server::combine_headers_for_test(&[
        ("sec-websocket-protocol", "a"),
        ("host", "127.0.0.1:1"),
        ("sec-websocket-protocol", "dsh-inspector-v0-token"),
        ("host", "evil.test"),
        ("cookie", "a=1"),
        ("cookie", "b=2"),
    ]);
    assert_eq!(combined, vec![
        ("sec-websocket-protocol".to_string(), "a, dsh-inspector-v0-token".to_string()),
        ("host".to_string(), "127.0.0.1:1".to_string()),
        ("cookie".to_string(), "a=1; b=2".to_string()),
    ]);
}

#[test]
fn wire_json_parses_deep_trees_lone_surrogates_and_rejects_bad_text() {
    let deep = format!("{}1{}", "[".repeat(600), "]".repeat(600));
    let mut value = &parse_wire_json(&deep).unwrap();
    for _ in 0..600 {
        value = &value[0];
    }
    assert_eq!(value, &json!(1));
    assert!(serde_json::from_str::<Value>(&deep).is_err(), "serde_json's own limit is what this replaces");
    assert!(parse_wire_json(&format!("{}{}", "[".repeat(MAX_WIRE_JSON_DEPTH + 1), "]".repeat(MAX_WIRE_JSON_DEPTH + 1))).is_err());
    assert_eq!(parse_wire_json(r#"{"s":"a\ud800b\udc00\ud83d\ude00"}"#).unwrap(), json!({ "s": "a\u{FFFD}b\u{FFFD}\u{1F600}" }));
    let duplicate = parse_wire_json(r#"{"a":1,"b":2,"a":3}"#).unwrap();
    assert_eq!(duplicate.as_object().unwrap().iter().map(|(k, v)| (k.as_str(), v.clone())).collect::<Vec<_>>(), vec![("a", json!(3)), ("b", json!(2))]);
    assert_eq!(parse_wire_json(" {\"x\" : [true,false,null,-1.5e2,\"\\n\\u00e9\"]} ").unwrap(), json!({ "x": [true, false, null, -150.0, "\né"] }));
    for bad in ["", "[1,]", "{\"a\"}", "01", "[1] x", "\"\u{1}\"", "{\"a\":1,}", "tru", "\"\\x\"", "[\"\\u12\"]", "1e400"] {
        assert!(parse_wire_json(bad).is_err(), "{bad}");
    }
}

#[test]
fn cordis_store_keeps_source_order_and_reinstalls_an_equal_revision_after_close() {
    use super::cordis::CordisTreeStore;
    let tree = |revision: u64| json!({ "schemaVersion": 0, "revision": revision, "objectRegistryId": "r", "truncated": false,
        "root": { "kind": "context", "objectHandle": "c0", "children": [] } });
    let client = |id: &str, generation: &str| SourceDescriptor {
        source_id: id.into(),
        generation: generation.into(),
        kind: "client".into(),
        label: id.into(),
        time_origin_ms: 0.0,
    };
    let records = |revision| vec![rec(1, "cordis/tree", tree(revision))];
    let order = |store: &CordisTreeStore| {
        store.read_tree(None)["clients"].as_array().unwrap().iter()
            .map(|c| (c["source"]["sourceId"].as_str().unwrap().to_string(), c["connection"]["state"].as_str().unwrap().to_string()))
            .collect::<Vec<_>>()
    };
    let mut store = CordisTreeStore::new(64, 8);
    let (a, b) = (client("a", "g1"), client("b", "g1"));
    assert!(store.append(&a, &records(1)).unwrap());
    assert!(store.append(&b, &records(1)).unwrap());
    assert!(store.append(&a, &records(2)).unwrap());
    store.close(&a, "gone");
    assert_eq!(order(&store), vec![("a".into(), "disconnected".into()), ("b".into(), "connected".into())]);
    // The same generation reopens with its retained revision: live again, still first.
    assert!(store.replace(&a, &records(2)).unwrap());
    assert_eq!(order(&store), vec![("a".into(), "connected".into()), ("b".into(), "connected".into())]);
    assert!(!store.replace(&a, &records(2)).unwrap());
    // A new generation also replaces in place.
    assert!(store.append(&client("a", "g2"), &records(1)).unwrap());
    assert_eq!(order(&store)[0].0, "a");
    // Eviction walks the disconnected set in close order.
    let mut bounded = CordisTreeStore::new(64, 1);
    bounded.append(&a, &records(1)).unwrap();
    bounded.append(&b, &records(1)).unwrap();
    bounded.close(&b, "x");
    bounded.close(&a, "y");
    assert_eq!(order(&bounded), vec![("a".into(), "disconnected".into())]);
}

#[test]
fn host_source_uses_a_wall_clock_time_origin() {
    let now = wall_time_ms();
    let origin = time_origin_ms();
    assert!(origin > 1.6e12 && origin <= now + 1.0, "{origin} vs {now}");
    assert!((origin + monotonic_ms() - now).abs() < 1_000.0);
}

#[derive(Default)]
struct TestRoot {
    records: Mutex<Vec<super::FiberRecord>>,
    collections: AtomicUsize,
}

impl super::FiberSource for TestRoot {
    fn fiber_records(&self) -> Vec<super::FiberRecord> {
        self.collections.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.records.lock().unwrap().clone()
    }
}

struct RootHost(std::sync::Weak<dyn super::FiberSource>);

impl super::host::InspectorHost for RootHost {
    fn config(&self) -> Value {
        json!({ "port": 0, "captureFetch": false })
    }
    fn devtools_assets_dir(&self) -> Option<std::path::PathBuf> {
        None
    }
    fn admission(&self) -> Option<Arc<dyn InspectorAdmission>> {
        None
    }
    fn fiber_source(&self) -> Option<std::sync::Weak<dyn super::FiberSource>> {
        Some(self.0.clone())
    }
    fn ready(&self, _: &super::InspectorEndpoint) {}
}

#[test]
fn fiber_changes_republish_the_inspected_root_until_the_inspector_stops() {
    use super::{fibers_changed, FiberRecord};
    let _lock = hub_lock();
    let root = Arc::new(TestRoot::default());
    *root.records.lock().unwrap() = vec![FiberRecord { uid: 7, parent: None }];
    let weak: std::sync::Weak<dyn super::FiberSource> = Arc::downgrade(&root) as std::sync::Weak<TestRoot>;
    let handle = super::start_inspector(&RootHost(weak)).unwrap();
    let service = handle.service();
    let host_uids = |service: &super::InspectorService| -> Vec<Value> {
        service.cordis_tree()["host"]["root"]["children"].as_array().map(|c| c.iter().map(|f| f["uid"].clone()).collect()).unwrap_or_default()
    };
    // The first tree is collected from the root during start.
    let deadline = Instant::now() + Duration::from_secs(5);
    while host_uids(&service) != vec![json!(7)] {
        assert!(Instant::now() < deadline, "{}", service.cordis_tree());
        std::thread::sleep(Duration::from_millis(5));
    }
    // A change only marks the tree dirty; the publisher re-collects the latest records.
    *root.records.lock().unwrap() = vec![FiberRecord { uid: 1, parent: None }, FiberRecord { uid: 2, parent: Some(1) }];
    {
        // Callable while the root's own list is locked: nothing is collected here.
        let _held = root.records.lock().unwrap();
        fibers_changed(&*root);
        fibers_changed(&*root);
    }
    while host_uids(&service) != vec![json!(1)] {
        assert!(Instant::now() < deadline, "{}", service.cordis_tree());
        std::thread::sleep(Duration::from_millis(5));
    }
    // Another root's changes are not this inspector's.
    let other = TestRoot::default();
    fibers_changed(&other);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(other.collections.load(std::sync::atomic::Ordering::SeqCst), 0);
    // Disposal removes the fiber.
    *root.records.lock().unwrap() = vec![FiberRecord { uid: 2, parent: None }];
    fibers_changed(&*root);
    while host_uids(&service) != vec![json!(2)] {
        assert!(Instant::now() < deadline, "{}", service.cordis_tree());
        std::thread::sleep(Duration::from_millis(5));
    }
    // Shutdown joins the publisher thread with the hub's other counted threads.
    assert_eq!(handle.close(), Ok(()));
    let collected = root.collections.load(std::sync::atomic::Ordering::SeqCst);
    fibers_changed(&*root);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(root.collections.load(std::sync::atomic::Ordering::SeqCst), collected, "no collection without a running inspector");
}

#[test]
fn fetch_headers_combine_repeated_names_like_headers_entries() {
    let entries = capture::fetch_header_entries(vec![
        ("X-B".into(), "1".into()), ("a".into(), "x".into()), ("x-b".into(), "2".into()),
        ("Set-Cookie".into(), "s1".into()), ("set-cookie".into(), "s2".into()),
    ]);
    let expected: Vec<(String, String)> = [("a", "x"), ("set-cookie", "s1"), ("set-cookie", "s2"), ("x-b", "1, 2")]
        .iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    assert_eq!(entries, expected);
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 8, max_response_body_bytes: 8, max_chunk_bytes: 8 };
    let headers = vec![("Accept".into(), "a".into()), ("accept".into(), "b".into())];
    let mut observed = observe_request_on(host.clone(), limits, RequestStart { url: "https://a.test/", method: "GET", headers, has_body: false });
    observed.response("https://a.test/", 200, "OK", vec![("Vary".into(), "x".into()), ("vary".into(), "y".into())]);
    observed.finish(None);
    let records = drain(&host);
    assert_eq!(records[0].payload["headers"], json!([["accept", "a, b"]]));
    let response = records.iter().find(|r| r.topic == "fetch/response").unwrap();
    assert_eq!(response.payload["headers"], json!([["vary", "x, y"]]));
}

#[test]
fn body_capture_ends_at_the_limit_and_when_the_inspector_stops() {
    let _lock = hub_lock();
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 4, max_response_body_bytes: 4, max_chunk_bytes: 4 };
    let lifetime = capture::install(host.clone(), Some(limits));
    let start = |url| RequestStart { url, method: "POST", headers: vec![], has_body: true };
    // Overflow: the end is published at once (truncated, no error) and later input is ignored.
    let mut full = capture::observe_request(start("https://a.test/")).unwrap();
    full.request_body(b"12345");
    full.request_body(b"6");
    full.response("https://a.test/", 200, "OK", vec![]);
    assert!(!full.is_ended());
    full.response_body(b"abcdef");
    assert!(full.is_ended());
    full.response_body(b"g");
    full.finish(None);
    // A registered drain is told to stop and awaited by uninstall.
    let mut draining = capture::observe_request(start("https://b.test/")).unwrap();
    draining.request_body_end(None);
    draining.response("https://b.test/", 200, "OK", vec![]);
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = draining.drain_guard(move || { let _ = stop_tx.send(()); }).unwrap();
    let reader = std::thread::spawn(move || {
        stop_rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        draining.stopped();
        drop(guard);
    });
    // An unregistered observation still reading when the inspector stops.
    let mut late = capture::observe_request(start("https://c.test/")).unwrap();
    late.request_body_end(None);
    late.response("https://c.test/", 200, "OK", vec![]);
    let began = Instant::now();
    assert_eq!(capture::uninstall(&lifetime, Instant::now() + Duration::from_secs(5)), Ok(()));
    assert!(began.elapsed() >= Duration::from_millis(100), "uninstall awaited the drain");
    let records = drain(&host);
    let ends: Vec<&Value> = records.iter().filter(|r| r.topic == "fetch/end").map(|r| &r.payload).collect();
    assert_eq!(ends.len(), 2, "{records:?}");
    assert_eq!((ends[0]["capturedBytes"].clone(), ends[0]["responseBodyTruncated"].clone()), (json!(4), json!(true)));
    assert!(ends[0].get("responseCaptureError").is_none());
    assert_eq!(ends[1]["responseCaptureError"], json!(capture::CAPTURE_STOPPED));
    assert_eq!(ends[1]["responseBodyTruncated"], json!(false));
    let uploads: Vec<&Value> = records.iter().filter(|r| r.topic == "fetch/request-body-end").map(|r| &r.payload).collect();
    assert_eq!((uploads[0]["capturedBytes"].clone(), uploads[0]["truncated"].clone()), (json!(4), json!(true)));
    reader.join().unwrap();
    // After stop: no new drain registers, and the next chunk ends the capture as stopped.
    assert!(late.drain_guard(|| {}).is_none());
    late.response_body(b"x");
    assert!(late.is_ended());
    let after = drain(&host);
    assert_eq!(after.iter().filter(|r| r.topic == "fetch/end").count(), 1);
    assert_eq!(after.last().unwrap().payload["responseCaptureError"], json!(capture::CAPTURE_STOPPED));
}

#[test]
fn handle_and_service_can_be_shared_across_threads() {
    // The desktop holds the handle in its `Arc<Host>` and closes it from a blocking task.
    fn shared<T: Send + Sync>() {}
    shared::<InspectorHandle>();
    shared::<super::InspectorService>();
}

#[test]
fn a_drain_held_past_the_deadline_fails_the_stop() {
    let _lock = hub_lock();
    let host = test_source();
    let limits = CaptureLimits { max_request_body_bytes: 8, max_response_body_bytes: 8, max_chunk_bytes: 8 };
    let lifetime = capture::install(host.clone(), Some(limits));
    let mut held = capture::observe_request(RequestStart { url: "https://a.test/", method: "GET", headers: vec![], has_body: false }).unwrap();
    held.response("https://a.test/", 200, "OK", vec![]);
    let guard = held.drain_guard(|| {}).unwrap();
    // The deadline is the caller's clock: an already-spent budget expires at once.
    let began = Instant::now();
    assert_eq!(capture::uninstall(&lifetime, began + Duration::from_millis(50)), Err("inspector: shutdown exceeded stopTimeoutMs".into()));
    assert!(began.elapsed() < Duration::from_secs(2));
    drop(guard);
    held.stopped();
}

#[test]
fn each_inspector_follows_only_its_own_root() {
    use super::{fibers_changed, FiberRecord};
    let _lock = hub_lock();
    let first = Arc::new(TestRoot::default());
    let second = Arc::new(TestRoot::default());
    let weak = |root: &Arc<TestRoot>| -> std::sync::Weak<dyn super::FiberSource> { Arc::downgrade(root) as std::sync::Weak<TestRoot> };
    let a = super::start_inspector(&RootHost(weak(&first))).unwrap();
    let b = super::start_inspector(&RootHost(weak(&second))).unwrap();
    let uids = |handle: &InspectorHandle| -> Vec<Value> {
        handle.service().cordis_tree()["host"]["root"]["children"].as_array().map(|c| c.iter().map(|f| f["uid"].clone()).collect()).unwrap_or_default()
    };
    *first.records.lock().unwrap() = vec![FiberRecord { uid: 1, parent: None }];
    *second.records.lock().unwrap() = vec![FiberRecord { uid: 2, parent: None }];
    fibers_changed(&*first);
    fibers_changed(&*second);
    let deadline = Instant::now() + Duration::from_secs(5);
    while uids(&a) != vec![json!(1)] || uids(&b) != vec![json!(2)] {
        assert!(Instant::now() < deadline, "{:?} {:?}", uids(&a), uids(&b));
        std::thread::sleep(Duration::from_millis(5));
    }
    // Stopping one leaves the other subscribed.
    assert_eq!(a.close(), Ok(()));
    *second.records.lock().unwrap() = vec![FiberRecord { uid: 3, parent: None }];
    fibers_changed(&*second);
    while uids(&b) != vec![json!(3)] {
        assert!(Instant::now() < deadline, "{:?}", uids(&b));
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(b.close(), Ok(()));
}

#[test]
fn closing_an_inspector_stops_its_own_readers_after_another_took_the_slot() {
    let _lock = hub_lock();
    let a = start(InspectorOptions { stop_timeout_ms: Some(5_000), ..Default::default() });
    let mut observed = capture::observe_request(RequestStart { url: "https://a.test/", method: "GET", headers: vec![], has_body: false })
        .expect("A captures");
    observed.response("https://a.test/", 200, "OK", vec![]);
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = observed.drain_guard(move || { let _ = stop_tx.send(()); }).unwrap();
    let reader = std::thread::spawn(move || {
        stop_rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        observed.stopped();
        drop(guard);
    });
    // B takes the routing slot; A still owns the reader it started.
    let b = start(InspectorOptions::default());
    let began = Instant::now();
    assert_eq!(a.close(), Ok(()));
    assert!(began.elapsed() >= Duration::from_millis(100), "A awaited its own reader");
    reader.join().unwrap();
    // A's close left B's routing in place.
    assert!(capture::observe_request(RequestStart { url: "u", method: "GET", headers: vec![], has_body: false }).is_some());
    assert_eq!(b.close(), Ok(()));
    assert!(capture::observe_request(RequestStart { url: "u", method: "GET", headers: vec![], has_body: false }).is_none());
}
