//! `@deepseek-ai/dsh-tool-skill` (packages/skill/tool-skill): the `skill`
//! tool, user `/name` invocation injection and the session skill catalog
//! (first catalog, then replacement updates when the digest changes).
//!
//! The tool returns the original's structured value (`name`, `provider`,
//! `resourceBase`, `content`) as `ToolOutcome::value`, with its rendered
//! text as the content. Known differences: catalog
//! visibility is read from the agent's request history (`messages()`), not
//! the Session surface node set; there is no per-agent scope key.
use super::registry::{escape_text, is_skill_name, render_skill_content, skills, LookupOptions, SkillRegistry, SkillSummary};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::tools::{ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::schema::ToolFailure;
use serde_json::{json, Value};
use sha2::Digest;
use std::collections::HashSet;
use std::sync::Arc;

const DEFAULT_DESCRIPTION_MAX: usize = 500;

/// Resolved configuration.
#[derive(Clone, Debug)]
pub struct ToolSkillConfig {
    pub description_max: usize,
    pub excluded: HashSet<String>,
}

impl ToolSkillConfig {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let max = match config.get("catalogDescriptionMaxLength") {
            None | Some(Value::Null) => DEFAULT_DESCRIPTION_MAX as f64,
            Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
            Some(other) => return Err(format!("$.catalogDescriptionMaxLength expected number but got {other}")),
        };
        if max.fract() != 0.0 || max < 3.0 {
            return Err("tool-skill: catalogDescriptionMaxLength must be an integer greater than or equal to 3".into());
        }
        let excluded: Vec<String> = match config.get("excludedSkills") {
            None | Some(Value::Null) => vec![],
            Some(Value::Array(items)) => items
                .iter()
                .map(|i| i.as_str().map(str::to_owned))
                .collect::<Option<_>>()
                .ok_or("$.excludedSkills expected string")?,
            Some(other) => return Err(format!("$.excludedSkills expected array but got {other}")),
        };
        if let Some(name) = excluded.iter().find(|name| !is_skill_name(name)) {
            return Err(format!("invalid excluded skill name \"{name}\""));
        }
        Ok(Self { description_max: max as usize, excluded: excluded.into_iter().collect() })
    }
}

/// `catalogDescription`: whitespace collapsed, cut with `...` (UTF-16 units).
pub fn catalog_description(value: &str, max: usize) -> String {
    let collapsed: Vec<&str> = value.split(is_js_space).filter(|s| !s.is_empty()).collect();
    let normalized = collapsed.join(" ");
    let units: Vec<u16> = normalized.encode_utf16().collect();
    if units.len() <= max {
        return normalized;
    }
    format!("{}...", String::from_utf16_lossy(&units[..max - 3]))
}

type Entries = Vec<(String, String)>;

