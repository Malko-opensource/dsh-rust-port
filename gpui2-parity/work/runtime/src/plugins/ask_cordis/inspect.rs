//! The `cordisInspect` registry (packages/extensions/cordis-host-runner/src/
//! inspect-registry.ts, `CordisInspectRegistryService`) and the part of
//! `@deepseek-ai/dsh-cordis-host-runner` that provides it with the
//! first-party Host providers (`inspect-providers.ts`).
//!
//! Differences from the original runner:
//! - Only the inspection registry is ported. `dynamicCordisRunner` (dynamic
//!   Plugin definition, the VM, Host/Client halves) is not provided.
//! - `syncInspectManifest` and `resolveInspectQuery` are Remote methods in
//!   the original; with no Typert gateway they are the Rust methods
//!   [`CordisInspectRegistry::sync_client_manifest`] and
//!   [`CordisInspectRegistry::resolve_client_query`]. The gateway's
//!   `hasLiveClient` check is skipped, as the original skips it without a
//!   gateway.
//! - The Config provider cannot project live plugin Config schemas
//!   (`createConfigProjector` is not ported): its query fails loudly.
use super::catalog::{query_event_api, query_service_api, HOST_EVENTS};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Event, ServiceBridge};
use crate::plugins::fs::schema::{js_trim, validate};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

pub const RUNNER_PACKAGE: &str = "@deepseek-ai/dsh-cordis-host-runner";
pub const SERVICE: &str = "cordisInspect";
const RUNNER_CONFIG: (&str, &str) = ("packages/extensions/cordis-host-runner/src/index.ts", "DynamicCordisRunnerService.Config");

/// A failed inspect query: a coded `HarnessError` (`code` set: an
/// `InspectError`, `ToolArgsError` or `ToolContextUnavailableError`), the
/// caller's cancellation, or a plain error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectFailure {
    pub name: String,
    pub code: Option<String>,
    pub message: String,
}

impl InspectFailure {
    /// `new InspectError(message, code)`.
    pub fn inspect(message: impl Into<String>, code: &str) -> Self {
        Self::coded("InspectError", message, code)
    }
    pub fn coded(name: &str, message: impl Into<String>, code: &str) -> Self {
        Self { name: name.into(), code: Some(code.into()), message: message.into() }
    }
    /// A plain `Error`.
    pub fn plain(message: impl Into<String>) -> Self {
        Self { name: "Error".into(), code: None, message: message.into() }
    }
    /// The tool-call cancellation (`signal.throwIfAborted()`).
    pub fn aborted() -> Self {
        Self { name: "AbortError".into(), code: None, message: "This operation was aborted".into() }
    }
    fn is_cancellation(&self) -> bool {
        self.code.is_none() && self.name == "AbortError"
    }
}

/// Context supplied to a Host inspect query.
#[derive(Clone)]
pub struct QueryContext {
    pub agent: AgentRef,
    pub signal: Signal,
}

/// A Host provider: its manifest (`{ id, description, methods: [{ name,
/// description, inputSchema, outputSchema }] }`) and its query handler.
pub trait HostInspectProvider: Send + Sync {
    fn manifest(&self) -> Value;
    fn query(&self, method: &str, input: Option<Value>, cx: QueryContext) -> BoxFuture<'static, Result<Value, InspectFailure>>;
}

