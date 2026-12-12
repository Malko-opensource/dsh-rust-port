//! Captured contributions of packages whose runtime is not ported yet.
//!
//! `resources/sdk-cli-catalog.json` holds tool schemas and guidance sections
//! captured from the original's assembled requests, and skill summaries of
//! packages that ship skills. A captured plugin registers exactly those
//! contributions through the `tools`, `systemPrompt` and `skills` registries
//! while its package is mounted. A captured tool has no handler unless an
//! interim runtime exists ([`super::interim`]); calls to it answer with an
//! error naming the missing runtime.
use super::core::context_order;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::skills::{Skill, Skills};
use crate::plugin_host::registries::system_prompt::{
    PromptContext, PromptSection, SystemPrompt, Text,
};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, Tools};
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::{Arc, LazyLock};

pub(crate) static CATALOG: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../resources/sdk-cli-catalog.json"))
        .expect("embedded captured catalog")
});

/// A captured tool definition by name.
pub(crate) fn tool(name: &str) -> Option<ToolDefinition> {
    let entry = CATALOG["tools"].get(name)?;
    Some(ToolDefinition {
        name: name.to_owned(),
        description: entry["description"].as_str().unwrap_or_default().to_owned(),
        parameters: entry["parameters"].clone(),
        defer_loading: false,
    })
}

/// Register a captured guidance section.
pub(crate) fn guidance(
    ctx: &Context,
    prompt: &Arc<SystemPrompt>,
    name: &str,
) -> Result<(), String> {
    let entry = CATALOG["guidance"]
        .get(name)
        .ok_or_else(|| format!("no captured guidance {name}"))?;
    prompt.section(
        ctx,
        PromptSection {
            name: name.to_owned(),
            order: entry["order"].as_f64().unwrap_or(0.0),
            text: Text::Static(entry["text"].as_str().unwrap_or_default().to_owned()),
            interpolate: false,
        },
    )?;
    Ok(())
}

/// Which tools and guidance sections a package contributes under `config`.
fn contributions(
    name: &str,
    config: &Value,
) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match name {
        "@deepseek-ai/dsh-tool-bash" => (&["bash"], &["tool:bash"]),
        "@deepseek-ai/dsh-tool-fs" => (
            &["read", "write", "edit", "apply_patch", "read_image"],
            &["tool:read", "tool:write", "tool:edit", "tool:apply_patch"],
        ),
        "@deepseek-ai/dsh-tool-fs-search" => (&["glob", "grep"], &["tool:glob", "tool:grep"]),
        "@deepseek-ai/dsh-tool-jobs" => (&["job_kill", "job_list", "job_output"], &["tool:jobs"]),
        "@deepseek-ai/dsh-tool-web" => {
            if config.get("fetch") == Some(&Value::Bool(true)) {
                (
                    &["web_search", "web_fetch"],
                    &["tool:web_search", "tool:web_fetch"],
                )
            } else {
                (&["web_search"], &["tool:web_search"])
            }
        }
        "@deepseek-ai/dsh-tool-goal" => {
            (&["create_goal", "get_goal", "update_goal"], &["tool:goal"])
        }
        "@deepseek-ai/dsh-tool-workflow" => (&["workflow"], &["tool:workflow"]),
        "@deepseek-ai/dsh-tool-subagent-control" => {
            (&["list_agents", "send_message", "wait_agent"], &[])
        }
        "@deepseek-ai/dsh-tool-todo" => (&["todo_write"], &[]),
        "@deepseek-ai/dsh-tool-subagent" => match config.get("toolName").and_then(Value::as_str) {
            Some("subagent_fork") => (&["subagent_fork"], &["tool:subagent"]),
            _ => (&["subagent"], &["tool:subagent"]),
        },
        _ => return None,
    })
}

struct CapturedTools {
    name: &'static str,
}

impl Plugin for CapturedTools {
    fn name(&self) -> &str {
        self.name
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let tools = ctx
            .get::<Tools>("tools")
            .ok_or("the tools service is unavailable")?;
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let (names, sections) = contributions(self.name, &config).unwrap_or((&[], &[]));
        for name in names {
            let definition =
                tool(name).ok_or_else(|| format!("no captured schema for tool {name}"))?;
            let handler: Option<Arc<dyn ToolHandler>> =
                super::interim::tool_handler(self.name, name, ctx, &config);
            tools.register(ctx, definition, handler)?;
        }
        for section in sections {
            guidance(ctx, &prompt, section)?;
        }
        if self.name == "@deepseek-ai/dsh-tool-subagent-control" {
            prompt.context(
                ctx,
                PromptContext {
                    name: "subagent:identity".into(),
                    order: context_order("SUBAGENT_DELEGATION")?,
                    text: Text::Static(
                        "You are the root agent. Your name is \"lead\".\n\nTo message other agents, use send_message({ agent: \"<agent-name>\", message: \"...\" }).\nUse list_agents({}) to find your collaborator agents and their names."
                            .into(),
                    ),
                    interpolate: false,
                },
            )?;
        }
        Ok(())
    }
}

/// Packages that ship skills, with their captured summaries.
struct CapturedSkills {
    name: String,
}

impl Plugin for CapturedSkills {
    fn name(&self) -> &str {
        &self.name
    }
    fn inject(&self) -> Inject {
        Inject::required(&["skills"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let skills = ctx
            .get::<Skills>("skills")
            .ok_or("the skills service is unavailable")?;
        // The originals register these as bundled providers (rank 600) with real bodies, and only
        // while their plugins can apply (plugin-recommendations/src/skill.ts:80-86,
        // creation-recommendations/src/skill.ts:11-16, skill-office/src/index.ts:110-123). Their
        // bodies need the action-cards / plugin-manager services and packaged office assets, which
        // the port doesn't have yet, so registering them here would offer the model empty skills.
        // They register through skill::bundled::register_bundled once those exist (context ctx2/ctx3).
        if matches!(
            self.name.as_str(),
            "@deepseek-ai/dsh-plugin-recommendations"
                | "@deepseek-ai/dsh-creation-recommendations"
                | "@deepseek-ai/dsh-skill-office"
        ) {
            return Ok(());
        }
        let (provider, user_invocable) = (self.name.as_str(), true);
        for entry in CATALOG["pluginSkills"][&self.name]
            .as_array()
            .into_iter()
            .flatten()
        {
            skills.register(
                ctx,
                Skill {
                    name: entry["name"].as_str().unwrap_or_default().to_owned(),
                    description: entry["description"].as_str().unwrap_or_default().to_owned(),
                    provider: provider.to_owned(),
                    content: String::new(),
                    resource_base: None,
                    model_invocable: true,
                    user_invocable,
                },
            )?;
        }
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    if let Some(static_name) = [
        "@deepseek-ai/dsh-tool-bash",
        "@deepseek-ai/dsh-tool-fs",
        "@deepseek-ai/dsh-tool-fs-search",
        "@deepseek-ai/dsh-tool-jobs",
        "@deepseek-ai/dsh-tool-web",
        "@deepseek-ai/dsh-tool-goal",
        "@deepseek-ai/dsh-tool-workflow",
        "@deepseek-ai/dsh-tool-subagent-control",
        "@deepseek-ai/dsh-tool-todo",
        "@deepseek-ai/dsh-tool-subagent",
    ]
    .into_iter()
    .find(|known| *known == name)
    {
        return Some(Arc::new(CapturedTools { name: static_name }));
    }
    CATALOG["pluginSkills"].get(name).map(|_| {
        Arc::new(CapturedSkills {
            name: name.to_owned(),
        }) as Arc<dyn Plugin>
    })
}
