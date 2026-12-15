//! `mcp-client` (packages/mcp/mcp-client): connects one MCP server and
//! registers its tools under `mcp__<serverName>__<rawName>`. Each instance
//! connects one server; a managing plugin mounts instances through
//! [`McpClientHost`].
pub mod config;
pub mod connection;
pub mod diagnostic;
pub mod generation;
pub mod probe;
pub mod schema_check;
pub mod server_context;
pub mod status;
pub mod templates;
pub mod tool_loading;
pub mod tools;

use crate::plugin_host::context::Scope;
use crate::plugin_host::{Context, Fiber, FiberState, Inject, Plugin, ServiceBridge};
use crate::plugins::mcp::wire::error::ErrorValue;
use crate::plugins::mcp::wire::runtime;
use config::{resolve_reconnect_policy, Config};
use connection::start_connection;
use generation::CloseResult;
use serde_json::Value;
use status::{connection_status_in, register_status_cell, StatusCell};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

/// A JavaScript number as JSON (integral values without a fraction).
pub fn js_number(value: f64) -> Value {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        Value::from(value as i64)
    } else {
        serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
    }
}

/// Live `serverName` reservations per root and registration scope.
static ACTIVE_SERVER_NAMES: Mutex<Vec<(usize, Option<String>, HashSet<String>)>> = Mutex::new(Vec::new());

fn reserve(ctx: &Context, server: &str) -> Result<(), String> {
    let root = Arc::as_ptr(ctx.root()) as *const () as usize;
    // Known difference (ask 24): the scope key is the context's receiver
    // (an agent id) until the host exposes scope identity.
    let scope = ctx.receiver().map(str::to_owned);
    let mut names = ACTIVE_SERVER_NAMES.lock().unwrap();
    let index = match names.iter().position(|(r, s, _)| *r == root && *s == scope) {
        Some(index) => index,
        None => {
            names.push((root, scope.clone(), HashSet::new()));
            names.len() - 1
        }
    };
    if !names[index].2.insert(server.to_owned()) {
        return Err(format!(
            "mcp-client: serverName \"{server}\" is already in use by another mcp-client instance — pick a unique serverName in cordis.yml"
        ));
    }
    Ok(())
}

fn release(ctx: &Context, server: &str) {
    let root = Arc::as_ptr(ctx.root()) as *const () as usize;
    let scope = ctx.receiver().map(str::to_owned);
    let mut names = ACTIVE_SERVER_NAMES.lock().unwrap();
    if let Some(entry) = names.iter_mut().find(|(r, s, _)| *r == root && *s == scope) {
        entry.2.remove(server);
    }
    names.retain(|(_, _, set)| !set.is_empty());
}

/// Wait for the first connection attempt from the plugin's `apply`.
///
/// Fallback for ask 23 (`defer_activation`): the host's `apply` is
/// synchronous, so activation blocks on the readiness channel. The MCP I/O
/// runs on its own thread, so this never blocks the work it waits for.
/// When the host gains deferred activation, return the readiness future
/// instead of blocking here.
/// Wait for the first attempt. A host-thread caller (`apply`) passes its
/// status cell: host work the attempt hands over (tool registration) runs
/// here meanwhile, since the host thread cannot serve its mailbox while it
/// waits.
fn await_activation(readiness: &connection::Readiness, lane: Option<&status::StatusCell>) -> Option<ErrorValue> {
    use status::LaneMessage;
    let readiness = readiness.clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    if let Some(cell) = lane {
        cell.set_apply_lane(Some(sender.clone()));
    }
    runtime::spawn(async move {
        let _ = sender.send(LaneMessage::Settled(readiness.wait().await));
    });
    let settled = loop {
        match receiver.recv() {
            Ok(LaneMessage::Job(job)) => job(),
            Ok(LaneMessage::Settled(settled)) => break settled,
            Err(_) => break Some(ErrorValue::plain("MCP client disposed")),
        }
    };
    if let Some(cell) = lane {
        cell.set_apply_lane(None);
        while let Ok(message) = receiver.try_recv() {
            if let LaneMessage::Job(job) = message {
                job();
            }
        }
    }
    settled
}

