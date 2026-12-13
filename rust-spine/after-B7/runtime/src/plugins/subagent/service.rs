//! The `subagents` service (packages/subagent/subagent/src/index.ts):
//! provider registry, activation admission and the browser control faces.
use super::activation::aborted;
use super::catalog::SubagentCatalogProjection;
use super::control::{reject_model_selection, reject_prompt, validate_control_request, ControlMethod};
use super::depth::{assert_subagent_max_depth, MAX_SAFE_INTEGER};
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{same_agent, AgentRc, SubagentHost};
use super::json_schema::assert_object_json_schema;
use super::lifecycle::{emit_provider_added, emit_provider_removed};
use super::list_children::{list_descendants, resolve_agent_path};
use super::manager::{
    ActivationReceipt, ActivationSpec, Authority, Capacity, MemberNames, Prepare, Start, SubagentManager,
};
use super::names::{json_string, ROOT_AGENT_NAME};
use super::projection::{SubagentIdentityProjection, SubagentTimingProjection};
use super::types::{ModelSelection, RemoteError, SubagentCapabilities};
use crate::plugin_host::registries::projections::{SessionProjections, WireView};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::Context;
use indexmap::IndexMap;
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};

/// `SubagentProvider`: a named backend. A local backend implements
/// `prepare_continuable`; an out-of-process one implements `start`.
pub trait SubagentProvider: Send + Sync {
    fn name(&self) -> &str;
    fn capabilities(&self) -> SubagentCapabilities;
    fn inherits_parent_context(&self) -> bool {
        false
    }
    /// `agentRouteDefaults`: route values an out-of-process backend applies.
    fn agent_route_defaults(&self) -> Option<super::types::AgentOptions> {
        None
    }
    fn prepare_continuable(&self) -> Option<Prepare> {
        None
    }
    fn start(&self) -> Option<Start> {
        None
    }
}

/// `SubagentRuntime.Config`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub max_depth: u64,
    pub max_active_subagents: u64,
}

impl Config {
    /// The schemastery parse: integers within range, defaults 1 and 8.
    pub fn parse(config: &Value) -> Result<Self, String> {
        let field = |name: &str, default: u64, min: u64| -> Result<u64, String> {
            match config.get(name) {
                None | Some(Value::Null) => Ok(default),
                Some(value) => {
                    let Some(number) = value.as_f64() else {
                        return Err(format!("expected number but got {value}"));
                    };
                    if number.fract() != 0.0 {
                        return Err(format!("expected number to be a multiple of 1 but got {number}"));
                    }
                    if number < min as f64 {
                        return Err(format!("expected number >= {min} but got {number}"));
                    }
                    if number > MAX_SAFE_INTEGER as f64 {
                        return Err(format!("expected number <= {MAX_SAFE_INTEGER} but got {number}"));
                    }
                    Ok(number as u64)
                }
            }
        };
        Ok(Self {
            max_depth: field("maxDepth", 1, 0)?,
            max_active_subagents: field("maxActiveSubagents", 8, 1)?,
        })
    }
}

/// `resolveMaxDepth(configured)`'s argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfiguredDepth {
    Value(u64),
    ProviderManaged,
}

pub struct SubagentRuntime {
    ctx: Context,
    config: Config,
    host: Arc<dyn SubagentHost>,
    providers: Arc<Mutex<IndexMap<String, Arc<dyn SubagentProvider>>>>,
    manager: Mutex<Option<Arc<SubagentManager>>>,
    /// The mounted delegation tools sharing the `tool:subagent` guidance,
    /// in mount order (the tools registry's guidance grouping).
    delegation_tools: Mutex<Vec<String>>,
}

/// `String(error)`.
fn render_error(error: &Failure) -> String {
    match error {
        Failure::Subagent(subagent) => format!("{}: {}", subagent.name(), subagent.message),
        Failure::Type(message) => format!("TypeError: {message}"),
        other => format!("Error: {}", other.message()),
    }
}

fn failure(message: impl Into<String>, code: SubagentErrorCode) -> Failure {
    SubagentError::new(message, code).into()
}

