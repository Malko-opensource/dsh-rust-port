//! plugin-recommendations/src/{index,skill,connectors}.ts: the
//! `official-plugins` skill, the `enable_official_plugin` card kind and the
//! `describe` Remote of `pluginRecommendations`.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::action_cards::{ActionCardKind, ActionCards, Verb};
use crate::plugins::plugin_manager::catalog::{bundle_catalog_entry, package_name, OFFICIAL_CONNECTOR_CATALOG};
use crate::plugins::plugin_manager::failure::Failure;
use crate::plugins::plugin_manager::remote::ManagerService;
use crate::plugins::plugin_manager::service::PluginManager;
use crate::plugins::plugin_manager::service_ops::InstallOptions;
use crate::plugins::skill::bundled::{official_plugins_content, official_plugins_description};
use crate::plugins::skill::registry::{
    skills, Invocation, LookupOptions, Observation, SkillCandidate, SkillDefinition, SkillProvider, SkillSummary, BUNDLED_SKILL_RANK,
};
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

pub const PACKAGE: &str = "@deepseek-ai/dsh-plugin-recommendations";
const ACTION: &str = "enable_official_plugin";
/// The Connectors tab bundle a connector card switches on (`CONNECTORS_TAB_BUNDLE`).
pub const CONNECTORS_TAB_BUNDLE: &str = "@deepseek-ai/dsh-client-ui-connectors";
const STATUS_GUIDANCE: &str = "Plugin cards: enabled means the plugin is on now, or after a DSH restart when application is restart-required; already-enabled means it was on before; failed, or unconfirmed when a reload cut enabling off, can be retried from the card; dismissed means the user declined it, so do not offer it again in this conversation; enabling authorizes nothing beyond that plugin; an enabled connector works once the user connects their account from the card or its Plugins page.";

/// `usable(bundle)`.
fn usable(bundle: &Value) -> bool {
    bundle["availability"] != "missing" && bundle.get("readOnlyReason").is_none() && bundle.get("error").is_none()
}

/// `eligible(bundle)`: a shipped optional plugin a card may enable.
pub fn eligible(bundle: &Value) -> bool {
    bundle["official"] == true && bundle["optional"] == true && usable(bundle)
}

/// What a card's plugin is in the profile now (`Target`).
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Enable { bundle: Value, connector: Option<Value> },
    Install { connector: Value },
}

/// `targetOf(bundles, name)`.
pub fn target_of(bundles: &[Value], name: &str) -> Option<Target> {
    let bundle = bundles.iter().find(|b| b["name"] == name);
    let connector = OFFICIAL_CONNECTOR_CATALOG.iter().find(|c| package_name(c) == name);
    match connector {
        None => bundle.filter(|b| eligible(b)).map(|b| Target::Enable { bundle: b.clone(), connector: None }),
        Some(connector) => match bundle {
            Some(b) if b["installed"] == true => usable(b).then(|| Target::Enable { bundle: b.clone(), connector: Some(connector.clone()) }),
            _ => Some(Target::Install { connector: connector.clone() }),
        },
    }
}

/// `offerable(target)`.
fn offerable(target: Option<&Target>) -> bool {
    match target {
        Some(Target::Install { .. }) => true,
        Some(Target::Enable { bundle, .. }) => bundle["enabled"] != true,
        None => false,
    }
}

/// `skillDescription(bundles)`.
pub fn skill_description(bundles: &[Value]) -> String {
    let apps: Vec<&str> = OFFICIAL_CONNECTOR_CATALOG
        .iter()
        .filter(|c| offerable(target_of(bundles, package_name(c)).as_ref()))
        .filter_map(|c| c["meta"]["title"]["en"].as_str())
        .collect();
    official_plugins_description(&apps)
}

/// The skill body's catalog for one listing.
pub fn skill_catalog(bundles: &[Value]) -> String {
    let mut catalog: Vec<Value> = bundles.iter().filter(|b| eligible(b)).map(bundle_catalog_entry).collect();
    for connector in OFFICIAL_CONNECTOR_CATALOG.iter() {
        let name = package_name(connector);
        let Some(target) = target_of(bundles, name) else { continue };
        let (installed, enabled) = match &target {
            Target::Enable { bundle, .. } => (true, bundle["enabled"] == true),
            Target::Install { .. } => (false, false),
        };
        let mut entry = Map::new();
        entry.insert("name".into(), json!(name));
        entry.insert("title".into(), connector["meta"]["title"]["en"].clone());
        entry.insert("description".into(), connector["meta"]["description"]["en"].clone());
        entry.insert("enabled".into(), json!(enabled));
        entry.insert("installed".into(), json!(installed));
        catalog.push(Value::Object(entry));
    }
    official_plugins_content(&Value::Array(catalog).to_string())
}

