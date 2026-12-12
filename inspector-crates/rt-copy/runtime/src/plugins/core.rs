//! Registry-providing packages: `dsh-tools`, `dsh-commands`,
//! `dsh-system-prompt`, `dsh-llm`, `dsh-skill` and
//! `dsh-deepseek-llm-api-extensions`.
use super::FnPlugin;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::{
    commands::Commands,
    llm::Llm,
    skills::Skills,
    system_prompt::{PromptSection, SystemPrompt, Text},
    tools::Tools,
};
use crate::plugin_host::{Context, Effect, ServiceBridge};
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// `SECTION_ORDERS[key]` or `CONTEXT_ORDERS[key]` of packages/core/system-prompt.
fn order(literal: crate::data_values::Value, key: &str) -> Result<f64, String> {
    use crate::data_values::Value as Literal;
    let Literal::Object(orders) = literal else {
        return Err("prompt orders are not an object".into());
    };
    let units: Vec<u16> = key.encode_utf16().collect();
    let found = match orders.borrow().get(&units) {
        Some(Literal::Number(order)) => Ok(*order),
        _ => Err(format!("missing prompt order {key}")),
    };
    found
}

pub(crate) fn section_order(key: &str) -> Result<f64, String> {
    order(
        crate::literal_initializers::port_index_e2798c556958::init_SECTION_ORDERS(),
        key,
    )
}

pub(crate) fn context_order(key: &str) -> Result<f64, String> {
    order(
        crate::literal_initializers::port_index_e2798c556958::init_CONTEXT_ORDERS(),
        key,
    )
}

/// A provided registry has no expression view or JavaScript methods.
struct Opaque;
impl ServiceBridge for Opaque {}

fn provide<T: Send + Sync + 'static>(
    ctx: &Context,
    name: &str,
    value: Arc<T>,
) -> Result<Effect, String> {
    ctx.provide(name, value, Some(Arc::new(Opaque)))
}

fn tools(ctx: &Context, _config: Value) -> Result<(), String> {
    provide(ctx, "tools", Tools::new()).map(drop)
}

fn commands(ctx: &Context, _config: Value) -> Result<(), String> {
    let commands = Commands::new();
    ctx.provide(
        "commands",
        commands.clone(),
        Some(Arc::new(CommandsBridge(commands))),
    )
    .map(drop)
}

/// `commands.execute(agent, line, attachments, signal)` and `commands.list(agent)` for JavaScript plugins.
struct CommandsBridge(Arc<Commands>);

impl ServiceBridge for CommandsBridge {
    fn call(
        &self,
        caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> crate::plugin_host::BoxFuture<'static, Result<Value, String>> {
        let commands = self.0.clone();
        Box::pin(async move {
            let agent = super::agent_loop::agent_arg(&caller, args.first())?;
            match method.as_str() {
                "list" => Ok(Value::Array(commands.list())),
                "execute" => {
                    let line = args
                        .get(1)
                        .and_then(Value::as_str)
                        .ok_or("commands.execute needs a line")?;
                    let attachments = args
                        .get(2)
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let execution = commands
                        .execute(
                            &agent,
                            line,
                            attachments,
                            crate::plugin_host::registries::never(),
                        )
                        .await?;
                    Ok(execution.map_or(Value::Null, |execution| execution.to_json()))
                }
                other => Err(format!(
                    "commands.{other}() is not available to JavaScript plugins"
                )),
            }
        })
    }
}

fn system_prompt(ctx: &Context, config: Value) -> Result<(), String> {
    let prompt = SystemPrompt::new();
    provide(ctx, "systemPrompt", prompt.clone())?;
    // The service registers its own deployment sections (packages/core/system-prompt `apply`).
    if config.get("includeHarnessIdentity") != Some(&Value::Bool(false)) {
        prompt.section(
            ctx,
            PromptSection {
                name: "harness:identity".into(),
                order: section_order("HARNESS_IDENTITY")?,
                text: Text::Static("You are an AI agent powered by DeepSeek Harness.".into()),
                interpolate: true,
            },
        )?;
    }
    for (key, name, field) in [
        (
            "DEPLOYMENT_PERSONA_PREFIX",
            "deployment:persona-prefix",
            "personaPrefix",
        ),
        (
            "DEPLOYMENT_PERSONA_SUFFIX",
            "deployment:persona-suffix",
            "personaSuffix",
        ),
    ] {
        let text = config
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        prompt.section(
            ctx,
            PromptSection {
                name: name.into(),
                order: section_order(key)?,
                text: Text::Static(text),
                interpolate: true,
            },
        )?;
    }
    prompt.variable(
        ctx,
        "provider",
        Arc::new(|context| Some(context.provider.clone())),
    )?;
    prompt.variable(
        ctx,
        "model",
        Arc::new(|context| Some(context.model.clone())),
    )?;
    Ok(())
}

fn llm(ctx: &Context, _config: Value) -> Result<(), String> {
    provide(ctx, "llm", Llm::new()).map(drop)
}

fn skill(ctx: &Context, _config: Value) -> Result<(), String> {
    provide(ctx, "skills", Skills::new()).map(drop)
}

/// The accept side of `deepseekLlmApiExtensions`: listeners run when a
/// DeepSeek provider call reaches its post-2xx commit point.
#[derive(Default)]
pub struct DeepseekApiExtensions {
    hooks: Mutex<Vec<(u64, AcceptHook)>>,
    next: Mutex<u64>,
}

pub type AcceptHook = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

impl DeepseekApiExtensions {
    pub fn on_accept(self: &Arc<Self>, ctx: &Context, hook: AcceptHook) -> Result<Effect, String> {
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        self.hooks.lock().unwrap().push((id, hook));
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.hooks.lock().unwrap().retain(|(entry, _)| *entry != id);
            }
        })
    }

    /// Run every accept hook for the call made by `session_id`.
    pub fn accept(&self, session_id: &str) -> Result<(), String> {
        let hooks: Vec<AcceptHook> = self
            .hooks
            .lock()
            .unwrap()
            .iter()
            .map(|(_, hook)| hook.clone())
            .collect();
        for hook in hooks {
            hook(session_id)?;
        }
        Ok(())
    }
}

fn deepseek_extensions(ctx: &Context, _config: Value) -> Result<(), String> {
    provide(
        ctx,
        "deepseekLlmApiExtensions",
        Arc::new(DeepseekApiExtensions::default()),
    )
    .map(drop)
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let (name, apply): (&'static str, fn(&Context, Value) -> Result<(), String>) = match name {
        "@deepseek-ai/dsh-tools" => ("@deepseek-ai/dsh-tools", tools),
        "@deepseek-ai/dsh-commands" => ("@deepseek-ai/dsh-commands", commands),
        "@deepseek-ai/dsh-system-prompt" => ("@deepseek-ai/dsh-system-prompt", system_prompt),
        "@deepseek-ai/dsh-llm" => ("@deepseek-ai/dsh-llm", llm),
        "@deepseek-ai/dsh-skill" => ("@deepseek-ai/dsh-skill", skill),
        "@deepseek-ai/dsh-deepseek-llm-api-extensions" => (
            "@deepseek-ai/dsh-deepseek-llm-api-extensions",
            deepseek_extensions,
        ),
        _ => return None,
    };
    Some(Arc::new(FnPlugin {
        name,
        inject: &[],
        apply,
    }))
}
