//! The Host observation source (`host/bridge/transport.ts` + `publisher.ts`) and the hub's source
//! registry (`worker/bridge/hub.ts` `InspectorSourceRegistry`, `DSHInspector.getSources`).
//! Publishing only locks the bounded buffer and signals the pump; it never waits for the hub or a
//! DevTools socket. The in-process Host and every `/ingest` Client go through the same registry:
//! kind must match carrier, a reopened `sourceId` replaces its generation, records must use a
//! declared topic, a sequence gap asks for `source/resnapshot`, an accepted append is
//! acknowledged, and an invalid frame answers `source/rejected` and closes its carrier with 1008.

use super::buffer::{InspectorSourceBuffer, InspectorSourceBufferOptions, SourceAppendFrame, SourceReplaceFrame};
use super::client_codec::{ClientConsoleEventFrame, ClientResponseFrame};
use super::frames::{
    accepted_frame, append_acknowledged_frame, parse_source_frame, rejected_frame, resnapshot_frame, SourceCapability,
    SourceToWorkerFrame,
};
use super::json::json_byte_length;
use super::network_store::{IngestedRecord, SourceDescriptor};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// The in-process Host source.
pub struct HostSource {
    pub descriptor: SourceDescriptor,
    state: Mutex<HostState>,
    signal: Condvar,
}

struct HostState {
    buffer: InspectorSourceBuffer,
    closed: bool,
    /// The registry asked for a complete replacement (`source/resnapshot`).
    replace: bool,
}

impl HostSource {
    pub fn new(descriptor: SourceDescriptor, options: InspectorSourceBufferOptions) -> Self {
        Self {
            descriptor,
            state: Mutex::new(HostState { buffer: InspectorSourceBuffer::new(options), closed: false, replace: false }),
            signal: Condvar::new(),
        }
    }

    /// Validate and enqueue; after close the record is discarded silently, as a stopped
    /// observer no longer reports.
    pub fn publish(&self, topic: &str, payload: Value, monotonic_ms: f64) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|_| "inspector: source lock poisoned".to_string())?;
        if state.closed {
            return Ok(());
        }
        state.buffer.publish(topic, payload, monotonic_ms)?;
        drop(state);
        self.signal.notify_one();
        Ok(())
    }

    pub fn set_state(&self, topic: &str, payload: Value, monotonic_ms: f64) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|_| "inspector: source lock poisoned".to_string())?;
        if state.closed {
            return Ok(());
        }
        state.buffer.set_state(topic, payload, monotonic_ms)?;
        drop(state);
        self.signal.notify_one();
        Ok(())
    }

    /// Wait up to `timeout` for the next batch; `Err(())` once closed and drained.
    pub fn next_batch(&self, timeout: Duration) -> Result<Option<SourceAppendFrame>, ()> {
        let Ok(mut state) = self.state.lock() else { return Err(()) };
        if !state.buffer.has_pending() && !state.closed && !state.replace {
            state = match self.signal.wait_timeout(state, timeout) {
                Ok((guard, _)) => guard,
                Err(_) => return Err(()),
            };
        }
        let (id, generation) = (self.descriptor.source_id.clone(), self.descriptor.generation.clone());
        match state.buffer.take_batch(&id, &generation) {
            Some(frame) => Ok(Some(frame)),
            None if state.closed => Err(()),
            None => Ok(None),
        }
    }

    /// `source/resnapshot` from the registry: the next pump turn sends a replacement first.
    pub fn request_replacement(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.replace = true;
        }
        self.signal.notify_one();
    }

    /// The pending replacement (retained state, next sequence), if one was requested.
    pub fn take_replacement(&self) -> Option<SourceReplaceFrame> {
        let mut state = self.state.lock().ok()?;
        if !std::mem::take(&mut state.replace) || state.closed {
            return None;
        }
        let (id, generation) = (self.descriptor.source_id.clone(), self.descriptor.generation.clone());
        Some(state.buffer.replacement(&id, &generation))
    }

    pub fn close(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.closed = true;
            state.buffer.discard_pending();
        }
        self.signal.notify_all();
    }

    pub fn is_closed(&self) -> bool {
        self.state.lock().map(|s| s.closed).unwrap_or(true)
    }
}


/// Identity of one source carrier (the Host's in-process port or one `/ingest` socket).
pub type ConnectionId = u64;

