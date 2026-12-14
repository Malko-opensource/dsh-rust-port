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

/// `@deepseek-ai/dsh-session-projection` (ask 47): the `sessionProjections`
/// registry of pure Session folds.
fn session_projection(ctx: &Context, _config: Value) -> Result<(), String> {
    let projections = crate::plugin_host::registries::projections::SessionProjections::new();
    provide(ctx, "sessionProjections", projections.clone())?;
    // The eager drive (`ctx.on('session/event', drive)`), registered with the
    // service so it runs before the listeners of later plugins. A failure
    // thrown by a unit or its view is reported, not propagated: the emit has
    // no error channel.
    let drive = Arc::downgrade(&projections);
    let report = ctx.clone();
    ctx.on::<crate::plugin_host::registries::agents::SessionEvent>(Arc::new(
        move |agent: &crate::plugin_host::registries::AgentRef, event: &Value| {
            let Some(projections) = drive.upgrade() else { return };
            if let Err(error) = projections.drive(agent, event) {
                report.warn(format!("session projection drive failed at seq {}: {error}", event["seq"]));
            }
        },
    ))?;
    Ok(())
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
    /// The registry's own context (for warnings), once provided.
    ctx: Mutex<Option<Context>>,
    fields: Mutex<Vec<(String, FieldProvider)>>,
    headers: Mutex<Vec<(String, HeaderProvider)>>,
    warned_fields: Mutex<std::collections::HashSet<String>>,
    warned_headers: Mutex<std::collections::HashSet<String>>,
}

/// Request identity visible to header and field providers
/// (`DeepSeekLlmApiHeaderRequest`).
#[derive(Clone, Default)]
pub struct ExtensionHeaderRequest {
    pub session_id: Option<String>,
    pub purpose: Option<String>,
}

/// Exact serialized request facts visible to field providers
/// (`DeepSeekLlmApiExtensionRequest`).
pub struct ExtensionRequest {
    pub session_id: Option<String>,
    pub purpose: Option<String>,
    /// The base request body before extension fields are merged.
    pub body: serde_json::Map<String, Value>,
    pub signal: crate::plugin_host::registries::Signal,
}

/// A post-2xx commit of one prepared field.
pub type FieldAccept =
    Box<dyn FnOnce() -> crate::plugin_host::BoxFuture<'static, Result<(), String>> + Send>;

/// One prepared field value and its optional commit.
pub struct PreparedField {
    pub value: Value,
    pub accept: Option<FieldAccept>,
}

/// The sole provider of one top-level request field (`register`).
pub type FieldProvider = Arc<
    dyn Fn(
            Arc<ExtensionRequest>,
        ) -> crate::plugin_host::BoxFuture<'static, Result<Option<PreparedField>, String>>
        + Send
        + Sync,
>;

/// The sole provider of one request header (`registerHeader`).
pub type HeaderProvider =
    Arc<dyn Fn(&ExtensionHeaderRequest) -> Result<Option<String>, String> + Send + Sync>;

/// Every field prepared for one request plus their joint acceptance.
pub struct PreparedExtensions {
    pub fields: serde_json::Map<String, Value>,
    callbacks: Mutex<Vec<FieldAccept>>,
    /// The one settlement every `accept()` caller awaits; it runs in its own
    /// task, so a caller that stops waiting cannot lose callbacks.
    acceptance: Mutex<Option<tokio::sync::watch::Receiver<Option<Result<(), String>>>>>,
}

