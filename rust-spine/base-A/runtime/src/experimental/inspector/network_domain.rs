//! `worker/cdp/domains/network/session.ts`: CDP `Network` projection over [`NetworkStore`].

use super::network_store::{Header, IngestedRecord, NetworkEvent, NetworkStore, SourceDescriptor};
use base64::Engine;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// The CDP session slice used by the Network domain.
pub trait NetworkSink: Send + Sync {
    fn send_event(&self, method: &str, params: Value);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ResourceType {
    EventSource,
    Fetch,
}

impl ResourceType {
    fn name(self) -> &'static str {
        match self {
            ResourceType::EventSource => "EventSource",
            ResourceType::Fetch => "Fetch",
        }
    }
}

struct Enabled {
    sink: Arc<dyn NetworkSink>,
    pending_starts: HashMap<String, NetworkEvent>,
    request_types: HashMap<String, ResourceType>,
}

/// `NetworkDomain`: owns the store; sessions are addressed by their connection id.
pub struct NetworkDomain {
    pub store: NetworkStore,
    enabled: Vec<(u64, Enabled)>,
    streamed: HashMap<u64, HashSet<String>>,
}

impl NetworkDomain {
    pub fn new(store: NetworkStore) -> Self {
        Self { store, enabled: Vec::new(), streamed: HashMap::new() }
    }

    /// Ingest records and project the resulting events to every enabled session.
    pub fn append(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) {
        let events = self.store.append(source, records);
        self.receive_all(events);
    }

    pub fn replace(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) {
        let events = self.store.replace(source, records);
        self.receive_all(events);
    }

    pub fn close_source(&mut self, source: &SourceDescriptor, reason: &str) {
        let events = self.store.close(source, reason);
        self.receive_all(events);
    }

    pub fn enable(&mut self, session: u64, sink: Arc<dyn NetworkSink>) {
        if self.enabled.iter().any(|(id, _)| *id == session) {
            return;
        }
        let mut state = Enabled { sink, pending_starts: HashMap::new(), request_types: HashMap::new() };
        for event in self.store.replay() {
            send(&mut state, &self.streamed, session, event);
        }
        self.enabled.push((session, state));
    }

    pub fn disable(&mut self, session: u64) {
        self.enabled.retain(|(id, _)| *id != session);
        self.streamed.remove(&session);
    }

    /// Forget a closed DevTools connection.
    pub fn detach(&mut self, session: u64) {
        self.disable(session);
    }

    pub fn close(&mut self) {
        self.enabled.clear();
        self.streamed.clear();
        self.store.dispose();
    }

    /// Handle one `Network.*` method for a session.
    pub fn handle(&mut self, method: &str, params: &Map<String, Value>, session: u64, sink: Arc<dyn NetworkSink>) -> Result<Value, String> {
        let request_id = params.get("requestId").cloned().unwrap_or(Value::Null);
        match method {
            "Network.enable" => {
                self.enable(session, sink);
                Ok(json!({}))
            }
            "Network.disable" => {
                self.disable(session);
                Ok(json!({}))
            }
            "Network.getResponseBody" => {
                let body = self.store.response_body(&request_id)?;
                let mut result = json!({
                    "body": b64(&body.bytes), "base64Encoded": true, "dshInspectorTruncated": body.truncated,
                });
                if let Some(error) = body.capture_error {
                    result["dshInspectorCaptureError"] = Value::String(error);
                }
                Ok(result)
            }
            "Network.getRequestPostData" => {
                let body = self.store.request_body(&request_id)?;
                let mut result = json!({
                    "postData": String::from_utf8_lossy(&body.bytes), "dshInspectorTruncated": body.truncated,
                });
                if let Some(error) = body.capture_error {
                    result["dshInspectorCaptureError"] = Value::String(error);
                }
                Ok(result)
            }
            "Network.streamResourceContent" => {
                let body = self.store.response_body(&request_id)?;
                let id = request_id.as_str().ok_or("Network requestId must be a string")?;
                if !body.complete {
                    self.streamed.entry(session).or_default().insert(id.to_string());
                }
                Ok(json!({ "bufferedData": b64(&body.bytes) }))
            }
            "Network.setCacheDisabled"
            | "Network.setBypassServiceWorker"
            | "Network.setExtraHTTPHeaders"
            | "Network.clearBrowserCache"
            | "Network.clearBrowserCookies" => Ok(json!({})),
            _ => Err(format!("unsupported Network method {method}")),
        }
    }

    fn receive_all(&mut self, events: Vec<NetworkEvent>) {
        for event in events {
            self.receive(&event);
        }
    }

