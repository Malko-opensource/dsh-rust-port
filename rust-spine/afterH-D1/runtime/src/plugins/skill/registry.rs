//! `@deepseek-ai/dsh-skill` (packages/skill/skill): the skill provider
//! registry. Providers contribute candidates, the registry merges them by
//! rank (then registration order, then provider order), loads the winning
//! body on demand and caches complete catalogs per cwd.
//!
//! Known differences: the host has no scope keys yet, so every registration
//! files into the global layer (no per-preset layers, spine ask 38); the
//! `skills` service bridge is opaque, so non-Rust callers have no
//! `list`/`get`/`register`. `skills/change` is the host event.
use crate::plugin_host::registries::skills::Skill;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

/// Service name.
pub const SERVICE: &str = "skills";
/// Standard rank of bundled skills.
pub const BUNDLED_SKILL_RANK: f64 = 600.0;
const RUNTIME_PROVIDER: &str = "runtime";
const RUNTIME_RANK: f64 = 250.0;
const DEFAULT_COLLECT_CACHE_ENTRIES: usize = 128;
const MAX_COLLECT_ATTEMPTS: u32 = 2;

/// `isSkillName`: `^[a-z0-9]+(?:-[a-z0-9]+)*$`.
pub fn is_skill_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// `SkillInvocationPolicy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub model_invocable: bool,
    pub user_invocable: bool,
}

impl Default for Invocation {
    fn default() -> Self {
        Self { model_invocable: true, user_invocable: true }
    }
}

/// `SkillResourceBase`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceBase {
    Directory(String),
    Url(String),
    Opaque(String),
}

impl ResourceBase {
    pub fn to_json(&self) -> Value {
        match self {
            ResourceBase::Directory(path) => json!({"kind": "directory", "path": path}),
            ResourceBase::Url(url) => json!({"kind": "url", "url": url}),
            ResourceBase::Opaque(description) => json!({"kind": "opaque", "description": description}),
        }
    }
    pub fn from_json(value: &Value) -> Option<Self> {
        match value["kind"].as_str()? {
            "directory" => Some(ResourceBase::Directory(value["path"].as_str()?.into())),
            "url" => Some(ResourceBase::Url(value["url"].as_str()?.into())),
            "opaque" => Some(ResourceBase::Opaque(value["description"].as_str()?.into())),
            _ => None,
        }
    }
}

/// `SkillSummary`.
#[derive(Clone, Debug, PartialEq)]
pub struct SkillSummary {
    pub path: Option<String>,
    pub name: String,
    pub description: String,
    pub when_to_use: Option<String>,
    pub invocation: Invocation,
    pub source: String,
    pub provider: String,
    pub resource_base: Option<ResourceBase>,
}

impl SkillSummary {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".into(), self.name.clone().into());
        if let Some(path) = &self.path {
            map.insert("path".into(), path.clone().into());
        }
        map.insert("description".into(), self.description.clone().into());
        if let Some(when) = &self.when_to_use {
            map.insert("whenToUse".into(), when.clone().into());
        }
        map.insert(
            "invocation".into(),
            json!({"modelInvocable": self.invocation.model_invocable, "userInvocable": self.invocation.user_invocable}),
        );
        map.insert("source".into(), self.source.clone().into());
        map.insert("provider".into(), self.provider.clone().into());
        if let Some(base) = &self.resource_base {
            map.insert("resourceBase".into(), base.to_json());
        }
        Value::Object(map)
    }
}

/// `SkillCandidate`.
#[derive(Clone, Debug)]
pub struct SkillCandidate {
    pub summary: SkillSummary,
    pub rank: f64,
    /// Opaque provider-owned handle.
    pub locator: Value,
    pub metadata: Option<Map<String, Value>>,
}

/// `SkillDefinition`.
#[derive(Clone, Debug, PartialEq)]
pub struct SkillDefinition {
    pub summary: SkillSummary,
    pub content: String,
    pub metadata: Option<Map<String, Value>>,
}

/// Lookup context passed to providers.
#[derive(Clone, Default)]
pub struct LookupOptions {
    pub cwd: Option<String>,
    pub signal: Option<Signal>,
}

/// A provider listing: candidates plus whether discovery completed.
pub struct Observation {
    pub candidates: Vec<SkillCandidate>,
    pub complete: bool,
}