/// `SourceConnection`: one connected carrier's reply and close operations. Both must return
/// without waiting on a socket (the ingest carrier queues into its bounded `SessionSink`).
pub trait SourceConnection: Send + Sync {
    fn id(&self) -> ConnectionId;
    /// `"host"` or `"client"`; a source must open on a carrier of its own kind.
    fn kind(&self) -> &'static str;
    fn send(&self, frame: Value);
    fn close(&self, code: u16, reason: &str);
}

/// One accepted source generation with its declared capabilities.
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveSource {
    pub descriptor: SourceDescriptor,
    pub capabilities: Vec<SourceCapability>,
}

impl ActiveSource {
    /// Whether this generation declared the capability (`client-runtime`, `client-console`,
    /// `client-sources`).
    pub fn supports(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|c| c.type_name() == capability)
    }
}

/// `InspectorRecordConsumer`: the stores fed by every source. An error rejects the frame (and
/// closes its carrier), as a throwing consumer did inside the original `receive`.
pub trait RecordConsumer {
    fn replace(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Result<(), String>;
    fn append(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Result<(), String>;
    fn close(&mut self, source: &SourceDescriptor, reason: &str);
}

/// `InspectorSourceEvent`, plus the carrier that opened a source (for its query peer).
#[derive(Clone, Debug, PartialEq)]
pub enum SourceEvent {
    Opened { source: ActiveSource, connection: ConnectionId },
    Closed { source: ActiveSource, reason: String },
    RuntimeResponse { source: ActiveSource, frame: ClientResponseFrame },
    ConsoleEvent { source: ActiveSource, frame: ClientConsoleEventFrame },
    SourcesResponse { source: ActiveSource, frame: ClientResponseFrame },
}

/// Events and status changes produced by one registry call, delivered by the hub in order
/// after the call (the original's synchronous listeners).
#[derive(Default, Debug)]
pub struct RegistryOutput {
    pub events: Vec<SourceEvent>,
    pub status_changed: bool,
}

struct SourceState {
    source: ActiveSource,
    topics: HashSet<String>,
    connection: Arc<dyn SourceConnection>,
    expected_sequence: u64,
    dropped: u64,
    topic_counts: Map<String, Value>,
}

/// `InspectorSourceRegistry`: serial owner of every Host and Client source generation.
pub struct SourceRegistry {
    /// Insertion-ordered, like the original `Map` (a replaced generation keeps its slot).
    sources: Vec<SourceState>,
    max_frame_bytes: usize,
    max_records_per_frame: usize,
}

impl SourceRegistry {
    pub fn new(max_frame_bytes: usize, max_records_per_frame: usize) -> Self {
        Self { sources: Vec::new(), max_frame_bytes, max_records_per_frame }
    }

    /// Parse and apply one decoded frame; malformed input closes only its carrier.
    pub fn receive(
        &mut self,
        connection: &Arc<dyn SourceConnection>,
        value: &Value,
        consumers: &mut dyn RecordConsumer,
        out: &mut RegistryOutput,
    ) {
        let applied = parse_source_frame(value, self.max_records_per_frame).and_then(|frame| {
            if json_byte_length(value) > self.max_frame_bytes {
                return Err(format!("inspector protocol: source frame exceeds {} bytes", self.max_frame_bytes));
            }
            self.apply(connection, frame, consumers, out)
        });
        if let Err(message) = applied {
            connection.send(rejected_frame("invalid-frame", &message));
            connection.close(1008, &message);
        }
    }

    /// Apply one frame already validated by its in-process producer (the Host pump).
    pub fn receive_trusted(
        &mut self,
        connection: &Arc<dyn SourceConnection>,
        frame: SourceToWorkerFrame,
        consumers: &mut dyn RecordConsumer,
        out: &mut RegistryOutput,
    ) {
        if let Err(message) = self.apply(connection, frame, consumers, out) {
            connection.send(rejected_frame("invalid-frame", &message));
            connection.close(1008, &message);
        }
    }

    /// Remove every generation carried by a closed connection.
    pub fn disconnect(&mut self, connection: ConnectionId, reason: &str, consumers: &mut dyn RecordConsumer, out: &mut RegistryOutput) {
        let mut index = 0;
        while index < self.sources.len() {
            if self.sources[index].connection.id() != connection {
                index += 1;
                continue;
            }
            let state = self.sources.remove(index);
            consumers.close(&state.source.descriptor, reason);
            out.events.push(SourceEvent::Closed { source: state.source, reason: reason.into() });
        }
        out.status_changed = true;
    }

    /// Close every source and forget all state (`inspector worker stopped`).
    pub fn close(&mut self, consumers: &mut dyn RecordConsumer, out: &mut RegistryOutput) {
        for state in std::mem::take(&mut self.sources) {
            consumers.close(&state.source.descriptor, "inspector worker stopped");
            out.events.push(SourceEvent::Closed { source: state.source, reason: "inspector worker stopped".into() });
        }
        out.status_changed = true;
    }

    /// Send a control frame only to its still-active generation; `Ok(false)` once it is gone.
    pub fn send(&self, source: &SourceDescriptor, frame: Value) -> Result<bool, String> {
        let Some(state) = self.state(&source.source_id) else { return Ok(false) };
        if state.source.descriptor.generation != source.generation {
            return Ok(false);
        }
        if json_byte_length(&frame) > self.max_frame_bytes {
            return Err(format!("inspector protocol: Worker source frame exceeds {} bytes", self.max_frame_bytes));
        }
        state.connection.send(frame);
        Ok(true)
    }

    /// The active generation of `source_id`.
    pub fn active(&self, source_id: &str) -> Option<&ActiveSource> {
        self.state(source_id).map(|s| &s.source)
    }

    fn state(&self, source_id: &str) -> Option<&SourceState> {
        self.sources.iter().find(|s| s.source.descriptor.source_id == source_id)
    }

    /// `InspectorSourceView[]`, optionally limited to Host plus one selected Client.
    pub fn describe(&self, selected_client: Option<&str>) -> Value {
        let views: Vec<Value> = self
            .sources
            .iter()
            .filter(|s| match selected_client {
                None => true,
                Some(id) => s.source.descriptor.kind == "host" || s.source.descriptor.source_id == id,
            })
            .map(|s| {
                let d = &s.source.descriptor;
                let capabilities: Vec<&str> = s.source.capabilities.iter().map(SourceCapability::type_name).collect();
                json!({
                    "sourceId": d.source_id, "generation": d.generation, "kind": d.kind, "label": d.label,
                    "capabilities": capabilities, "expectedSequence": s.expected_sequence,
                    "dropped": s.dropped, "topics": s.topic_counts,
                })
            })
            .collect();
        Value::Array(views)
    }

    fn apply(
        &mut self,
        connection: &Arc<dyn SourceConnection>,
        frame: SourceToWorkerFrame,
        consumers: &mut dyn RecordConsumer,
        out: &mut RegistryOutput,
    ) -> Result<(), String> {
        let (source_id, generation) = match &frame {
            SourceToWorkerFrame::Open(open) => {
                let source = ActiveSource { descriptor: open.source.clone(), capabilities: open.capabilities.clone() };
                return self.open(connection, source, &open.topics, consumers, out);
            }
            SourceToWorkerFrame::Replace(f) => (f.source_id.clone(), f.generation.clone()),
            SourceToWorkerFrame::Append(f) => (f.source_id.clone(), f.generation.clone()),
            SourceToWorkerFrame::Close { source_id, generation } => (source_id.clone(), generation.clone()),
            SourceToWorkerFrame::RuntimeResponse(f) | SourceToWorkerFrame::SourcesResponse(f) => {
                (f.source_id.clone(), f.generation.clone())
            }
            SourceToWorkerFrame::ConsoleEvent(f) => (f.source_id.clone(), f.generation.clone()),
        };
        let index = self
            .sources
            .iter()
            .position(|s| s.source.descriptor.source_id == source_id)
            .filter(|i| {
                let s = &self.sources[*i];
                s.connection.id() == connection.id() && s.source.descriptor.generation == generation
            })
            .ok_or("inspector protocol: frame does not belong to the active source generation")?;
        let client_capability = |state: &SourceState, capability: &str, name: &str| {
            if state.source.descriptor.kind != "client" || !state.source.supports(capability) {
                return Err(format!("inspector protocol: source did not declare {name}"));
            }
            Ok(state.source.clone())
        };
        match frame {
            SourceToWorkerFrame::Open(_) => unreachable!("handled above"),
            SourceToWorkerFrame::Close { .. } => {
                let state = self.sources.remove(index);
                consumers.close(&state.source.descriptor, "source closed");
                out.events.push(SourceEvent::Closed { source: state.source, reason: "source closed".into() });
                out.status_changed = true;
                Ok(())
            }
            SourceToWorkerFrame::RuntimeResponse(frame) => {
                let source = client_capability(&self.sources[index], "client-runtime", "Client Runtime")?;
                out.events.push(SourceEvent::RuntimeResponse { source, frame });
                Ok(())
            }
            SourceToWorkerFrame::ConsoleEvent(frame) => {
                let source = client_capability(&self.sources[index], "client-console", "Client Console")?;
                out.events.push(SourceEvent::ConsoleEvent { source, frame });
                Ok(())
            }
            SourceToWorkerFrame::SourcesResponse(frame) => {
                let source = client_capability(&self.sources[index], "client-sources", "Client Sources")?;
                out.events.push(SourceEvent::SourcesResponse { source, frame });
                Ok(())
            }
            SourceToWorkerFrame::Replace(frame) => {
                let state = &mut self.sources[index];
                assert_topics(state, &frame.records)?;
                state.expected_sequence = frame.next_sequence;
                let records = sequenced(frame.next_sequence, &frame.records);
                consumers.replace(&state.source.descriptor, &records)?;
                count(state, &records);
                out.status_changed = true;
                Ok(())
            }
            SourceToWorkerFrame::Append(frame) => {
                let state = &mut self.sources[index];
                assert_topics(state, &frame.records)?;
                let gap = frame.first_sequence.checked_sub(state.expected_sequence);
                if gap != Some(frame.dropped_before) {
                    let d = &state.source.descriptor;
                    let reason = format!("expected sequence {}, received {}", state.expected_sequence, frame.first_sequence);
                    connection.send(resnapshot_frame(&d.source_id, &d.generation, state.expected_sequence, &reason));
                    return Ok(());
                }
                state.dropped += frame.dropped_before;
                let records = sequenced(frame.first_sequence, &frame.records);
                state.expected_sequence = frame.first_sequence + records.len() as u64;
                consumers.append(&state.source.descriptor, &records)?;
                count(state, &records);
                let d = &state.source.descriptor;
                connection.send(append_acknowledged_frame(&d.source_id, &d.generation, state.expected_sequence));
                out.status_changed = true;
                Ok(())
            }
        }
    }

    fn open(
        &mut self,
        connection: &Arc<dyn SourceConnection>,
        source: ActiveSource,
        topics: &[String],
        consumers: &mut dyn RecordConsumer,
        out: &mut RegistryOutput,
    ) -> Result<(), String> {
        if source.descriptor.kind != connection.kind() {
            return Err("inspector protocol: source kind does not match its carrier".into());
        }
        let prior = self.sources.iter().position(|s| s.source.descriptor.source_id == source.descriptor.source_id);
        if let Some(index) = prior {
            let prior = self.sources[index].source.clone();
            consumers.close(&prior.descriptor, "source generation replaced");
            out.events.push(SourceEvent::Closed { source: prior, reason: "source generation replaced".into() });
        }
        let state = SourceState {
            source: source.clone(),
            topics: topics.iter().cloned().collect(),
            connection: connection.clone(),
            expected_sequence: 1,
            dropped: 0,
            topic_counts: Map::new(),
        };
        match prior {
            Some(index) => self.sources[index] = state,
            None => self.sources.push(state),
        }
        connection.send(accepted_frame(&source.descriptor.source_id, &source.descriptor.generation));
        out.events.push(SourceEvent::Opened { source, connection: connection.id() });
        out.status_changed = true;
        Ok(())
    }
}

fn assert_topics(state: &SourceState, records: &[super::buffer::InspectorRecordInput]) -> Result<(), String> {
    for record in records {
        if !state.topics.contains("*") && !state.topics.contains(&record.topic) {
            return Err(format!(
                "inspector protocol: source did not declare topic {}",
                Value::String(record.topic.clone())
            ));
        }
    }
    Ok(())
}

fn sequenced(first: u64, records: &[super::buffer::InspectorRecordInput]) -> Vec<IngestedRecord> {
    records
        .iter()
        .enumerate()
        .map(|(offset, record)| IngestedRecord {
            sequence: first + offset as u64,
            monotonic_ms: record.monotonic_ms,
            topic: record.topic.clone(),
            payload: record.payload.clone(),
        })
        .collect()
}

fn count(state: &mut SourceState, records: &[IngestedRecord]) {
    for record in records {
        let count = state.topic_counts.get(&record.topic).and_then(Value::as_u64).unwrap_or(0) + 1;
        state.topic_counts.insert(record.topic.clone(), json!(count));
    }
}