fn digest(entries: &Entries, incomplete: bool) -> String {
    let canonical: Vec<String> = entries.iter().map(|(n, d)| json!([n, d]).to_string()).collect();
    let mut hasher = sha2::Sha256::new();
    if incomplete {
        hasher.update(b"incomplete\n");
    }
    hasher.update(canonical.join("\n").as_bytes());
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn read_entries(source: &Value) -> Option<Entries> {
    source["entries"]
        .as_array()?
        .iter()
        .map(|entry| {
            let name = entry.get("name")?.as_str().filter(|n| !n.is_empty())?;
            Some((name.to_owned(), entry.get("description")?.as_str()?.to_owned()))
        })
        .collect()
}

fn render_entries(entries: &Entries) -> Vec<String> {
    entries.iter().map(|(name, description)| format!("- `{name}`: {}", escape_text(description))).collect()
}

const INCOMPLETE_NOTICE: &str = "Some skills could not be checked. Only confirmed skills are listed; a lower-priority definition of the same name may be selected when a preferred source is unavailable. Discovery will be retried on the next request.";

fn entries_json(entries: &Entries) -> Value {
    Value::Array(entries.iter().map(|(n, d)| json!({"name": n, "description": d})).collect())
}

fn message(text: String, mut source: Value, entries: &Entries, incomplete: bool) -> Value {
    source["entries"] = entries_json(entries);
    if incomplete {
        source["incomplete"] = json!(true);
    }
    crate::plugins::agentflow::user_message(vec![json!({"type": "text", "text": text})], source)
}

/// `renderCatalogMessage`.
pub fn catalog_message(entries: &Entries, incomplete: bool) -> Value {
    let mut lines = vec![
        "<system-reminder>".to_owned(),
        if entries.is_empty() {
            "No skills could be confirmed in this discovery attempt.".into()
        } else {
            "A skill is a reusable set of task-specific instructions. The following skills are available in this session:".into()
        },
        String::new(),
        "<available_skills>".into(),
    ];
    lines.extend(render_entries(entries));
    lines.push("</available_skills>".into());
    lines.push(String::new());
    if incomplete {
        lines.push(INCOMPLETE_NOTICE.into());
        lines.push(String::new());
    }
    lines.push(if entries.is_empty() {
        "Wait for an updated catalog before calling the `skill` tool. Do not infer skill instructions from an empty catalog.".into()
    } else {
        "If the user names a skill, or the task clearly matches a skill's description, call the `skill` tool with the exact skill name before taking task actions. Load all applicable skills, then follow their full instructions. This catalog contains summaries only; do not infer or follow a skill's instructions until it has been loaded.".into()
    });
    lines.push("A user may also invoke a skill directly; its <skill_content> block then appears in this conversation. Follow it, and do not call the `skill` tool again for that skill.".into());
    lines.push("</system-reminder>".into());
    message(lines.join("\n"), json!({"kind": "skill-catalog", "form": "catalog"}), entries, incomplete)
}

/// `renderCatalogUpdate`.
pub fn catalog_update(entries: &Entries, incomplete: bool) -> Value {
    let mut lines = vec![
        "<system-reminder>".to_owned(),
        if incomplete {
            "Skill discovery is incomplete. This catalog of currently available skills replaces every earlier available-skills list in this session:".into()
        } else {
            "The available skill catalog changed. This complete catalog replaces every earlier available-skills list in this session:".into()
        },
        String::new(),
        "<available_skills>".into(),
    ];
    lines.extend(render_entries(entries));
    lines.push("</available_skills>".into());
    lines.push(String::new());
    if incomplete {
        lines.push(INCOMPLETE_NOTICE.into());
        lines.push(String::new());
    }
    if entries.is_empty() {
        lines.push(if incomplete {
            "No skills could be confirmed in this discovery attempt. Do not use names from earlier skill catalogs.".into()
        } else {
            "No skills are currently available through the `skill` tool. Do not use names from earlier skill catalogs.".into()
        });
        lines.push("A user may still invoke a skill directly; its <skill_content> block then appears in this conversation. Follow it, and do not call the `skill` tool for it.".into());
    } else {
        lines.push("Use only names in this replacement catalog. If the user names a listed skill, or the task clearly matches its description, call the `skill` tool with the exact name before acting.".into());
        lines.push("A user may also invoke a skill directly; its <skill_content> block then appears in this conversation. Follow it, and do not call the `skill` tool again for that skill.".into());
    }
    lines.push("</system-reminder>".into());
    message(lines.join("\n"), json!({"kind": "skill-catalog", "form": "catalog", "update": true}), entries, incomplete)
}

/// `invokedSkillNames`: `/name` gestures in user-sourced text blocks.
pub fn invoked_skill_names(messages: &[Value]) -> Vec<String> {
    let mut names = Vec::new();
    for message in messages {
        if message["source"]["kind"] != "user" {
            continue;
        }
        for block in message["content"].as_array().into_iter().flatten() {
            if block["type"] != "text" {
                continue;
            }
            let text = block["text"].as_str().unwrap_or_default();
            // `(^|\s)\/([a-z0-9]+(?:-[a-z0-9]+)*)(?=\s|$)` — JS `\s` is Unicode whitespace.
            let chars: Vec<(usize, char)> = text.char_indices().collect();
            for (i, &(at, c)) in chars.iter().enumerate() {
                if c != '/' || (i > 0 && !is_js_space(chars[i - 1].1)) {
                    continue;
                }
                let rest = &text[at + 1..];
                let end = rest.find(is_js_space).unwrap_or(rest.len());
                let name = &rest[..end];
                if is_skill_name(name) && !names.iter().any(|n| n == name) {
                    names.push(name.to_owned());
                }
            }
        }
    }
    names
}

/// JavaScript `\s` (no U+0085; U+FEFF included).
fn is_js_space(c: char) -> bool {
    crate::js_text::space_char(c)
}

fn aborted(signal: &Signal) -> Result<(), String> {
    if *signal.borrow() {
        return Err(crate::plugins::context::instructions::files::ABORTED.into());
    }
    Ok(())
}

async fn lookup(ctx: &Context, agent: &AgentRef, signal: &Signal) -> Result<LookupOptions, String> {
    let cwd = match working_directory(ctx) {
        Some(service) => service.ensure(agent, Some(signal.clone())).await?,
        None => agent.cwd(),
    };
    Ok(LookupOptions { cwd: Some(cwd), signal: Some(signal.clone()) })
}

/// The `skill` tool handler over `registry`, without exclusions (tests).
#[cfg(test)]
pub(crate) fn handler(ctx: &Context, registry: &Arc<SkillRegistry>) -> Arc<dyn ToolHandler> {
    Arc::new(SkillTool { ctx: ctx.clone(), registry: registry.clone(), excluded: HashSet::new() })
}

struct SkillTool {
    ctx: Context,
    registry: Arc<SkillRegistry>,
    excluded: HashSet<String>,
}

impl SkillTool {
    async fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let arguments = crate::plugins::agentflow::parse_arguments(&call.arguments);
        let Some(name) = arguments.get("name").and_then(Value::as_str) else {
            return Err(ToolFailure::arg("name: expected string"));
        };
        if !is_skill_name(name) {
            return Err(ToolFailure::arg(format!("invalid skill name \"{name}\"")));
        }
        let options = lookup(&self.ctx, &call.agent, &call.signal).await.map_err(ToolFailure::plain)?;
        let not_found = || ToolFailure::named(format!("skill \"{name}\" is unknown or no longer available"), "SkillError", "SKILL_NOT_FOUND");
        let not_model = || ToolFailure::named(format!("skill \"{name}\" is not available for model invocation"), "SkillError", "SKILL_NOT_MODEL_INVOCABLE");
        let listed = self.registry.list(&options).await.map_err(ToolFailure::plain)?;
        let Some(summary) = listed.into_iter().find(|s| s.name == name).filter(|_| !self.excluded.contains(name)) else {
            return Err(not_found());
        };
        if !summary.invocation.model_invocable {
            return Err(not_model());
        }
        let Some(skill) = self.registry.get(name, &options).await.map_err(ToolFailure::plain)? else {
            return Err(not_found());
        };
        if !skill.summary.invocation.model_invocable {
            return Err(not_model());
        }
        let text = render_skill_content(&skill.summary.name, &skill.summary.provider, skill.summary.resource_base.as_ref(), &skill.content);
        // The structured `{ name, provider, resourceBase?, content }` the
        // original returns; its `render` gives the model-facing text.
        let mut value = serde_json::Map::new();
        value.insert("name".into(), skill.summary.name.clone().into());
        value.insert("provider".into(), skill.summary.provider.clone().into());
        if let Some(base) = &skill.summary.resource_base {
            value.insert("resourceBase".into(), base.to_json());
        }
        value.insert("content".into(), skill.content.clone().into());
        Ok(ToolOutcome::success(vec![json!({"type": "text", "text": text})], Value::Object(value)))
    }
}

