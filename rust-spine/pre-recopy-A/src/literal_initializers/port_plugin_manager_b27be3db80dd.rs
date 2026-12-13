#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_EXTENSION_BUNDLES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("@deepseek-ai/dsh-experimental-voice-input-bundle"),
D::Text("@deepseek-ai/dsh-read-aloud-bundle"),
D::Text("@deepseek-ai/dsh-experimental-plugin-market-bundle"),
D::Text("@deepseek-ai/dsh-experimental-auto-review")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MORE_BUNDLES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("@deepseek-ai/dsh-experimental-inspector-profile"),
D::Text("@deepseek-ai/dsh-cua-bundle"),
D::Text("@deepseek-ai/dsh-timeline"),
D::Text("@deepseek-ai/dsh-experimental-terminal-bundle"),
D::Text("@deepseek-ai/dsh-experimental-cot-translation-bundle"),
D::Text("@deepseek-ai/dsh-experimental-session-search"),
D::Text("@deepseek-ai/dsh-experimental-session-titles-bundle"),
D::Text("@deepseek-ai/dsh-experimental-badge-skill-bundle"),
D::Text("@deepseek-ai/dsh-experimental-ralph-bundle"),
D::Text("@deepseek-ai/dsh-deepseek-chat-import"),
D::Text("@deepseek-ai/dsh-office-frame-forwarding-bundle"),
D::Text("@deepseek-ai/dsh-subagent-codex"),
D::Text("@deepseek-ai/dsh-subagent-claude-code")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
