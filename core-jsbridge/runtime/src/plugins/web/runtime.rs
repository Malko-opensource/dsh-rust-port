//! `@deepseek-ai/dsh-web` (packages/web/web/src): the `web` capability seam.
//!
//! Design note (original 841f76d → Rust):
//! - `WebRuntime` → [`WebRuntime`], provided as `web` with a bridge whose
//!   only remote method is `listProviders`.
//! - `registerSearchProvider` / `registerFetchProvider` take the calling
//!   context, as a cordis service access traces the caller: the
//!   registration is withdrawn with that fiber or through the returned
//!   [`Effect`]. Each committed change emits [`WebProvidersChanged`]; a
//!   listener's failure is logged and never vetoes the change.
//! - Provider selection, readiness, and the `maxResults` cap follow
//!   `resolveProvider`, `selectedProviderReady` and `capSources`.
//! - Known difference: `searchProvider` / `fetchProvider` are volatile in the
//!   original (a saved selection applies to the next operation without a
//!   remount). The Rust host hands a plugin its configuration once, so a
//!   changed selection applies when the loader remounts `web`.
//! - `$DSH_WEB_SEARCH_PROVIDER` / `$DSH_WEB_FETCH_PROVIDER` are read from the
//!   launch environment snapshot when the service is constructed, and fill
//!   only an unset configured value.
use crate::plugin_host::events::Event;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// Provider routes of the DeepSeek API-key and account models.
const DEEPSEEK_MODEL_ROUTES: [&str; 2] = ["deepseek-official", "deepseek-account"];
/// Search provider preferred on a DeepSeek model route while none is configured.
const DEEPSEEK_ROUTE_SEARCH_PROVIDER: &str = "deepseek-official";
/// Search provider preferred on every other route and outside a model request.
const OTHER_ROUTE_SEARCH_PROVIDER: &str = "deepseek-search-api";

/// `WebError` (a `HarnessError`): a message with an open-string code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebError {
    /// The error class name the tool layer reports (`WebError` unless a
    /// provider failed with another class).
    pub name: String,
    pub message: String,
    pub code: Option<String>,
}

impl WebError {
    pub fn new(message: impl Into<String>, code: &str) -> Self {
        Self {
            name: "WebError".into(),
            message: message.into(),
            code: Some(code.to_owned()),
        }
    }

    /// A failure that is not a `WebError` (a provider's plain `Error`).
    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            name: "Error".into(),
            message: message.into(),
            code: None,
        }
    }
}

impl std::fmt::Display for WebError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// `WebSearchRequest`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WebSearchRequest {
    pub query: String,
    pub max_results: Option<usize>,
    pub llm_provider: Option<String>,
}

/// `WebSearchSource`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchSource {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
}

impl WebSearchSource {
    pub fn url(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }
}

/// `WebSearchResult`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WebSearchResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    pub sources: Vec<WebSearchSource>,
    pub truncated: bool,
}

/// `WebFetchRequest`.
#[derive(Clone, Debug, PartialEq)]
pub struct WebFetchRequest {
    pub url: String,
}

/// `WebFetchBody`: the closed union of decoded body kinds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum WebFetchBody {
    Html { content: String },
    Text { content: String },
}

impl WebFetchBody {
    pub fn content(&self) -> &str {
        match self {
            Self::Html { content } | Self::Text { content } => content,
        }
    }
}

/// `WebFetchResult`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebFetchResult {
    pub url: String,
    pub status_code: u16,
    pub body: WebFetchBody,
    pub truncated: bool,
}

pub type ReadyFuture = BoxFuture<'static, Result<bool, String>>;