impl SubagentRuntime {
    pub fn new(ctx: Context, config: Config, host: Arc<dyn SubagentHost>) -> Arc<Self> {
        Arc::new(Self {
            ctx,
            config,
            host,
            providers: Arc::default(),
            manager: Mutex::default(),
            delegation_tools: Mutex::default(),
        })
    }

    /// The `ctx.inject(['agents'], …)` binding of the manager.
    pub fn bind_manager(self: &Arc<Self>) -> Result<Arc<SubagentManager>, Failure> {
        // `() => this.maxActiveSubagents`: read the current setting per use.
        let runtime = Arc::downgrade(self);
        let max_active = Arc::new(move || runtime.upgrade().map_or(0, |runtime| runtime.max_active_subagents()));
        let manager = SubagentManager::new(self.host.clone(), max_active)?;
        *self.manager.lock().unwrap() = Some(manager.clone());
        Ok(manager)
    }

    /// The binding's disposal: forget `manager` if it is still current.
    pub fn unbind_manager(&self, manager: &Arc<SubagentManager>) {
        let mut current = self.manager.lock().unwrap();
        if current.as_ref().is_some_and(|bound| Arc::ptr_eq(bound, manager)) {
            *current = None;
        }
    }

    pub(crate) fn manager(&self) -> Option<Arc<SubagentManager>> {
        self.manager.lock().unwrap().clone()
    }

    fn require_manager(&self) -> Result<Arc<SubagentManager>, Failure> {
        self.manager().ok_or_else(|| {
            failure("continuable subagents require the agents service", SubagentErrorCode::ContinuationUnavailable)
        })
    }

    /// The host seam this runtime runs on (for the tool handlers).
    /// The service's context.
    pub fn context(&self) -> Context {
        self.ctx.clone()
    }

    pub fn host(&self) -> Arc<dyn SubagentHost> {
        self.host.clone()
    }

    pub fn add_delegation_tool(&self, name: &str) {
        self.delegation_tools.lock().unwrap().push(name.to_owned());
    }

    pub fn remove_delegation_tool(&self, name: &str) {
        let mut tools = self.delegation_tools.lock().unwrap();
        if let Some(index) = tools.iter().position(|held| held == name) {
            tools.remove(index);
        }
    }

    /// The names of the mounted delegation tools.
    pub fn delegation_tools(&self) -> Vec<String> {
        self.delegation_tools.lock().unwrap().clone()
    }

    pub fn max_active_subagents(&self) -> u64 {
        self.config.max_active_subagents
    }

    /// `resolveMaxDepth(configured)`.
    pub fn resolve_max_depth(&self, configured: Option<ConfiguredDepth>) -> Result<Option<u64>, Failure> {
        match configured {
            Some(ConfiguredDepth::ProviderManaged) => Ok(None),
            Some(ConfiguredDepth::Value(depth)) => Ok(Some(depth)),
            None => {
                let depth = self.config.max_depth;
                assert_subagent_max_depth(Some(&json!(depth))).map_err(Failure::Other)?;
                Ok(Some(depth))
            }
        }
    }

    /// `startActivation(spec)`.
    pub async fn start_activation(&self, spec: ActivationSpec) -> Result<ActivationReceipt, Failure> {
        let provider = self.expect_provider(&spec.provider)?;
        let prepare = provider.prepare_continuable();
        if spec.child_id.is_some() && prepare.is_none() {
            return Err(failure("reserved child ids require a local backend", SubagentErrorCode::UnsupportedCapability));
        }
        assert_subagent_max_depth(spec.max_depth.map(|depth| json!(depth)).as_ref()).map_err(Failure::Other)?;
        self.assert_capabilities(&provider, &spec)?;
        let manager = self.require_manager()?;
        if !self.host.agent(&spec.parent.id()).is_some_and(|live| same_agent(&live, &spec.parent)) {
            return Err(failure(
                "subagent creation requires the exact live parent agent",
                SubagentErrorCode::Unauthorized,
            ));
        }
        if let Some(schema) = &spec.output_schema {
            assert_object_json_schema(schema).map_err(Failure::Other)?;
        }
        if let Some(prepare) = prepare {
            let runtime = self.weak_check(&provider);
            let wrapped: Prepare = Arc::new(move |request| {
                if let Err(error) = runtime() {
                    return Box::pin(async move { Err(error) });
                }
                prepare(request)
            });
            return manager.start_local(spec, wrapped).await;
        }
        let start = provider.start().expect("a provider implements start or prepareContinuable");
        let runtime = self.weak_check(&provider);
        let wrapped: Start = Arc::new(move |request| {
            if let Err(error) = runtime() {
                return Box::pin(async move { Err(error) });
            }
            start(request)
        });
        manager.start_external(spec, wrapped).await
    }

