//! Model-facing contributions of the composed tool, prompt, and skill plugins.
//!
//! Each native plugin row contributes the tools it registers and the prompt
//! guidance section it owns. Descriptors and guidance text live in
//! `resources/sdk-cli-catalog.json`, keyed by tool and section name; the
//! selection, ordering, and configuration-dependent parts are decided here.
use super::profile::{Profile, PACKAGED_ROOT};
use serde_json::{json, Value};
use std::sync::LazyLock;

static CATALOG: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../resources/sdk-cli-catalog.json"))
        .expect("embedded SDK CLI catalog")
});

/// One system prompt section.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Section {
    pub name: String,
    pub order: i64,
    pub text: String,
}

/// Tools and guidance each plugin package registers.
fn contributions(profile: &Profile) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut tools: Vec<&'static str> = Vec::new();
    let mut guidance: Vec<&'static str> = Vec::new();
    for row in &profile.rows {
        let (row_tools, row_guidance): (&[&'static str], &[&'static str]) = match row.name.as_str()
        {
            "@deepseek-ai/dsh-tool-bash" => (&["bash"], &["tool:bash"]),
            "@deepseek-ai/dsh-tool-fs" => (
                &["read", "write", "edit", "apply_patch", "read_image"],
                &["tool:read", "tool:write", "tool:edit", "tool:apply_patch"],
            ),
            "@deepseek-ai/dsh-tool-fs-search" => (&["glob", "grep"], &["tool:glob", "tool:grep"]),
            "@deepseek-ai/dsh-tool-jobs" => {
                (&["job_kill", "job_list", "job_output"], &["tool:jobs"])
            }
            "@deepseek-ai/dsh-tool-web" => {
                if row.config.get("fetch") == Some(&Value::Bool(true)) {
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
            "@deepseek-ai/dsh-tool-skill" => (&["skill"], &[]),
            "@deepseek-ai/dsh-tool-subagent" => {
                match row.config.get("toolName").and_then(Value::as_str) {
                    Some("subagent_fork") => (&["subagent_fork"], &["tool:subagent"]),
                    _ => (&["subagent"], &["tool:subagent"]),
                }
            }
            _ => (&[], &[]),
        };
        for tool in row_tools {
            if !tools.contains(tool) {
                tools.push(tool);
            }
        }
        for section in row_guidance {
            if !guidance.contains(section) {
                guidance.push(section);
            }
        }
    }
    (tools, guidance)
}

/// Model-facing tool schemas in request order (sorted by name).
pub(crate) fn tools(profile: &Profile) -> Vec<Value> {
    let (mut names, _) = contributions(profile);
    names.sort_unstable();
    names
        .into_iter()
        .filter_map(|name| {
            let entry = CATALOG["tools"].get(name)?;
            Some(json!({"name": name, "description": entry["description"], "parameters": entry["parameters"]}))
        })
        .collect()
}

/// Replace `{{name}}` prompt variables (`model`, `provider`).
fn interpolate(text: &str, provider: &str, model: &str) -> String {
    text.replace("{{model}}", model)
        .replace("{{provider}}", provider)
}

/// The system prompt sections in prompt order.
pub(crate) fn system_sections(profile: &Profile, provider: &str, model: &str) -> Vec<Section> {
    let mut sections = Vec::new();
    if let Some(row) = profile.plugin("@deepseek-ai/dsh-system-prompt") {
        if row.config.get("includeHarnessIdentity") != Some(&Value::Bool(false)) {
            sections.push(Section {
                name: "harness:identity".into(),
                order: -1000,
                text: "You are an AI agent powered by DeepSeek Harness.".into(),
            });
        }
        let prefix = row
            .config
            .get("personaPrefix")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !prefix.trim().is_empty() {
            sections.push(Section {
                name: "deployment:persona-prefix".into(),
                order: 0,
                text: interpolate(prefix.trim_end_matches('\n'), provider, model),
            });
        }
        let suffix = row
            .config
            .get("personaSuffix")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !suffix.trim().is_empty() {
            sections.push(Section {
                name: "deployment:persona-suffix".into(),
                order: 1_000_000,
                text: interpolate(suffix.trim_end_matches('\n'), provider, model),
            });
        }
    }
    let (_, guidance) = contributions(profile);
    for name in guidance {
        if let Some(entry) = CATALOG["guidance"].get(name) {
            sections.push(Section {
                name: name.into(),
                order: entry["order"].as_i64().unwrap_or(0),
                text: entry["text"].as_str().unwrap_or_default().into(),
            });
        }
    }
    sections.sort_by_key(|section| section.order);
    sections
}

/// One skill catalog entry.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Skill {
    pub name: String,
    pub description: String,
}

