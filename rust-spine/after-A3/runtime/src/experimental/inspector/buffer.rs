//! `shared/bridge/buffer.ts`: bounded, sequenced observation queue with retained state topics.

use super::json::{is_json_value, json_byte_length};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::VecDeque;

/// `INSPECTOR_PROTOCOL_VERSION`.
pub const INSPECTOR_PROTOCOL_VERSION: u32 = 0;
const SOURCE_FRAME_OVERHEAD_BYTES: usize = 4_096;
const MAX_TOPIC_CODE_UNITS: usize = 128;
const STATE_RECORD_OVERHEAD_BYTES: usize = 1_024;

/// `maxStatePayloadBytes`; negative when the frame leaves no state budget.
pub fn max_state_payload_bytes(max_frame_bytes: u64) -> i64 {
    max_frame_bytes as i64 - SOURCE_FRAME_OVERHEAD_BYTES as i64 - STATE_RECORD_OVERHEAD_BYTES as i64
}

/// `InspectorSourceBufferOptions`.
#[derive(Clone, Debug)]
pub struct InspectorSourceBufferOptions {
    pub topics: Vec<String>,
    pub max_queued_records: usize,
    pub max_queued_bytes: usize,
    pub max_records_per_frame: usize,
    pub max_frame_bytes: usize,
}

/// `InspectorRecordInput`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InspectorRecordInput {
    #[serde(rename = "monotonicMs")]
    pub monotonic_ms: f64,
    pub topic: String,
    pub payload: Value,
}

/// `source/append`.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceAppendFrame {
    pub source_id: String,
    pub generation: String,
    pub first_sequence: u64,
    pub dropped_before: u64,
    pub records: Vec<InspectorRecordInput>,
}

/// `source/replace`.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceReplaceFrame {
    pub source_id: String,
    pub generation: String,
    pub next_sequence: u64,
    pub records: Vec<InspectorRecordInput>,
}

impl SourceReplaceFrame {
    /// The wire object, used to check the frame budget.
    pub fn to_json(&self) -> Value {
        json!({
            "v": INSPECTOR_PROTOCOL_VERSION, "t": "source/replace", "sourceId": self.source_id,
            "generation": self.generation, "nextSequence": self.next_sequence, "records": self.records,
        })
    }
}

struct QueuedRecord {
    sequence: u64,
    bytes: usize,
    record: InspectorRecordInput,
}

/// `InspectorSourceBuffer`.
pub struct InspectorSourceBuffer {
    options: InspectorSourceBufferOptions,
    queue: VecDeque<QueuedRecord>,
    state: Vec<(String, InspectorRecordInput)>,
    queued_bytes: usize,
    next_sequence: u64,
    expected_sequence: u64,
}

impl InspectorSourceBuffer {
    pub fn new(options: InspectorSourceBufferOptions) -> Self {
        Self {
            options,
            queue: VecDeque::new(),
            state: Vec::new(),
            queued_bytes: 0,
            next_sequence: 1,
            expected_sequence: 1,
        }
    }

    pub fn has_pending(&self) -> bool {
        !self.queue.is_empty()
    }

    pub fn publish(&mut self, topic: &str, payload: Value, monotonic_ms: f64) -> Result<(), String> {
        let record = self.record(topic, payload, monotonic_ms)?;
        self.enqueue(record);
        Ok(())
    }

    pub fn set_state(&mut self, topic: &str, payload: Value, monotonic_ms: f64) -> Result<(), String> {
        let record = self.record(topic, payload, monotonic_ms)?;
        let index = self.state.iter().position(|(name, _)| name == topic);
        let previous = match index {
            Some(i) => Some(std::mem::replace(&mut self.state[i].1, record.clone())),
            None => {
                self.state.push((topic.to_string(), record.clone()));
                None
            }
        };
        if !self.state_fits() {
            match (index, previous) {
                (Some(i), Some(prior)) => self.state[i].1 = prior,
                _ => {
                    self.state.pop();
                }
            }
            return Err("inspector: source state exceeds the source-frame byte limit".into());
        }
        self.enqueue(record);
        Ok(())
    }

