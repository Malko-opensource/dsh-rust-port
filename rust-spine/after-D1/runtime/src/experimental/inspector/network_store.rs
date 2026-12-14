//! `worker/inspection/network-store.ts`: validated `fetch/*` observations, bounded retention of
//! request metadata and bodies, and transport-independent change events. The original notified
//! subscribers synchronously; here every ingest returns its events in order.

use super::event_source::EventSourceParser;
use super::json::monotonic_ms;
use base64::Engine;
use serde_json::{Map, Value};
use std::collections::{HashMap, VecDeque};

/// `FETCH_TOPICS`.
pub const FETCH_TOPICS: [&str; 7] = [
    "fetch/start",
    "fetch/request-body-chunk",
    "fetch/request-body-end",
    "fetch/response",
    "fetch/response-body-chunk",
    "fetch/end",
    "fetch/error",
];

pub type Header = (String, String);

/// `InspectorSourceDescriptor` fields the stores read.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceDescriptor {
    pub source_id: String,
    pub generation: String,
    pub kind: String,
    pub label: String,
    pub time_origin_ms: f64,
}

/// `IngestedInspectorRecord`.
#[derive(Clone, Debug, PartialEq)]
pub struct IngestedRecord {
    pub sequence: u64,
    pub monotonic_ms: f64,
    pub topic: String,
    pub payload: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapturedBody {
    pub bytes: Vec<u8>,
    pub truncated: bool,
    pub capture_error: Option<String>,
    pub complete: bool,
}

/// `NetworkStoreEvent`.
#[derive(Clone, Debug, PartialEq)]
pub enum NetworkEvent {
    RequestStarted { key: String, timestamp_ms: f64, wall_time_ms: f64, url: String, method: String, headers: Vec<Header>, has_body: bool },
    ResponseReceived { key: String, timestamp_ms: f64, url: String, status: f64, status_text: String, headers: Vec<Header>, mime_type: String },
    ResponseData { key: String, timestamp_ms: f64, data: String, byte_length: usize },
    EventSourceMessage { key: String, timestamp_ms: f64, event_name: String, event_id: String, data: String },
    RequestFinished { key: String, timestamp_ms: f64, encoded_data_length: usize, truncated: bool },
    RequestFailed { key: String, timestamp_ms: f64, error_text: String, canceled: bool },
    RequestEvicted { key: String },
}

impl NetworkEvent {
    /// The request key, which is also the public CDP `requestId`.
    pub fn key(&self) -> &str {
        match self {
            NetworkEvent::RequestStarted { key, .. }
            | NetworkEvent::ResponseReceived { key, .. }
            | NetworkEvent::ResponseData { key, .. }
            | NetworkEvent::EventSourceMessage { key, .. }
            | NetworkEvent::RequestFinished { key, .. }
            | NetworkEvent::RequestFailed { key, .. }
            | NetworkEvent::RequestEvicted { key } => key,
        }
    }
}

struct CapturedRequest {
    source_id: String,
    request_body: Vec<u8>,
    response_body: Vec<u8>,
    request_body_truncated: bool,
    response_body_truncated: bool,
    request_capture_error: Option<String>,
    response_capture_error: Option<String>,
    response_seen: bool,
    completed: bool,
    event_source: Option<EventSourceParser>,
    next_event_source_id: u64,
}

/// `NetworkStore`.
pub struct NetworkStore {
    max_retained_requests: usize,
    max_journal_bytes: usize,
    requests: HashMap<String, CapturedRequest>,
    order: Vec<String>,
    journal: Vec<NetworkEvent>,
    completed: VecDeque<String>,
    journal_bytes: usize,
    out: Vec<NetworkEvent>,
}

impl NetworkStore {
    pub fn new(max_retained_requests: usize, max_journal_bytes: usize) -> Self {
        Self {
            max_retained_requests,
            max_journal_bytes,
            requests: HashMap::new(),
            order: Vec::new(),
            journal: Vec::new(),
            completed: VecDeque::new(),
            journal_bytes: 0,
            out: Vec::new(),
        }
    }

