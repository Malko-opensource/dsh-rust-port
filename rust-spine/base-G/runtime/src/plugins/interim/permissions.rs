//! `dsh-sandbox-policy`, `dsh-user-approval` and `dsh-permission-presets`:
//! per-agent standing modes, their opening Session events, and their
//! runtime-context contributions.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentCreated, SessionStartSource};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptContext, SystemPrompt, Text,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, ServiceBridge};
use crate::plugins::core::context_order;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A standing mode per agent, defaulting to the configured one.
pub struct Policy {
    default: String,
    modes: Mutex<HashMap<String, String>>,
}

impl Policy {
    pub fn mode(&self, agent: &str) -> String {
        self.modes
            .lock()
            .unwrap()
            .get(agent)
            .cloned()
            .unwrap_or_else(|| self.default.clone())
    }
    pub fn set(&self, agent: &str, mode: &str) {
        self.modes
            .lock()
            .unwrap()
            .insert(agent.to_owned(), mode.to_owned());
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn quoted(path: &str) -> String {
    Value::String(path.to_owned()).to_string()
}

fn sandbox_text(mode: &str, cwd: &str, roots: &[Value]) -> String {
    match mode {
        "read-only" => "Current DSH file policy: read-only. Any available operation enforced by the DSH file sandbox cannot modify files in the standing mode. Do not refuse a required modification from this policy alone: try an available tool normally and follow any denial and escalation guidance it returns.".to_owned(),
        "danger-full-access" => "Current DSH file policy: danger-full-access. The DSH file sandbox does not restrict file modifications by available operations.".to_owned(),
        _ => {
            let extra = if roots.is_empty() {
                String::new()
            } else {
                format!(
                    " Additional writable directories: {}. On Windows, these additional grants apply to file tools only, not sandboxed processes.",
                    Value::Array(roots.to_vec())
                )
            };
            format!(
                "Current DSH file policy: workspace-write. Any available operation enforced by the DSH file sandbox may modify files under the session workspace: {}.{extra} Some platform temporary areas may also be writable.",
                quoted(cwd)
            )
        }
    }
}

fn approval_text(policy: &str) -> &'static str {
    if policy == "never" {
        "Approval prompts are disabled in this session: actions that require approval are rejected automatically \u{2014} do not request sandbox escalation (do not set `sandbox_permissions`)."
    } else {
        "Approval prompts are enabled in this session: operations that require approval may ask through the configured answerers; without an available answerer, the request fails closed."
    }
}

fn agent_of(context: &AssembleContext) -> Option<&AgentRef> {
    context.agent.as_ref()
}

struct Standing {
    name: &'static str,
    service: &'static str,
    field: &'static str,
    fallback: &'static str,
    event: &'static str,
    context: &'static str,
    order: &'static str,
}

const SANDBOX: Standing = Standing {
    name: "@deepseek-ai/dsh-sandbox-policy",
    service: "sandboxPolicy",
    field: "mode",
    fallback: "workspace-write",
    event: "sandbox/mode",
    context: "sandbox:policy",
    order: "SANDBOX_POLICY",
};

const APPROVAL: Standing = Standing {
    name: "@deepseek-ai/dsh-user-approval",
    service: "approvalPolicy",
    field: "policy",
    fallback: "ask",
    event: "approval/policy",
    context: "approval:policy",
    order: "APPROVAL_POLICY",
};

struct StandingPlugin(&'static Standing);

impl Plugin for StandingPlugin {
    fn name(&self) -> &str {
        self.0.name
    }
    fn inject(&self) -> Inject {
        Inject::required(&["systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let spec = self.0;
        let policy = Arc::new(Policy {
            default: config
                .get(spec.field)
                .and_then(Value::as_str)
                .unwrap_or(spec.fallback)
                .to_owned(),
            modes: Mutex::default(),
        });
        ctx.provide(spec.service, policy.clone(), Some(Arc::new(Opaque)))?;
        let roots: Vec<Value> = config
            .get("additionalWritableRoots")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let reader = policy.clone();
        let is_sandbox = std::ptr::eq(spec, &SANDBOX);
        prompt.context(
            ctx,
            PromptContext {
                name: spec.context.into(),
                order: context_order(spec.order)?,
                text: Text::Provided(Arc::new(move |context: &AssembleContext| {
                    let Some(agent) = agent_of(context) else {
                        return String::new();
                    };
                    let mode = reader.mode(&agent.id());
                    if is_sandbox {
                        sandbox_text(&mode, &agent.cwd(), &roots)
                    } else {
                        approval_text(&mode).to_owned()
                    }
                })),
                interpolate: false,
            },
        )?;
        let event = spec.event;
        let event_type = spec.event;
        let field = spec.field;
        ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
            let policy = policy.clone();
            Box::pin(async move {
                // A restored Session already records its standing modes:
                // adopt its latest one (the session projection's view) so
                // rendering matches the log after a restart.
                if agent.start_source() == SessionStartSource::Resume {
                    let recorded = agent
                        .snapshot_events(0, None)
                        .iter()
                        .rev()
                        .find(|event| event["type"] == event_type)
                        .and_then(|event| event["data"][field].as_str().map(str::to_owned));
                    if let Some(mode) = recorded {
                        policy.set(&agent.id(), &mode);
                    }
                    return Ok(());
                }
                let mode = policy.mode(&agent.id());
                agent
                    .append(event, json!({ field: mode }), None, false)
                    .map(drop)
            })
        }))?;
        Ok(())
    }
}

/// `dsh-permission-presets`: records the preset matching the standing modes first.
struct Presets;

impl Plugin for Presets {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-permission-presets"
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let presets = config
            .get("presets")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let lookup = ctx.clone();
        ctx.on_prepend::<AgentCreated>(Arc::new(move |agent: AgentRef| {
            let presets = presets.clone();
            let lookup = lookup.clone();
            Box::pin(async move {
                if agent.start_source() == SessionStartSource::Resume {
                    return Ok(());
                }
                let id = agent.id();
                let sandbox = lookup
                    .get::<Policy>("sandboxPolicy")
                    .map(|policy| policy.mode(&id));
                let approval = lookup
                    .get::<Policy>("approvalPolicy")
                    .map(|policy| policy.mode(&id));
                let matched = presets.iter().find(|(_, preset)| {
                    sandbox
                        .as_deref()
                        .is_some_and(|mode| preset["sandbox"] == mode)
                        && approval
                            .as_deref()
                            .is_some_and(|mode| preset["approval"] == mode)
                });
                if let Some((name, _)) = matched {
                    agent.append("permission/preset", json!({"preset": name}), None, false)?;
                }
                Ok(())
            })
        }))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-sandbox-policy" => Some(Arc::new(StandingPlugin(&SANDBOX))),
        "@deepseek-ai/dsh-user-approval" => Some(Arc::new(StandingPlugin(&APPROVAL))),
        "@deepseek-ai/dsh-permission-presets" => Some(Arc::new(Presets)),
        _ => None,
    }
}