/// The `mcp-client` plugin.
pub struct McpClientPlugin;

impl Plugin for McpClientPlugin {
    fn name(&self) -> &str {
        "mcp-client"
    }

    fn inject(&self) -> Inject {
        Inject::required(&["tools"])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = config::resolve(&config, &[])?;
        apply_config(ctx, config, None)
    }
}

/// Where a hosted instance's `apply` leaves its first attempt.
type ReadinessSlot = Arc<Mutex<Option<connection::Readiness>>>;

/// An instance [`McpClientHost::mount`] starts: its `apply` returns without
/// waiting, and `mount` waits for the first attempt after the host's
/// activation pass, so a manager's startup never holds that pass (and every
/// fiber mounted meanwhile) for the length of a connection attempt.
struct HostedClientPlugin {
    readiness: ReadinessSlot,
}

impl Plugin for HostedClientPlugin {
    fn name(&self) -> &str {
        "mcp-client"
    }

    fn inject(&self) -> Inject {
        Inject::required(&["tools"])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = config::resolve(&config, &[])?;
        apply_config(ctx, config, Some(&self.readiness))
    }
}

/// `apply(ctx, config)` for a resolved configuration. A hosted instance
/// hands its first attempt to `hosted` instead of waiting for it.
pub fn apply_config(ctx: &Context, config: Config, hosted: Option<&ReadinessSlot>) -> Result<(), String> {
    if config.oauth_with_authorization_header() {
        return Err("MCP OAuth and an Authorization header cannot be configured together".into());
    }
    if config.has_oauth() {
        // Known difference: the passive OAuth client (oauth.ts,
        // oauth-credentials.ts) is not ported; such servers are refused.
        return Err(format!(
            "mcp-client({}): MCP OAuth is not supported by this runtime",
            config.server_name
        ));
    }
    let label = format!("mcp-client({})", config.server_name);
    let policy = resolve_reconnect_policy(config.reconnect.as_ref(), &format!("{label}: reconnect"))?;
    reserve(ctx, &config.server_name)?;
    let warn_ctx = ctx.clone();
    let warn_label = label.clone();
    let status = register_status_cell(
        ctx.fiber(),
        Arc::new(move |message: &str| warn_ctx.warn(format!("{warn_label}: {message}"))),
    );
    status.set_route(crate::plugins::mcp::manager::HostRoute::of(ctx));
    let lane = status.clone();
    {
        let ctx_release = ctx.clone();
        let server = config.server_name.clone();
        let cell = status.clone();
        if let Err(error) = ctx.effect(move || {
            cell.detach();
            release(&ctx_release, &server);
        }) {
            release(ctx, &config.server_name);
            return Err(error);
        }
    }
    let closure = status.closure();
    if !closure.clean() {
        return Err(format!(
            "{label}: previous connection cleanup is incomplete; restart the Host"
        ));
    }
    let supervisor = start_connection(ctx, &config, policy, status).map_err(|error| error.display())?;
    {
        let supervisor = supervisor.clone();
        ctx.effect_async(move || {
            Box::pin(async move {
                let _ = runtime::spawn(supervisor.dispose()).await;
            })
        })?;
    }
    server_context::register_server_context(ctx, &config.server_name, supervisor.clone())?;
    if let Some(slot) = hosted {
        // Hosted instances never fail on startup (the host's clientConfig
        // sets failOnStartupError: false); `mount` waits for the attempt.
        *slot.lock().unwrap() = Some(supervisor.readiness.clone());
        return Ok(());
    }
    let error = await_activation(&supervisor.readiness, Some(&lane));
    if error.is_some() && config.fail_on_startup_error {
        return Err(format!("{label}: initial connection or tool synchronization failed"));
    }
    Ok(())
}

