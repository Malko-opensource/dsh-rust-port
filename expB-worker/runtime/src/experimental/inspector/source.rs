//! The Host observation source (`host/bridge/transport.ts` + `publisher.ts`) and the hub's source
//! registry (`worker/bridge/hub.ts`, `DSHInspector.getSources`). Publishing only locks the bounded
//! buffer and signals the pump; it never waits for the hub or a DevTools socket.

use super::buffer::{InspectorSourceBuffer, InspectorSourceBufferOptions, SourceAppendFrame};
use super::network_store::{IngestedRecord, SourceDescriptor};
use serde_json::{json, Map, Value};
use std::sync::{Condvar, Mutex};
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
}

impl HostSource {
    pub fn new(descriptor: SourceDescriptor, options: InspectorSourceBufferOptions) -> Self {
        Self {
            descriptor,
            state: Mutex::new(HostState { buffer: InspectorSourceBuffer::new(options), closed: false }),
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
        if !state.buffer.has_pending() && !state.closed {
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

struct SourceEntry {
    descriptor: SourceDescriptor,
    capabilities: Vec<String>,
    expected_sequence: u64,
    dropped: u64,
    topic_counts: Map<String, Value>,
}

/// Source status for `DSHInspector.getSources`.
#[derive(Default)]
pub struct SourceRegistry {
    sources: Vec<SourceEntry>,
}

impl SourceRegistry {
    pub fn open(&mut self, descriptor: SourceDescriptor, capabilities: Vec<String>) {
        self.sources.retain(|s| s.descriptor.source_id != descriptor.source_id);
        self.sources.push(SourceEntry {
            descriptor,
            capabilities,
            expected_sequence: 1,
            dropped: 0,
            topic_counts: Map::new(),
        });
    }

    pub fn close(&mut self, source_id: &str) {
        self.sources.retain(|s| s.descriptor.source_id != source_id);
    }

    /// Account one append frame (sequence gap -> `dropped`) and sequence its records.
    pub fn accept(&mut self, frame: SourceAppendFrame) -> Result<Vec<IngestedRecord>, String> {
        let entry = self
            .sources
            .iter_mut()
            .find(|s| s.descriptor.source_id == frame.source_id && s.descriptor.generation == frame.generation)
            .ok_or("inspector protocol: frame from an unknown source generation")?;
        let gap = frame.first_sequence.checked_sub(entry.expected_sequence);
        if gap != Some(frame.dropped_before) {
            return Err(format!(
                "expected sequence {}, received {}",
                entry.expected_sequence, frame.first_sequence
            ));
        }
        entry.dropped += frame.dropped_before;
        entry.expected_sequence = frame.first_sequence + frame.records.len() as u64;
        let mut records = Vec::with_capacity(frame.records.len());
        for (offset, record) in frame.records.into_iter().enumerate() {
            let count = entry.topic_counts.get(&record.topic).and_then(Value::as_u64).unwrap_or(0) + 1;
            entry.topic_counts.insert(record.topic.clone(), json!(count));
            records.push(IngestedRecord {
                sequence: frame.first_sequence + offset as u64,
                monotonic_ms: record.monotonic_ms,
                topic: record.topic,
                payload: record.payload,
            });
        }
        Ok(records)
    }

    /// `InspectorSourceView[]`, optionally limited to Host plus one selected Client.
    pub fn describe(&self, selected_client: Option<&str>) -> Value {
        let views: Vec<Value> = self
            .sources
            .iter()
            .filter(|s| match selected_client {
                None => true,
                Some(id) => s.descriptor.kind == "host" || s.descriptor.source_id == id,
            })
            .map(|s| {
                json!({
                    "sourceId": s.descriptor.source_id, "generation": s.descriptor.generation,
                    "kind": s.descriptor.kind, "label": s.descriptor.label,
                    "capabilities": s.capabilities, "expectedSequence": s.expected_sequence,
                    "dropped": s.dropped, "topics": s.topic_counts,
                })
            })
            .collect();
        Value::Array(views)
    }
}
