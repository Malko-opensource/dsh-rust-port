//! `@deepseek-ai/dsh-session-title-first-prompt-llm`
//! (packages/session/session-title-first-prompt-llm): the first-human-message
//! model provider for `sessionTitle`, executed through [`super::title_llm`].
//!
//! It registers through `plugins::session::session_title` (the
//! `sessionTitle` provider seam), so it runs only where that module is
//! mounted. The SDK application disables the base bundle's
//! `session-title-llm` row (packages/bundle/sdk-app/cordis.patch.yml); the
//! SDK snapshot scenario `session-title-after-turn` composes this provider.
//!
//! Known difference: the seam's `generate` returns its failure as a message
//! (`Result<Value, String>`), so the identity [`title_llm::TitleLlmError`]
//! carries (`code` such as `SESSION_TITLE_TIMEOUT` or `NO_ADAPTER`, and
//! `timeoutMs`) does not cross into the `sessionTitle` service; the message
//! does.
use super::title_llm::{self, PreparedRequest, TitleLlmConfig, TitleLlmResponse};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::llm::ModelInfo;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::session::session_title::{AutomaticMode, ProviderRequest, SessionTitleProvider, SessionTitleService};
use serde_json::{json, Map, Value};
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-session-title-first-prompt-llm";
/// Cordis plugin name, also the registered provider id.
pub const NAME: &str = "session-title-first-prompt-llm";

/// Validated provider policy (`ResolvedConfig`).
#[derive(Clone, Debug, PartialEq)]
pub struct FirstPromptConfig {
    pub execution: TitleLlmConfig,
    pub target_words: u64,
    pub target_cjk_characters: u64,
}

fn target(map: &Map<String, Value>, name: &str) -> Result<u64, String> {
    match map.get(name).and_then(Value::as_f64) {
        Some(n) if n.is_finite() && n.fract() == 0.0 && n > 0.0 && n <= 9_007_199_254_740_991.0 => Ok(n as u64),
        _ => Err(format!("session-title-first-prompt-llm: {name} must be a positive integer")),
    }
}

/// `resolveConfig(config)`: the shared execution controls first, then this
/// provider's title-length targets.
pub fn resolve_config(config: &Value) -> Result<FirstPromptConfig, String> {
    let map = config.as_object().cloned().unwrap_or_default();
    let mut execution = map.clone();
    execution.remove("targetWords");
    execution.remove("targetCjkCharacters");
    let execution = if config.is_object() {
        title_llm::resolve_config(&Value::Object(execution))?
    } else {
        title_llm::resolve_config(config)?
    };
    Ok(FirstPromptConfig {
        execution,
        target_words: target(&map, "targetWords")?,
        target_cjk_characters: target(&map, "targetCjkCharacters")?,
    })
}

/// The route's least supported reasoning effort.
fn select_reasoning_effort(model: &ModelInfo) -> Option<String> {
    model.reasoning.as_ref().and_then(|reasoning| reasoning.efforts.first().cloned())
}

/// Language-aware system instruction for a title derived from one message.
pub fn system_prompt(config: &FirstPromptConfig) -> String {
    [
        "Create a concise title for an AI coding-assistant session from the supplied human messages.".to_owned(),
        "Return only the title on one line, **in plain text of natural language**, with no quotes, prefix, explanation, Markdown, XML, or terminal control codes. No code is allowed.".to_owned(),
        "Use the language of the messages.".to_owned(),
        format!(
            "Aim for about {} words in non-CJK languages or {} CJK characters.",
            config.target_words, config.target_cjk_characters
        ),
        "If the messages give little to name, still return a short best-effort title, such as Greeting, instead of explaining.".to_owned(),
    ]
    .join("\n")
}

/// Frame the selected messages as JSON so user text cannot break structural delimiters.
fn frame_messages(messages: &[Value]) -> String {
    format!(
        "Generate the session title from this JSON array of human messages:\n{}",
        serde_json::to_string(messages).unwrap_or_default()
    )
}

/// `String.prototype.trim` (JS whitespace).
fn js_trim(text: &str) -> &str {
    text.trim_matches(crate::js_text::space_char)
}