impl ToolHandler for SkillTool {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("skill")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = SkillTool { ctx: self.ctx.clone(), registry: self.registry.clone(), excluded: self.excluded.clone() };
        Box::pin(async move { tool.run(&call).await.unwrap_or_else(|failure| failure.outcome()) })
    }
}

fn is_catalog(message: &Value) -> bool {
    message["source"]["kind"] == "skill-catalog"
}

/// (`visibleDigest`, `published`) of `catalogHistory`.
fn catalog_history(agent: &dyn AgentHandle) -> (Option<String>, bool) {
    let digest_of = |source: &Value| read_entries(source).map(|e| digest(&e, source["incomplete"] == true));
    let visible = agent
        .messages()
        .unwrap_or_default()
        .iter()
        .rev()
        .filter(|m| is_catalog(m))
        .find_map(|m| digest_of(&m["source"]));
    let published = visible.is_some()
        || agent.snapshot_events(0, None).iter().any(|event| {
            event["type"] == "user/message" && is_catalog(&event["data"]) && read_entries(&event["data"]["source"]).is_some()
        });
    (visible, published)
}

async fn invocation_step(ctx: Context, registry: Arc<SkillRegistry>, excluded: HashSet<String>, input: Arc<PreStep>, next: PreStepNext) -> Result<PreStepDecision, String> {
    let decision = next().await?;
    let PreStepDecision::Enter { mut messages } = decision else { return Ok(decision) };
    let names: Vec<String> = invoked_skill_names(&input.messages).into_iter().filter(|n| !excluded.contains(n)).collect();
    if names.is_empty() {
        return Ok(PreStepDecision::Enter { messages });
    }
    aborted(&input.signal)?;
    let options = lookup(&ctx, &input.agent, &input.signal).await?;
    for name in names {
        let skill = registry.get(&name, &options).await?;
        aborted(&input.signal)?;
        let Some(skill) = skill.filter(|s| s.summary.invocation.user_invocable) else { continue };
        let text = render_skill_content(&skill.summary.name, &skill.summary.provider, skill.summary.resource_base.as_ref(), &skill.content);
        messages.push(crate::plugins::agentflow::user_message(
            vec![json!({"type": "text", "text": text})],
            json!({"kind": "skill-invocation", "name": name, "form": "instructions"}),
        ));
    }
    Ok(PreStepDecision::Enter { messages })
}