    /// `assertProviderCurrent(provider)` as a closure over the registry.
    fn weak_check(&self, provider: &Arc<dyn SubagentProvider>) -> impl Fn() -> Result<(), Failure> + Send + Sync {
        let providers = self.providers.clone();
        let provider = provider.clone();
        move || {
            let current = providers.lock().unwrap().get(provider.name()).cloned();
            if current.is_some_and(|current| Arc::ptr_eq(&current, &provider)) {
                Ok(())
            } else {
                Err(failure(
                    format!("subagent provider \"{}\" changed during startup; retry the delegation", provider.name()),
                    SubagentErrorCode::ProviderChanged,
                ))
            }
        }
    }

    pub fn root_of(&self, caller: &AgentRc) -> Result<AgentRc, Failure> {
        self.require_manager()?.root_of(caller)
    }

    pub fn capacity_of(&self, caller: &AgentRc) -> Result<Capacity, Failure> {
        self.require_manager()?.capacity_of(caller)
    }

    pub fn names_of(&self, agent: &AgentRc) -> Result<MemberNames, Failure> {
        self.require_manager()?.names_of(agent)
    }

    /// `resolveName(caller, name, signal)`.
    pub async fn resolve_name(&self, caller: &AgentRc, name: &str, signal: Signal) -> Result<String, Failure> {
        let root = self.root_of(caller)?;
        if name == ROOT_AGENT_NAME {
            return Ok(root.id());
        }
        if let Some(resolved) = resolve_agent_path(self.host.as_ref(), &root.id(), name, signal).await? {
            return Ok(resolved);
        }
        if name.contains('/') {
            return Err(failure(
                format!(
                    "agent name {} was not found in this subagent tree; use list_agents to see the names",
                    json_string(name)
                ),
                SubagentErrorCode::AgentNameNotFound,
            ));
        }
        Ok(name.to_owned())
    }

    pub async fn wait_for_tree_work(&self, root: &AgentRc) -> Result<bool, Failure> {
        match self.manager() {
            None => Ok(false),
            Some(manager) => manager.wait_for_tree_work(root).await,
        }
    }

    pub async fn send_message(
        &self,
        sender: &AgentRc,
        target_id: &str,
        content: Vec<Value>,
        signal: Signal,
    ) -> Result<String, Failure> {
        self.require_manager()?.send_message(sender, target_id, content, signal).await
    }

    pub fn interrupt(&self, target: &str, authority: &Authority) -> Result<(), Failure> {
        match self.manager() {
            None => Ok(()),
            Some(manager) => manager.interrupt(target, authority),
        }
    }

    pub async fn select_model(
        &self,
        child_id: &str,
        selection: ModelSelection,
        authority: Authority,
        signal: Signal,
    ) -> Result<ModelSelection, Failure> {
        self.require_manager()?.select_model(child_id, selection, authority, signal).await
    }

    pub async fn drain_descendants(&self, parents: &[AgentRc]) -> Result<(), Failure> {
        match self.manager() {
            None => Ok(()),
            Some(manager) => manager.drain_descendants(parents).await,
        }
    }

    pub async fn list_descendants(&self, root_id: &str, signal: Option<Signal>) -> Result<Vec<Value>, Failure> {
        list_descendants(self.host.as_ref(), root_id, signal).await
    }