/// A Client query sent to the pages (`CordisInspectQueryRequest`).
pub struct CordisInspectQuery;
impl Event for CordisInspectQuery {
    const NAME: &'static str = "cordis/inspect-query";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// A pending Client query settled (`{ requestId }`).
pub struct CordisInspectQueryResolved;
impl Event for CordisInspectQueryResolved {
    const NAME: &'static str = "cordis/inspect-query-resolved";
    type Listener = dyn Fn(&str) + Send + Sync;
}

/// `CordisInspectQueryResolution`.
#[derive(Clone, Debug, PartialEq)]
pub enum Resolution {
    Ok(Value),
    /// `reason` is `cancelled` or `provider-error`.
    Failed { reason: String, message: String },
}

struct Registered {
    token: u64,
    manifest: Value,
    provider: Arc<dyn HostInspectProvider>,
}

struct Pending {
    agent_id: String,
    provider: String,
    method: Value,
    failure: Option<String>,
    settle: Option<oneshot::Sender<Resolution>>,
}

#[derive(Default)]
struct State {
    providers: Vec<Registered>,
    client: Option<Vec<Value>>,
    pending: HashMap<String, Pending>,
    next_request: u64,
    next_token: u64,
}

/// The `cordisInspect` service.
pub struct CordisInspectRegistry {
    ctx: Context,
    client_timeout_ms: u64,
    state: Mutex<State>,
}

fn is_aborted(signal: &Signal) -> bool {
    *signal.borrow()
}

async fn aborted(mut signal: Signal) {
    if signal.wait_for(|aborted| *aborted).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// `validateManifest(manifest)`: a frozen copy, or why it is invalid.
fn validate_manifest(manifest: &Value) -> Result<Value, String> {
    let id = manifest["id"].as_str().unwrap_or_default();
    if js_trim(id).is_empty() {
        return Err("Cordis inspect provider id must not be empty".into());
    }
    if js_trim(manifest["description"].as_str().unwrap_or_default()).is_empty() {
        return Err(format!("Cordis inspect provider \"{id}\" needs a description"));
    }
    let methods = manifest["methods"]
        .as_array()
        .ok_or_else(|| format!("Cordis inspect provider \"{id}\" needs a methods array"))?;
    let mut names: Vec<&str> = Vec::new();
    for method in methods {
        let name = method["name"].as_str().unwrap_or_default();
        if js_trim(name).is_empty() {
            return Err(format!("Cordis inspect provider \"{id}\" has an empty method name"));
        }
        if names.contains(&name) {
            return Err(format!("Cordis inspect provider \"{id}\" repeats method \"{name}\""));
        }
        if js_trim(method["description"].as_str().unwrap_or_default()).is_empty() {
            return Err(format!("Cordis inspect method {id}.{name} needs a description"));
        }
        for key in ["inputSchema", "outputSchema"] {
            if !crate::plugins::ptc::registry::ts_types::supported(&method[key]) {
                return Err(format!("Cordis inspect method {id}.{name} declares an unsupported {key}"));
            }
        }
        names.push(name);
    }
    Ok(manifest.clone())
}

/// `view(platform, manifest)`.
fn view(platform: &str, manifest: &Value) -> Value {
    let mut out = Map::new();
    out.insert("platform".into(), Value::String(platform.into()));
    if let Value::Object(fields) = manifest {
        for (key, value) in fields {
            out.insert(key.clone(), value.clone());
        }
    }
    Value::Object(out)
}

/// `findMethod(manifest, name)`.
fn find_method(manifest: &Value, name: &str) -> Result<Value, InspectFailure> {
    manifest["methods"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|method| method["name"] == name)
        .cloned()
        .ok_or_else(|| {
            InspectFailure::inspect(
                format!("Cordis inspect provider \"{}\" has no method \"{name}\"", manifest["id"].as_str().unwrap_or_default()),
                "INSPECT_METHOD_NOT_FOUND",
            )
        })
}

fn validate_input(platform: &str, provider: &str, method: &Value, input: Option<&Value>) -> Result<(), InspectFailure> {
    let empty = json!({});
    let violations = validate(&method["inputSchema"], input.unwrap_or(&empty), "input");
    if violations.is_empty() {
        return Ok(());
    }
    Err(InspectFailure::inspect(
        format!(
            "{platform} Cordis inspect {provider}.{} rejected input: {}",
            method["name"].as_str().unwrap_or_default(),
            violations.join("; ")
        ),
        "INSPECT_INVALID_INPUT",
    ))
}

fn validate_output(platform: &str, provider: &str, method: &Value, data: Value) -> Result<Value, InspectFailure> {
    let violations = validate(&method["outputSchema"], &data, "output");
    if violations.is_empty() {
        return Ok(data);
    }
    Err(InspectFailure::inspect(
        format!(
            "{platform} Cordis inspect {provider}.{} returned invalid output: {}",
            method["name"].as_str().unwrap_or_default(),
            violations.join("; ")
        ),
        "INSPECT_INVALID_OUTPUT",
    ))
}

impl CordisInspectRegistry {
    /// The registry of `ctx` with the Client response deadline.
    pub fn new(ctx: &Context, client_timeout_ms: u64) -> Arc<Self> {
        Arc::new(Self { ctx: ctx.clone(), client_timeout_ms, state: Mutex::new(State::default()) })
    }

    /// Register one Host provider; the returned token unregisters it.
    pub fn register(&self, provider: Arc<dyn HostInspectProvider>) -> Result<u64, String> {
        let manifest = validate_manifest(&provider.manifest())?;
        let id = manifest["id"].as_str().unwrap_or_default().to_owned();
        let mut state = self.state.lock().unwrap();
        if state.providers.iter().any(|entry| entry.manifest["id"] == id.as_str()) {
            return Err(format!("Host Cordis inspect provider \"{id}\" is already registered"));
        }
        state.next_token += 1;
        let token = state.next_token;
        state.providers.push(Registered { token, manifest, provider });
        Ok(token)
    }

    /// The idempotent disposer of a [`Self::register`] call.
    pub fn unregister(&self, token: u64) {
        self.state.lock().unwrap().providers.retain(|entry| entry.token != token);
    }

    /// `syncClientManifest(providers)`: replace the mirrored Client directory.
    pub fn sync_client_manifest(&self, providers: &[Value]) -> Result<(), String> {
        let mut ids: Vec<String> = Vec::new();
        let mut validated = Vec::new();
        for provider in providers {
            let manifest = validate_manifest(provider)?;
            let id = manifest["id"].as_str().unwrap_or_default().to_owned();
            if ids.contains(&id) {
                return Err(format!("Client Cordis inspect manifest repeats provider \"{id}\""));
            }
            ids.push(id);
            validated.push(manifest);
        }
        self.state.lock().unwrap().client = Some(validated);
        Ok(())
    }

    /// `list()`: Host providers, then the Client providers.
    pub fn list(&self) -> Vec<Value> {
        let state = self.state.lock().unwrap();
        state
            .providers
            .iter()
            .map(|entry| view("host", &entry.manifest))
            .chain(state.client.iter().flatten().map(|manifest| view("client", manifest)))
            .collect()
    }

    /// `query(platform, provider, method, input, agent, signal)`.
    pub async fn query(
        self: &Arc<Self>,
        platform: &str,
        provider_id: &str,
        method_name: &str,
        input: Option<Value>,
        agent: AgentRef,
        signal: Signal,
    ) -> Result<Value, InspectFailure> {
        if platform != "host" {
            return self.query_client(provider_id, method_name, input, agent, signal).await;
        }
        let registered = {
            let state = self.state.lock().unwrap();
            state.providers.iter().find(|entry| entry.manifest["id"] == provider_id).map(|entry| (entry.manifest.clone(), entry.provider.clone()))
        };
        let Some((manifest, provider)) = registered else {
            return Err(InspectFailure::inspect(
                format!("Host Cordis inspect provider \"{provider_id}\" is not registered"),
                "INSPECT_PROVIDER_NOT_FOUND",
            ));
        };
        let method = find_method(&manifest, method_name)?;
        validate_input("Host", provider_id, &method, input.as_ref())?;
        if is_aborted(&signal) {
            return Err(InspectFailure::aborted());
        }
        let data = match provider.query(method_name, input, QueryContext { agent, signal: signal.clone() }).await {
            Ok(data) => data,
            // Coded errors and the cancellation itself pass through.
            Err(error) if error.code.is_some() || (is_aborted(&signal) && error.is_cancellation()) => return Err(error),
            Err(error) => {
                return Err(InspectFailure::inspect(
                    format!("Host Cordis inspect {provider_id}.{method_name} failed: {}", error.message),
                    "INSPECT_FAILED",
                ))
            }
        };
        if is_aborted(&signal) {
            return Err(InspectFailure::aborted());
        }
        validate_output("Host", provider_id, &method, data)
    }

    async fn query_client(
        self: &Arc<Self>,
        provider_id: &str,
        method_name: &str,
        input: Option<Value>,
        agent: AgentRef,
        signal: Signal,
    ) -> Result<Value, InspectFailure> {
        let manifest = {
            let state = self.state.lock().unwrap();
            state.client.iter().flatten().find(|candidate| candidate["id"] == provider_id).cloned()
        };
        let Some(manifest) = manifest else {
            return Err(InspectFailure::inspect(
                format!("Client Cordis inspect provider \"{provider_id}\" is not registered"),
                "INSPECT_PROVIDER_NOT_FOUND",
            ));
        };
        let method = find_method(&manifest, method_name)?;
        validate_input("Client", provider_id, &method, input.as_ref())?;
        if is_aborted(&signal) {
            return Err(InspectFailure::aborted());
        }
        let (sender, receiver) = oneshot::channel();
        let request_id = {
            let mut state = self.state.lock().unwrap();
            state.next_request += 1;
            let request_id = format!("inspect-{}", state.next_request);
            state.pending.insert(
                request_id.clone(),
                Pending {
                    agent_id: agent.id(),
                    provider: provider_id.to_owned(),
                    method,
                    failure: None,
                    settle: Some(sender),
                },
            );
            request_id
        };
        let mut request = json!({
            "requestId": request_id,
            "agentId": agent.id(),
            "provider": provider_id,
            "method": method_name,
        });
        if let Some(input) = input {
            request["input"] = input;
        }
        for listener in self.ctx.listeners::<CordisInspectQuery>() {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(&request))).is_err() {
                self.ctx.warn(format!("[cordis-host-runner] a {} listener failed", CordisInspectQuery::NAME));
            }
        }
        let timeout = std::time::Duration::from_millis(self.client_timeout_ms);
        let resolution = tokio::select! {
            settled = receiver => settled.unwrap_or(Resolution::Failed {
                reason: "cancelled".into(),
                message: "Client inspect registry was disposed".into(),
            }),
            () = aborted(signal.clone()) => {
                self.settle(&request_id, Resolution::Failed {
                    reason: "cancelled".into(),
                    message: format!("Client inspect query {provider_id}.{method_name} was cancelled"),
                });
                return Err(InspectFailure::aborted());
            }
            () = tokio::time::sleep(timeout) => {
                let failure = self.state.lock().unwrap().pending.get(&request_id).and_then(|pending| pending.failure.clone());
                let detail = match failure {
                    None => "Open or reconnect the Harness page, then retry.".to_owned(),
                    Some(failure) => format!("Client failure: {failure}"),
                };
                let resolution = Resolution::Failed {
                    reason: "provider-error".into(),
                    message: format!(
                        "Client inspect query {provider_id}.{method_name} timed out after {}ms. {detail}",
                        self.client_timeout_ms
                    ),
                };
                self.settle(&request_id, resolution.clone());
                resolution
            }
        };
        self.state.lock().unwrap().pending.remove(&request_id);
        match resolution {
            Resolution::Ok(data) => Ok(data),
            Resolution::Failed { reason, message } => {
                if is_aborted(&signal) {
                    return Err(InspectFailure::aborted());
                }
                // Locally settled failures: the deadline, or registry disposal.
                let code = if reason == "cancelled" { "INSPECT_CLIENT_UNAVAILABLE" } else { "INSPECT_TIMEOUT" };
                Err(InspectFailure::inspect(format!("{provider_id}.{method_name}: {message}"), code))
            }
        }
    }