    pub fn replacement(&mut self, source_id: &str, generation: &str) -> SourceReplaceFrame {
        let next_sequence = self.queue.front().map(|q| q.sequence).unwrap_or(self.next_sequence);
        self.expected_sequence = next_sequence;
        SourceReplaceFrame {
            source_id: source_id.into(),
            generation: generation.into(),
            next_sequence,
            records: self.state.iter().map(|(_, record)| record.clone()).collect(),
        }
    }

    pub fn take_batch(&mut self, source_id: &str, generation: &str) -> Option<SourceAppendFrame> {
        let first = self.queue.front()?.sequence;
        let mut batch: Vec<QueuedRecord> = Vec::new();
        let mut batch_bytes = SOURCE_FRAME_OVERHEAD_BYTES;
        while batch.len() < self.options.max_records_per_frame {
            let Some(candidate) = self.queue.front() else { break };
            if candidate.sequence != first + batch.len() as u64 {
                break;
            }
            if !batch.is_empty() && batch_bytes + candidate.bytes > self.options.max_frame_bytes {
                break;
            }
            let item = self.queue.pop_front().expect("front checked");
            batch_bytes += item.bytes;
            batch.push(item);
        }
        self.queued_bytes -= batch.iter().map(|item| item.bytes).sum::<usize>();
        let frame = SourceAppendFrame {
            source_id: source_id.into(),
            generation: generation.into(),
            first_sequence: first,
            dropped_before: first.saturating_sub(self.expected_sequence),
            records: batch.into_iter().map(|item| item.record).collect(),
        };
        self.expected_sequence = first + frame.records.len() as u64;
        Some(frame)
    }

    pub fn discard_pending(&mut self) {
        self.queue.clear();
        self.queued_bytes = 0;
    }

    fn record(&self, topic: &str, payload: Value, monotonic_ms: f64) -> Result<InspectorRecordInput, String> {
        let units = topic.encode_utf16().count();
        if units == 0 || units > MAX_TOPIC_CODE_UNITS {
            return Err(format!("inspector: topic must contain 1 to {MAX_TOPIC_CODE_UNITS} characters"));
        }
        let declared = self.options.topics.iter().any(|t| t == "*" || t == topic);
        if !declared {
            return Err(format!("inspector: source does not declare topic {}", Value::String(topic.into())));
        }
        if !is_json_value(&payload) {
            return Err("inspector: source payload must be lossless JSON data".into());
        }
        if !monotonic_ms.is_finite() {
            return Err("inspector: monotonicMs must be finite".into());
        }
        Ok(InspectorRecordInput { monotonic_ms, topic: topic.into(), payload })
    }

    fn enqueue(&mut self, record: InspectorRecordInput) {
        let bytes = json_byte_length(&serde_json::to_value(&record).unwrap_or(Value::Null));
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        if bytes + SOURCE_FRAME_OVERHEAD_BYTES > self.options.max_frame_bytes {
            return;
        }
        self.queue.push_back(QueuedRecord { sequence, bytes, record });
        self.queued_bytes += bytes;
        while self.queue.len() > self.options.max_queued_records || self.queued_bytes > self.options.max_queued_bytes {
            let Some(dropped) = self.queue.pop_front() else { break };
            self.queued_bytes -= dropped.bytes;
        }
    }

    fn state_fits(&self) -> bool {
        let records: Vec<&InspectorRecordInput> = self.state.iter().map(|(_, r)| r).collect();
        let bytes = json_byte_length(&serde_json::to_value(records).unwrap_or(Value::Null));
        bytes + SOURCE_FRAME_OVERHEAD_BYTES <= self.options.max_frame_bytes
    }
}