impl PreparedExtensions {
    /// Commit every captured provider after HTTP 2xx; repeated calls join
    /// the same settlement. Every callback settles before failures report.
    pub async fn accept(&self) -> Result<(), String> {
        let mut settled = {
            let mut acceptance = self.acceptance.lock().unwrap();
            match &*acceptance {
                Some(settled) => settled.clone(),
                None => {
                    let callbacks = std::mem::take(&mut *self.callbacks.lock().unwrap());
                    let (done, settled) = tokio::sync::watch::channel(None);
                    *acceptance = Some(settled.clone());
                    tokio::spawn(async move {
                        // Callbacks start together, like upstream's allSettled.
                        let mut running = tokio::task::JoinSet::new();
                        for (index, callback) in callbacks.into_iter().enumerate() {
                            running.spawn(async move { (index, callback().await) });
                        }
                        let mut outcomes = Vec::new();
                        while let Some(joined) = running.join_next().await {
                            outcomes.push(joined.unwrap_or_else(|error| {
                                (
                                    usize::MAX,
                                    Err(format!("acceptance callback failed: {error}")),
                                )
                            }));
                        }
                        outcomes.sort_by_key(|(index, _)| *index);
                        let mut failures: Vec<String> = outcomes
                            .into_iter()
                            .filter_map(|(_, outcome)| outcome.err())
                            .collect();
                        let result = match failures.len() {
                            0 => Ok(()),
                            1 => Err(failures.remove(0)),
                            _ => Err(format!(
                                "DeepSeek LLM API extension acceptance failed: {}",
                                failures.join("; ")
                            )),
                        };
                        done.send_replace(Some(result));
                    });
                    settled
                }
            }
        };
        let result = settled
            .wait_for(Option::is_some)
            .await
            .map_err(|_| "DeepSeek LLM API extension acceptance was abandoned".to_owned())?;
        result.clone().unwrap_or(Ok(()))
    }
}

/// Lowercase `x-deepseek-harness-` name of hyphen-separated ASCII letters and digits.
fn valid_header_name(name: &str) -> bool {
    name.strip_prefix("x-deepseek-harness-")
        .is_some_and(|rest| {
            !rest.is_empty()
                && rest.split('-').all(|part| {
                    !part.is_empty()
                        && part
                            .bytes()
                            .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase())
                })
        })
}

/// Non-empty printable ASCII; spaces and tabs only between visible characters.
fn valid_header_value(value: &str) -> bool {
    let bytes = value.as_bytes();
    let visible = |byte: &u8| (0x21..=0x7e).contains(byte);
    match (bytes.first(), bytes.last()) {
        (Some(first), Some(last)) => {
            visible(first)
                && visible(last)
                && bytes
                    .iter()
                    .all(|byte| *byte == b'\t' || (0x20..=0x7e).contains(byte))
        }
        _ => false,
    }
}

