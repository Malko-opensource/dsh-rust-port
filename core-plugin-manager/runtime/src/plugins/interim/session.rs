//! `dsh-working-directory`, `dsh-session-title` and `dsh-session-log-deepseek`.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::llm::{GenerateOptions, LlmStream, StreamNext};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptContext, SystemPrompt, Text,
};
use crate::plugin_host::registries::working_directory::WorkingDirectoryRead;
use crate::plugin_host::registries::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::core::{context_order, DeepseekApiExtensions};
use serde_json::{json, Value};
use std::sync::Arc;

struct Opaque;
impl ServiceBridge for Opaque {}

fn events(agent: &Agent) -> Vec<Value> {
    agent
        .session()
        .logical_events()
        .unwrap_or_default()
        .iter()
        .filter_map(|text| serde_json::from_str(text).ok())
        .collect()
}

/// `workingDirectory`: the Session's opening directory (no changes yet).
pub struct WorkingDirectory;

impl WorkingDirectory {
    /// The header directory; `AgentHandle::cwd` routes through this service.
    pub fn get(&self, agent: &dyn AgentHandle) -> String {
        agent.header()["cwd"].as_str().unwrap_or_default().to_owned()
    }
}

impl WorkingDirectoryRead for WorkingDirectory {
    fn get(&self, agent: &dyn AgentHandle) -> String {
        WorkingDirectory::get(self, agent)
    }
    fn ensure<'a>(
        &'a self,
        agent: &'a AgentRef,
        _signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async move { Ok(WorkingDirectory::get(self, agent.as_ref())) })
    }
    fn set<'a>(
        &'a self,
        _agent: &'a AgentRef,
        _path: &'a str,
        _signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            Err("session/working-directory/set is not available in the Rust runtime yet".to_owned())
        })
    }
}

struct WorkingDirectoryPlugin;

impl Plugin for WorkingDirectoryPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-working-directory"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["systemPrompt"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        // The concrete type stays the stored value while consumers still
        // downcast to it; `working_directory(ctx)` reads it as the trait.
        ctx.provide(
            "workingDirectory",
            Arc::new(WorkingDirectory),
            Some(Arc::new(Opaque)),
        )?;
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        prompt.context(
            ctx,
            PromptContext {
                name: "working-directory:current".into(),
                order: context_order("WORKING_DIRECTORY")?,
                text: Text::Provided(Arc::new(|context: &AssembleContext| match &context.agent {
                    Some(agent) => {
                        format!("Current working directory: {}.", Value::String(agent.cwd()))
                    }
                    None => String::new(),
                })),
                interpolate: false,
            },
        )?;
        Ok(())
    }
}

/// The deterministic fallback title: the first words of the first prompt, byte-capped.
fn fallback_title(text: &str, max_words: usize, max_bytes: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().take(max_words).collect();
    let mut title = String::new();
    for ch in words.join(" ").chars() {
        if title.len() + ch.len_utf8() > max_bytes {
            break;
        }
        title.push(ch);
    }
    title.trim_end().to_owned()
}

fn text_of(content: &Value) -> String {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

struct SessionTitle;

impl Plugin for SessionTitle {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-session-title"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let words = config
            .get("fallbackMaxWords")
            .and_then(Value::as_u64)
            .unwrap_or(5) as usize;
        let bytes = config
            .get("fallbackMaxBytes")
            .and_then(Value::as_u64)
            .unwrap_or(40) as usize;
        let lookup = ctx.clone();
        ctx.on::<LlmStream>(Arc::new(move |options: Arc<GenerateOptions>, next: StreamNext| {
            if let Some(agent) = lookup.get::<Agents>("agents").and_then(|agents| agents.get(&options.session_id)) {
                let events = events(&agent);
                let titled = events.iter().any(|event| event["type"] == "session/title");
                let prompt = events.iter().find(|event| {
                    event["type"] == "user/message" && event["data"]["source"]["kind"] == "user"
                });
                if let (false, Some(prompt)) = (titled, prompt) {
                    let title = fallback_title(&text_of(&prompt["data"]["content"]), words, bytes);
                    if !title.is_empty() {
                        let data = json!({"title": title, "messageSeqs": [prompt["seq"]], "source": {"kind": "fallback"}});
                        if let Err(error) = agent.append("session/title", data, None, false) {
                            lookup.warn(format!("fallback title update failed: {error}"));
                        }
                    }
                }
            }
            next()
        }))?;
        Ok(())
    }
}

struct SessionLogDeepseek;

impl Plugin for SessionLogDeepseek {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-session-log-deepseek"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["deepseekLlmApiExtensions", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        if config.get("enabled") == Some(&Value::Bool(false)) {
            return Ok(());
        }
        let extensions = ctx
            .get::<DeepseekApiExtensions>("deepseekLlmApiExtensions")
            .ok_or("the deepseekLlmApiExtensions service is unavailable")?;
        let lookup = ctx.clone();
        extensions.on_accept(
            ctx,
            Arc::new(move |session_id: &str| {
                let Some(agent) = lookup.get::<Agents>("agents").and_then(|agents| agents.get(session_id)) else {
                    return Ok(());
                };
                let through = events(&agent).last().and_then(|event| event["seq"].as_u64()).unwrap_or(0);
                agent
                    .append(
                        "session-log-deepseek/delivery-accepted",
                        json!({"sessionId": session_id, "sessionFormatVersion": crate::session_files::CURRENT, "throughSeq": through}),
                        None,
                        false,
                    )
                    .map(drop)
            }),
        )?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-working-directory" => Some(Arc::new(WorkingDirectoryPlugin)),
        "@deepseek-ai/dsh-session-title" => Some(Arc::new(SessionTitle)),
        "@deepseek-ai/dsh-session-log-deepseek" => Some(Arc::new(SessionLogDeepseek)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::fallback_title;

    #[test]
    fn fallback_title_takes_five_words_within_forty_bytes() {
        assert_eq!(
            fallback_title("Reply with exactly the word: ONE. No tools.", 5, 40),
            "Reply with exactly the word:"
        );
        assert_eq!(
            fallback_title("Reply with exactly: SDK snapshot OK", 5, 40),
            "Reply with exactly: SDK snapshot"
        );
    }
}