async fn catalog_step(ctx: Context, registry: Arc<SkillRegistry>, config: ToolSkillConfig, input: Arc<PreStep>, next: PreStepNext) -> Result<PreStepDecision, String> {
    let decision = next().await?;
    let PreStepDecision::Enter { messages } = decision else { return Ok(decision) };
    aborted(&input.signal)?;
    let options = lookup(&ctx, &input.agent, &input.signal).await?;
    let snapshot = registry.snapshot(&options).await?;
    aborted(&input.signal)?;
    let skills: Vec<SkillSummary> = snapshot
        .skills
        .into_iter()
        .filter(|s| s.invocation.model_invocable && !config.excluded.contains(&s.name))
        .collect();
    let entries: Entries = skills.iter().map(|s| (s.name.clone(), catalog_description(&s.description, config.description_max))).collect();
    let incomplete = !snapshot.complete;
    let current = digest(&entries, incomplete);
    let (visible, published) = catalog_history(input.agent.as_ref());
    let existing = messages.iter().position(|m| is_catalog(m) && read_entries(&m["source"]).is_some());
    let without = |messages: Vec<Value>| match existing {
        Some(index) => messages.into_iter().enumerate().filter(|(i, _)| *i != index).map(|(_, m)| m).collect(),
        None => messages,
    };
    if visible.as_deref() == Some(current.as_str()) {
        return Ok(PreStepDecision::Enter { messages: without(messages) });
    }
    if let Some(index) = existing {
        let source = &messages[index]["source"];
        if read_entries(source).map(|e| digest(&e, source["incomplete"] == true)).as_deref() == Some(current.as_str()) {
            return Ok(PreStepDecision::Enter { messages });
        }
    }
    if !published && skills.is_empty() && !incomplete {
        return Ok(PreStepDecision::Enter { messages: without(messages) });
    }
    let catalog = if published { catalog_update(&entries, incomplete) } else { catalog_message(&entries, incomplete) };
    let mut messages = messages;
    match existing {
        Some(index) => messages[index] = catalog,
        None => messages.push(catalog),
    }
    Ok(PreStepDecision::Enter { messages })
}

/// `apply` of `@deepseek-ai/dsh-tool-skill`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let config = ToolSkillConfig::parse(&config)?;
    let registry = skills(ctx).ok_or("the skills service is unavailable")?;
    let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
    let definition = crate::plugins::captured::tool("skill").ok_or("no captured schema for tool skill")?;
    tools.register(
        ctx,
        definition,
        Some(Arc::new(SkillTool { ctx: ctx.clone(), registry: registry.clone(), excluded: config.excluded.clone() })),
    )?;
    let (owner, invocations, excluded) = (ctx.clone(), registry.clone(), config.excluded.clone());
    ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
        Box::pin(invocation_step(owner.clone(), invocations.clone(), excluded.clone(), input, next))
    }))?;
    let (owner, catalogs) = (ctx.clone(), registry);
    ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
        Box::pin(catalog_step(owner.clone(), catalogs.clone(), config.clone(), input, next))
    }))?;
    Ok(())
}
