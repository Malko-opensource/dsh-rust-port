//! `shared/network/event-source.ts`: incremental UTF-8 Server-Sent Event parser.

/// `InspectorEventSourceMessage`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventSourceMessage {
    pub event_name: String,
    pub event_id: String,
    pub data: String,
}

/// `InspectorEventSourceParser`.
#[derive(Default)]
pub struct EventSourceParser {
    pending: Vec<u8>,
    line: String,
    event_name: String,
    event_id: String,
    data: String,
    after_carriage_return: bool,
    /// The decoder has produced its first code point (a leading BOM is consumed then).
    started: bool,
}

impl EventSourceParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Consume one response-body chunk; returns the events completed by it.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<EventSourceMessage> {
        let text = self.decode(bytes);
        self.consume(&text)
    }

    /// `TextDecoder.decode(bytes, { stream: true })`: invalid sequences become U+FFFD, an
    /// incomplete trailing sequence waits for the next chunk, and a leading BOM (even one split
    /// across chunks) is consumed once, as the default `ignoreBOM: false` does.
    fn decode(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut out = String::new();
        let mut rest: &[u8] = &self.pending;
        loop {
            match std::str::from_utf8(rest) {
                Ok(text) => {
                    out.push_str(text);
                    rest = &[];
                    break;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    out.push_str(std::str::from_utf8(&rest[..valid]).unwrap_or_default());
                    match error.error_len() {
                        Some(len) => {
                            out.push('\u{FFFD}');
                            rest = &rest[valid + len..];
                        }
                        None => {
                            rest = &rest[valid..];
                            break;
                        }
                    }
                }
            }
        }
        self.pending = rest.to_vec();
        if !self.started && !out.is_empty() {
            self.started = true;
            if let Some(stripped) = out.strip_prefix('\u{FEFF}') {
                return stripped.to_string();
            }
        }
        out
    }

    fn consume(&mut self, chunk: &str) -> Vec<EventSourceMessage> {
        let mut messages = Vec::new();
        let mut start = 0;
        for (index, ch) in chunk.char_indices() {
            if self.after_carriage_return && ch == '\n' {
                self.after_carriage_return = false;
                start = index + 1;
                continue;
            }
            self.after_carriage_return = false;
            if ch != '\r' && ch != '\n' {
                continue;
            }
            self.line.push_str(&chunk[start..index]);
            if let Some(message) = self.parse_line() {
                messages.push(message);
            }
            self.line.clear();
            start = index + 1;
            self.after_carriage_return = ch == '\r';
        }
        self.line.push_str(&chunk[start..]);
        messages
    }

    fn parse_line(&mut self) -> Option<EventSourceMessage> {
        if self.line.is_empty() {
            let data = std::mem::take(&mut self.data);
            let event_name = std::mem::take(&mut self.event_name);
            if data.is_empty() {
                return None;
            }
            return Some(EventSourceMessage {
                event_name: if event_name.is_empty() { "message".into() } else { event_name },
                event_id: self.event_id.clone(),
                data: data[..data.len() - 1].to_string(),
            });
        }
        if self.line.starts_with(':') {
            return None;
        }
        let (field, mut value) = match self.line.find(':') {
            None => (self.line.as_str(), ""),
            Some(colon) => (&self.line[..colon], &self.line[colon + 1..]),
        };
        if let Some(stripped) = value.strip_prefix(' ') {
            value = stripped;
        }
        match field {
            "event" => self.event_name = value.to_string(),
            "data" => {
                let line = format!("{value}\n");
                self.data.push_str(&line);
            }
            "id" => {
                if !value.contains('\0') {
                    self.event_id = value.to_string();
                }
            }
            _ => {}
        }
        None
    }
}