/// `SkillProvider`.
pub trait SkillProvider: Send + Sync {
    fn name(&self) -> String;
    fn list<'a>(&'a self, options: &'a LookupOptions) -> BoxFuture<'a, Result<Observation, String>>;
    fn get<'a>(
        &'a self,
        candidate: &'a SkillCandidate,
        options: &'a LookupOptions,
    ) -> BoxFuture<'a, Result<Option<SkillDefinition>, String>>;
}

/// `SkillProviderControl`: lifecycle and invalidation of one registration.
#[derive(Clone)]
pub struct ProviderControl {
    pub signal: Signal,
    abort: Arc<tokio::sync::watch::Sender<bool>>,
    registry: Weak<SkillRegistry>,
    id: Arc<Mutex<Option<u64>>>,
}

impl ProviderControl {
    /// Invalidate catalogs while this exact registration is active.
    pub fn invalidate(&self) {
        let (Some(registry), Some(id)) = (self.registry.upgrade(), *self.id.lock().unwrap()) else {
            return;
        };
        if registry.state.lock().unwrap().providers.iter().any(|p| p.id == id) {
            registry.invalidate_cache();
        }
    }
}

struct Registered {
    id: u64,
    order: u64,
    provider: Arc<dyn SkillProvider>,
}

#[derive(Default)]
struct State {
    providers: Vec<Registered>,
    runtime: Vec<SkillDefinition>,
    cache: Vec<(String, HashMap<String, Indexed>)>,
    revision: u64,
    next_order: u64,
}

#[derive(Clone)]
struct Indexed {
    candidate: SkillCandidate,
    /// `None` for a runtime skill (its candidate locator is the definition index).
    provider: Option<(u64, Arc<dyn SkillProvider>)>,
    runtime: Option<SkillDefinition>,
    provider_order: i64,
    local_order: i64,
}

/// A catalog observation.
pub struct CatalogSnapshot {
    pub skills: Vec<SkillSummary>,
    pub complete: bool,
}

type ChangeListener = Arc<dyn Fn() + Send + Sync>;

/// The `skills/change` host event (`@mode emit`), dispatched to every
/// listener in the app whenever a catalog may have changed.
pub struct SkillsChangeEvent;
impl crate::plugin_host::Event for SkillsChangeEvent {
    const NAME: &'static str = "skills/change";
    type Listener = dyn Fn() + Send + Sync;
}

/// The `skills` service.
pub struct SkillRegistry {
    ctx: Context,
    cache_max: usize,
    state: Mutex<State>,
    next_id: Mutex<u64>,
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn aborted(signal: Option<&Signal>) -> Result<(), String> {
    if signal.is_some_and(|signal| *signal.borrow()) {
        return Err(crate::plugins::context::instructions::files::ABORTED.into());
    }
    Ok(())
}

/// `waitWithAbort`: settle with `future`, or reject as soon as `signal`
/// aborts, whichever comes first (the provider is not awaited further).
async fn wait_with_abort<T>(future: impl std::future::Future<Output = Result<T, String>>, signal: Option<&Signal>) -> Result<T, String> {
    let Some(signal) = signal else {
        return future.await;
    };
    aborted(Some(signal))?;
    let mut watch = signal.clone();
    let abort = async move {
        loop {
            if *watch.borrow_and_update() {
                return;
            }
            if watch.changed().await.is_err() {
                // The sender is gone: the signal can never abort.
                std::future::pending::<()>().await;
            }
        }
    };
    tokio::select! {
        biased;
        () = abort => Err(crate::plugins::context::instructions::files::ABORTED.into()),
        result = future => result,
    }
}

/// The registry visible from `ctx`.
pub fn skills(ctx: &Context) -> Option<Arc<SkillRegistry>> {
    ctx.get::<SkillRegistry>(SERVICE)
}

impl SkillRegistry {
    /// `new SkillRegistry(ctx, config)`.
    pub fn new(ctx: &Context, config: &Value) -> Result<Arc<Self>, String> {
        let cache_max = match config.get("collectCacheMaxEntries") {
            None | Some(Value::Null) => DEFAULT_COLLECT_CACHE_ENTRIES as f64,
            Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
            Some(other) => return Err(format!("$.collectCacheMaxEntries expected number but got {other}")),
        };
        if cache_max.fract() != 0.0 || cache_max < 1.0 {
            return Err("skill: collectCacheMaxEntries must be an integer greater than or equal to 1".into());
        }
        Ok(Arc::new(Self {
            ctx: ctx.clone(),
            cache_max: cache_max as usize,
            state: Mutex::default(),
            next_id: Mutex::new(0),
        }))
    }