    /// Settle one pending query and announce it.
    fn settle(&self, request_id: &str, resolution: Resolution) {
        let sender = {
            let mut state = self.state.lock().unwrap();
            state.pending.remove(request_id).and_then(|mut pending| pending.settle.take())
        };
        if let Some(sender) = sender {
            self.deliver(request_id, sender, resolution);
        }
    }

    /// Send a claimed settlement and announce it (no lock held).
    fn deliver(&self, request_id: &str, sender: oneshot::Sender<Resolution>, resolution: Resolution) {
        let _ = sender.send(resolution);
        for listener in self.ctx.listeners::<CordisInspectQueryResolved>() {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(request_id))).is_err() {
                self.ctx.warn("[cordis-host-runner] notifying Client inspect completion failed");
            }
        }
    }

    /// `resolveClientQuery(sessionId, requestId, resolution)`: whether this
    /// success settled the query. Only the first failure diagnostic is kept.
    pub fn resolve_client_query(&self, session_id: &str, request_id: &str, resolution: Resolution) -> bool {
        // The success is validated and its pending entry claimed under one
        // lock, so exactly one response is accepted.
        let (sender, settled) = {
            let mut state = self.state.lock().unwrap();
            let Some(pending) = state.pending.get_mut(request_id) else { return false };
            if pending.agent_id != session_id {
                return false;
            }
            match resolution {
                Resolution::Failed { reason, message } => {
                    pending.failure.get_or_insert(format!("{reason}: {message}"));
                    return false;
                }
                Resolution::Ok(data) => match validate_output("Client", &pending.provider, &pending.method, data) {
                    Ok(data) => {
                        let Some(sender) = pending.settle.take() else { return false };
                        state.pending.remove(request_id);
                        (sender, Resolution::Ok(data))
                    }
                    Err(error) => {
                        pending.failure.get_or_insert(error.message);
                        return false;
                    }
                },
            }
        };
        self.deliver(request_id, sender, settled);
        true
    }

    /// Unload: every pending Client query fails as cancelled.
    fn close(&self) {
        let ids: Vec<String> = self.state.lock().unwrap().pending.keys().cloned().collect();
        for id in ids {
            self.settle(
                &id,
                Resolution::Failed { reason: "cancelled".into(), message: "Client inspect registry was disposed".into() },
            );
        }
    }
}

