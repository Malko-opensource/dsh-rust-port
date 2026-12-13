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

/// `workingDirectory` (pinned session/working-directory): the agent's
/// directory is the latest `workspace-root/change`, else the header
/// directory, else the process directory. `set` and `ensure` run one at a
/// time per Session; a change appends `workspace-root/change` and queues a
/// notice for the next step, so policy reading `get` follows moves (ask 46).
pub struct WorkingDirectory;

/// Per-Session serialization of `ensure`/`set` (`pending`).
fn session_lane(id: &str) -> Arc<tokio::sync::Mutex<()>> {
    static LANES: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<String, std::sync::Weak<tokio::sync::Mutex<()>>>,
        >,
    > = std::sync::OnceLock::new();
    let mut lanes = LANES.get_or_init(Default::default).lock().unwrap();
    lanes.retain(|_, lane| lane.strong_count() > 0);
    if let Some(lane) = lanes.get(id).and_then(std::sync::Weak::upgrade) {
        return lane;
    }
    let lane = Arc::new(tokio::sync::Mutex::new(()));
    lanes.insert(id.to_owned(), Arc::downgrade(&lane));
    lane
}

/// `fs.resolve(path, { cwd })` + `processPath`: absolute as is, relative
/// against `cwd`, `.`/`..` folded lexically.
fn resolve_directory(path: &str, cwd: &str) -> String {
    use std::path::{Component, Path, PathBuf};
    let joined = if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        Path::new(cwd).join(path)
    };
    let mut out = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out.to_string_lossy().into_owned()
}

async fn is_directory(path: &str) -> bool {
    tokio::fs::metadata(path)
        .await
        .map(|info| info.is_dir())
        .unwrap_or(false)
}

impl WorkingDirectory {
    /// The recorded directory (`stateOf`): the latest change, else the
    /// header directory.
    fn recorded(agent: &dyn AgentHandle) -> Option<String> {
        let changed = agent
            .snapshot_events(0, None)
            .iter()
            .rev()
            .find(|event| event["type"] == "workspace-root/change")
            .and_then(|event| event["data"]["cwd"].as_str().map(str::to_owned));
        changed.or_else(|| agent.header()["cwd"].as_str().map(str::to_owned))
    }

    fn default_directory() -> String {
        std::env::current_dir()
            .map(|dir| dir.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// `get(session)`: the recorded directory, else the default.
    pub fn get(&self, agent: &dyn AgentHandle) -> String {
        Self::recorded(agent).unwrap_or_else(Self::default_directory)
    }

    /// `commit`: record a different directory and queue its notice.
    fn commit(&self, agent: &AgentRef, directory: &str, recovered: bool) -> Result<(), String> {
        let previous = self.get(agent.as_ref());
        if previous == directory {
            return Ok(());
        }
        agent.append(
            "workspace-root/change",
            json!({ "cwd": directory }),
            None,
            false,
        )?;
        let text = if recovered {
            format!(
                "The working directory {} is unavailable. The working directory is now {}.",
                Value::String(previous),
                Value::String(directory.to_owned())
            )
        } else {
            format!(
                "The working directory changed from {} to {}.",
                Value::String(previous),
                Value::String(directory.to_owned())
            )
        };
        let notice = json!({
            "role": "user",
            "id": uuid::Uuid::new_v4().to_string(),
            "content": [{"type": "text", "text": text}],
            "source": {"kind": "working-directory"},
        });
        if let Err(error) = agent.inject(notice) {
            agent.context().warn(format!(
                "working-directory: committed {}, but could not queue its notice: {error}",
                Value::String(directory.to_owned())
            ));
        }
        Ok(())
    }
}

impl WorkingDirectoryRead for WorkingDirectory {
    fn get(&self, agent: &dyn AgentHandle) -> String {
        WorkingDirectory::get(self, agent)
    }
    fn ensure<'a>(
        &'a self,
        agent: &'a AgentRef,
        signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            let lane = session_lane(&agent.id());
            let _turn = lane.lock().await;
            let aborted = || signal.as_ref().is_some_and(|signal| *signal.borrow());
            let current = self.get(agent.as_ref());
            if is_directory(&current).await {
                if aborted() {
                    return Err("working-directory: operation aborted".to_owned());
                }
                if Self::recorded(agent.as_ref()).is_none() {
                    agent.append(
                        "workspace-root/change",
                        json!({ "cwd": current }),
                        None,
                        false,
                    )?;
                }
                return Ok(current);
            }
            let original = agent.header()["cwd"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(Self::default_directory);
            let restored = resolve_directory(&original, &original);
            if !is_directory(&restored).await {
                return Err(format!(
                    "working-directory: directory does not exist: {}; the current working directory {} is also unavailable",
                    Value::String(original),
                    Value::String(current)
                ));
            }
            if aborted() {
                return Err("working-directory: operation aborted".to_owned());
            }
            self.commit(agent, &restored, true)?;
            Ok(restored)
        })
    }
    fn set<'a>(
        &'a self,
        agent: &'a AgentRef,
        path: &'a str,
        signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            let lane = session_lane(&agent.id());
            let _turn = lane.lock().await;
            if path.is_empty() {
                return Err("working-directory: path must not be empty".to_owned());
            }
            let directory = resolve_directory(path, &self.get(agent.as_ref()));
            if !is_directory(&directory).await {
                return Err(format!(
                    "working-directory: directory does not exist: {}",
                    Value::String(path.to_owned())
                ));
            }
            if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
                return Err("working-directory: operation aborted".to_owned());
            }
            self.commit(agent, &directory, false)?;
            Ok(directory)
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
