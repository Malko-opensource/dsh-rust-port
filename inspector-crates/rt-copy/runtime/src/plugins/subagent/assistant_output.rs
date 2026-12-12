//! The final assistant output of one child epoch
//! (packages/subagent/subagent/src/assistant-output.ts): the last non-empty
//! assistant message, else the text streamed so far.
use serde_json::{json, Value};

/// `joinAssistantStreamText(stream)` (packages/llm/llm assistant-stream.ts).
pub fn join_assistant_stream_text(stream: &Value) -> String {
    let mut out = String::new();
    for record in stream.as_array().into_iter().flatten() {
        match record["type"].as_str() {
            Some("text-chunks") => {
                for text in record["texts"].as_array().into_iter().flatten() {
                    out.push_str(text.as_str().unwrap_or_default());
                }
            }
            Some("chunk") if record["chunk"]["type"] == "text-delta" => {
                out.push_str(record["chunk"]["text"].as_str().unwrap_or_default());
            }
            _ => {}
        }
    }
    out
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

    /// Fold one committed Session event.
    pub fn push(&mut self, event: &Value) {
        let kind = event["type"].as_str();
        if kind == Some("assistant/message") {
            if let Some(content) = event["data"]["message"]["content"].as_array() {
                if !content.is_empty() {
                    self.message = Some(content.clone());
                    self.partial.clear();
                }
            }
        }
        if matches!(kind, Some("assistant/message" | "assistant/attempt")) {
            self.push_text(&join_assistant_stream_text(&event["data"]["stream"]));
        }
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
pub fn final_assistant_output<'a>(events: impl IntoIterator<Item = &'a Value>) -> Option<Vec<Value>> {
    let mut fold = AssistantOutputFold::new();
    for event in events {
        fold.push(event);
    }
    fold.collect()
}