// ------------------------------------------------------------ Host providers

fn empty_input() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

fn any_output() -> Value {
    json!({ "description": "JSON data owned by this inspect provider." })
}

fn exact_input(field: &str, description: &str) -> Value {
    let mut properties = Map::new();
    properties.insert(field.into(), json!({ "type": "string", "description": description }));
    json!({ "type": "object", "properties": properties, "additionalProperties": false })
}

/// `readExact(input, field)`.
fn read_exact<'a>(input: Option<&'a Value>, field: &str) -> Option<&'a str> {
    input.and_then(Value::as_object).and_then(|fields| fields.get(field)).and_then(Value::as_str)
}

type Query = Box<dyn Fn(Option<Value>, QueryContext) -> BoxFuture<'static, Result<Value, InspectFailure>> + Send + Sync>;

/// `registration(id, description, method, query, inputSchema, outputSchema)`.
struct SingleMethod {
    id: &'static str,
    description: &'static str,
    method: &'static str,
    method_description: &'static str,
    input: Value,
    output: Value,
    query: Query,
}

impl HostInspectProvider for SingleMethod {
    fn manifest(&self) -> Value {
        json!({
            "id": self.id,
            "description": self.description,
            "methods": [{
                "name": self.method,
                "description": self.method_description,
                "inputSchema": self.input,
                "outputSchema": self.output
            }]
        })
    }
    fn query(&self, method: &str, input: Option<Value>, cx: QueryContext) -> BoxFuture<'static, Result<Value, InspectFailure>> {
        if method != self.method {
            let failure = InspectFailure::inspect(format!("unknown {} inspect method \"{method}\"", self.id), "INSPECT_METHOD_NOT_FOUND");
            return Box::pin(async move { Err(failure) });
        }
        (self.query)(input, cx)
    }
}