    /// Remote `prompt`.
    pub async fn prompt(&self, request: &Value, signal: Signal) -> Result<Value, RemoteError> {
        validate_control_request(ControlMethod::Prompt, request)?;
        let child_id = request["childSessionId"].as_str().unwrap_or_default().to_owned();
        let client_time_zone = request.get("clientTimeZone").and_then(Value::as_str);
        let canonical = client_time_zone.and_then(|zone| crate::schedule_calendar::canonical_zone(zone).ok());
        if let (Some(zone), None) = (client_time_zone, canonical) {
            return Err(RemoteError::new(
                "subagent/invalid-time-zone",
                "clientTimeZone must be UTC or a valid IANA Area/Location name",
                json!({ "value": zone }),
            ));
        }
        let mut source = Map::new();
        source.insert("kind".into(), "user".into());
        source.insert("rpcId".into(), request["requestId"].clone());
        if let Some(zone) = canonical {
            source.insert("clientTimeZone".into(), zone.into());
        }
        let steer = request["delivery"] == "steer";
        let delivered: Result<String, Failure> = async {
            let parts = request["content"].as_array().cloned().unwrap_or_default();
            let content: Vec<Value> = if parts.iter().all(|part| part["type"] == "text") {
                parts.iter().map(|part| json!({ "type": "text", "text": part["text"] })).collect()
            } else {
                return Err(Failure::Other("subagent image prompt requires an attachment store".into()));
            };
            self.require_manager()?
                .deliver_prompt(&child_id, content, Value::Object(source), steer, signal.clone())
                .await
        }
        .await;
        match delivered {
            Ok(message_id) => Ok(json!({ "messageId": message_id })),
            Err(error) => Err(reject_prompt(&error, &child_id, aborted(&signal))),
        }
    }

    /// Remote `interruptByUser`.
    pub fn interrupt_by_user(&self, child_session_id: &Value) -> Result<Value, RemoteError> {
        validate_control_request(ControlMethod::Interrupt, &json!({ "childSessionId": child_session_id }))?;
        let child = child_session_id.as_str().unwrap_or_default();
        if let Err(error) = self.interrupt(child, &Authority::User) {
            return Err(RemoteError::new(
                "gateway/internal",
                format!("subagent interrupt failed: {}", render_error(&error)),
                json!({}),
            ));
        }
        Ok(json!({ "accepted": true }))
    }

    /// Remote `selectModelByUser`.
    pub async fn select_model_by_user(&self, request: &Value, signal: Signal) -> Result<Value, RemoteError> {
        validate_control_request(ControlMethod::SelectModel, request)?;
        let child_id = request["childSessionId"].as_str().unwrap_or_default().to_owned();
        let selection = ModelSelection {
            provider: request["provider"].as_str().unwrap_or_default().to_owned(),
            model: request["model"].as_str().unwrap_or_default().to_owned(),
            reasoning_effort: request.get("reasoningEffort").and_then(Value::as_str).map(str::to_owned),
        };
        let selected: Result<ModelSelection, Failure> = async {
            self.assert_listed_model(&selection).await?;
            self.select_model(&child_id, selection.clone(), Authority::User, signal.clone()).await
        }
        .await;
        match selected {
            Ok(selected) => Ok(json!({ "selected": selected.to_json() })),
            Err(error) => Err(reject_model_selection(&error, &child_id, aborted(&signal))),
        }
    }

    async fn assert_listed_model(&self, selection: &ModelSelection) -> Result<(), Failure> {
        if !self.host.has_llm() {
            return Err(failure(
                "cannot validate the selected subagent model because the LLM service is unavailable",
                SubagentErrorCode::ModelUnavailable,
            ));
        }
        if !self.host.is_model_in_catalog(&selection.provider, &selection.model).await? {
            return Err(failure(
                format!("provider \"{}\" does not list model \"{}\"", selection.provider, selection.model),
                SubagentErrorCode::ModelUnavailable,
            ));
        }
        Ok(())
    }

