//! Host side of the PTC JSON wire (`json-wire.ts`) and the serialized-size
//! accounting of captured output (`output-json.ts`, `output-ledger.ts`).
//!
//! The wire is a flat token list: scalars stand for themselves, an array is
//! `{kind:'array', length}` followed by its items, an object is
//! `{kind:'object', keys}` followed by its values, and a host-issued image is
//! `{kind:'image', id, attachmentId, path, width, height}`. The host never
//! accepts image tokens from the child (`decodePtcJsonWire` without an image
//! decoder), so decoding yields plain JSON.
use super::super::seam::{PtcImage, PtcOutput, PtcRunFailure, PtcRunResult, PtcValue};
use serde_json::{json, Map, Number, Value};

/// `encodePtcJsonWire`, with `image` registering each host image.
pub fn encode(value: &PtcValue, image: &mut dyn FnMut(&PtcImage) -> Value) -> Vec<Value> {
    let mut wire = Vec::new();
    let mut pending: Vec<Pending> = vec![Pending::Value(value)];
    while let Some(current) = pending.pop() {
        match current {
            Pending::Json(Value::Array(items)) => {
                wire.push(json!({"kind": "array", "length": items.len()}));
                pending.extend(items.iter().rev().map(Pending::Json));
            }
            Pending::Json(Value::Object(map)) => {
                wire.push(json!({"kind": "object", "keys": map.keys().collect::<Vec<_>>()}));
                pending.extend(map.values().rev().map(Pending::Json));
            }
            Pending::Json(scalar) => wire.push(scalar.clone()),
            Pending::Value(PtcValue::Json(value)) => pending.push(Pending::Json(value)),
            Pending::Value(PtcValue::Image(img)) => wire.push(image(img)),
            Pending::Value(PtcValue::Array(items)) => {
                wire.push(json!({"kind": "array", "length": items.len()}));
                pending.extend(items.iter().rev().map(Pending::Value));
            }
            Pending::Value(PtcValue::Object(entries)) => {
                wire.push(json!({"kind": "object", "keys": entries.iter().map(|(k, _)| k).collect::<Vec<_>>()}));
                pending.extend(entries.iter().rev().map(|(_, v)| Pending::Value(v)));
            }
        }
    }
    wire
}

