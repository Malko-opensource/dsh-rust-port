//! The loopback model (development and tests): no request leaves the
//! process. Registered over the desktop route `deepseek-official` only when
//! the shell is started with `--loopback` or by the tests.
//!
//! It echoes the last owner text back in a few paced deltas, so a turn
//! visibly streams. Two markers script the rest of a turn:
//! - `#think` anywhere in the prompt: a reasoning block streams first.
//! - a prompt starting `#tool NAME ARGS`: the first step calls tool `NAME`
//!   with the argument text `ARGS`; the step after its result echoes.
//!
//! It also registers the tool `loopback_command` (development only): it asks
//! the Host's approval service for permission (`approval/request`, the
//! path a sandbox escalation takes), then answers `ran: COMMAND` without
//! running anything, or fails when the answer is not "allowed once". The
//! desktop profile registers no tools of its own yet.
use ported_runtime::{
    plugin_host::BoxFuture,
    plugin_host::registries::llm::{Adapter, BoxStream, ChunkStream, GenerateOptions, Llm, ModelInfo},
    plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, Tools},
    plugins::permissions::{ApprovalOutcome, ApprovalRequest, ApprovalService},
};
use serde_json::{json, Value};
use std::sync::{Arc, Weak};

/// The development tool's name.
pub const TOOL: &str = "loopback_command";

/// The loopback model.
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
        Box::new(Paced { rest: script(&options.body).into() })
    }
}

/// The chunks of one model call.
pub fn script(body: &Value) -> Vec<Value> {
    let said = last_user_text(body).unwrap_or_default();
    let last_role = body["messages"].as_array().and_then(|messages| messages.last()).map(|message| message["role"].clone());
    if let Some(rest) = said.strip_prefix("#tool ") {
        // The first step of the turn calls the tool; the next one answers.
        if last_role == Some(json!("user")) {
            let (name, args) = rest.split_once(' ').unwrap_or((rest, "{}"));
            // Unique per Session: earlier assistant messages count.
            let earlier = body["messages"].as_array().map_or(0, |messages| messages.iter().filter(|m| m["role"] == "assistant").count());
            let id = format!("call-{}", earlier + 1);
            let mut chunks = vec![json!({"type": "block-start", "index": 0, "blockType": "tool-call"})];
            // The arguments stream in two pieces, so a card is seen preparing.
            let split = args.char_indices().nth(args.chars().count() / 2).map_or(args.len(), |(at, _)| at);
            for piece in [&args[..split], &args[split..]] {
                chunks.push(json!({"type": "tool-call-delta", "index": 0, "id": id, "name": name, "argumentsDelta": piece}));
            }
            chunks.push(json!({"type": "block-end", "index": 0, "block": {"type": "tool-call", "id": id, "name": name, "arguments": args}}));
            chunks.push(json!({"type": "finish", "reason": {"kind": "tool-calls"}}));
            return chunks;
        }
    }
    let mut chunks = Vec::new();
    let mut index = 0;
    if said.contains("#think") {
        let thought = "Reading the request.\nThe user wants an echo.\n\nReplying now.";
        chunks.push(json!({"type": "block-start", "index": index, "blockType": "reasoning"}));
        for line in thought.split_inclusive('\n') {
            chunks.push(json!({"type": "reasoning-delta", "index": index, "text": line}));
        }
        chunks.push(json!({"type": "block-end", "index": index, "block": {"type": "reasoning", "text": thought}}));
        index += 1;
    }
    let reply = format!("Echo: {said}");
    chunks.push(json!({"type": "block-start", "index": index, "blockType": "text"}));
    for word in reply.split_inclusive(' ') {
        chunks.push(json!({"type": "text-delta", "index": index, "text": word}));
    }
    chunks.push(json!({"type": "block-end", "index": index, "block": {"type": "text", "text": reply}}));
    chunks.push(json!({"type": "finish", "reason": {"kind": "stop"}}));
    chunks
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

/// `loopback_command`: asks for approval, then pretends to run.
struct Command {
    approval: Weak<ApprovalService>,
}

impl ToolHandler for Command {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let approval = self.approval.upgrade();
        Box::pin(async move {
            let Some(approval) = approval else { return ToolOutcome::failure("the approval service is unavailable", None) };
            let command = call.arguments["command"].as_str().unwrap_or("").to_owned();
            let reason = call.arguments["reason"].as_str().map(str::to_owned);
            let outcome = approval
                .request(ApprovalRequest {
                    agent: call.agent.clone(),
                    tool_name: TOOL.into(),
                    call_id: Some(call.call_id.clone()),
                    reason,
                    display_reason: None,
                    signal: Some(call.signal.clone()),
                })
                .await;
            match outcome {
                Ok(ApprovalOutcome::AllowedOnce) => {
                    ToolOutcome::success(vec![json!({"type": "text", "text": format!("ran: {command}")})], json!({"command": command}))
                }
                Ok(other) => ToolOutcome::failure(format!("not approved ({})", other.as_str()), None),
                Err(error) => ToolOutcome::failure(error, None),
            }
        })
    }
}