const TOOL_DESCRIPTION: &str = "Tools the requesting Agent can call directly: under a native root, every tool it sees, including scoped and dynamic registrations; under a PTC root, only the program entry.";
const CONFIG_UNPORTED: &str = "Config inspection is not available in this build: the Rust port does not project live plugin Config schemas";

/// `hostInspectProviders(ctx)`: Service, Event, Config, Runtime and Tool.
pub fn host_inspect_providers(ctx: &Context) -> Vec<Arc<dyn HostInspectProvider>> {
    let ready = |result: Result<Value, InspectFailure>| -> BoxFuture<'static, Result<Value, InspectFailure>> {
        Box::pin(async move { result })
    };
    let tools = ctx.get::<Tools>("tools");
    vec![
        Arc::new(SingleMethod {
            id: "Service",
            description: "Progressive Host Service discovery: compact capability/signature directory, then one exact coding contract.",
            method: "listService",
            method_description: "Progressive Host Service discovery: compact capability/signature directory, then one exact coding contract.",
            input: exact_input("service", "Exact Service key. Omit it for the compact Service and method-signature directory."),
            output: json!({ "description": "Compact Service directory, or one exact Service contract with only its referenced type declarations." }),
            query: Box::new(move |input, _| ready(query_service_api(read_exact(input.as_ref(), "service")).map_err(InspectFailure::plain))),
        }),
        Arc::new(SingleMethod {
            id: "Event",
            description: "Progressive Host Event discovery: compact listener directory, then one exact event contract.",
            method: "listEvents",
            method_description: "Progressive Host Event discovery: compact listener directory, then one exact event contract.",
            input: exact_input("event", "Exact Event name. Omit it for the compact Event and listener-signature directory."),
            output: json!({ "description": "Compact Event directory, or one exact Event contract with only its referenced type declarations." }),
            query: Box::new(move |input, _| {
                ready(query_event_api(read_exact(input.as_ref(), "event"), &HOST_EVENTS).map_err(InspectFailure::plain))
            }),
        }),
        Arc::new(SingleMethod {
            id: "Config",
            description: "Progressive live plugin Config discovery: paged entry directory with schema status, then one entry's exact JSON Schema.",
            method: "listConfigs",
            method_description: "Progressive live plugin Config discovery: paged entry directory with schema status, then one entry's exact JSON Schema.",
            input: json!({
                "type": "object",
                "properties": {
                    "entry": { "type": "string", "description": "Exact Loader entry id from the directory; returns that entry's projected Config schema." },
                    "name": { "type": "string", "description": "Exact plugin package name; limits the directory to its entries." },
                    "offset": { "type": "number", "description": "Zero-based directory offset; defaults to 0." },
                    "limit": { "type": "number", "description": "Directory page size, from 1 to 100; defaults to 25." }
                },
                "additionalProperties": false
            }),
            output: json!({ "description": "One directory page of live entries with patch ids, Config status, total, and nextOffset, or one entry's projected JSON Schema with shared definitions, omission acceptance, and projection limitations." }),
            query: Box::new(move |_, _| {
                ready(Err(InspectFailure::coded("ToolContextUnavailableError", CONFIG_UNPORTED, "TOOL_CONTEXT_UNAVAILABLE")))
            }),
        }),
        Arc::new(SingleMethod {
            id: "Runtime",
            description: "Running DSH version, the version that plugin engines.dsh ranges and DSH peer dependencies are checked against.",
            method: "getVersion",
            method_description: "Running DSH version, the version that plugin engines.dsh ranges and DSH peer dependencies are checked against.",
            input: empty_input(),
            output: json!({ "description": "Object whose version field is the exact running DSH version." }),
            query: Box::new(move |_, _| {
                ready(crate::plugins::plugin_manager::profile::runtime_version()
                    .map(|version| json!({ "version": version }))
                    .map_err(InspectFailure::plain))
            }),
        }),
        Arc::new(SingleMethod {
            id: "Tool",
            description: TOOL_DESCRIPTION,
            method: "listTools",
            method_description: LIST_TOOLS_DESCRIPTION,
            input: empty_input(),
            output: any_output(),
            query: Box::new(move |_, cx| {
                let listed = match &tools {
                    None => Err(InspectFailure::plain("the tools service is unavailable")),
                    Some(tools) => tools
                        .entries_for(Some(&cx.agent.id()))
                        .map(|entries| {
                            // `projectToolSchema(tool, true)`: detached lossless JSON.
                            let tools: Vec<Value> = entries.into_iter().map(|entry| entry.definition.to_json()).collect();
                            json!({ "tools": tools })
                        })
                        .map_err(InspectFailure::plain),
                };
                ready(listed)
            }),
        }),
    ]
}