/// `EMPHASIS_WRAPPER.exec(line)`: `/^(\*{1,3})(\S(?:.*\S)?)\1$/u`, trying
/// the longest marker first as the greedy quantifier does.
fn emphasis(line: &str) -> Option<(&str, &str)> {
    for length in (1..=3).rev() {
        let marker = &"***"[..length];
        if line.len() < 2 * length + 1 || !line.starts_with(marker) || !line.ends_with(marker) {
            continue;
        }
        let inner = &line[length..line.len() - length];
        // `.` stops at line terminators the `\r?\n` split leaves in place.
        if inner.contains(['\r', '\u{2028}', '\u{2029}']) {
            continue;
        }
        let first = inner.chars().next();
        let last = inner.chars().next_back();
        let solid = |c: Option<char>| c.is_some_and(|c| !crate::js_text::space_char(c));
        if solid(first) && solid(last) {
            return Some((marker, inner));
        }
    }
    None
}

/// `titleFromOutput(text)`: the first non-empty line, without asterisk
/// emphasis that wraps that whole line.
pub fn title_from_output(text: &str) -> String {
    let line = text
        .split('\n')
        .map(|item| js_trim(item.strip_suffix('\r').unwrap_or(item)))
        .find(|item| !item.is_empty())
        .unwrap_or("");
    match emphasis(line) {
        Some((marker, inner)) if !inner.contains(marker) => inner.to_owned(),
        _ => line.to_owned(),
    }
}

