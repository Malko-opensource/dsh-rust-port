//! The final assistant output of one child epoch
//! (packages/subagent/subagent/src/assistant-output.ts): the last non-empty
//! assistant message, else the text streamed so far.
use serde_json::{json, Value};

/// The value [`read`] yields for an absent property: JavaScript's
/// `undefined`, told apart from a present `null` by address.
static UNDEFINED: Value = Value::Null;

fn is_undefined(value: &Value) -> bool {
    std::ptr::eq(value, &UNDEFINED)
}

/// `undefined.<property>` / `null.<property>` in V8's words.
pub(crate) fn unreadable(value: &Value, property: &str) -> String {
    let what = if is_undefined(value) { "undefined" } else { "null" };
    format!("Cannot read properties of {what} (reading '{property}')")
}

/// `value.<property>` with JavaScript's failure on `undefined`/`null`.
pub(crate) fn read<'a>(value: &'a Value, property: &str) -> Result<&'a Value, String> {
    match value {
        Value::Object(map) => Ok(map.get(property).unwrap_or(&UNDEFINED)),
        Value::Null => Err(unreadable(value, property)),
        _ => Ok(&UNDEFINED),
    }
}

/// A present JSON value; `Value::Null` stands for both `undefined` and
/// `null`, which the folds treat alike.
fn present(value: &Value) -> bool {
    !value.is_null()
}

/// `joinAssistantStreamText(stream)` (packages/llm/llm assistant-stream.ts).
/// A missing stream is "not iterable"; a record without its payload throws
/// as the original's property reads do.
pub fn join_assistant_stream_text(stream: &Value) -> Result<String, String> {
    let Some(records) = stream.as_array() else {
        return Err("stream is not iterable".into());
    };
    let mut out = String::new();
    for record in records {
        match read(record, "type")?.as_str() {
            Some("text-chunks") => {
                let texts = read(record, "texts")?;
                let Some(texts) = texts.as_array() else { return Err(unreadable(texts, "join")) };
                for text in texts {
                    out.push_str(text.as_str().unwrap_or_default());
                }
            }
            Some("chunk") => {
                let chunk = read(record, "chunk")?;
                if read(chunk, "type")? == "text-delta" {
                    out.push_str(read(chunk, "text")?.as_str().unwrap_or_default());
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// `AssistantOutputFold`.
#[derive(Clone, Debug, Default)]
pub struct AssistantOutputFold {
    message: Option<Vec<Value>>,
    partial: Vec<String>,
}

impl AssistantOutputFold {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fold one committed Session event. A malformed event throws the
    /// original's `TypeError` text; what was folded before it stays.
    pub fn push(&mut self, event: &Value) -> Result<(), String> {
        let kind = event["type"].as_str();
        if kind == Some("assistant/message") {
            let content = read(read(read(event, "data")?, "message")?, "content")?;
            match content {
                Value::Array(blocks) => {
                    if !blocks.is_empty() {
                        self.message = Some(blocks.clone());
                        self.partial.clear();
                    }
                }
                other if !present(other) => return Err(unreadable(other, "length")),
                _ => {}
            }
        }
        if matches!(kind, Some("assistant/message" | "assistant/attempt")) {
            let text = join_assistant_stream_text(read(read(event, "data")?, "stream")?)?;
            self.push_text(&text);
        }
        Ok(())
    }

    /// Fold raw streamed text (transport chunks without Session events).
    pub fn push_text(&mut self, text: &str) {
        if self.message.is_none() && !text.is_empty() {
            self.partial.push(text.to_owned());
        }
    }

    /// The selected message, the joined streamed text, or nothing.
    pub fn collect(&self) -> Option<Vec<Value>> {
        if let Some(message) = &self.message {
            return Some(message.clone());
        }
        let text = self.partial.concat();
        (!text.is_empty()).then(|| vec![json!({ "type": "text", "text": text })])
    }
}

/// `finalAssistantOutput(events)`.
pub fn final_assistant_output<'a>(events: impl IntoIterator<Item = &'a Value>) -> Result<Option<Vec<Value>>, String> {
    let mut fold = AssistantOutputFold::new();
    for event in events {
        fold.push(event)?;
    }
    Ok(fold.collect())
}