/// The Tool provider's method description (`listTools`).
pub const LIST_TOOLS_DESCRIPTION: &str = "Return the schema of every Tool this Agent can call directly now.";

struct Opaque;
impl ServiceBridge for Opaque {}

/// `@deepseek-ai/dsh-cordis-host-runner` (`DynamicCordisRunnerService`,
/// `inject = ['tools']`), narrowed to the inspection registry.
pub struct CordisHostRunnerPlugin;

impl Plugin for CordisHostRunnerPlugin {
    fn name(&self) -> &str {
        RUNNER_PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let input = (!config.is_null()).then_some(&config);
        let resolved = crate::plugin_config::resolve(RUNNER_CONFIG.0, RUNNER_CONFIG.1, input)?.unwrap_or_default();
        let timeout = resolved["clientInspectTimeoutMs"].as_f64().unwrap_or(10_000.0) as u64;
        let registry = CordisInspectRegistry::new(ctx, timeout);
        let closing = Arc::downgrade(&registry);
        ctx.effect(move || {
            if let Some(registry) = closing.upgrade() {
                registry.close();
            }
        })?;
        for provider in host_inspect_providers(ctx) {
            let token = registry.register(provider)?;
            let owner = Arc::downgrade(&registry);
            ctx.effect(move || {
                if let Some(registry) = owner.upgrade() {
                    registry.unregister(token);
                }
            })?;
        }
        ctx.provide(SERVICE, registry, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}