fn candidate(description: String) -> SkillCandidate {
    SkillCandidate {
        summary: SkillSummary {
            path: None,
            name: "official-plugins".into(),
            description,
            when_to_use: None,
            invocation: Invocation { model_invocable: true, user_invocable: false },
            source: "bundled".into(),
            provider: "dsh-official-plugins".into(),
            resource_base: None,
        },
        rank: BUNDLED_SKILL_RANK,
        locator: Value::Null,
        metadata: None,
    }
}

/// The skill provider: one composed entry serves every lookup until a
/// Plugin Manager change; a failed listing is not kept.
struct OfficialPlugins {
    cards: Arc<ActionCards>,
    manager: Arc<PluginManager>,
    composed: Arc<Mutex<Option<String>>>,
}

impl SkillProvider for OfficialPlugins {
    fn name(&self) -> String {
        "dsh-official-plugins".into()
    }
    fn list<'a>(&'a self, options: &'a LookupOptions) -> BoxFuture<'a, Result<Observation, String>> {
        Box::pin(async move {
            if !self.cards.enabled() {
                return Ok(Observation { candidates: Vec::new(), complete: true });
            }
            if options.signal.as_ref().is_some_and(|s| *s.borrow()) {
                return Err("This operation was aborted".into());
            }
            let cached = self.composed.lock().unwrap().clone();
            let description = match cached {
                Some(description) => description,
                None => {
                    let description = skill_description(&self.manager.list_bundles().map_err(|e| e.message())?);
                    *self.composed.lock().unwrap() = Some(description.clone());
                    description
                }
            };
            Ok(Observation { candidates: vec![candidate(description)], complete: true })
        })
    }
    fn get<'a>(&'a self, listed: &'a SkillCandidate, options: &'a LookupOptions) -> BoxFuture<'a, Result<Option<SkillDefinition>, String>> {
        Box::pin(async move {
            let bundles = self.manager.list_bundles().map_err(|e| e.message())?;
            if options.signal.as_ref().is_some_and(|s| *s.borrow()) {
                return Err("This operation was aborted".into());
            }
            Ok(Some(SkillDefinition { summary: listed.summary.clone(), content: skill_catalog(&bundles), metadata: None }))
        })
    }
}

/// `PluginRecommendations`.
pub struct PluginRecommendations {
    ctx: Context,
    cards: Arc<ActionCards>,
    manager: Arc<PluginManager>,
    stopped: watch::Sender<bool>,
}

fn refused(reason: &str) -> Value {
    json!({"status": "refused", "reason": reason})
}

fn own_entry<'a>(map: &'a Value, key: &str) -> Option<&'a Value> {
    map.as_object().and_then(|m| m.get(key))
}

impl PluginRecommendations {
    fn is_stopping(&self) -> bool {
        *self.stopped.borrow() || self.ctx.fiber().state() != crate::plugin_host::FiberState::Active
    }

    fn is_live_root(&self, agent: &AgentRef) -> bool {
        let live = self
            .ctx
            .get::<crate::plugins::agent_loop::Agents>("agents")
            .and_then(|agents| agents.get(&agent.id()))
            .is_some_and(|live| std::ptr::addr_eq(Arc::as_ptr(&live), Arc::as_ptr(agent)));
        live && agent.header()["origin"] != "subagent"
    }

