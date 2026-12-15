//! The loopback model (development and tests): it echoes the last owner
//! text back in a few paced deltas, so a turn visibly streams and no request
//! leaves the process. Registered over the desktop route `deepseek-official`
//! only when the shell is started with `--loopback` or by the tests.
use ported_runtime::{
    plugin_host::BoxFuture,
    plugin_host::registries::llm::{Adapter, BoxStream, ChunkStream, GenerateOptions, Llm, ModelInfo},
};
use serde_json::{json, Value};
use std::sync::Arc;

/// The loopback model: echoes the last user text back in a few deltas with
/// a short pause between them, so the transcript visibly streams.
struct Loopback;

impl Adapter for Loopback {
    fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
        Ok(ModelInfo::default())
    }
    fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
        let listed = json!({"id": "loopback", "name": "Loopback", "provider": provider});
        Box::pin(async move { Ok(vec![listed]) })
    }
    fn stream(&self, options: GenerateOptions) -> BoxStream {
        let said = last_user_text(&options.body).unwrap_or_default();
        let reply = format!("Echo: {said}");
        let mut chunks = vec![json!({"type": "block-start", "index": 0, "blockType": "text"})];
        let words: Vec<&str> = reply.split_inclusive(' ').collect();
        for word in &words {
            chunks.push(json!({"type": "text-delta", "index": 0, "text": word}));
        }
        chunks.push(json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": reply}}));
        chunks.push(json!({"type": "finish", "reason": {"kind": "stop"}}));
        Box::new(Paced { rest: chunks.into() })
    }
}

struct Paced {
    rest: std::collections::VecDeque<Value>,
}

impl ChunkStream for Paced {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            tokio::time::sleep(std::time::Duration::from_millis(40)).await;
            self.rest.pop_front()
        })
    }
}

/// The text of the last owner message in the request body (runtime-context
/// reminders are user-role messages too; they start with `<system-reminder>`).
fn last_user_text(body: &Value) -> Option<String> {
    let messages = body.get("messages")?.as_array()?;
    messages.iter().rev().filter(|message| message["role"] == "user").find_map(|message| {
        let text = match &message["content"] {
            Value::String(text) => text.clone(),
            Value::Array(parts) => {
                parts.iter().filter_map(|part| part.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("")
            }
            _ => return None,
        };
        (!text.starts_with("<system-reminder>")).then_some(text)
    })
}

pub fn register(root: &ported_runtime::desktop_root::DesktopRoot) -> Result<ported_runtime::plugin_host::Effect, String> {
    let llm = root.context().get::<Llm>("llm").ok_or("the root has no llm registry")?;
    llm.register_adapter(root.context(), vec!["deepseek-official".into()], Arc::new(Loopback))
}