pub fn register(root: &ported_runtime::desktop_root::DesktopRoot) -> Result<ported_runtime::plugin_host::Effect, String> {
    let ctx = root.context();
    let llm = ctx.get::<Llm>("llm").ok_or("the root has no llm registry")?;
    if let (Some(tools), Some(approval)) = (ctx.get::<Tools>("tools"), ctx.get::<ApprovalService>("approval")) {
        let definition = ToolDefinition {
            name: TOOL.into(),
            description: "Development only: asks for approval, then reports the command without running it.".into(),
            parameters: json!({"type": "object", "properties": {
                "description": {"type": "string"}, "command": {"type": "string"}, "reason": {"type": "string"},
            }}),
            defer_loading: false,
        };
        // A root fiber effect: it lives as long as the root.
        let _ = tools.register(ctx, definition, Some(Arc::new(Command { approval: Arc::downgrade(&approval) })))?;
    }
    llm.register_adapter(ctx, vec!["deepseek-official".into()], Arc::new(Loopback))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The owner's prompt, then (after a tool step) the tool's result.
    fn body(text: &str, last_role: &str) -> Value {
        let mut messages = vec![json!({"role": "user", "content": [{"type": "text", "text": text}]})];
        if last_role != "user" {
            messages.push(json!({"role": last_role, "content": [{"type": "text", "text": "x"}]}));
        }
        json!({ "messages": messages })
    }

    #[test]
    fn scripts_tool_steps_reasoning_and_echoes() {
        let call = script(&body("#tool loopback_command {\"command\":\"ls\"}", "user"));
        assert_eq!(call[0]["blockType"], "tool-call");
        let args: String = call.iter().filter_map(|chunk| chunk["argumentsDelta"].as_str()).collect();
        assert_eq!(args, "{\"command\":\"ls\"}");
        assert_eq!(call.last().unwrap()["reason"]["kind"], "tool-calls");
        assert_eq!(call[1]["id"], "call-1");
        // A later turn's call gets its own id.
        let later = json!({"messages": [
            {"role": "user", "content": "#tool x {}"}, {"role": "assistant", "content": []}, {"role": "tool", "content": []},
            {"role": "assistant", "content": []}, {"role": "user", "content": "#tool x {}"},
        ]});
        assert_eq!(script(&later)[1]["id"], "call-3");
        // After the tool result: the echo.
        let after = script(&body("#tool loopback_command {}", "tool"));
        assert_eq!(after[0]["blockType"], "text");
        let thought = script(&body("hi #think", "user"));
        assert_eq!(thought[0]["blockType"], "reasoning");
        let text: String = thought.iter().filter(|chunk| chunk["type"] == "text-delta").filter_map(|chunk| chunk["text"].as_str()).collect();
        assert_eq!(text, "Echo: hi #think");
    }
}