    /// `describe(agent, cardId)`.
    pub fn describe(&self, agent: &AgentRef, card_id: &str) -> Result<Value, Failure> {
        if self.is_stopping() {
            return Ok(refused("closing"));
        }
        if !self.is_live_root(agent) {
            return Ok(refused("not-live-root"));
        }
        let view = self.cards.view(agent);
        let Some(name) = own_entry(&view["proposals"], card_id)
            .filter(|p| p["action"] == ACTION)
            .and_then(|p| validate_details(&p["details"]))
            .and_then(|d| d["name"].as_str().map(str::to_owned))
        else {
            return Ok(refused("unknown"));
        };
        Ok(match target_of(&self.manager.list_bundles()?, &name) {
            None => refused("unavailable"),
            Some(Target::Install { connector }) => {
                json!({"status": "installable", "title": connector["meta"]["title"], "description": connector["meta"]["description"]})
            }
            Some(Target::Enable { bundle, connector }) => {
                let meta = bundle.get("meta");
                let mut out = Map::new();
                out.insert("status".into(), json!("available"));
                out.insert("title".into(), meta.and_then(|m| m.get("title")).cloned().unwrap_or_else(|| bundle["name"].clone()));
                out.insert(
                    "description".into(),
                    meta.and_then(|m| m.get("description")).or_else(|| bundle.get("description")).cloned().unwrap_or_else(|| json!("")),
                );
                out.insert("enabled".into(), bundle["enabled"].clone());
                if connector.is_some() {
                    out.insert("connector".into(), json!(true));
                }
                Value::Object(out)
            }
        })
    }

    fn change_refusal(&self, agent: &AgentRef) -> Option<Value> {
        if self.is_stopping() {
            return Some(refused("closing"));
        }
        (!self.is_live_root(agent)).then(|| refused("not-live-root"))
    }

    /// Wait for one profile change; an unload while waiting reports `None`.
    async fn until_stopped<T>(&self, change: impl std::future::Future<Output = T>) -> Option<T> {
        let mut stopped = self.stopped.subscribe();
        // A change that has settled wins over a stop that is ready at the same time (`Promise.race`).
        tokio::select! {
            biased;
            value = change => Some(value),
            _ = stopped.wait_for(|s| *s) => None,
        }
    }

    async fn show_connectors_tab(&self, bundles: &[Value]) {
        let Some(tab) = bundles.iter().find(|b| b["name"] == CONNECTORS_TAB_BUNDLE) else { return };
        if !eligible(tab) || tab["enabled"] == true {
            return;
        }
        match self.until_stopped(self.manager.set_bundle_enabled(CONNECTORS_TAB_BUNDLE, true)).await {
            Some(Ok(result)) if result["application"] == "failed" => {
                self.ctx.warn(format!("Switching on {CONNECTORS_TAB_BUNDLE} failed: {}", result["error"]["code"].as_str().unwrap_or("undefined")))
            }
            Some(Err(error)) => self.ctx.warn(format!("Switching on {CONNECTORS_TAB_BUNDLE} was rejected: {error}")),
            _ => {}
        }
    }

    fn record(&self, agent: &AgentRef, card_id: &str, phase: &str, data: Map<String, Value>) -> Result<Value, String> {
        let mut decision = Map::new();
        decision.insert("cardId".into(), json!(card_id));
        decision.insert("action".into(), json!(ACTION));
        decision.insert("phase".into(), json!(phase));
        if !data.is_empty() {
            decision.insert("data".into(), Value::Object(data));
        }
        let decision = Value::Object(decision);
        self.cards.record(agent, decision.clone())?;
        Ok(json!({"status": "settled", "decision": decision}))
    }

    async fn settle(&self, agent: &AgentRef, card_id: &str, name: &str, change: BoxFuture<'_, Result<Map<String, Value>, Failure>>) -> Result<Value, String> {
        match self.until_stopped(change).await {
            None => {
                self.record(agent, card_id, "unconfirmed", Map::new())?;
                Ok(json!({"status": "unconfirmed", "reason": "closing"}))
            }
            Some(Err(error)) => {
                self.ctx.warn(format!("The profile change for {name} was rejected: {error}"));
                self.record(agent, card_id, "failed", Map::from_iter([("errorCode".to_owned(), json!("operation-error"))]))
            }
            Some(Ok(result)) => {
                let application = result["application"].as_str().unwrap_or_default();
                let phase = if matches!(application, "failed" | "cancelled") { "failed" } else { "enabled" };
                let mut data = Map::new();
                if application == "restart-required" {
                    data.insert("application".into(), json!("restart-required"));
                }
                if let Some(code) = result.get("error").and_then(|e| e.get("code")) {
                    data.insert("errorCode".into(), code.clone());
                }
                let blocked = (result.get("packageResult").and_then(|p| p.get("kind")) == Some(&json!("build-blocked")))
                    .then(|| result.get("pendingBuilds").cloned())
                    .flatten()
                    .filter(|b| b.as_array().is_some_and(|a| !a.is_empty()));
                if let Some(blocked) = blocked {
                    data.insert("pendingBuilds".into(), blocked);
                }
                self.record(agent, card_id, phase, data)
            }
        }
    }