/// `titleFromResponse(response)`.
pub fn title_from_response(response: &TitleLlmResponse) -> Result<String, String> {
    match response.finish["kind"].as_str() {
        Some("stop") => {}
        Some("tool-calls") => return Err("session-title-llm: title output must contain text only".into()),
        Some("max-tokens") => return Err("session-title-llm: title output reached maxOutputTokens".into()),
        _ => return Err(format!("unreachable variant in SessionTitleLlmFinish: {}", response.finish)),
    }
    if response.blocks.iter().any(|block| block["type"] == "tool-call") {
        return Err("session-title-llm: title output must contain text only".into());
    }
    let text = response
        .blocks
        .iter()
        .filter(|block| block["type"] == "text")
        .map(|block| block["text"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join(" ");
    let units: Vec<u16> = title_from_output(&text).encode_utf16().collect();
    let title = crate::session_title::normalize_session_title(&units, 9_007_199_254_740_991.0)?;
    if title.is_empty() {
        return Err("session-title-llm: title model produced no text".into());
    }
    Ok(String::from_utf16_lossy(&title))
}

/// The registered provider.
pub struct FirstPromptProvider {
    ctx: Context,
    config: FirstPromptConfig,
}

impl FirstPromptProvider {
    pub fn new(ctx: Context, config: FirstPromptConfig) -> Self {
        Self { ctx, config }
    }
}

impl SessionTitleProvider for FirstPromptProvider {
    fn id(&self) -> String {
        NAME.into()
    }
    fn automatic(&self) -> AutomaticMode {
        AutomaticMode::FirstPrompt
    }
    fn generate(&self, request: ProviderRequest) -> BoxFuture<'static, Result<Value, String>> {
        let ctx = self.ctx.clone();
        let config = self.config.clone();
        Box::pin(async move {
            let Some(first) = request.messages.first() else {
                return Err("first-prompt title provider requires one human message".into());
            };
            let prepared = PreparedRequest {
                system: system_prompt(&config),
                input: frame_messages(&[first.to_json()]),
                message_seqs: vec![first.seq],
                select_reasoning_effort: Arc::new(select_reasoning_effort),
            };
            let response = title_llm::execute(&ctx, &config.execution, &request, NAME, &prepared)
                .await
                .map_err(|error| error.message)?;
            Ok(json!({
                "title": title_from_response(&response)?,
                "messageSeqs": [first.seq],
                "model": response.model,
            }))
        })
    }
}

struct FirstPromptPlugin;

impl Plugin for FirstPromptPlugin {
    fn name(&self) -> &str {
        NAME
    }
    /// The original injects `sessions`; the port's live-Session registry is
    /// `agents`, which the provider does not read.
    fn inject(&self) -> Inject {
        Inject::required(&["sessionTitle", "llm"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = resolve_config(&config)?;
        let service = ctx
            .get::<SessionTitleService>("sessionTitle")
            .ok_or("the sessionTitle service is unavailable")?;
        service.register(ctx, Arc::new(FirstPromptProvider::new(ctx.clone(), config)))?;
        Ok(())
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(FirstPromptPlugin)
}

#[cfg(test)]
mod tests {
    //! packages/session/session-title-first-prompt-llm/tests/provider.spec.ts
    use super::*;
    use crate::plugin_host::registries::AgentRef;
    use crate::plugins::context::testkit::{Clock, TestAgent};
    use crate::plugins::leaves2::title_llm::tests::harness;
    use crate::plugins::session::session_title::TitleUserMessage;
    use tokio::sync::watch;

    const SYSTEM: &str = "Create a concise title for an AI coding-assistant session from the supplied human messages.\nReturn only the title on one line, **in plain text of natural language**, with no quotes, prefix, explanation, Markdown, XML, or terminal control codes. No code is allowed.\nUse the language of the messages.\nAim for about 5 words in non-CJK languages or 10 CJK characters.\nIf the messages give little to name, still return a short best-effort title, such as Greeting, instead of explaining.";

    fn llm_config() -> Value {
        json!({
            "targetWords": 5, "targetCjkCharacters": 10, "maxInputBytes": 1_000, "maxOutputTokens": 32,
            "timeoutMs": 1_000, "provider": "title-route", "model": "title-model",
        })
    }

    fn first_title_script() -> Vec<Value> {
        vec![
            json!({"type": "text-delta", "index": 0, "text": "First-message model title"}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ]
    }

    struct Call {
        agent: Arc<TestAgent>,
        request: ProviderRequest,
        _cancel: watch::Sender<bool>,
    }

    fn call(prompts: &[&str]) -> Call {
        let agent = TestAgent::new(&format!("first-{}", uuid::Uuid::new_v4()), &Clock::at(0.0));
        let messages = prompts
            .iter()
            .map(|text| TitleUserMessage { seq: agent.user_message(text, json!({"kind": "user"})), text: (*text).into() })
            .collect();
        let (cancel, signal) = watch::channel(false);
        Call {
            request: ProviderRequest { agent: agent.clone() as AgentRef, messages, route: None, current_title: None, signal },
            agent,
            _cancel: cancel,
        }
    }

    fn provider(h: &crate::plugins::leaves2::title_llm::tests::Harness) -> FirstPromptProvider {
        FirstPromptProvider::new(h.ctx.clone(), resolve_config(&llm_config()).unwrap())
    }

    async fn generate(script: Vec<Value>, efforts: Option<&[&str]>, prompts: &[&str]) -> (Result<Value, String>, Vec<Value>, Call) {
        let h = harness();
        h.adapter("title-route", script, efforts);
        let c = call(prompts);
        let result = provider(&h).generate(ProviderRequest {
            agent: c.request.agent.clone(),
            messages: c.request.messages.iter().map(|m| TitleUserMessage { seq: m.seq, text: m.text.clone() }).collect(),
            route: None,
            current_title: None,
            signal: c.request.signal.clone(),
        })
        .await;
        let requests = h.requests.lock().unwrap().clone();
        (result, requests, c)
    }

    #[tokio::test]
    async fn selects_only_the_first_human_message_and_frames_it_as_data() {
        let (result, requests, c) = generate(first_title_script(), None, &["Room \"quote\" and 番茄", "second input must be ignored"]).await;
        let first = c.request.messages[0].seq;
        let expected = format!(
            "Generate the session title from this JSON array of human messages:\n[{{\"seq\":{first},\"text\":\"Room \\\"quote\\\" and 番茄\"}}]"
        );
        assert_eq!(requests[0]["messages"][0]["content"][0]["text"], json!(expected));
        assert_eq!(requests[0]["system"], json!(SYSTEM));
        assert_eq!(
            result.unwrap(),
            json!({"title": "First-message model title", "messageSeqs": [first], "model": {"provider": "title-route", "model": "title-model"}})
        );
        let logged = c.agent.snapshot().iter().rev().find(|e| e["type"] == "session/title-llm-request").unwrap()["data"].clone();
        assert_eq!(
            logged,
            json!({
                "titleProvider": NAME, "messageSeqs": [first],
                "route": {"provider": "title-route", "model": "title-model"},
                "system": SYSTEM, "messages": requests[0]["messages"], "maxTokens": 32,
            })
        );
    }

    #[tokio::test]
    async fn selects_the_route_least_supported_reasoning_effort() {
        let (_result, requests, _c) = generate(first_title_script(), Some(&["low", "high"]), &["first input"]).await;
        assert_eq!(requests[0]["reasoningEffort"], "low");
    }

    #[tokio::test]
    async fn takes_the_title_from_the_first_non_empty_output_line() {
        for (deltas, title) in [
            (vec!["**Continuing Previous", " Session**\n\nThe only message is \"continue\"."], "Continuing Previous Session"),
            (vec!["\n  *Greeting*  \n"], "Greeting"),
            (vec!["**a** and **b**\nnote"], "**a** and **b**"),
            (vec!["Use **bold** for emphasis"], "Use **bold** for emphasis"),
            (vec!["Fix *args* handling"], "Fix *args* handling"),
            (vec!["*args"], "*args"),
            (vec!["****"], "****"),
        ] {
            let mut script = vec![json!({"type": "block-start", "index": 0, "blockType": "text"})];
            script.extend(deltas.iter().map(|text| json!({"type": "text-delta", "index": 0, "text": text})));
            script.push(json!({"type": "finish", "reason": {"kind": "stop"}}));
            let (result, _requests, _c) = generate(script, None, &["first input"]).await;
            assert_eq!(result.unwrap()["title"], json!(title), "{deltas:?}");
        }
    }

    #[tokio::test]
    async fn rejects_tool_calls_and_max_tokens_termination() {
        for (kind, message) in [("tool-calls", "output must contain text only"), ("max-tokens", "reached maxOutputTokens")] {
            let script = vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": "Title from text"}),
                json!({"type": "finish", "reason": {"kind": kind}}),
            ];
            let (result, _requests, _c) = generate(script, None, &["first input"]).await;
            assert!(result.unwrap_err().contains(message), "{kind}");
        }
    }

    #[tokio::test]
    async fn rejects_tool_call_blocks_and_a_response_with_no_text() {
        let tool = vec![
            json!({"type": "block-start", "index": 0, "blockType": "tool-call"}),
            json!({"type": "tool-call-delta", "index": 0, "id": "title-tool", "name": "unexpected", "argumentsDelta": "{}"}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ];
        let (result, _requests, _c) = generate(tool, None, &["first input"]).await;
        assert!(result.unwrap_err().contains("output must contain text only"));
        let reasoning = vec![
            json!({"type": "block-start", "index": 0, "blockType": "reasoning"}),
            json!({"type": "reasoning-delta", "index": 0, "text": "no final title"}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ];
        let (result, _requests, _c) = generate(reasoning, None, &["first input"]).await;
        assert!(result.unwrap_err().contains("produced no text"));
    }

    #[test]
    fn requires_positive_target_settings_and_rejects_unknown_configuration_keys() {
        let with = |key: &str, value: Value| {
            let mut config = llm_config();
            config[key] = value;
            resolve_config(&config).unwrap_err()
        };
        assert_eq!(with("targetWords", json!(0)), "session-title-first-prompt-llm: targetWords must be a positive integer");
        assert_eq!(with("targetCjkCharacters", json!(1.5)), "session-title-first-prompt-llm: targetCjkCharacters must be a positive integer");
        assert_eq!(with("extra", json!(true)), "session-title-llm: unknown config key \"extra\"");
        assert_eq!(system_prompt(&resolve_config(&llm_config()).unwrap()), SYSTEM);
    }

    #[tokio::test]
    async fn rejects_an_impossible_empty_provider_request() {
        let h = harness();
        let c = call(&[]);
        let error = provider(&h).generate(c.request).await.unwrap_err();
        assert_eq!(error, "first-prompt title provider requires one human message");
    }

    /// What crosses the seam is the message (see the module docs); the
    /// original's service logs a provider failure as `String(error)`, which
    /// carries no code either (session-title index.ts:585).
    #[tokio::test]
    async fn a_failure_crosses_the_seam_as_its_message() {
        let h = harness();
        let c = call(&["first input"]);
        let error = provider(&h).generate(c.request).await.unwrap_err();
        assert_eq!(error, "no adapter registered for provider \"title-route\"");
    }

    #[test]
    fn registers_as_the_first_prompt_provider() {
        let h = harness();
        let p = provider(&h);
        assert_eq!(p.id(), "session-title-first-prompt-llm");
        assert_eq!(p.automatic(), AutomaticMode::FirstPrompt);
    }
}
