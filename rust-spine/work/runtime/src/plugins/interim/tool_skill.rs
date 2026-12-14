//! `dsh-tool-skill`: the `skill` tool and the skill catalog message added to
//! the first step (an `agent/pre-step` listener); `dsh-skill-filesystem`:
//! skills discovered from SKILL.md front matter under the configured roots.
//! Interim: catalog updates, user `/skill` invocation and resource bases are
//! not ported; discovery runs once at activation.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::skills::{Skill, Skills};
use crate::plugin_host::registries::tools::{ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::AgentHandle;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agent_loop::Agents;
use crate::plugins::captured::{tool, CATALOG};
use crate::plugins::{new_id, PACKAGED_ROOT};
use serde_json::{json, Value};
use std::sync::Arc;

/// The first skill catalog message text.
fn catalog_text(skills: &[Skill]) -> String {
    let mut lines = vec![
        "<system-reminder>".to_owned(),
        if skills.is_empty() {
            "No skills could be confirmed in this discovery attempt.".to_owned()
        } else {
            "A skill is a reusable set of task-specific instructions. The following skills are available in this session:".to_owned()
        },
        String::new(),
        "<available_skills>".to_owned(),
    ];
    for skill in skills {
        lines.push(format!("- `{}`: {}", skill.name, skill.description));
    }
    lines.push("</available_skills>".into());
    lines.push(String::new());
    lines.push(if skills.is_empty() {
        "Wait for an updated catalog before calling the `skill` tool. Do not infer skill instructions from an empty catalog.".to_owned()
    } else {
        "If the user names a skill, or the task clearly matches a skill's description, call the `skill` tool with the exact skill name before taking task actions. Load all applicable skills, then follow their full instructions. This catalog contains summaries only; do not infer or follow a skill's instructions until it has been loaded.".to_owned()
    });
    lines.push("A user may also invoke a skill directly; its <skill_content> block then appears in this conversation. Follow it, and do not call the `skill` tool again for that skill.".into());
    lines.push("</system-reminder>".into());
    lines.join("\n")
}

fn published(ctx: &Context, agent: &dyn AgentHandle) -> bool {
    let Some(agent) = ctx
        .get::<Agents>("agents")
        .and_then(|agents| agents.get(&agent.id()))
    else {
        return false;
    };
    agent
        .session()
        .logical_events()
        .unwrap_or_default()
        .iter()
        .any(|text| {
            serde_json::from_str::<Value>(text).is_ok_and(|event| {
                event["type"] == "user/message"
                    && event["data"]["source"]["kind"] == "skill-catalog"
            })
        })
}

struct SkillTool {
    skills: Arc<Skills>,
}

impl ToolHandler for SkillTool {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("skill")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let skills = self.skills.clone();
        Box::pin(async move {
            let name = call.arguments["name"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            match skills.get(&name).filter(|skill| skill.model_invocable) {
                Some(skill) if !skill.content.is_empty() => ToolOutcome {
                    content: vec![json!({"type": "text", "text": skill.content})],
                    is_error: false,
                    meta: None,
                    ..ToolOutcome::default()
                },
                Some(_) => ToolOutcome::error(format!(
                    "skill \"{name}\" content is not available in this runtime"
                )),
                None => ToolOutcome::error(format!(
                    "skill \"{name}\" is unknown or no longer available"
                )),
            }
        })
    }
}

struct ToolSkill;

impl Plugin for ToolSkill {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-skill"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "skills", "agents"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let tools = ctx
            .get::<Tools>("tools")
            .ok_or("the tools service is unavailable")?;
        let skills = ctx
            .get::<Skills>("skills")
            .ok_or("the skills service is unavailable")?;
        let definition = tool("skill").ok_or("no captured schema for tool skill")?;
        tools.register(
            ctx,
            definition,
            Some(Arc::new(SkillTool {
                skills: skills.clone(),
            })),
        )?;
        let lookup = ctx.clone();
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            let skills = skills.clone();
            let lookup = lookup.clone();
            Box::pin(async move {
                let decision = next().await?;
                let PreStepDecision::Enter { mut messages } = decision else {
                    return Ok(decision);
                };
                if published(&lookup, input.agent.as_ref()) {
                    return Ok(PreStepDecision::Enter { messages });
                }
                let catalog: Vec<Skill> = skills
                    .snapshot()
                    .into_iter()
                    .filter(|skill| skill.model_invocable)
                    .collect();
                let entries: Vec<Value> = catalog
                    .iter()
                    .map(|skill| json!({"name": skill.name, "description": skill.description}))
                    .collect();
                messages.push(json!({
                    "content": [{"type": "text", "text": catalog_text(&catalog)}],
                    "source": {"kind": "skill-catalog", "form": "catalog", "entries": entries},
                    "role": "user",
                    "id": new_id(),
                }));
                Ok(PreStepDecision::Enter { messages })
            })
        }))?;
        Ok(())
    }
}