/// Parse `name` and `description` from SKILL.md YAML front matter.
fn front_matter(text: &str) -> Option<Skill> {
    let body = text.strip_prefix("---\n")?;
    let end = body.find("\n---")?;
    let value = crate::profile_yaml::document(&body[..end]).ok()?;
    Some(Skill {
        name: value.get("name")?.as_str()?.to_owned(),
        description: value.get("description")?.as_str()?.trim().to_owned(),
    })
}

fn scan_root(root: &str, skills: &mut Vec<Skill>) {
    if let Some(relative) = root.strip_prefix(PACKAGED_ROOT) {
        let prefix = format!("{}/", relative.trim_start_matches('/'));
        if let Some(files) = CATALOG["packagedFiles"].as_object() {
            for (path, text) in files {
                let Some(rest) = path.strip_prefix(&prefix) else {
                    continue;
                };
                if rest.split('/').count() == 2 && rest.ends_with("/SKILL.md") {
                    skills.extend(text.as_str().and_then(front_matter));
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
            skills.extend(front_matter(&text));
        }
    }
}

/// Skills available to the model, sorted by name; the first provider wins a name.
pub(crate) fn skills(profile: &Profile, cwd: &str) -> Vec<Skill> {
    let mut found = Vec::new();
    if !profile.has("@deepseek-ai/dsh-tool-skill") {
        return found;
    }
    for row in profile.plugins("@deepseek-ai/dsh-skill-filesystem") {
        let defaults = row.config.get("includeDefaultRoots") != Some(&Value::Bool(false));
        let mut roots: Vec<String> = Vec::new();
        if defaults {
            roots.push(format!("{cwd}/.dsh/skills"));
            roots.push(format!("{cwd}/.agents/skills"));
        }
        for dir in row
            .config
            .get("customSkillDirs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            roots.extend(dir.as_str().map(str::to_owned));
        }
        if defaults {
            roots.push(profile.home.join("skills").to_string_lossy().into_owned());
            let agents = profile.env.get("DSH_AGENTS_HOME").cloned().or_else(|| {
                std::env::home_dir().map(|home| home.join(".agents").to_string_lossy().into_owned())
            });
            if let Some(agents) = agents {
                roots.push(format!("{agents}/skills"));
            }
        }
        for root in roots {
            scan_root(&root, &mut found);
        }
    }
    if let Some(map) = CATALOG["pluginSkills"].as_object() {
        for (package, entries) in map {
            if profile.has(package) {
                for entry in entries.as_array().into_iter().flatten() {
                    found.push(Skill {
                        name: entry["name"].as_str().unwrap_or_default().into(),
                        description: entry["description"].as_str().unwrap_or_default().into(),
                    });
                }
            }
        }
    }
    let mut unique: Vec<Skill> = Vec::new();
    for skill in found {
        if !unique.iter().any(|known| known.name == skill.name) {
            unique.push(skill);
        }
    }
    unique.sort_by(|a, b| a.name.cmp(&b.name));
    unique
}

/// The first skill catalog message text, ported from `@deepseek-ai/dsh-tool-skill`.
pub(crate) fn skill_catalog_text(skills: &[Skill]) -> String {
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