/// A search-capable backend (`WebSearchProvider`).
pub trait WebSearchProvider: Send + Sync {
    fn id(&self) -> String;
    fn title(&self) -> Option<String> {
        None
    }
    /// `LocalizedText`: language id → text, with a required `en` entry.
    fn description(&self) -> Option<Value> {
        None
    }
    /// Cheap local usability check; no network.
    fn available(&self) -> bool;
    /// Whether a search for a model request on `llm_provider` can
    /// authenticate; `None` means the provider declares no `ready()`.
    fn ready(&self, _llm_provider: Option<String>) -> Option<ReadyFuture> {
        None
    }
    fn search(
        &self,
        request: WebSearchRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<WebSearchResult, WebError>>;
}

/// A fetch-capable backend (`WebFetchProvider`).
pub trait WebFetchProvider: Send + Sync {
    fn id(&self) -> String;
    fn title(&self) -> Option<String> {
        None
    }
    fn description(&self) -> Option<Value> {
        None
    }
    fn available(&self) -> bool;
    fn ready(&self, _llm_provider: Option<String>) -> Option<ReadyFuture> {
        None
    }
    fn fetch(
        &self,
        request: WebFetchRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<WebFetchResult, WebError>>;
}

/// `web/providers-changed` (emit, payload-free). A listener's `Err` is
/// logged and does not stop later listeners or the mutation.
pub struct WebProvidersChanged;
impl Event for WebProvidersChanged {
    const NAME: &'static str = "web/providers-changed";
    type Listener = dyn Fn() -> Result<(), String> + Send + Sync;
}

/// Selection config (`WebRuntime.Config`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WebRuntimeConfig {
    pub search_provider: Option<String>,
    pub fetch_provider: Option<String>,
}

impl WebRuntimeConfig {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let field = |name: &str| -> Result<Option<String>, String> {
            match config.get(name) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::String(value)) => Ok(Some(value.clone())),
                Some(other) => Err(format!("expected string but got {other}")),
            }
        };
        if !(config.is_null() || config.is_object()) {
            return Err(format!("expected object but got {config}"));
        }
        Ok(Self {
            search_provider: field("searchProvider")?,
            fetch_provider: field("fetchProvider")?,
        })
    }
}

struct Registered<P: ?Sized> {
    token: u64,
    provider: Arc<P>,
}

/// The web access service (`ctx.web`).
pub struct WebRuntime {
    ctx: Context,
    config: WebRuntimeConfig,
    search_env: Option<String>,
    fetch_env: Option<String>,
    search: Mutex<Vec<Registered<dyn WebSearchProvider>>>,
    fetch: Mutex<Vec<Registered<dyn WebFetchProvider>>>,
    next: Mutex<u64>,
}

/// One picker entry (`WebProviderInfo`).
fn provider_info(id: String, title: Option<String>, description: Option<Value>) -> Value {
    let mut info = json!({"id": id});
    if let Some(title) = title {
        info["title"] = title.into();
    }
    if let Some(description) = description {
        info["description"] = description;
    }
    info
}

/// What `resolveProvider` needs from either provider kind.
trait Resolvable: Send + Sync {
    fn rid(&self) -> String;
    fn usable(&self) -> bool;
}

impl Resolvable for dyn WebSearchProvider {
    fn rid(&self) -> String {
        self.id()
    }
    fn usable(&self) -> bool {
        self.available()
    }
}

impl Resolvable for dyn WebFetchProvider {
    fn rid(&self) -> String {
        self.id()
    }
    fn usable(&self) -> bool {
        self.available()
    }
}

/// `resolveProvider`: the selected provider or the matching `WebError`.
fn resolve<P: Resolvable + ?Sized>(
    providers: &[Registered<P>],
    configured: Option<&str>,
    preferred: Option<&str>,
) -> Result<Arc<P>, WebError> {
    if let Some(configured) = configured {
        let provider = providers
            .iter()
            .find(|entry| entry.provider.rid() == configured)
            .ok_or_else(|| {
                WebError::new(
                    format!("configured web provider \"{configured}\" is not registered"),
                    "WEB_PROVIDER_CONFIGURED_MISSING",
                )
            })?;
        if !provider.provider.usable() {
            return Err(WebError::new(
                format!("configured web provider \"{configured}\" is registered but unavailable"),
                "WEB_PROVIDER_CONFIGURED_UNAVAILABLE",
            ));
        }
        return Ok(provider.provider.clone());
    }
    let usable: Vec<&Arc<P>> = providers
        .iter()
        .map(|entry| &entry.provider)
        .filter(|provider| provider.usable())
        .collect();
    if let Some(preferred) = usable
        .iter()
        .find(|provider| Some(provider.rid().as_str()) == preferred)
    {
        return Ok((*preferred).clone());
    }
    match usable.as_slice() {
        [] => Err(WebError::new(
            "no usable web provider is registered",
            "WEB_PROVIDER_UNAVAILABLE",
        )),
        [single] => Ok((*single).clone()),
        several => {
            let ids: Vec<String> = several.iter().map(|provider| provider.rid()).collect();
            Err(WebError::new(
                format!(
                    "multiple usable web providers are registered ({}); configure one explicitly",
                    ids.join(", ")
                ),
                "WEB_PROVIDER_AMBIGUOUS",
            ))
        }
    }
}

