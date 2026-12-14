//! Model-visible messages between tree members and settlement notices
//! (packages/subagent/subagent/src/continuation-messages.ts).
use super::types::{StopReason, SubagentResult};
use serde_json::{json, Map, Value};

/// `createUserMessage({ content, source })`: a new user message with a
/// fresh id, keys in the original's order.
pub fn create_user_message(content: Vec<Value>, source: Value) -> Value {
    json!({
        "content": content,
        "source": source,
        "role": "user",
        "id": crate::plugins::new_id(),
    })
}

/// `boundContextSummary(summary)` (packages/llm/llm message.ts).
pub fn bound_context_summary(summary: &str) -> String {
    let units: Vec<u16> = summary.encode_utf16().collect();
    String::from_utf16_lossy(
        &crate::scalar_functions::port_message_8794d8f04901::f_boundContextSummary(&units),
    )
}

/// `JSON.stringify(value)` with JavaScript number formatting.
pub fn js_json_stringify(value: &Value) -> String {
    match value {
        Value::Number(number) => match number.as_f64() {
            Some(n) if !(number.is_i64() || number.is_u64()) => crate::scalar_ops::number_text(n),
            _ => number.to_string(),
        },
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(js_json_stringify).collect::<Vec<_>>().join(",")
        ),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(key, value)| format!(
                    "{}:{}",
                    serde_json::to_string(key).expect("key"),
                    js_json_stringify(value)
                ))
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => other.to_string(),
    }
}

/// `createAgentMessage(sender, senderName, content)`: a relayed message
/// attributed to its sender.
pub fn create_agent_message(sender_id: &str, sender_name: &str, content: Vec<Value>) -> Value {
    let mut blocks = vec![json!({ "type": "text", "text": format!("Agent {sender_name} sent a message: ") })];
    blocks.extend(content);
    create_user_message(
        blocks,
        json!({ "kind": "agent-message", "form": "relay", "senderSessionId": sender_id }),
    )
}

/// The result-delivery instruction appended to a parent-delivered child's
/// first prompt (`withResultDeliveryGuidance`).
pub const RESULT_DELIVERY_GUIDANCE: &str = "Your final answer is delivered automatically if your parent is still online. Include the result and relevant evidence in that answer; the parent does not receive your full transcript, tool output, or reasoning. If your last action is a message to your parent, the completion notice omits your final answer; include the result and relevant evidence in that message.";

/// `withResultDeliveryGuidance(prompt)`.
pub fn with_result_delivery_guidance(mut prompt: Vec<Value>) -> Vec<Value> {
    prompt.push(json!({ "type": "text", "text": RESULT_DELIVERY_GUIDANCE }));
    prompt
}

fn settlement_summary(child_name: &str, stop_reason: StopReason, continuable: bool) -> String {
    let subject = format!("Background subagent {child_name}");
    match stop_reason {
        StopReason::Completed if continuable => {
            format!("{subject} finished and will do no further work unless you send it more.")
        }
        StopReason::Completed => format!("{subject} finished. It cannot receive follow-up messages."),
        StopReason::Aborted => format!("{subject} was stopped before it finished."),
        StopReason::MaxTokens => format!("{subject} ran out of room before it finished."),
        StopReason::Refusal => format!("{subject} declined the task."),
        StopReason::Error => format!("{subject} failed before it finished."),
    }
}

/// `createSettlementMessage(childId, childName, terminal, continuable,
/// omitClosingText)`: the notice a parent receives when a child settles.
pub fn create_settlement_message(
    child_id: &str,
    child_name: &str,
    terminal: &SubagentResult,
    continuable: bool,
    omit_closing_text: bool,
) -> Value {
    let summary = settlement_summary(child_name, terminal.stop_reason, continuable);
    let closing: Vec<Value> = terminal
        .output
        .iter()
        .filter(|block| block["type"] == "text" && block["text"].as_str().is_some_and(|t| !t.is_empty()))
        .cloned()
        .collect();
    let mut content = vec![json!({ "type": "text", "text": summary })];
    if omit_closing_text {
        content.push(json!({ "type": "text", "text": "It sent you a message just before finishing, so its closing message is omitted." }));
    } else if closing.is_empty() {
        content.push(json!({ "type": "text", "text": "It left no closing message." }));
    } else {
        content.push(json!({ "type": "text", "text": "Its closing message:" }));
        content.extend(closing);
    }
    if let Some(structured) = &terminal.structured {
        content.push(json!({ "type": "text", "text": format!("Structured result: {}", js_json_stringify(structured)) }));
    }
    if let Some(diagnostic) = &terminal.diagnostic {
        content.push(json!({ "type": "text", "text": diagnostic }));
    }
    let mut source = Map::new();
    source.insert("kind".into(), "subagent-settled".into());
    source.insert("form".into(), "notice".into());
    source.insert("summary".into(), bound_context_summary(&summary).into());
    source.insert("stopReason".into(), terminal.stop_reason.as_str().into());
    source.insert("senderSessionId".into(), child_id.into());
    create_user_message(content, Value::Object(source))
}
