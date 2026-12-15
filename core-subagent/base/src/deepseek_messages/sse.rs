use super::{
    failure::stream_error, field, object, translate::Translator, ProviderFailure, RawValue,
    StreamChunk,
};

/// Incremental decoder for one DeepSeek Messages response. The caller owns the
/// HTTP body and may stop reading it as soon as `push` returns true.
pub struct MessagesDecoder {
    translator: Translator,
    line: Vec<u8>,
    first_line: bool,
    after_cr: bool,
    data: Option<String>,
    event: Option<String>,
    done: bool,
}

impl MessagesDecoder {
    pub fn new(model: String) -> Self {
        Self {
            translator: Translator::new(model),
            line: Vec::new(),
            first_line: true,
            after_cr: false,
            data: None,
            event: None,
            done: false,
        }
    }

    /// Forward chunks in arrival order. A refusal can emit final usage before
    /// returning its error. Heartbeats and dispatched frames pulse the idle watchdog.
    pub fn push(
        &mut self,
        bytes: &[u8],
        mut activity: impl FnMut(),
        mut emit: impl FnMut(StreamChunk),
    ) -> Result<bool, ProviderFailure> {
        if self.done {
            return Ok(true);
        }
        for &byte in bytes {
            if self.after_cr {
                self.after_cr = false;
                if byte == b'\n' {
                    continue;
                }
            }
            if matches!(byte, b'\r' | b'\n') {
                self.after_cr = byte == b'\r';
                let mut line = std::mem::take(&mut self.line);
                let result = self.line(&line, &mut activity, &mut emit);
                line.clear();
                self.line = line;
                if result? {
                    self.done = true;
                    return Ok(true);
                }
            } else {
                self.line.push(byte);
            }
        }
        Ok(false)
    }

    pub(super) fn model(&self) -> &str {
        self.translator.model()
    }

    pub fn finish(&self) -> Result<(), ProviderFailure> {
        if self.done {
            Ok(())
        } else {
            Err(ProviderFailure::new(
                "STREAM_CLOSED",
                "DeepSeek Messages stream ended before message_stop",
            ))
        }
    }

    fn line(
        &mut self,
        bytes: &[u8],
        activity: &mut impl FnMut(),
        emit: &mut impl FnMut(StreamChunk),
    ) -> Result<bool, ProviderFailure> {
        let bytes = if self.first_line {
            self.first_line = false;
            bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes)
        } else {
            bytes
        };
        if bytes.is_empty() {
            let event_type = self.event.take();
            let Some(data) = self.data.take() else {
                return Ok(false);
            };
            activity();
            let raw = serde_json::from_str::<Box<RawValue>>(&data).map_err(|_| {
                ProviderFailure::new(
                    "MALFORMED_RESPONSE",
                    "DeepSeek Messages SSE contains invalid JSON",
                )
            })?;
            let event = object(Some(&raw))?;
            let kind: String = field(&event, "type")
                .filter(|kind: &String| {
                    event_type
                        .as_ref()
                        .is_none_or(|event_type| event_type == kind)
                })
                .ok_or_else(|| {
                    ProviderFailure::new(
                        "MALFORMED_RESPONSE",
                        "DeepSeek Messages SSE event type mismatch",
                    )
                })?;
            if kind == "error" {
                return Err(stream_error(event));
            }
            return self.translator.event(event, &kind, emit);
        }
        if bytes[0] == b':' {
            activity();
            return Ok(false);
        }
        let line = String::from_utf8_lossy(bytes);
        let (field, value) = line
            .split_once(':')
            .map_or((line.as_ref(), ""), |(field, value)| {
                (field, value.strip_prefix(' ').unwrap_or(value))
            });
        match field {
            "event" => self.event = (!value.is_empty()).then(|| value.to_owned()),
            "data" => {
                if let Some(data) = &mut self.data {
                    data.push('\n');
                    data.push_str(value);
                } else {
                    self.data = Some(value.to_owned());
                }
            }
            _ => {}
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn translates_split_frames_and_preserves_usage_and_reasoning_signature() {
        let frames = [
            json!({"type":"message_start","message":{"usage":{"input_tokens":4,"cache_read_input_tokens":2}}}),
            json!({"type":"content_block_start","index":7,"content_block":{"type":"thinking","thinking":"초"}}),
            json!({"type":"content_block_delta","index":7,"delta":{"type":"signature_delta","signature":"signed"}}),
            json!({"type":"content_block_stop","index":7}),
            json!({"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":3}}),
            json!({"type":"message_stop"}),
        ];
        let mut wire = String::from("\u{feff}: heartbeat\r\n");
        for event in frames {
            wire.push_str(&format!(
                "event: {}\r\ndata: {event}\r\n\r\n",
                event["type"].as_str().unwrap()
            ));
        }
        let mut decoder = MessagesDecoder::new("deepseek".into());
        let mut usage = 0;
        let mut emitted = Vec::<Value>::new();
        for byte in wire.bytes() {
            decoder
                .push(
                    &[byte],
                    || usage += 1,
                    |value| emitted.push(serde_json::to_value(value).unwrap()),
                )
                .unwrap();
        }
        decoder.finish().unwrap();
        assert_eq!(usage, 7);
        assert_eq!(
            emitted[0],
            json!({"type":"block-start","index":0,"blockType":"reasoning"})
        );
        assert_eq!(emitted[1]["text"], "초");
        assert_eq!(emitted[3]["usage"]["totalTokens"], 9);
        assert_eq!(
            emitted[4]["replayState"]["blocks"],
            json!([{"type":"reasoning","signature":"signed"}])
        );
    }

    #[test]
    fn refusal_yields_usage_and_unterminated_frames_are_discarded() {
        let start = "data: {\"type\":\"message_start\",\"message\":{\"usage\":{}}}\n\n";
        let refusal =
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\"}}\n\n";
        let stop = "data: {\"type\":\"message_stop\"}\n";
        let mut decoder = MessagesDecoder::new("deepseek".into());
        decoder
            .push(format!("{start}{refusal}{stop}").as_bytes(), || {}, |_| {})
            .unwrap();
        assert_eq!(decoder.finish().unwrap_err().code, "STREAM_CLOSED");
        let mut output = Vec::new();
        let failure = decoder
            .push(b"\n", || {}, |chunk| output.push(chunk))
            .unwrap_err();
        assert_eq!(failure.code, "CONTENT_REFUSED");
        assert!(matches!(output.as_slice(), [StreamChunk::Usage { .. }]));
    }
}