/// `capSources`: enforce `maxResults` on a search result.
fn cap_sources(mut result: WebSearchResult, max_results: Option<usize>) -> WebSearchResult {
    match max_results {
        Some(max) if result.sources.len() > max => {
            result.sources.truncate(max);
            result.truncated = true;
            result
        }
        _ => result,
    }
}

impl WebRuntime {
    pub fn new(ctx: &Context, config: WebRuntimeConfig) -> Arc<Self> {
        let env = &ctx.facts().env;
        Arc::new(Self {
            ctx: ctx.clone(),
            config,
            search_env: env.get("DSH_WEB_SEARCH_PROVIDER").cloned(),
            fetch_env: env.get("DSH_WEB_FETCH_PROVIDER").cloned(),
            search: Mutex::default(),
            fetch: Mutex::default(),
            next: Mutex::default(),
        })
    }

    fn token(&self) -> u64 {
        let mut next = self.next.lock().unwrap();
        *next += 1;
        *next
    }

    /// Register a search provider owned by `ctx`'s fiber.
    pub fn register_search_provider(
        self: &Arc<Self>,
        ctx: &Context,
        provider: Arc<dyn WebSearchProvider>,
    ) -> Result<Effect, WebError> {
        let token = self.token();
        {
            let store = self.search.lock().unwrap();
            let id = provider.id();
            if store.iter().any(|entry| entry.provider.id() == id) {
                return Err(duplicate(&id));
            }
        }
        // `ctx.effect(function* () { store.set(..); yield () => store.delete(..) })`:
        // the provider is stored only once its owner accepted the effect.
        let web = Arc::downgrade(self);
        let effect = ctx
            .effect(move || {
                if let Some(web) = web.upgrade() {
                    web.search.lock().unwrap().retain(|entry| entry.token != token);
                    web.emit_changed();
                }
            })
            .map_err(WebError::plain)?;
        self.search.lock().unwrap().push(Registered { token, provider });
        self.emit_changed();
        Ok(effect)
    }

    /// Register a fetch provider owned by `ctx`'s fiber.
    pub fn register_fetch_provider(
        self: &Arc<Self>,
        ctx: &Context,
        provider: Arc<dyn WebFetchProvider>,
    ) -> Result<Effect, WebError> {
        let token = self.token();
        {
            let store = self.fetch.lock().unwrap();
            let id = provider.id();
            if store.iter().any(|entry| entry.provider.id() == id) {
                return Err(duplicate(&id));
            }
        }
        // `ctx.effect(function* () { store.set(..); yield () => store.delete(..) })`:
        // the provider is stored only once its owner accepted the effect.
        let web = Arc::downgrade(self);
        let effect = ctx
            .effect(move || {
                if let Some(web) = web.upgrade() {
                    web.fetch.lock().unwrap().retain(|entry| entry.token != token);
                    web.emit_changed();
                }
            })
            .map_err(WebError::plain)?;
        self.fetch.lock().unwrap().push(Registered { token, provider });
        self.emit_changed();
        Ok(effect)
    }

    /// `listProviders()`: every registered provider per capability.
    pub fn list_providers(&self) -> Value {
        let search: Vec<Value> = self
            .search
            .lock()
            .unwrap()
            .iter()
            .map(|entry| {
                let p = &entry.provider;
                provider_info(p.id(), p.title(), p.description())
            })
            .collect();
        let fetch: Vec<Value> = self
            .fetch
            .lock()
            .unwrap()
            .iter()
            .map(|entry| {
                let p = &entry.provider;
                provider_info(p.id(), p.title(), p.description())
            })
            .collect();
        json!({"search": search, "fetch": fetch})
    }