enum Pending<'a> {
    Value(&'a PtcValue),
    Json(&'a Value),
}

/// `snapshotPtcJsonValue` of a host value: `false` when a number is not a
/// lossless JSON number (`-0`).
pub fn is_lossless(value: &PtcValue) -> bool {
    fn json_ok(value: &Value) -> bool {
        match value {
            Value::Number(n) => !n.as_f64().is_some_and(|f| f == 0.0 && f.is_sign_negative() && n.is_f64()),
            Value::Array(items) => items.iter().all(json_ok),
            Value::Object(map) => map.values().all(json_ok),
            _ => true,
        }
    }
    match value {
        PtcValue::Json(value) => json_ok(value),
        PtcValue::Array(items) => items.iter().all(is_lossless),
        PtcValue::Object(entries) => entries.iter().all(|(_, v)| is_lossless(v)),
        PtcValue::Image(_) => true,
    }
}

enum Frame {
    Array { target: Vec<Value>, length: usize },
    Object { target: Map<String, Value>, keys: Vec<String> },
}

impl Frame {
    fn full(&self) -> bool {
        match self {
            Frame::Array { target, length } => target.len() >= *length,
            Frame::Object { target, keys } => target.len() >= keys.len(),
        }
    }
    fn into_value(self) -> Value {
        match self {
            Frame::Array { target, .. } => Value::Array(target),
            Frame::Object { target, .. } => Value::Object(target),
        }
    }
}

enum Marker {
    Array(usize),
    Object(Vec<String>),
}

fn safe_integer(value: &Value) -> Option<i64> {
    let n = value.as_f64()?;
    (n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0).then_some(n as i64)
}

fn marker(token: &Map<String, Value>) -> Option<Marker> {
    match token.get("kind")?.as_str()? {
        "array" => {
            if token.len() != 2 || !token.contains_key("length") {
                return None;
            }
            let length = safe_integer(&token["length"])?;
            (length >= 0).then_some(Marker::Array(length as usize))
        }
        "object" => {
            if token.len() != 2 || !token.contains_key("keys") {
                return None;
            }
            let keys = token["keys"].as_array()?;
            let mut out: Vec<String> = Vec::with_capacity(keys.len());
            for key in keys {
                let key = key.as_str()?;
                if out.iter().any(|seen| seen == key) {
                    return None;
                }
                out.push(key.to_owned());
            }
            Some(Marker::Object(out))
        }
        // Image tokens are host-issued only; the host never decodes one.
        _ => None,
    }
}

/// `decodePtcJsonWire(input)` without an image decoder: the JSON value, or
/// `None` for any malformed, lossy or image-bearing wire.
pub fn decode(input: &Value) -> Option<Value> {
    let wire = input.as_array()?;
    if wire.is_empty() {
        return None;
    }
    let mut frames: Vec<Frame> = Vec::new();
    let mut root: Option<Value> = None;
    for (index, token) in wire.iter().enumerate() {
        let (value, frame) = match token {
            Value::Null | Value::Bool(_) | Value::String(_) => (token.clone(), None),
            Value::Number(n) => {
                if n.is_f64() && n.as_f64().is_some_and(|f| !f.is_finite() || (f == 0.0 && f.is_sign_negative())) {
                    return None;
                }
                (token.clone(), None)
            }
            Value::Array(_) => return None,
            Value::Object(map) => {
                let remaining = wire.len() - index - 1;
                match marker(map)? {
                    Marker::Array(length) => {
                        if length > remaining {
                            return None;
                        }
                        if length == 0 {
                            (Value::Array(Vec::new()), None)
                        } else {
                            (Value::Null, Some(Frame::Array { target: Vec::with_capacity(length.min(1024)), length }))
                        }
                    }
                    Marker::Object(keys) => {
                        if keys.len() > remaining {
                            return None;
                        }
                        if keys.is_empty() {
                            (Value::Object(Map::new()), None)
                        } else {
                            (Value::Null, Some(Frame::Object { target: Map::new(), keys }))
                        }
                    }
                }
            }
        };
        if let Some(frame) = frame {
            // The container attaches when it completes; reserve its slot by depth.
            if frames.is_empty() && root.is_some() {
                return None;
            }
            frames.push(frame);
            continue;
        }
        attach(&mut frames, &mut root, value)?;
        // Close every completed frame, attaching it to its parent.
        while frames.last().is_some_and(Frame::full) {
            let done = frames.pop().expect("frame").into_value();
            attach(&mut frames, &mut root, done)?;
            if frames.is_empty() {
                break;
            }
        }
    }
    if frames.is_empty() { root } else { None }
}

fn attach(frames: &mut [Frame], root: &mut Option<Value>, value: Value) -> Option<()> {
    match frames.last_mut() {
        None => {
            if root.is_some() {
                return None;
            }
            *root = Some(value);
        }
        Some(Frame::Array { target, length }) => {
            if target.len() >= *length {
                return None;
            }
            target.push(value);
        }
        Some(Frame::Object { target, keys }) => {
            let key = keys.get(target.len())?.clone();
            target.insert(key, value);
        }
    }
    Some(())
}

// ------------------------------------------------------------ byte accounting

fn char_bytes(c: char) -> usize {
    match c {
        '"' | '\\' => 2,
        '\u{08}' | '\t' | '\n' | '\u{0c}' | '\r' => 2,
        c if (c as u32) < 0x20 => 6,
        c => c.len_utf8(),
    }
}

/// `jsonStringBytesUpTo`: the serialized size of `text` as a JSON string, or
/// `None` above `max`.
pub fn json_string_bytes_up_to(text: &str, max: i64) -> Option<i64> {
    if max < 2 {
        return None;
    }
    let mut bytes = 2i64;
    for c in text.chars() {
        bytes += char_bytes(c) as i64;
        if bytes > max {
            return None;
        }
    }
    Some(bytes)
}

/// `truncateJsonStringBytes`: the longest prefix whose JSON string fits `max`.
pub fn truncate_json_string_bytes(text: &str, max: i64) -> String {
    if max < 2 {
        return String::new();
    }
    let mut bytes = 2i64;
    let mut end = 0usize;
    for c in text.chars() {
        let cost = char_bytes(c) as i64;
        if bytes + cost > max {
            break;
        }
        bytes += cost;
        end += c.len_utf8();
    }
    text[..end].to_owned()
}

fn number_bytes(n: &Number) -> i64 {
    let text = match (n.as_i64(), n.as_u64()) {
        (Some(i), _) if i.unsigned_abs() <= (1u64 << 53) => i.to_string(),
        (None, Some(u)) if u <= (1u64 << 53) => u.to_string(),
        _ => crate::scalar_ops::number_text(n.as_f64().unwrap_or(f64::NAN)),
    };
    text.len() as i64
}

/// `jsonValueBytesUpTo`: the serialized size of `value`, or `None` above `max`.
pub fn json_value_bytes_up_to(value: &Value, max: i64) -> Option<i64> {
    let mut bytes = 0i64;
    let mut stack: Vec<&Value> = vec![value];
    // Separators and keys are counted when their container is entered.
    while let Some(current) = stack.pop() {
        match current {
            Value::Null => bytes += 4,
            Value::Bool(b) => bytes += if *b { 4 } else { 5 },
            Value::Number(n) => bytes += number_bytes(n),
            Value::String(s) => bytes += json_string_bytes_up_to(s, max - bytes)?,
            Value::Array(items) => {
                bytes += 2 + items.len().saturating_sub(1) as i64;
                stack.extend(items.iter().rev());
            }
            Value::Object(map) => {
                bytes += 2 + map.len().saturating_sub(1) as i64;
                for key in map.keys() {
                    if bytes > max {
                        return None;
                    }
                    bytes += json_string_bytes_up_to(key, max - bytes)? + 1;
                }
                stack.extend(map.values().rev());
            }
        }
        if bytes > max {
            return None;
        }
    }
    Some(bytes)
}

fn entry_bytes(entry: &PtcOutput, available: i64) -> Option<i64> {
    match entry {
        PtcOutput::Text(text) => json_string_bytes_up_to(text, available),
        PtcOutput::Image(attachment) => {
            json_value_bytes_up_to(&json!({"type": "image", "attachment": attachment}), available)
        }
    }
}

/// One run's combined outer-output ledger (`OutputLedger`).
pub struct OutputLedger {
    max_bytes: i64,
    bytes: i64,
    entries: usize,
    pub truncated: bool,
}

impl OutputLedger {
    pub fn new(max_bytes: i64) -> Self {
        Self { max_bytes, bytes: 2, entries: 0, truncated: false }
    }

    /// Admit one entry against the budget; `false` once truncated.
    pub fn admit(&mut self, entry: PtcOutput, sink: &mut Vec<PtcOutput>) -> bool {
        if self.truncated {
            return false;
        }
        let separator = if self.entries > 0 { 1 } else { 0 };
        let remaining = self.max_bytes - self.bytes - separator;
        match entry_bytes(&entry, remaining) {
            None => {
                self.truncated = true;
                if let PtcOutput::Text(text) = &entry {
                    let prefix = truncate_json_string_bytes(text, remaining);
                    if !prefix.is_empty() {
                        sink.push(PtcOutput::Text(prefix));
                    }
                }
                false
            }
            Some(bytes) => {
                self.bytes += bytes + separator;
                self.entries += 1;
                sink.push(entry);
                true
            }
        }
    }

    /// Finalize a successful completion against the combined cap.
    pub fn success(&mut self, output: &[PtcOutput], value: Option<Value>) -> PtcRunResult {
        let value_bytes = match &value {
            None => Some(0),
            Some(value) => json_value_bytes_up_to(value, self.max_bytes - 2),
        };
        let Some(value_bytes) = value_bytes else {
            let message = format!("completion value exceeded {} bytes", self.max_bytes);
            return self.failure(output, PtcRunFailure::new(super::super::seam::PtcFailureKind::OutputLimit, message));
        };
        let mut result = self.retain(output, value_bytes);
        result.value = value;
        result
    }

    /// Prioritize the terminal diagnostic without changing its kind.
    pub fn failure(&mut self, output: &[PtcOutput], error: PtcRunFailure) -> PtcRunResult {
        let message = truncate_json_string_bytes(&error.message, self.max_bytes - 2);
        if message != error.message {
            self.truncated = true;
        }
        let terminal = json_string_bytes_up_to(&message, i64::MAX).unwrap_or(2);
        let mut result = self.retain(output, terminal);
        result.error = Some(PtcRunFailure { kind: error.kind, message });
        result
    }

    fn retain(&mut self, output: &[PtcOutput], terminal_bytes: i64) -> PtcRunResult {
        let mut retained = Vec::new();
        let mut ledger = OutputLedger::new(self.max_bytes - terminal_bytes);
        for entry in output {
            if !ledger.admit(entry.clone(), &mut retained) {
                break;
            }
        }
        self.truncated |= ledger.truncated;
        PtcRunResult { output: retained, output_truncated: self.truncated, ..PtcRunResult::default() }
    }
}