    fn id(&self) -> u64 {
        let mut next = self.next_id.lock().unwrap();
        *next += 1;
        *next
    }

    /// `ctx.on('skills/change', listener)` for the life of `ctx`'s fiber.
    pub fn on_change(self: &Arc<Self>, ctx: &Context, listener: ChangeListener) -> Result<Effect, String> {
        ctx.on::<SkillsChangeEvent>(listener)
    }

    fn invalidate_cache(&self) {
        {
            let mut state = self.state.lock().unwrap();
            state.revision += 1;
            state.cache.clear();
        }
        // `notifyChange`: `ctx.events.dispatch('emit', ['skills/change'])`.
        for listener in self.ctx.listeners::<SkillsChangeEvent>() {
            if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener())) {
                let message = panic.downcast_ref::<String>().cloned().unwrap_or_default();
                self.ctx.warn(&format!("skills/change listener threw: {message}"));
            }
        }
    }

    /// `registerProvider(create)` for the life of `ctx`'s fiber.
    pub fn register_provider(
        self: &Arc<Self>,
        ctx: &Context,
        create: impl FnOnce(ProviderControl) -> Result<Arc<dyn SkillProvider>, String>,
    ) -> Result<Effect, String> {
        let (sender, signal) = tokio::sync::watch::channel(false);
        let control = ProviderControl {
            signal,
            abort: Arc::new(sender),
            registry: Arc::downgrade(self),
            id: Arc::default(),
        };
        let abort = control.abort.clone();
        let slot = control.id.clone();
        let provider = match create(control) {
            Ok(provider) => provider,
            Err(error) => {
                let _ = abort.send(true);
                return Err(error);
            }
        };
        let name = provider.name();
        let fail = |message: String| {
            let _ = abort.send(true);
            Err(message)
        };
        if name == RUNTIME_PROVIDER {
            return fail(format!("\"{RUNTIME_PROVIDER}\" is reserved for runtime skill registrations"));
        }
        let id = self.id();
        {
            let mut state = self.state.lock().unwrap();
            if state.providers.iter().any(|p| p.provider.name() == name) {
                drop(state);
                return fail(format!("a skill provider named \"{name}\" is already registered"));
            }
            let order = state.next_order;
            state.next_order += 1;
            state.providers.push(Registered { id, order, provider });
        }
        *slot.lock().unwrap() = Some(id);
        self.invalidate_cache();
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            *slot.lock().unwrap() = None;
            if let Some(this) = this.upgrade() {
                this.state.lock().unwrap().providers.retain(|p| p.id != id);
                this.invalidate_cache();
            }
            let _ = abort.send(true);
        })
    }

    /// `register(skill)`: a runtime skill; a duplicate name warns and is ignored.
    pub fn register(self: &Arc<Self>, ctx: &Context, skill: SkillDefinition) -> Result<Option<Effect>, String> {
        if !is_skill_name(&skill.summary.name) {
            return Err(format!("invalid skill name \"{}\"", skill.summary.name));
        }
        if skill.summary.description.is_empty() {
            return Err(format!("skill \"{}\" requires a description", skill.summary.name));
        }
        let name = skill.summary.name.clone();
        {
            let mut state = self.state.lock().unwrap();
            if state.runtime.iter().any(|s| s.summary.name == name) {
                drop(state);
                self.ctx.warn(&format!("runtime skill \"{name}\" ignored because it is already registered"));
                return Ok(None);
            }
            state.runtime.push(skill);
        }
        self.invalidate_cache();
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.state.lock().unwrap().runtime.retain(|s| s.summary.name != name);
                this.invalidate_cache();
            }
        })
        .map(Some)
    }

    /// `list(options)`: sorted winning summaries.
    pub async fn list(&self, options: &LookupOptions) -> Result<Vec<SkillSummary>, String> {
        Ok(self.snapshot(options).await?.skills)
    }

    /// `snapshot(options)`.
    pub async fn snapshot(&self, options: &LookupOptions) -> Result<CatalogSnapshot, String> {
        let (entries, complete) = self.collect(options).await?;
        let mut skills: Vec<SkillSummary> = entries.into_values().map(|entry| entry.candidate.summary).collect();
        skills.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(CatalogSnapshot { skills, complete })
    }

    /// `get(name, options)`: the winning definition, loaded on demand.
    pub async fn get(&self, name: &str, options: &LookupOptions) -> Result<Option<SkillDefinition>, String> {
        if !is_skill_name(name) {
            return Ok(None);
        }
        let (entries, _) = self.collect(options).await?;
        aborted(options.signal.as_ref())?;
        let Some(found) = entries.get(name).cloned() else {
            return Ok(None);
        };
        let definition = match (&found.runtime, &found.provider) {
            (Some(definition), _) => Some(definition.clone()),
            (None, Some((_, provider))) => wait_with_abort(provider.get(&found.candidate, options), options.signal.as_ref()).await?,
            (None, None) => None,
        };
        aborted(options.signal.as_ref())?;
        let Some(definition) = definition else {
            return Ok(None);
        };
        if !is_skill_name(&definition.summary.name) {
            return Err(format!("loaded skill has invalid name \"{}\"", definition.summary.name));
        }
        if definition.summary.description.is_empty() {
            return Err(format!("loaded skill \"{}\" requires a description", definition.summary.name));
        }
        if definition.summary.name != found.candidate.summary.name {
            if let Some((id, _)) = &found.provider {
                let live = self.state.lock().unwrap().providers.iter().any(|p| p.id == *id);
                if live {
                    self.invalidate_cache();
                }
            }
            return Ok(None);
        }
        Ok(Some(definition))
    }

    async fn collect(&self, options: &LookupOptions) -> Result<(HashMap<String, Indexed>, bool), String> {
        aborted(options.signal.as_ref())?;
        let mut attempt = 1;
        loop {
            let revision = self.state.lock().unwrap().revision;
            let key = json!({"cwd": options.cwd, "revision": revision}).to_string();
            if let Some((_, cached)) = self.state.lock().unwrap().cache.iter().find(|(k, _)| *k == key) {
                return Ok((cached.clone(), true));
            }
            let (entries, cacheable) = self.collect_fresh(options).await?;
            aborted(options.signal.as_ref())?;
            let mut state = self.state.lock().unwrap();
            if revision != state.revision {
                if attempt < MAX_COLLECT_ATTEMPTS {
                    attempt += 1;
                    continue;
                }
                return Ok((entries, false));
            }
            if cacheable {
                // `Map.set`: a present key keeps its place and takes the new value.
                if let Some(slot) = state.cache.iter_mut().find(|(k, _)| *k == key) {
                    slot.1 = entries.clone();
                } else {
                    state.cache.push((key, entries.clone()));
                    if state.cache.len() > self.cache_max {
                        state.cache.remove(0);
                    }
                }
            }
            return Ok((entries, cacheable));
        }
    }

    async fn collect_fresh(&self, options: &LookupOptions) -> Result<(HashMap<String, Indexed>, bool), String> {
        let (runtime, providers) = {
            let state = self.state.lock().unwrap();
            let mut runtime = state.runtime.clone();
            runtime.sort_by(|a, b| a.summary.name.cmp(&b.summary.name));
            let providers: Vec<(u64, u64, Arc<dyn SkillProvider>)> =
                state.providers.iter().map(|p| (p.id, p.order, p.provider.clone())).collect();
            (runtime, providers)
        };
        let mut entries: Vec<Indexed> = Vec::new();
        for (index, skill) in runtime.into_iter().enumerate() {
            entries.push(Indexed {
                candidate: SkillCandidate {
                    summary: skill.summary.clone(),
                    rank: RUNTIME_RANK,
                    locator: Value::Null,
                    metadata: skill.metadata.clone(),
                },
                provider: None,
                runtime: Some(skill),
                provider_order: -1,
                local_order: index as i64,
            });
        }
        let mut cacheable = true;
        for (id, order, provider) in providers {
            let output = match wait_with_abort(provider.list(options), options.signal.as_ref()).await {
                Ok(output) => output,
                Err(error) => {
                    aborted(options.signal.as_ref())?;
                    cacheable = false;
                    self.ctx.warn(&format!("skill provider \"{}\" skipped: Error: {error}", provider.name()));
                    continue;
                }
            };
            if !output.complete {
                cacheable = false;
            }
            let name = provider.name();
            for (local, candidate) in output.candidates.into_iter().enumerate() {
                validate_candidate(&candidate, &name)?;
                entries.push(Indexed {
                    candidate,
                    provider: Some((id, provider.clone())),
                    runtime: None,
                    provider_order: order as i64,
                    local_order: local as i64,
                });
            }
        }
        entries.sort_by(|a, b| {
            a.candidate
                .rank
                .partial_cmp(&b.candidate.rank)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.provider_order.cmp(&b.provider_order))
                .then(a.local_order.cmp(&b.local_order))
        });
        let mut merged: HashMap<String, Indexed> = HashMap::new();
        for entry in entries {
            let name = entry.candidate.summary.name.clone();
            if merged.contains_key(&name) {
                self.ctx.warn(&format!(
                    "skill \"{name}\" from {} ignored because a higher-priority skill already exists",
                    entry.candidate.summary.source
                ));
                continue;
            }
            merged.insert(name, entry);
        }
        Ok((merged, cacheable))
    }
}