    /// `registerProvider(provider)`: the registration lives as long as `ctx`.
    /// `registerProvider(provider)`: the returned effect is the disposer. A
    /// throwing `provider-added` listener unwinds the registration.
    pub fn register_provider(
        self: &Arc<Self>,
        ctx: &Context,
        provider: Arc<dyn SubagentProvider>,
    ) -> Result<crate::plugin_host::Effect, Failure> {
        let name = provider.name().to_owned();
        if provider.start().is_none() && provider.prepare_continuable().is_none() {
            return Err(failure(
                format!("subagent provider \"{name}\" must implement start or prepareContinuable"),
                SubagentErrorCode::UnsupportedCapability,
            ));
        }
        {
            let mut providers = self.providers.lock().unwrap();
            if providers.contains_key(&name) {
                return Err(failure(
                    format!("a subagent provider named \"{name}\" is already registered"),
                    SubagentErrorCode::DuplicateProvider,
                ));
            }
            providers.insert(name.clone(), provider.clone());
        }
        let runtime = Arc::downgrade(self);
        let removed = name.clone();
        let registered = provider.clone();
        let effect = ctx.effect(move || {
            let Some(runtime) = runtime.upgrade() else { return };
            {
                let mut providers = runtime.providers.lock().unwrap();
                if providers.get(&removed).is_some_and(|current| Arc::ptr_eq(current, &registered)) {
                    providers.shift_remove(&removed);
                }
            }
            emit_provider_removed(&runtime.ctx, &removed);
        })
        .map_err(Failure::Other)?;
        if let Err(thrown) = emit_provider_added(&self.ctx, &provider) {
            effect.dispose();
            return Err(Failure::Other(thrown));
        }
        Ok(effect)
    }

    pub fn get_provider(&self, name: &str) -> Option<Arc<dyn SubagentProvider>> {
        self.providers.lock().unwrap().get(name).cloned()
    }

    fn expect_provider(&self, name: &str) -> Result<Arc<dyn SubagentProvider>, Failure> {
        self.get_provider(name)
            .ok_or_else(|| failure(format!("no subagent provider registered for \"{name}\""), SubagentErrorCode::NoProvider))
    }

    fn assert_capabilities(&self, provider: &Arc<dyn SubagentProvider>, spec: &ActivationSpec) -> Result<(), Failure> {
        let capabilities = provider.capabilities();
        if spec.agent_preset.is_some() && (!capabilities.agent_preset || provider.inherits_parent_context()) {
            return Err(failure(
                format!("subagent provider \"{}\" does not support independent agent preset selection", provider.name()),
                SubagentErrorCode::UnsupportedCapability,
            ));
        }
        let needs = [
            (spec.agent_options.is_some(), capabilities.agent_options, "agentOptions"),
            (spec.output_schema.is_some(), capabilities.output_schema, "outputSchema"),
            (spec.max_depth.is_some(), capabilities.depth_limit, "depthLimit"),
        ];
        for (when, supported, cap) in needs {
            if when && !supported {
                return Err(failure(
                    format!("subagent provider \"{}\" does not support the \"{cap}\" capability", provider.name()),
                    SubagentErrorCode::UnsupportedCapability,
                ));
            }
        }
        Ok(())
    }
}

/// `Service.init`: register the three projections.
pub fn register_projections(ctx: &Context) -> Result<(), String> {
    let projections = ctx
        .get::<SessionProjections>("sessionProjections")
        .ok_or("the sessionProjections service is unavailable")?;
    // Each unit's `wire.view` (catalog.ts, projection.ts); summaries carry all three.
    projections.register_wire(
        ctx,
        SubagentCatalogProjection,
        WireView {
            reads: Some(|name| name == "subagent/catalog"),
            ..WireView::fallible(|state: &super::catalog::SubagentCatalogState| state.entries().map(Value::Array))
        },
    )?;
    projections.register_wire(ctx, SubagentTimingProjection, WireView::new(super::projection::TimingState::view))?;
    projections.register_wire(
        ctx,
        SubagentIdentityProjection,
        WireView { reads: Some(|name| name == "subagent/descriptor"), ..WireView::new(super::projection::IdentityState::view) },
    )?;
    Ok(())
}