    pub fn handles(topic: &str) -> bool {
        FETCH_TOPICS.contains(&topic)
    }

    pub fn replace(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Vec<NetworkEvent> {
        let mut events = self.close(source, "source state replaced");
        events.extend(self.append(source, records));
        events
    }

    /// Ingest records; a malformed payload loses only that observation.
    pub fn append(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Vec<NetworkEvent> {
        for record in records {
            if !Self::handles(&record.topic) {
                continue;
            }
            let _ = self.ingest(source, record);
        }
        std::mem::take(&mut self.out)
    }

    pub fn close(&mut self, source: &SourceDescriptor, reason: &str) -> Vec<NetworkEvent> {
        let keys: Vec<String> = self.order.clone();
        for key in keys {
            let request = match self.requests.get_mut(&key) {
                Some(r) => r,
                None => continue,
            };
            if request.source_id != source.source_id || request.completed {
                continue;
            }
            request.completed = true;
            self.publish(NetworkEvent::RequestFailed {
                key: key.clone(),
                timestamp_ms: monotonic_ms(),
                error_text: reason.into(),
                canceled: true,
            });
            self.completed.push_back(key);
        }
        self.enforce_retention();
        std::mem::take(&mut self.out)
    }

    /// Retained lifecycle events in observation order.
    pub fn replay(&self) -> &[NetworkEvent] {
        &self.journal
    }

    pub fn request_body(&self, request_id: &Value) -> Result<CapturedBody, String> {
        let r = self.request_by_id(request_id)?;
        Ok(body(&r.request_body, r.request_body_truncated, &r.request_capture_error, r.completed))
    }

    pub fn response_body(&self, request_id: &Value) -> Result<CapturedBody, String> {
        let r = self.request_by_id(request_id)?;
        if !r.response_seen {
            return Err("response headers have not arrived".into());
        }
        Ok(body(&r.response_body, r.response_body_truncated, &r.response_capture_error, r.completed))
    }

    pub fn dispose(&mut self) {
        self.requests.clear();
        self.order.clear();
        self.journal.clear();
        self.completed.clear();
        self.journal_bytes = 0;
    }

    fn ingest(&mut self, source: &SourceDescriptor, record: &IngestedRecord) -> Result<(), String> {
        let payload = match &record.payload {
            Value::Object(map) => map,
            _ => return Err("fetch payload must be an object".into()),
        };
        let local_id = string_field(payload, "requestId")?;
        let key = format!("{}:{}:{}", source.source_id, source.generation, local_id);
        let timestamp_ms = source.time_origin_ms + record.monotonic_ms;
        if record.topic == "fetch/start" {
            if self.requests.contains_key(&key) {
                return Err("fetch observation reused an active request id".into());
            }
            let event = NetworkEvent::RequestStarted {
                key: key.clone(),
                timestamp_ms,
                wall_time_ms: number_field(payload, "wallTimeMs")?,
                url: string_field(payload, "url")?,
                method: string_field(payload, "method")?,
                headers: header_field(payload, "headers")?,
                has_body: boolean_field(payload, "hasBody")?,
            };
            self.requests.insert(key.clone(), CapturedRequest {
                source_id: source.source_id.clone(),
                request_body: Vec::new(),
                response_body: Vec::new(),
                request_body_truncated: false,
                response_body_truncated: false,
                request_capture_error: None,
                response_capture_error: None,
                response_seen: false,
                completed: false,
                event_source: None,
                next_event_source_id: 0,
            });
            self.order.push(key);
            self.publish(event);
            self.enforce_retention();
            return Ok(());
        }
        if !self.requests.contains_key(&key) {
            return Ok(());
        }
        match record.topic.as_str() {
            "fetch/request-body-chunk" => {
                let data = string_field(payload, "data")?;
                self.append_body(&key, false, &data)?;
            }
            "fetch/request-body-end" => {
                let truncated = boolean_field(payload, "truncated")?;
                let error = optional_string_field(payload, "captureError")?;
                let request = self.requests.get_mut(&key).expect("checked");
                request.request_body_truncated |= truncated;
                if error.is_some() {
                    request.request_capture_error = error;
                }
            }
            "fetch/response" => {
                let mime_type = string_field(payload, "mimeType")?.to_lowercase();
                let event = NetworkEvent::ResponseReceived {
                    key: key.clone(),
                    timestamp_ms,
                    url: string_field(payload, "url")?,
                    status: number_field(payload, "status")?,
                    status_text: string_field(payload, "statusText")?,
                    headers: header_field(payload, "headers")?,
                    mime_type: mime_type.clone(),
                };
                let request = self.requests.get_mut(&key).expect("checked");
                request.response_seen = true;
                request.event_source = (mime_type == "text/event-stream").then(EventSourceParser::new);
                self.publish(event);
            }
            "fetch/response-body-chunk" => {
                let data = string_field(payload, "data")?;
                let bytes = self.append_body(&key, true, &data)?;
                let mut messages = Vec::new();
                if let Some(request) = self.requests.get_mut(&key) {
                    if let Some(parser) = request.event_source.as_mut() {
                        for message in parser.push(&bytes) {
                            request.next_event_source_id += 1;
                            messages.push((message, request.next_event_source_id));
                        }
                    }
                }
                for (message, id) in messages {
                    self.publish(NetworkEvent::EventSourceMessage {
                        key: key.clone(),
                        timestamp_ms,
                        event_name: message.event_name,
                        event_id: id.to_string(),
                        data: message.data,
                    });
                }
                self.out.push(NetworkEvent::ResponseData { key, timestamp_ms, data, byte_length: bytes.len() });
            }
            "fetch/end" => {
                let truncated = boolean_field(payload, "responseBodyTruncated")?;
                let error = optional_string_field(payload, "responseCaptureError")?;
                let request = self.requests.get_mut(&key).expect("checked");
                request.response_body_truncated |= truncated;
                if error.is_some() {
                    request.response_capture_error = error;
                }
                let event = NetworkEvent::RequestFinished {
                    key: key.clone(),
                    timestamp_ms,
                    encoded_data_length: request.response_body.len(),
                    truncated: request.response_body_truncated,
                };
                self.complete(&key, event);
            }
            "fetch/error" => {
                let request = self.requests.get_mut(&key).expect("checked");
                if request.completed {
                    return Ok(());
                }
                let error_text = string_field(payload, "message")?;
                let canceled = boolean_field(payload, "canceled")?;
                if request.response_seen {
                    request.response_body_truncated = true;
                    request.response_capture_error = Some(error_text.clone());
                }
                self.complete(&key, NetworkEvent::RequestFailed { key: key.clone(), timestamp_ms, error_text, canceled });
            }
            _ => {}
        }
        Ok(())
    }

    fn append_body(&mut self, key: &str, response: bool, encoded: &str) -> Result<Vec<u8>, String> {
        let bytes = decode_base64(encoded)?;
        self.evict_completed_for(bytes.len(), key);
        let room = self.max_journal_bytes.saturating_sub(self.journal_bytes);
        let retained = &bytes[..bytes.len().min(room)];
        let request = self.requests.get_mut(key).ok_or("request evicted")?;
        let (target, truncated) = if response {
            (&mut request.response_body, &mut request.response_body_truncated)
        } else {
            (&mut request.request_body, &mut request.request_body_truncated)
        };
        target.extend_from_slice(retained);
        *truncated |= retained.len() < bytes.len();
        self.journal_bytes += retained.len();
        self.enforce_retention();
        Ok(bytes)
    }

    fn complete(&mut self, key: &str, event: NetworkEvent) {
        let request = match self.requests.get_mut(key) {
            Some(r) if !r.completed => r,
            _ => return,
        };
        request.completed = true;
        self.publish(event);
        self.completed.push_back(key.to_string());
        self.enforce_retention();
    }

    fn publish(&mut self, event: NetworkEvent) {
        self.journal.push(event.clone());
        self.out.push(event);
    }

    fn enforce_retention(&mut self) {
        while self.requests.len() > self.max_retained_requests || self.journal_bytes > self.max_journal_bytes {
            let key = match self.completed.pop_front() {
                Some(key) => key,
                None => match self.order.first() {
                    Some(key) => key.clone(),
                    None => return,
                },
            };
            let request = match self.requests.get_mut(&key) {
                Some(r) => r,
                None => continue,
            };
            if !request.completed {
                request.completed = true;
                self.publish(NetworkEvent::RequestFailed {
                    key: key.clone(),
                    timestamp_ms: monotonic_ms(),
                    error_text: "Inspector retained-request limit exceeded".into(),
                    canceled: true,
                });
            }
            self.evict(&key);
        }
    }

    fn evict_completed_for(&mut self, bytes: usize, protected: &str) {
        while self.journal_bytes + bytes > self.max_journal_bytes {
            let index = match self.completed.iter().position(|key| key != protected) {
                Some(index) => index,
                None => return,
            };
            let key = self.completed.remove(index).expect("position found");
            self.evict(&key);
        }
    }

    fn evict(&mut self, key: &str) {
        if let Some(request) = self.requests.remove(key) {
            self.journal_bytes -= request.request_body.len() + request.response_body.len();
        }
        self.order.retain(|k| k != key);
        self.completed.retain(|k| k != key);
        self.journal.retain(|event| event.key() != key);
        self.out.push(NetworkEvent::RequestEvicted { key: key.to_string() });
    }

    fn request_by_id(&self, value: &Value) -> Result<&CapturedRequest, String> {
        let id = value.as_str().ok_or("Network requestId must be a string")?;
        self.requests
            .get(id)
            .ok_or_else(|| format!("No resource with given identifier: {id}"))
    }
}

fn body(bytes: &[u8], truncated: bool, error: &Option<String>, complete: bool) -> CapturedBody {
    CapturedBody { bytes: bytes.to_vec(), truncated, capture_error: error.clone(), complete }
}

/// Canonical, non-empty, padded base64 only.
fn decode_base64(value: &str) -> Result<Vec<u8>, String> {
    const MESSAGE: &str = "fetch payload body chunk must be canonical base64";
    if value.is_empty() || value.len() % 4 != 0 {
        return Err(MESSAGE.into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(value).map_err(|_| MESSAGE.to_string())?;
    if base64::engine::general_purpose::STANDARD.encode(&bytes) != value {
        return Err(MESSAGE.into());
    }
    Ok(bytes)
}

fn string_field(value: &Map<String, Value>, name: &str) -> Result<String, String> {
    value.get(name).and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("fetch payload {name} must be a string"))
}

fn optional_string_field(value: &Map<String, Value>, name: &str) -> Result<Option<String>, String> {
    match value.get(name) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("fetch payload {name} must be a string")),
    }
}

fn number_field(value: &Map<String, Value>, name: &str) -> Result<f64, String> {
    value.get(name).and_then(Value::as_f64).filter(|f| f.is_finite()).ok_or_else(|| format!("fetch payload {name} must be finite"))
}

fn boolean_field(value: &Map<String, Value>, name: &str) -> Result<bool, String> {
    value.get(name).and_then(Value::as_bool).ok_or_else(|| format!("fetch payload {name} must be boolean"))
}

fn header_field(value: &Map<String, Value>, name: &str) -> Result<Vec<Header>, String> {
    let list = value.get(name).and_then(Value::as_array).ok_or_else(|| format!("fetch payload {name} must be a header list"))?;
    list.iter()
        .map(|entry| match entry.as_array().map(Vec::as_slice) {
            Some([Value::String(k), Value::String(v)]) => Ok((k.clone(), v.clone())),
            _ => Err(format!("fetch payload {name} contains an invalid header")),
        })
        .collect()
}
