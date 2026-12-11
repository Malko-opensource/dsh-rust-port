//! Port of `@deepseek-ai/dsh-experimental-llm-mock`: the `mock` provider whose one model streams
//! the configured reply. Registration with the LLM runtime is the host's.

use serde_json::{json, Value};

/// The provider and model id.
pub const MOCK_PROVIDER: &str = "mock";
pub const MOCK_MODEL: &str = "mock";
/// `Config.reply` default.
pub const DEFAULT_REPLY: &str = "This is a mock model reply.";

/// `Config` check: `reply` is a non-empty string (`z.string().min(1)`, UTF-16 length).
pub fn check_reply(reply: &str) -> Result<(), String> {
    if reply.encode_utf16().count() < 1 {
        return Err("llm-mock: reply must be a non-empty string".into());
    }
    Ok(())
}

/// `providerInfo(provider)`.
pub fn provider_info(provider: &str) -> Value {
    json!({ "id": provider, "name": "Mock" })
}

/// `listModels(provider)`.
pub fn list_models(provider: &str) -> Value {
    json!([{ "provider": provider, "id": MOCK_MODEL, "name": "Mock model", "inputModalities": ["text"] }])
}

/// `stream(options)`: the four chunks, or `Err` when the signal already aborted.
pub fn stream(reply: &str, aborted: bool) -> Result<Vec<Value>, String> {
    if aborted {
        return Err("AbortError: This operation was aborted".into());
    }
    Ok(vec![
        json!({ "type": "block-start", "index": 0, "blockType": "text" }),
        json!({ "type": "text-delta", "index": 0, "text": reply }),
        json!({ "type": "block-end", "index": 0, "block": { "type": "text", "text": reply } }),
        json!({ "type": "finish", "reason": { "kind": "stop" } }),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tests/llm-mock.spec.ts`.
    #[test]
    fn streams_the_configured_and_the_default_reply() {
        assert_eq!(
            provider_info("mock"),
            json!({ "id": "mock", "name": "Mock" })
        );
        assert_eq!(
            list_models("mock"),
            json!([{ "provider": "mock", "id": "mock", "name": "Mock model", "inputModalities": ["text"] }])
        );
        assert_eq!(
            stream("Configured reply.", false).unwrap(),
            vec![
                json!({ "type": "block-start", "index": 0, "blockType": "text" }),
                json!({ "type": "text-delta", "index": 0, "text": "Configured reply." }),
                json!({ "type": "block-end", "index": 0, "block": { "type": "text", "text": "Configured reply." } }),
                json!({ "type": "finish", "reason": { "kind": "stop" } }),
            ]
        );
        assert_eq!(
            stream(DEFAULT_REPLY, false).unwrap()[1]["text"],
            "This is a mock model reply."
        );
        assert!(check_reply("").is_err());
    }
}