fn validate_candidate(candidate: &SkillCandidate, provider: &str) -> Result<(), String> {
    let s = &candidate.summary;
    if !is_skill_name(&s.name) {
        return Err(format!("skill provider \"{provider}\" returned invalid skill name \"{}\"", s.name));
    }
    if s.description.is_empty() {
        return Err(format!("skill provider \"{provider}\" returned skill \"{}\" without a description", s.name));
    }
    if !candidate.rank.is_finite() {
        return Err(format!("skill provider \"{provider}\" returned skill \"{}\" with an invalid rank", s.name));
    }
    if s.provider != provider {
        return Err(format!(
            "skill provider \"{provider}\" returned skill \"{}\" for provider \"{}\"",
            s.name, s.provider
        ));
    }
    Ok(())
}

fn escape_attr(value: &str) -> String {
    value.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

/// `escapeText`.
pub fn escape_text(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `renderSkillContent`.
pub fn render_skill_content(name: &str, provider: &str, base: Option<&ResourceBase>, content: &str) -> String {
    let hint: [String; 2] = match base {
        None => [
            format!("Resources for this skill are managed by provider \"{}\".", escape_text(provider)),
            "Load referenced resources only as needed.".into(),
        ],
        Some(ResourceBase::Directory(path)) => [
            format!("Base directory for this skill: {}", escape_text(path)),
            "Resolve relative paths mentioned by this skill against the base directory before using them. Load referenced resources only as needed.".into(),
        ],
        Some(ResourceBase::Url(url)) => [
            format!("Base URL for this skill: {}", escape_text(url)),
            "Resolve relative URLs mentioned by this skill against the base URL before using them. Load referenced resources only as needed.".into(),
        ],
        Some(ResourceBase::Opaque(description)) => [
            format!("Resources for this skill: {}", escape_text(description)),
            "Load referenced resources only as needed.".into(),
        ],
    };
    [
        format!("<skill_content name=\"{}\">", escape_attr(name)),
        "<skill_resources>".into(),
        hint[0].clone(),
        hint[1].clone(),
        "</skill_resources>".into(),
        String::new(),
        "<skill_instructions>".into(),
        content.into(),
        "</skill_instructions>".into(),
        "</skill_content>".into(),
    ]
    .join("\n")
}

/// The `register(ctx, Skill)` shim for callers of the interim flat registry.
pub fn register(ctx: &Context, skill: Skill) -> Result<Option<Effect>, String> {
    let registry = skills(ctx).ok_or("the skills service is unavailable")?;
    registry.register(
        ctx,
        SkillDefinition {
            summary: SkillSummary {
                path: None,
                name: skill.name,
                description: skill.description,
                when_to_use: None,
                invocation: Invocation {
                    model_invocable: skill.model_invocable,
                    user_invocable: skill.user_invocable,
                },
                source: RUNTIME_PROVIDER.into(),
                provider: skill.provider,
                resource_base: skill.resource_base.as_ref().and_then(ResourceBase::from_json),
            },
            content: skill.content,
            metadata: None,
        },
    )
}

/// `apply` of `@deepseek-ai/dsh-skill`: provide the registry.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let registry = SkillRegistry::new(ctx, &config)?;
    ctx.provide(SERVICE, registry, Some(Arc::new(Opaque)))?;
    Ok(())
}