    /// `enable(agent, proposal, verb)`.
    async fn enable(self: Arc<Self>, agent: AgentRef, proposal: Value, verb: String) -> Result<Value, String> {
        let card_id = proposal["cardId"].as_str().unwrap_or_default().to_owned();
        let view = self.cards.view(&agent);
        let previous = own_entry(&view["decisions"], &card_id).cloned();
        let approved_builds: Option<Vec<String>> = (verb == "approve")
            .then(|| previous.as_ref().filter(|d| d["phase"] == "failed").and_then(|d| d["data"]["pendingBuilds"].as_array().cloned()))
            .flatten()
            .filter(|builds| !builds.is_empty() && builds.iter().all(Value::is_string))
            .map(|builds| builds.iter().filter_map(Value::as_str).map(str::to_owned).collect());
        if verb == "approve" && approved_builds.is_none() {
            return Ok(refused("unavailable"));
        }
        if let Some(previous) = previous.as_ref().filter(|d| d["phase"] != "failed" && d["phase"] != "unconfirmed") {
            return Ok(json!({"status": "settled", "decision": previous}));
        }
        let bundles = match self.manager.list_bundles() {
            Ok(bundles) => bundles,
            // A listing failure rejects the action, as `await listBundles()` does.
            Err(error) => return Err(error.message()),
        };
        let name = proposal["details"]["name"].as_str().unwrap_or_default().to_owned();
        let Some(target) = target_of(&bundles, &name) else { return Ok(refused("unavailable")) };
        let mut refusal = self.change_refusal(&agent);
        let has_connector = matches!(&target, Target::Install { .. } | Target::Enable { connector: Some(_), .. });
        if refusal.is_none() && has_connector {
            self.show_connectors_tab(&bundles).await;
            refusal = self.change_refusal(&agent);
        }
        if let Some(refusal) = refusal {
            return Ok(refusal);
        }
        match target {
            Target::Enable { bundle, .. } => {
                if bundle["enabled"] == true {
                    let phase = if previous.as_ref().is_some_and(|p| p["phase"] == "unconfirmed") { "enabled" } else { "already-enabled" };
                    return self.record(&agent, &card_id, phase, Map::new());
                }
                let bundle_name = bundle["name"].as_str().unwrap_or_default().to_owned();
                let manager = self.manager.clone();
                let target = bundle_name.clone();
                self.settle(&agent, &card_id, &bundle_name, Box::pin(async move { manager.set_bundle_enabled(&target, true).await })).await
            }
            Target::Install { connector } => {
                let package = package_name(&connector).to_owned();
                let manager = self.manager.clone();
                let service = self.clone();
                let target = package.clone();
                self.settle(
                    &agent,
                    &card_id,
                    &package,
                    Box::pin(async move {
                        let version = crate::profile_compatibility::runtime_version().map_err(Failure::Other)?;
                        let result = manager
                            .install_bundle(
                                &format!("{target}@{version}"),
                                InstallOptions {
                                    save_exact: true,
                                    expected: Some((target.clone(), version.clone())),
                                    approved_builds,
                                    ..Default::default()
                                },
                            )
                            .await?;
                        if result.get("error").and_then(|e| e.get("code")) == Some(&json!("already-installed")) && !service.is_stopping() {
                            return manager.set_bundle_enabled(&target, true).await;
                        }
                        Ok(result)
                    }),
                )
                .await
            }
        }
    }

    /// `confirm(agent, proposal)`: an unconfirmed card whose plugin is on now records `enabled`.
    fn confirm(&self, agent: &AgentRef, proposal: &Value) -> Result<(), String> {
        let card_id = proposal["cardId"].as_str().unwrap_or_default();
        let view = self.cards.view(agent);
        if own_entry(&view["decisions"], card_id).map(|d| &d["phase"]) != Some(&json!("unconfirmed")) {
            return Ok(());
        }
        let name = proposal["details"]["name"].as_str().unwrap_or_default();
        let bundles = self.manager.list_bundles().map_err(|e| e.message())?;
        if bundles.iter().any(|b| b["name"] == name && b["enabled"] == true) {
            self.cards.record(agent, json!({"cardId": card_id, "action": ACTION, "phase": "enabled"}))?;
        }
        Ok(())
    }
}