/// One server instance the host mounted below its own fiber.
pub struct ServerInstance {
    pub fiber: Arc<Fiber>,
    pub server_name: String,
}

impl ServerInstance {
    /// The instance's status handle once activation finished.
    pub fn status(&self) -> Option<Arc<StatusCell>> {
        connection_status_in(&self.fiber)
    }
}

/// `McpClientHost` (`ctx.mcpClientHost`).
pub struct McpClientHost {
    owner: Context,
    /// The host thread, for the manager worker's fiber work.
    route: crate::plugins::mcp::manager::HostRoute,
}

struct Opaque;
impl ServiceBridge for Opaque {}

impl McpClientHost {
    /// Provide `mcpClientHost` for the managing plugin's lifetime.
    pub fn provide(ctx: &Context) -> Result<Arc<McpClientHost>, String> {
        let host = Arc::new(McpClientHost {
            owner: ctx.clone(),
            route: crate::plugins::mcp::manager::HostRoute::of(ctx),
        });
        ctx.provide("mcpClientHost", host.clone(), Some(Arc::new(Opaque)))?;
        Ok(host)
    }

    /// `validate(input, path)`.
    pub fn validate(&self, input: &Value, path: &[String]) -> Result<Config, String> {
        let location = path.join(".");
        let name = input.get("serverName").and_then(Value::as_str).unwrap_or_default();
        if !config::server_name_ok(name) {
            return Err(format!("{location}: server name must match {}", config::SERVER_NAME_PATTERN));
        }
        let resolved = config::resolve(input, path)?;
        if resolved.oauth_with_authorization_header() {
            return Err(format!("{location}: OAuth and an Authorization header cannot be configured together"));
        }
        if resolved.expand_templates {
            for (value, field) in templates::templated_fields(&resolved) {
                templates::assert_template_syntax(&value, &format!("{location}.{field}"))?;
            }
        }
        resolve_reconnect_policy(resolved.reconnect.as_ref(), &format!("{location}.reconnect"))?;
        Ok(resolved)
    }

    /// `mount(config)`: one instance below the host's fiber, returned once
    /// its first connection attempt settled. Call it off the MCP thread.
    pub fn mount(&self, config: &Config) -> Result<ServerInstance, String> {
        let readiness: ReadinessSlot = Arc::default();
        let plugin = Arc::new(HostedClientPlugin { readiness: readiness.clone() });
        // The fiber is created and read on the host thread (thread policy);
        // only the wait for the first attempt stays on the caller.
        let owner = self.owner.clone();
        let json = config.json.clone();
        let fiber = self.route.run(move || owner.plugin(plugin, json, Scope::default()))??;
        // An activation pass may still hold this fiber: wait (bounded by the
        // startup budget) until it activated or failed.
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(config.startup_timeout_ms.unwrap_or(30_000.0) as u64);
        loop {
            let probe = fiber.clone();
            let state = self.route.run(move || probe.state())?;
            if !matches!(state, FiberState::Pending | FiberState::Loading) || std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let attempt = readiness.lock().unwrap().take();
        if let Some(attempt) = attempt {
            await_activation(&attempt, None);
        }
        Ok(ServerInstance {
            fiber,
            server_name: config.server_name.clone(),
        })
    }

    /// `instance.dispose()`: stop the instance and return its last cleanup result.
    pub async fn dispose(&self, instance: &ServerInstance) -> Option<CloseResult> {
        // Settle only this instance's subtree: a root-wide settle would join
        // the very disposer (a manager row's) that is waiting for this call.
        instance.fiber.stop_and_settle(&self.owner).await;
        connection_status_in(&instance.fiber).map(|cell| cell.closure())
    }

    /// `probe(config, options)`.
    pub async fn probe(&self, config: &Config, options: probe::ProbeOptions) -> Result<Value, ErrorValue> {
        let ctx = self.owner.clone();
        let config = config.clone();
        runtime::run(async move { probe::probe_server(&ctx, &config, options).await }).await
    }
}