fn front_matter(text: &str) -> Option<(String, String)> {
    let body = text.strip_prefix("---\n")?;
    let end = body.find("\n---")?;
    let value = crate::profile_yaml::document(&body[..end]).ok()?;
    Some((
        value.get("name")?.as_str()?.to_owned(),
        value.get("description")?.as_str()?.trim().to_owned(),
    ))
}

fn scan_root(root: &str, found: &mut Vec<(String, String, String)>) {
    if let Some(relative) = root.strip_prefix(PACKAGED_ROOT) {
        let prefix = format!("{}/", relative.trim_start_matches('/'));
        for (path, text) in CATALOG["packagedFiles"].as_object().into_iter().flatten() {
            let Some(rest) = path.strip_prefix(&prefix) else {
                continue;
            };
            if rest.split('/').count() == 2 && rest.ends_with("/SKILL.md") {
                if let Some(text) = text.as_str() {
                    if let Some((name, description)) = front_matter(text) {
                        found.push((name, description, text.to_owned()));
                    }
                }
            }
        }
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if let Ok(text) = std::fs::read_to_string(path.join("SKILL.md")) {
            if let Some((name, description)) = front_matter(&text) {
                found.push((name, description, text));
            }
        }
    }
}

struct SkillFilesystem;

impl Plugin for SkillFilesystem {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-skill-filesystem"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["skills"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let skills = ctx
            .get::<Skills>("skills")
            .ok_or("the skills service is unavailable")?;
        let facts = ctx.facts();
        let defaults = config.get("includeDefaultRoots") != Some(&Value::Bool(false));
        let mut roots: Vec<String> = Vec::new();
        if defaults {
            roots.push(format!("{}/.dsh/skills", facts.cwd));
            roots.push(format!("{}/.agents/skills", facts.cwd));
        }
        for dir in config
            .get("customSkillDirs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            roots.extend(dir.as_str().map(str::to_owned));
        }
        if defaults {
            roots.push(facts.home.join("skills").to_string_lossy().into_owned());
            let agents = facts.env.get("DSH_AGENTS_HOME").cloned().or_else(|| {
                std::env::home_dir().map(|home| home.join(".agents").to_string_lossy().into_owned())
            });
            if let Some(agents) = agents {
                roots.push(format!("{agents}/skills"));
            }
        }
        let mut found = Vec::new();
        for root in roots {
            scan_root(&root, &mut found);
        }
        let mut seen: Vec<String> = Vec::new();
        for (name, description, content) in found {
            if seen.contains(&name) {
                continue;
            }
            seen.push(name.clone());
            skills.register(
                ctx,
                Skill {
                    name,
                    description,
                    provider: "dsh-skill-filesystem".into(),
                    content,
                    resource_base: None,
                    model_invocable: true,
                    user_invocable: true,
                },
            )?;
        }
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-tool-skill" => Some(Arc::new(ToolSkill)),
        "@deepseek-ai/dsh-skill-filesystem" => Some(Arc::new(SkillFilesystem)),
        _ => None,
    }
}