const ADAPTER_HEADERS: [&str; 3] = [
    "x-deepseek-harness-user-id",
    "x-deepseek-harness-session-id",
    "x-deepseek-harness-compact",
];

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

    fn warn(&self, message: String) {
        match &*self.ctx.lock().unwrap() {
            Some(ctx) => ctx.warn(message),
            None => eprintln!("dsh: {message}"),
        }
    }

    /// Register the sole provider of one top-level request field, scoped to
    /// `ctx` (`deepseekLlmApiExtensions.register`).
    pub fn register(
        self: &Arc<Self>,
        ctx: &Context,
        field: &str,
        provider: FieldProvider,
    ) -> Result<Effect, String> {
        if field.is_empty() || field.trim() != field {
            return Err(
                "deepseek-llm-api-extensions: field must be a non-blank trimmed string".into(),
            );
        }
        {
            let mut fields = self.fields.lock().unwrap();
            if fields.iter().any(|(name, _)| name == field) {
                return Err(format!(
                    "deepseek-llm-api-extensions: field {} is already registered",
                    Value::from(field)
                ));
            }
            fields.push((field.to_owned(), provider));
        }
        let this = Arc::downgrade(self);
        let field = field.to_owned();
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.fields
                    .lock()
                    .unwrap()
                    .retain(|(name, _)| *name != field);
            }
        })
    }

    /// Prepare every registered field from one base request. A failing
    /// provider is omitted (warned once per field); only cancellation fails.
    pub async fn prepare(&self, request: ExtensionRequest) -> Result<PreparedExtensions, String> {
        if *request.signal.borrow() {
            return Err("DeepSeek request extension preparation was canceled".into());
        }
        let mut signal = request.signal.clone();
        let request = Arc::new(request);
        let providers: Vec<(String, FieldProvider)> = self.fields.lock().unwrap().clone();
        // Providers start together and keep registration order.
        let work = async {
            let mut running = tokio::task::JoinSet::new();
            let fields: Vec<String> = providers.iter().map(|(field, _)| field.clone()).collect();
            for (index, (_, provider)) in providers.into_iter().enumerate() {
                let request = request.clone();
                running.spawn(async move { (index, provider(request).await) });
            }
            let mut outcomes: Vec<(usize, Result<Option<PreparedField>, String>)> = Vec::new();
            while let Some(joined) = running.join_next().await {
                if let Ok(outcome) = joined {
                    outcomes.push(outcome);
                }
            }
            outcomes.sort_by_key(|(index, _)| *index);
            outcomes
                .into_iter()
                .map(|(index, outcome)| (fields[index].clone(), outcome))
                .collect::<Vec<_>>()
        };
        let outcomes = tokio::select! {
            biased;
            _ = crate::plugin_host::registries::aborted(&mut signal) => None,
            outcomes = work => Some(outcomes),
        };
        let Some(outcomes) = outcomes else {
            return Err("DeepSeek request extension preparation was canceled".into());
        };
        if *request.signal.borrow() {
            return Err("DeepSeek request extension preparation was canceled".into());
        }
        let mut fields = serde_json::Map::new();
        let mut callbacks = Vec::new();
        for (field, outcome) in outcomes {
            match outcome {
                Ok(Some(prepared)) => {
                    fields.insert(field, prepared.value);
                    callbacks.extend(prepared.accept);
                }
                Ok(None) => {}
                Err(error) => {
                    if self.warned_fields.lock().unwrap().insert(field.clone()) {
                        self.warn(format!(
                            "deepseek-llm-api-extensions: omitting field {} from this request because its preparation failed: {error}",
                            Value::from(field)
                        ));
                    }
                }
            }
        }
        Ok(PreparedExtensions {
            fields,
            callbacks: Mutex::new(callbacks),
            acceptance: Mutex::default(),
        })
    }

    /// Register the sole provider of one request header, scoped to `ctx`
    /// (`deepseekLlmApiExtensions.registerHeader`).
    pub fn register_header(
        self: &Arc<Self>,
        ctx: &Context,
        name: &str,
        provider: HeaderProvider,
    ) -> Result<Effect, String> {
        if !valid_header_name(name) {
            return Err(format!(
                "deepseek-llm-api-extensions: header {} must be a lowercase x-deepseek-harness- name of hyphen-separated ASCII letters and digits",
                Value::from(name)
            ));
        }
        if ADAPTER_HEADERS.contains(&name) {
            return Err(format!(
                "deepseek-llm-api-extensions: header {} is reserved by the adapter",
                Value::from(name)
            ));
        }
        {
            let mut headers = self.headers.lock().unwrap();
            if headers.iter().any(|(own, _)| own == name) {
                return Err(format!(
                    "deepseek-llm-api-extensions: header {} is already registered",
                    Value::from(name)
                ));
            }
            headers.push((name.to_owned(), provider));
        }
        let this = Arc::downgrade(self);
        let name = name.to_owned();
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.headers.lock().unwrap().retain(|(own, _)| *own != name);
            }
        })
    }

    /// Every registered header for one request, in registration order. A
    /// failing provider or a value HTTP cannot carry verbatim is omitted
    /// (warned once per header).
    pub fn headers(&self, request: &ExtensionHeaderRequest) -> Vec<(String, String)> {
        let providers: Vec<(String, HeaderProvider)> = self.headers.lock().unwrap().clone();
        let mut headers = Vec::new();
        for (name, provider) in providers {
            let reason = match provider(request) {
                Ok(None) => continue,
                Ok(Some(value)) if valid_header_value(&value) => {
                    headers.push((name, value));
                    continue;
                }
                Ok(Some(_)) => {
                    "its value cannot be sent verbatim as an HTTP field value".to_owned()
                }
                Err(error) => format!("its provider failed: {error}"),
            };
            if self.warned_headers.lock().unwrap().insert(name.clone()) {
                self.warn(format!(
                    "deepseek-llm-api-extensions: omitting header {} from this request because {reason}",
                    Value::from(name)
                ));
            }
        }
        headers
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
    let registry = Arc::new(DeepseekApiExtensions::default());
    *registry.ctx.lock().unwrap() = Some(ctx.clone());
    provide(ctx, "deepseekLlmApiExtensions", registry).map(drop)
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let (name, apply): (&'static str, fn(&Context, Value) -> Result<(), String>) = match name {
        "@deepseek-ai/dsh-tools" => ("@deepseek-ai/dsh-tools", tools),
        "@deepseek-ai/dsh-commands" => ("@deepseek-ai/dsh-commands", commands),
        "@deepseek-ai/dsh-session-projection" => {
            ("@deepseek-ai/dsh-session-projection", session_projection)
        }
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