/// `detailsSchema`: `{ name: string.trim().min(1) }`.
fn validate_details(details: &Value) -> Option<Value> {
    let name = details.get("name")?.as_str()?;
    let name = crate::plugins::plugin_manager::install_spec::js_trim(name);
    (!name.is_empty()).then(|| json!({"name": name}))
}

struct Kind(Arc<PluginRecommendations>);

impl ActionCardKind for Kind {
    fn action(&self) -> &str {
        ACTION
    }
    fn validate(&self, details: &Value) -> Option<Value> {
        validate_details(details)
    }
    fn verbs(&self) -> Vec<(String, Verb)> {
        vec![("enable".into(), Verb { global: true, writes: false }), ("approve".into(), Verb { global: true, writes: false })]
    }
    fn open_phases(&self) -> Vec<String> {
        vec!["failed".into(), "unconfirmed".into()]
    }
    fn status_guidance(&self) -> Option<String> {
        Some(STATUS_GUIDANCE.into())
    }
    fn status_fields(&self) -> Option<Vec<String>> {
        Some(vec!["application".into(), "errorCode".into()])
    }
    fn reconcile(&self, agent: AgentRef, proposal: Value) -> Option<BoxFuture<'static, Result<(), String>>> {
        let service = self.0.clone();
        Some(Box::pin(async move { service.confirm(&agent, &proposal) }))
    }
    fn act(&self, agent: AgentRef, proposal: Value, verb: String, _payload: Option<Value>) -> BoxFuture<'static, Result<Value, String>> {
        Box::pin(self.0.clone().enable(agent, proposal, verb))
    }
}

struct Bridge(std::sync::Weak<PluginRecommendations>);

impl ServiceBridge for Bridge {
    fn call(&self, _caller: Context, method: String, args: Vec<Value>) -> BoxFuture<'static, Result<Value, String>> {
        let service = self.0.upgrade();
        Box::pin(async move {
            let service = service.ok_or("plugin recommendations are disposed")?;
            match method.as_str() {
                "describe" => {
                    let session = args.first().and_then(Value::as_str).ok_or("describe: argument 0 must be a session id")?;
                    let agents = service.ctx.get::<crate::plugins::agent_loop::Agents>("agents").ok_or("the agents service is unavailable")?;
                    let Some(agent) = agents.get(session) else { return Ok(refused("not-live-root")) };
                    let agent: AgentRef = agent;
                    service.describe(&agent, args.get(1).and_then(Value::as_str).unwrap_or_default()).map_err(|e| e.message())
                }
                other => Err(format!("{other}() is not available to JavaScript plugins")),
            }
        })
    }
}

pub struct PluginRecommendationsPlugin;

impl Plugin for PluginRecommendationsPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["pluginManager", "agents", "skills", "actionCards"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let cards = ctx.get::<ActionCards>("actionCards").ok_or("the actionCards service is unavailable")?;
        let manager = ctx.get::<ManagerService>("pluginManager").ok_or("the pluginManager service is unavailable")?.0.clone();
        let service = Arc::new(PluginRecommendations { ctx: ctx.clone(), cards: cards.clone(), manager: manager.clone(), stopped: watch::channel(false).0 });
        // The skill: composed once per Plugin Manager change.
        let composed = Arc::new(Mutex::new(None));
        let registry = skills(ctx).ok_or("the skills service is unavailable")?;
        let provider_cards = cards.clone();
        let provider_manager = manager.clone();
        let provider_composed = composed.clone();
        let listener_ctx = ctx.clone();
        registry.register_provider(ctx, move |control| {
            let invalidate = control.clone();
            let cache = provider_composed.clone();
            listener_ctx.on::<crate::plugins::plugin_manager::events::Changed>(Arc::new(move |_change: &Value| {
                *cache.lock().unwrap() = None;
                invalidate.invalidate();
            }))?;
            Ok(Arc::new(OfficialPlugins { cards: provider_cards, manager: provider_manager, composed: provider_composed }) as Arc<dyn SkillProvider>)
        })?;
        cards.register(ctx, Arc::new(Kind(service.clone())))?;
        let draining = service.clone();
        ctx.effect(move || {
            let _ = draining.stopped.send(true);
        })?;
        ctx.provide("pluginRecommendations", service.clone(), Some(Arc::new(Bridge(Arc::downgrade(&service)))))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