    fn emit_changed(&self) {
        for listener in self.ctx.listeners::<WebProvidersChanged>() {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener()));
            let failure = match outcome {
                Ok(Ok(())) => continue,
                Ok(Err(error)) => error,
                Err(_) => "listener panicked".to_owned(),
            };
            self.ctx.warn("web: a web/providers-changed listener failed");
            self.ctx.warn(failure);
        }
    }

    fn select_search(&self, llm_provider: Option<&str>) -> Result<Arc<dyn WebSearchProvider>, WebError> {
        let configured = self
            .config
            .search_provider
            .as_deref()
            .or(self.search_env.as_deref());
        let preferred = if llm_provider.is_some_and(|route| DEEPSEEK_MODEL_ROUTES.contains(&route)) {
            DEEPSEEK_ROUTE_SEARCH_PROVIDER
        } else {
            OTHER_ROUTE_SEARCH_PROVIDER
        };
        resolve(&self.search.lock().unwrap(), configured, Some(preferred))
    }

    fn select_fetch(&self) -> Result<Arc<dyn WebFetchProvider>, WebError> {
        let configured = self
            .config
            .fetch_provider
            .as_deref()
            .or(self.fetch_env.as_deref());
        resolve(&self.fetch.lock().unwrap(), configured, None)
    }

    /// `search(request, signal)`: the selected provider's result, capped.
    pub async fn search(
        &self,
        request: WebSearchRequest,
        signal: Option<Signal>,
    ) -> Result<WebSearchResult, WebError> {
        let provider = self.select_search(request.llm_provider.as_deref())?;
        let max = request.max_results;
        let result = provider.search(request, signal).await?;
        Ok(cap_sources(result, max))
    }

    /// `searchReady(llmProvider)`: false only when the provider `search()`
    /// would select says it cannot authenticate.
    pub async fn search_ready(&self, llm_provider: Option<&str>) -> Result<bool, String> {
        let Ok(provider) = self.select_search(llm_provider) else {
            // The operation surfaces the same failure when called.
            return Ok(true);
        };
        match provider.ready(llm_provider.map(str::to_owned)) {
            None => Ok(true),
            Some(ready) => ready.await,
        }
    }

    /// `fetch(request, signal)` through the selected provider.
    pub async fn fetch(
        &self,
        request: WebFetchRequest,
        signal: Option<Signal>,
    ) -> Result<WebFetchResult, WebError> {
        self.select_fetch()?.fetch(request, signal).await
    }

    /// `fetchReady(llmProvider)`.
    pub async fn fetch_ready(&self, llm_provider: Option<&str>) -> Result<bool, String> {
        let Ok(provider) = self.select_fetch() else {
            return Ok(true);
        };
        match provider.ready(llm_provider.map(str::to_owned)) {
            None => Ok(true),
            Some(ready) => ready.await,
        }
    }
}

fn duplicate(id: &str) -> WebError {
    WebError::new(
        format!("a web provider with id \"{id}\" is already registered"),
        "WEB_DUPLICATE_PROVIDER",
    )
}

/// The `web` Remote namespace: `listProviders`.
struct Remote(std::sync::Weak<WebRuntime>);

impl ServiceBridge for Remote {
    fn call(
        &self,
        _caller: Context,
        method: String,
        _args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let web = self.0.upgrade();
        Box::pin(async move {
            match (method.as_str(), web) {
                ("listProviders", Some(web)) => Ok(web.list_providers()),
                ("listProviders", None) => Err("the web service is unavailable".into()),
                _ => Err(format!("{method}() is not available to JavaScript plugins")),
            }
        })
    }
}

/// `@deepseek-ai/dsh-web`.
pub struct WebPlugin;

impl Plugin for WebPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-web"
    }
    fn inject(&self) -> Inject {
        Inject::required(&[])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let web = WebRuntime::new(ctx, WebRuntimeConfig::parse(&config)?);
        let bridge = Arc::new(Remote(Arc::downgrade(&web)));
        ctx.provide("web", web, Some(bridge))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;