    fn receive(&mut self, event: &NetworkEvent) {
        if let NetworkEvent::RequestEvicted { key } = event {
            for requests in self.streamed.values_mut() {
                requests.remove(key);
            }
            self.streamed.retain(|_, requests| !requests.is_empty());
            for (_, state) in self.enabled.iter_mut() {
                state.pending_starts.remove(key);
                state.request_types.remove(key);
            }
            return;
        }
        for (session, state) in self.enabled.iter_mut() {
            send(state, &self.streamed, *session, event);
        }
        if matches!(event, NetworkEvent::RequestFinished { .. } | NetworkEvent::RequestFailed { .. }) {
            let key = event.key();
            for requests in self.streamed.values_mut() {
                requests.remove(key);
            }
            self.streamed.retain(|_, requests| !requests.is_empty());
        }
    }
}

fn send(state: &mut Enabled, streamed: &HashMap<u64, HashSet<String>>, session: u64, event: &NetworkEvent) {
    match event {
        NetworkEvent::RequestStarted { key, .. } => {
            state.pending_starts.insert(key.clone(), event.clone());
        }
        NetworkEvent::ResponseReceived { key, timestamp_ms, url, status, status_text, headers, mime_type } => {
            let kind = if mime_type == "text/event-stream" { ResourceType::EventSource } else { ResourceType::Fetch };
            send_request_start(state, key, kind);
            let encoded_data_length: i64 = if kind == ResourceType::EventSource { -1 } else { 0 };
            state.sink.send_event("Network.responseReceived", json!({
                "requestId": key, "loaderId": "dsh-inspector-loader", "frameId": "dsh-inspector-host-frame",
                "timestamp": seconds(*timestamp_ms), "type": kind.name(),
                "response": {
                    "url": url, "status": number(*status), "statusText": status_text,
                    "headers": cdp_headers(headers), "mimeType": mime_type, "connectionReused": false,
                    "connectionId": 0, "encodedDataLength": encoded_data_length,
                    "securityState": "neutral",
                },
            }));
        }
        NetworkEvent::EventSourceMessage { key, timestamp_ms, event_name, event_id, data } => {
            state.sink.send_event("Network.eventSourceMessageReceived", json!({
                "requestId": key, "timestamp": seconds(*timestamp_ms), "eventName": event_name,
                "eventId": event_id, "data": data,
            }));
        }
        NetworkEvent::ResponseData { key, timestamp_ms, data, byte_length } => {
            let mut params = json!({
                "requestId": key, "timestamp": seconds(*timestamp_ms), "dataLength": byte_length,
                "encodedDataLength": byte_length,
            });
            if streamed.get(&session).is_some_and(|set| set.contains(key)) {
                params["data"] = Value::String(data.clone());
            }
            state.sink.send_event("Network.dataReceived", params);
        }
        NetworkEvent::RequestFinished { key, timestamp_ms, encoded_data_length, truncated } => {
            send_request_start(state, key, ResourceType::Fetch);
            state.sink.send_event("Network.loadingFinished", json!({
                "requestId": key, "timestamp": seconds(*timestamp_ms),
                "encodedDataLength": encoded_data_length, "dshInspectorTruncated": truncated,
            }));
            stop_request(state, key);
        }
        NetworkEvent::RequestFailed { key, timestamp_ms, error_text, canceled } => {
            send_request_start(state, key, ResourceType::Fetch);
            let kind = state.request_types.get(key).copied().unwrap_or(ResourceType::Fetch);
            state.sink.send_event("Network.loadingFailed", json!({
                "requestId": key, "timestamp": seconds(*timestamp_ms), "type": kind.name(),
                "errorText": error_text, "canceled": canceled,
            }));
            stop_request(state, key);
        }
        NetworkEvent::RequestEvicted { .. } => {}
    }
}

fn send_request_start(state: &mut Enabled, key: &str, kind: ResourceType) {
    let Some(NetworkEvent::RequestStarted { timestamp_ms, wall_time_ms, url, method, headers, has_body, .. }) =
        state.pending_starts.remove(key)
    else {
        return;
    };
    state.request_types.insert(key.to_string(), kind);
    state.sink.send_event("Network.requestWillBeSent", json!({
        "requestId": key, "loaderId": "dsh-inspector-loader", "documentURL": "dsh://host",
        "request": { "url": url, "method": method, "headers": cdp_headers(&headers), "hasPostData": has_body },
        "timestamp": seconds(timestamp_ms), "wallTime": wall_time_ms / 1_000.0,
        "initiator": { "type": "other" }, "type": kind.name(),
    }));
}

fn stop_request(state: &mut Enabled, key: &str) {
    state.pending_starts.remove(key);
    state.request_types.remove(key);
}

/// Duplicate header names join with a newline, as the original projection does.
fn cdp_headers(entries: &[Header]) -> Value {
    let mut headers = Map::new();
    for (name, value) in entries {
        let joined = match headers.get(name).and_then(Value::as_str) {
            Some(prior) => format!("{prior}\n{value}"),
            None => value.clone(),
        };
        headers.insert(name.clone(), Value::String(joined));
    }
    Value::Object(headers)
}

/// CDP `MonotonicTime`: the host source's time origin is 0, so this is milliseconds / 1000.
fn seconds(ms: f64) -> f64 {
    ms / 1_000.0
}

fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9.0e15 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}
