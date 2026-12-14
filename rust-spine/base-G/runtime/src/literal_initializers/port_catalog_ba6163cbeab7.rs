#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_NO_COST() -> Value {
    const LITERAL: D = D::Object(&[("input", D::Number(f64::from_bits(0x0000000000000000))),
("output", D::Number(f64::from_bits(0x0000000000000000))),
("cacheRead", D::Number(f64::from_bits(0x0000000000000000))),
("cacheWrite", D::Number(f64::from_bits(0x0000000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MODALITY_GATE() -> Value {
    const LITERAL: D = D::Object(&[("text", D::Bool(true)),
("image", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_THINKING_LEVEL_GATE() -> Value {
    const LITERAL: D = D::Object(&[("off", D::Bool(true)),
("minimal", D::Bool(true)),
("low", D::Bool(true)),
("medium", D::Bool(true)),
("high", D::Bool(true)),
("xhigh", D::Bool(true)),
("max", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_THINKING_FORMAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("openai", D::Bool(true)),
("deepseek", D::Bool(true)),
("openrouter", D::Bool(true)),
("together", D::Bool(true)),
("baseten", D::Bool(true)),
("zai", D::Bool(true)),
("qwen", D::Bool(true)),
("chat-template", D::Bool(true)),
("qwen-chat-template", D::Bool(true)),
("string-thinking", D::Bool(true)),
("ant-ling", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MAX_TOKENS_FIELD_GATE() -> Value {
    const LITERAL: D = D::Object(&[("max_completion_tokens", D::Bool(true)),
("max_tokens", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_THINKING_TOKEN_BUDGET_FIELD_GATE() -> Value {
    const LITERAL: D = D::Object(&[("thinking_token_budget", D::Bool(true)),
("thinking_budget", D::Bool(true)),
("thinking_budget_tokens", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CACHE_CONTROL_FORMAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("anthropic", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CHAT_TEMPLATE_VAR_GATE() -> Value {
    const LITERAL: D = D::Object(&[("thinking.enabled", D::Bool(true)),
("thinking.effort", D::Bool(true)),
("thinking.budget", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_COMPLETIONS_COMPAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("supportsStore", D::Text("offer")),
("supportsDeveloperRole", D::Text("offer")),
("supportsReasoningEffort", D::Text("offer")),
("supportsUsageInStreaming", D::Text("offer")),
("supportsFinishReason", D::Text("offer")),
("maxTokensField", D::Text("offer")),
("requiresToolResultName", D::Text("offer")),
("requiresAssistantAfterToolResult", D::Text("offer")),
("requiresThinkingAsText", D::Text("offer")),
("requiresReasoningContentOnAssistantMessages", D::Text("offer")),
("thinkingFormat", D::Text("offer")),
("chatTemplateKwargs", D::Text("offer")),
("chatTemplateArgs", D::Text("offer")),
("supportsThinkingTokenBudget", D::Text("offer")),
("thinkingTokenBudgetField", D::Text("offer")),
("vllmPriority", D::Text("offer")),
("supportsStrictMode", D::Text("offer")),
("cacheControlFormat", D::Text("offer")),
("supportsLongCacheRetention", D::Text("offer")),
("openRouterRouting", D::Text("withhold")),
("vercelGatewayRouting", D::Text("withhold")),
("zaiToolStream", D::Text("withhold")),
("supportsOpenAIGrammarTools", D::Text("withhold")),
("sendSessionAffinityHeaders", D::Text("withhold")),
("supportsMidConvoSystemMessages", D::Text("withhold")),
("supportsMidConvoToolAdditions", D::Text("withhold")),
("sessionAffinityFormat", D::Text("withhold"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RESPONSES_COMPAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("supportsDeveloperRole", D::Text("offer")),
("supportsMaxOutputTokens", D::Text("offer")),
("supportsStrictMode", D::Text("offer")),
("supportsLongCacheRetention", D::Text("offer")),
("sessionAffinityFormat", D::Text("withhold")),
("supportsOpenAIGrammarTools", D::Text("withhold")),
("supportsAdditionalTools", D::Text("withhold")),
("supportsToolSearch", D::Text("withhold")),
("supportsExplicitPromptCacheMode", D::Text("withhold")),
("supportsMidConvoSystemMessages", D::Text("withhold")),
("supportsMidConvoEffort", D::Text("withhold"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ANTHROPIC_COMPAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("supportsEagerToolInputStreaming", D::Text("offer")),
("supportsLongCacheRetention", D::Text("offer")),
("supportsCacheControlOnTools", D::Text("offer")),
("supportsTemperature", D::Text("offer")),
("forceAdaptiveThinking", D::Text("offer")),
("allowEmptySignature", D::Text("offer")),
("supportsStrictTools", D::Text("offer")),
("sendSessionAffinityHeaders", D::Text("withhold")),
("sessionAffinityFormat", D::Text("withhold")),
("supportsMidConvoSystemMessages", D::Text("withhold")),
("supportsMidConvoToolChanges", D::Text("withhold")),
("supportsMidConvoEffort", D::Text("withhold")),
("allowedFallbackModels", D::Text("withhold"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_BEDROCK_COMPAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("supportsStrictMode", D::Text("offer"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MISTRAL_COMPAT_GATE() -> Value {
    const LITERAL: D = D::Object(&[("supportsMidConvoSystemMessages", D::Text("withhold"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
