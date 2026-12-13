//! packages/llm/llm-deepseek/src/{host,adapter}.ts: `registerDeepSeekProvider` and the
//! `DeepSeekAdapter` over the existing Messages transport ([`crate::deepseek_messages`]).
//!
//! One adapter serves one route. Every operation re-reads the route's connection
//! (`options()`), so a configuration change reaches the next request without
//! re-registration; the resolved retry policy travels on each `model_info`.
use super::config::{model_info, Connection};
use super::listed_catalog::{refuse_listed_model, Refusal};
use super::listing_cache::{Dependencies, ModelListingCache};
use super::{LlmError, LlmModelsUpdated};
use crate::deepseek_messages::{
    prepare_messages, CredentialKind, GenerateOptions as MessagesOptions, MessagesClient, MessagesCredential,
    MessagesRequest, MessagesRoute, MessagesStream, PreparedMessages, ProviderFailure, RequestImages, ToolDefinition,
};
use crate::plugin_host::registries::llm::{Adapter, BoxStream, ChunkStream, GenerateOptions, Llm, ModelInfo};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::core::{DeepseekApiExtensions, ExtensionHeaderRequest, ExtensionRequest};
use crate::wire::WireText;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One operation's connection: the protocol settings and the catalog refusals resolved
/// with them (both routes' `OfficialConnection` / `AccountConnection`).
#[derive(Clone, Debug)]
pub struct RouteConnection {
    pub protocol: Connection,
    pub refusals: HashMap<String, Refusal>,
    /// The API-key route's credential reference of the same generation.
    pub api_key_env: Option<String>,
}

/// Classify a request failure with the credential it carried (`onRequestError`).
pub type OnRequestError = Arc<dyn Fn(LlmError) -> BoxFuture<'static, LlmError> + Send + Sync>;

/// `DeepSeekRequestAuth`.
#[derive(Clone)]
pub struct RequestAuth {
    pub headers: Vec<(String, String)>,
    pub revoked: Option<Signal>,
    pub on_request_error: Option<OnRequestError>,
}

/// The provider-owned hooks of `registerDeepSeekProvider` (`DeepSeekAdapterOptions`).
#[derive(Clone)]
pub struct ProviderHooks {
    /// `providerName`.
    pub provider_name: &'static str,
    /// `options()`: the current connection, without I/O.
    pub options: Arc<dyn Fn() -> Result<RouteConnection, String> + Send + Sync>,
    /// `connect(signal)`: the connection of one prepared call (may await a listing load).
    pub connect: Arc<dyn Fn(Signal) -> BoxFuture<'static, Result<RouteConnection, LlmError>> + Send + Sync>,
    /// `resolveAuth(connection, endpoint)`.
    pub resolve_auth: Arc<dyn Fn(RouteConnection, String) -> BoxFuture<'static, Result<Option<RequestAuth>, LlmError>> + Send + Sync>,
    /// `missingCredential(connection, provider)`.
    pub missing_credential: Arc<dyn Fn(&RouteConnection, &str) -> LlmError + Send + Sync>,
    /// `discoverModels(provider)`.
    pub discover_models: Arc<dyn Fn(String) -> BoxFuture<'static, Result<Vec<Value>, String>> + Send + Sync>,
}

/// The decoded chunks of one Messages response.
pub trait MessagesSource: Send {
    fn next(&mut self) -> BoxFuture<'_, Result<Option<Value>, ProviderFailure>>;
}

/// The HTTP exchange of one Messages request (`fetch` + `parseSse` + `translate`); a seam
/// so tests drive the adapter without network I/O.
pub trait MessagesTransport: Send + Sync {
    fn open(&self, exchange: Exchange) -> Result<Box<dyn MessagesSource>, ProviderFailure>;
}

/// What the transport sends.
pub struct Exchange {
    pub base_url: String,
    pub idle_ms: f64,
    pub payload: PreparedMessages,
    pub session_id: Option<String>,
    pub user_id: Arc<str>,
    pub compaction: bool,
    pub headers: HeaderMap,
    pub credential: HeaderMap,
    pub revoked: Option<Signal>,
    pub cancellation: Signal,
}

/// The production transport: [`MessagesClient`] per base URL and idle timeout.
#[derive(Default)]
pub struct HttpTransport {
    client: Mutex<Option<(String, u64, Arc<MessagesClient>)>>,
}

struct HttpSource(MessagesStream);

impl MessagesSource for HttpSource {
    fn next(&mut self) -> BoxFuture<'_, Result<Option<Value>, ProviderFailure>> {
        Box::pin(async move {
            let chunk = self.0.next_chunk().await?;
            Ok(chunk.map(|chunk| serde_json::to_value(chunk).unwrap_or(Value::Null)))
        })
    }
}

impl MessagesTransport for HttpTransport {
    fn open(&self, exchange: Exchange) -> Result<Box<dyn MessagesSource>, ProviderFailure> {
        let idle = exchange.idle_ms.to_bits();
        let client = {
            let mut cached = self.client.lock().unwrap();
            match &*cached {
                Some((base, at, client)) if *base == exchange.base_url && *at == idle => client.clone(),
                _ => {
                    let client = Arc::new(MessagesClient::new(
                        &exchange.base_url,
                        Duration::from_secs_f64(exchange.idle_ms / 1000.0).max(Duration::from_nanos(1)),
                    )?);
                    *cached = Some((exchange.base_url.clone(), idle, client.clone()));
                    client
                }
            }
        };
        let credential =
            MessagesCredential::new(&exchange.base_url, CredentialKind::ApiKey, exchange.credential, exchange.revoked)?;
        let stream = client.stream(
            MessagesRequest {
                session_id: exchange.session_id.as_deref(),
                user_id: &exchange.user_id,
                payload: &exchange.payload,
                compaction: exchange.compaction,
                additional_headers: exchange.headers,
            },
            credential,
            Some(exchange.cancellation),
        )?;
        Ok(Box::new(HttpSource(stream)))
    }
}

/// Warn once per key (`degradedReplays`, `omittedRoutes`, `unacceptedRoutes`).
#[derive(Default)]
struct Once(Mutex<HashSet<String>>);
impl Once {
    fn first(&self, key: String) -> bool {
        self.0.lock().unwrap().insert(key)
    }
}

/// `DeepSeekAdapter`.
pub struct DeepSeekAdapter {
    ctx: Context,
    hooks: ProviderHooks,
    transport: Arc<dyn MessagesTransport>,
    user_id: Arc<str>,
    degraded: Arc<Once>,
    unaccepted: Arc<Once>,
}

impl DeepSeekAdapter {
    pub fn new(ctx: &Context, hooks: ProviderHooks, transport: Arc<dyn MessagesTransport>) -> Self {
        Self {
            ctx: ctx.clone(),
            hooks,
            transport,
            user_id: crate::deepseek_messages::anonymous_user_id(&ctx.facts().home),
            degraded: Arc::default(),
            unaccepted: Arc::default(),
        }
    }
}

impl Adapter for DeepSeekAdapter {
    /// `resolveModel` over the current connection (`options()`, no listing load).
    fn model_info(&self, _provider: &str, model: &str) -> Result<ModelInfo, String> {
        Ok(model_info(&(self.hooks.options)()?.protocol, model))
    }

    fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
        (self.hooks.discover_models)(provider.to_owned())
    }

    fn stream(&self, options: GenerateOptions) -> BoxStream {
        let call = Call {
            ctx: self.ctx.clone(),
            hooks: self.hooks.clone(),
            transport: self.transport.clone(),
            user_id: self.user_id.clone(),
            degraded: self.degraded.clone(),
            unaccepted: self.unaccepted.clone(),
            options,
        };
        Box::new(CallStream { state: CallState::Start(Box::new(call)) })
    }
}

struct Call {
    ctx: Context,
    hooks: ProviderHooks,
    transport: Arc<dyn MessagesTransport>,
    user_id: Arc<str>,
    degraded: Arc<Once>,
    unaccepted: Arc<Once>,
    options: GenerateOptions,
}

enum CallState {
    Start(Box<Call>),
    Streaming { source: Box<dyn MessagesSource>, accept: Option<Acceptance>, auth: Option<RequestAuth>, caller: Signal },
    Done,
}

/// The post-2xx commit of one request's extensions.
struct Acceptance {
    ctx: Context,
    prepared: Option<crate::plugins::core::PreparedExtensions>,
    session_id: String,
    route: String,
    unaccepted: Arc<Once>,
}

impl Acceptance {
    async fn run(self) {
        let mut failure = None;
        if let Some(prepared) = &self.prepared {
            if let Err(error) = prepared.accept().await {
                failure = Some(error);
            }
        }
        if let Some(extensions) = self.ctx.get::<DeepseekApiExtensions>("deepseekLlmApiExtensions") {
            if let Err(error) = extensions.accept(&self.session_id) {
                failure.get_or_insert(error);
            }
        }
        if let Some(error) = failure {
            if self.unaccepted.first(self.route.clone()) {
                self.ctx.warn(format!(
                    "llm-deepseek: route \"{}\" request extension acceptance failed; contributors resend on a later request: {error}",
                    self.route
                ));
            }
        }
    }
}

struct CallStream {
    state: CallState,
}

fn str_field<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str)
}

/// Whether the request history carries an image block.
fn has_image(messages: &[Value]) -> bool {
    messages.iter().any(|message| {
        message["content"].as_array().is_some_and(|content| content.iter().any(|block| block["type"] == "image"))
    })
}

impl Call {
    /// Everything before the HTTP exchange: connection, admission, credential, request body.
    /// `Err(Prepare)`: `prepareCall` (connect, admission) failed before `generate`, so the
    /// runtime's `adapterFailureChunk` reports it; `Err(Request)` failed inside `generate`.
    async fn open(self) -> Result<(Box<dyn MessagesSource>, Acceptance, Option<RequestAuth>), Failed> {
        let options = &self.options;
        let caller = options.signal.clone();
        if *caller.borrow() {
            return Err(Failed::Request(LlmError::new("DeepSeek Messages request aborted", "ABORTED"), None));
        }
        let connection = (self.hooks.connect)(caller.clone()).await.map_err(Failed::Prepare)?;
        refuse_listed_model(&options.model, connection.refusals.get(&options.model)).map_err(Failed::Prepare)?;
        let protocol = connection.protocol.clone();
        let messages: Vec<Value> = options.body["messages"].as_array().cloned().unwrap_or_default();
        let configured = protocol.models.iter().find(|entry| entry.id == options.model).cloned();
        let accepts_images = configured
            .as_ref()
            .and_then(|entry| entry.input_modalities.as_ref())
            .is_some_and(|modalities| modalities.iter().any(|m| m == "image"));
        if accepts_images && has_image(&messages) {
            // Known difference: request images need the attachments store bridge (spine ask).
            return Err(Failed::Request(
                LlmError::new(
                    "llm-deepseek: request images are not supported on this plugin-host route yet",
                    "INVALID_REQUEST",
                ),
                None,
            ));
        }
        // The idle watchdog of `generate` also bounds credential release and extension
        // preparation; the transport keeps its own idle window per demand from here on.
        let idle = Duration::from_secs_f64(protocol.stream_idle_timeout_ms / 1000.0).max(Duration::from_millis(1));
        let request = async {
            let auth = (self.hooks.resolve_auth)(connection.clone(), protocol.base_url.clone())
                .await
                .map_err(|error| Failed::Request(error, None))?;
            let Some(auth) = auth else {
                return Err(Failed::Request((self.hooks.missing_credential)(&connection, &options.provider), None));
            };
            match self.request(&protocol, configured.as_ref(), &messages, &auth).await {
                Ok((source, acceptance)) => Ok((source, acceptance, Some(auth))),
                Err(error) => Err(Failed::Request(error, Some(auth))),
            }
        };
        match tokio::time::timeout(idle, request).await {
            Ok(outcome) => outcome,
            Err(_) => Err(Failed::Request(LlmError::new(IDLE_TIMEOUT, "TIMEOUT"), None)),
        }
    }

    async fn request(
        &self,
        protocol: &Connection,
        configured: Option<&super::config::CatalogModel>,
        messages: &[Value],
        auth: &RequestAuth,
    ) -> Result<(Box<dyn MessagesSource>, Acceptance), LlmError> {
        let options = &self.options;
        let body = &options.body;
        let history: Vec<Box<RawValue>> = messages
            .iter()
            .map(serde_json::value::to_raw_value)
            .collect::<Result<_, _>>()
            .map_err(|error| LlmError::foreign(error.to_string()))?;
        let history: Vec<&RawValue> = history.iter().map(Box::as_ref).collect();
        let tool_values: Vec<Value> = body["tools"].as_array().cloned().unwrap_or_default();
        let mut names = Vec::new();
        let mut descriptions = Vec::new();
        let mut parameters = Vec::new();
        for tool in &tool_values {
            names.push(WireText::from(str_field(tool, "name").unwrap_or_default()));
            descriptions.push(WireText::from(str_field(tool, "description").unwrap_or_default()));
            parameters.push(
                serde_json::value::to_raw_value(&tool["parameters"]).map_err(|error| LlmError::foreign(error.to_string()))?,
            );
        }
        let tools: Vec<ToolDefinition<'_>> = (0..tool_values.len())
            .map(|index| ToolDefinition {
                name: &names[index],
                description: &descriptions[index],
                parameters: &parameters[index],
                defer_loading: tool_values[index]["deferLoading"] == Value::Bool(true),
            })
            .collect();
        let system = str_field(body, "system").map(WireText::from);
        let stop: Option<Vec<WireText>> =
            body["stop"].as_array().map(|stop| stop.iter().filter_map(Value::as_str).map(WireText::from).collect());
        let generate = MessagesOptions {
            model: &options.model,
            reasoning_effort: str_field(body, "reasoningEffort"),
            system: system.as_ref(),
            max_tokens: body["maxTokens"].as_u64(),
            temperature: body["temperature"].as_f64(),
            stop: stop.as_deref(),
            tools: (!tool_values.is_empty() || body.get("tools").is_some()).then_some(&tools[..]),
        };
        let route = MessagesRoute {
            default_max_tokens: protocol.max_tokens as u64,
            model_max_tokens: configured.and_then(|entry| entry.max_tokens).map(|limit| limit as u64),
            default_reasoning_effort: protocol.reasoning_effort.as_deref(),
            thinking_disabled: protocol.thinking.as_deref() == Some("disabled"),
            system_updates_in_history: configured.is_some_and(|entry| entry.system_prompt_update.is_some()),
        };
        let images = RequestImages { text_only: true, ..RequestImages::default() };
        let route_name = format!("{}/{}", options.provider, options.model);
        let ctx = self.ctx.clone();
        let degraded = self.degraded.clone();
        let mut payload = prepare_messages(generate, &route, &history, &images, |_| None, |reason| {
            if degraded.first(format!("{route_name}\u{0}{reason}")) {
                ctx.warn(format!(
                    "llm-deepseek: unusable Messages replay state on assistant history for route \"{route_name}\"; sending provider-neutral content ({reason})"
                ));
            }
        })?;
        let session_id = (!options.session_id.is_empty()).then(|| options.session_id.clone());
        let purpose = str_field(body, "purpose").map(str::to_owned);
        let extensions = self.ctx.get::<DeepseekApiExtensions>("deepseekLlmApiExtensions");
        let mut prepared = None;
        let mut extra = HeaderMap::new();
        if let Some(extensions) = &extensions {
            let base: Map<String, Value> =
                serde_json::from_str(payload.body().get()).map_err(|error| LlmError::foreign(error.to_string()))?;
            let fields = extensions
                .prepare(ExtensionRequest {
                    session_id: session_id.clone(),
                    purpose: purpose.clone(),
                    body: base.clone(),
                    signal: options.signal.clone(),
                })
                .await
                .map_err(|error| {
                    LlmError::new(format!("DeepSeek request extension preparation failed: {error}"), "REQUEST_EXTENSION")
                })?;
            if let Some(field) = fields.fields.keys().find(|field| base.contains_key(*field)) {
                return Err(LlmError::new(
                    format!("DeepSeek request extension field {} collides with the base request", Value::from(field.clone())),
                    "REQUEST_EXTENSION",
                ));
            }
            if !fields.fields.is_empty() {
                let mut merged = base;
                merged.extend(fields.fields.clone());
                let raw = serde_json::value::to_raw_value(&merged).map_err(|error| LlmError::foreign(error.to_string()))?;
                payload.replace_body(raw);
            }
            prepared = Some(fields);
            let request = ExtensionHeaderRequest { session_id: session_id.clone(), purpose: purpose.clone() };
            for (name, value) in extensions.headers(&request) {
                if let (Ok(name), Ok(value)) = (HeaderName::from_bytes(name.as_bytes()), HeaderValue::from_str(&value)) {
                    extra.insert(name, value);
                }
            }
        }
        let mut credential = HeaderMap::new();
        for (name, value) in &auth.headers {
            let name = HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| LlmError::new("Invalid DeepSeek credential header", "INVALID_CREDENTIAL"))?;
            let value = HeaderValue::from_str(value)
                .map_err(|_| LlmError::new("Invalid DeepSeek credential header", "INVALID_CREDENTIAL"))?;
            credential.append(name, value);
        }
        // The request ends with its credential: a withdrawn one is not sent.
        if *options.signal.borrow() || auth.revoked.as_ref().is_some_and(|revoked| *revoked.borrow()) {
            return Err(LlmError::new("DeepSeek Messages request aborted", "ABORTED"));
        }
        let source = self.transport.open(Exchange {
            base_url: protocol.base_url.clone(),
            idle_ms: protocol.stream_idle_timeout_ms,
            payload,
            session_id: session_id.clone(),
            user_id: self.user_id.clone(),
            compaction: purpose.as_deref() == Some("compaction"),
            headers: extra,
            credential,
            revoked: auth.revoked.clone(),
            cancellation: options.signal.clone(),
        })?;
        Ok((
            source,
            Acceptance {
                ctx: self.ctx.clone(),
                prepared,
                session_id: options.session_id.clone(),
                route: format!("{}/{}", options.provider, options.model),
                unaccepted: self.unaccepted.clone(),
            },
        ))
    }
}

/// A failed call: before `generate` (`prepareCall`) or inside it, with the credential it
/// carried.
enum Failed {
    Prepare(LlmError),
    Request(LlmError, Option<RequestAuth>),
}

/// The idle watchdog's failure text (adapter.ts, and `MessagesStream`'s idle window).
const IDLE_TIMEOUT: &str = "DeepSeek Messages stream idle timeout";

/// The idle watchdog's failure (`timeoutOf(watchdog.signal, 'MESSAGES_IDLE')`).
fn idle_timeout(error: &LlmError) -> bool {
    error.code == "TIMEOUT" && error.message == IDLE_TIMEOUT
}

/// Apply the credential's classification (`auth.onRequestError`), then the generator's
/// catch: the idle watchdog's timeout wins, then a caller abort is `ABORTED`.
async fn classify(error: LlmError, auth: Option<&RequestAuth>, caller: &Signal) -> LlmError {
    let error = match auth.and_then(|auth| auth.on_request_error.clone()) {
        Some(map) => map(error).await,
        None => error,
    };
    if *caller.borrow() && !idle_timeout(&error) {
        return LlmError::new("DeepSeek Messages request aborted", "ABORTED");
    }
    error
}

/// The terminal chunk of a failed call (`adapterFailureChunk(error, signal)`).
async fn failure_chunk(failed: Failed, caller: &Signal) -> Value {
    match failed {
        Failed::Prepare(error) => {
            let kind = if *caller.borrow() || error.code == "ABORTED" { "aborted" } else { "error" };
            serde_json::json!({"type": "finish", "reason": {"kind": kind, "failure": error.failure()}})
        }
        Failed::Request(error, auth) => classify(error, auth.as_ref(), caller).await.chunk(),
    }
}

impl ChunkStream for CallStream {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            loop {
                match std::mem::replace(&mut self.state, CallState::Done) {
                    CallState::Done => return None,
                    CallState::Start(call) => {
                        let caller = call.options.signal.clone();
                        match call.open().await {
                            Ok((source, accept, auth)) => {
                                self.state = CallState::Streaming { source, accept: Some(accept), auth, caller };
                            }
                            Err(failed) => return Some(failure_chunk(failed, &caller).await),
                        }
                    }
                    CallState::Streaming { mut source, mut accept, auth, caller } => match source.next().await {
                        Ok(chunk) => {
                            // The first decoded chunk follows the 2xx answer: commit the extensions.
                            if let Some(acceptance) = accept.take() {
                                acceptance.run().await;
                            }
                            let Some(chunk) = chunk else { return None };
                            let failed = chunk["type"] == "finish" && matches!(chunk["reason"]["kind"].as_str(), Some("error" | "aborted"));
                            if failed {
                                let failure = &chunk["reason"]["failure"];
                                let error = LlmError {
                                    message: failure["message"].as_str().unwrap_or_default().to_owned(),
                                    code: failure["code"].as_str().unwrap_or("UNKNOWN").to_owned(),
                                    status: failure["status"].as_u64().map(|status| status as u16),
                                    request_id: failure["requestId"].as_str().map(str::to_owned),
                                    provider_retry_after_ms: failure["providerRetryAfterMs"].as_f64(),
                                    name: "LlmError",
                                };
                                return Some(classify(error, auth.as_ref(), &caller).await.chunk());
                            }
                            self.state = CallState::Streaming { source, accept, auth, caller };
                            return Some(chunk);
                        }
                        Err(failure) => {
                            return Some(classify(failure.into(), auth.as_ref(), &caller).await.chunk());
                        }
                    },
                }
            }
        })
    }
}

/// `createModelListingCache(ctx, owner, provider, dependencies)`: diagnostics on stderr,
/// `llm/models-updated` on a change, disposed with the provider.
pub fn create_model_listing_cache(
    ctx: &Context,
    owner: &'static str,
    provider: &'static str,
    settings: Arc<dyn Fn() -> Result<Option<super::config::ListingSettings>, String> + Send + Sync>,
    credential: super::listing_cache::CredentialFn,
    load: Option<super::listing_cache::LoadFn>,
) -> Result<Arc<ModelListingCache>, String> {
    let tag = format!("[{owner}]");
    let warn_tag = tag.clone();
    let emitter = ctx.clone();
    let cache = ModelListingCache::new(Dependencies {
        settings,
        credential,
        load: load.unwrap_or_else(|| {
            Arc::new(|url, headers, timeout, signal| {
                Box::pin(async move { super::listing::request_model_listing(&url, &headers, timeout, signal).await })
            })
        }),
        now: Arc::new(|| crate::plugins::now_ms() as f64),
        info: Arc::new(move |message| eprintln!("{tag} {message}")),
        warn: Arc::new(move |message| eprintln!("{warn_tag} {message}")),
        changed: Arc::new(move || {
            for listener in emitter.listeners::<LlmModelsUpdated>() {
                listener(provider);
            }
            Ok(())
        }),
    });
    let disposing = cache.clone();
    ctx.effect_async(move || Box::pin(async move { disposing.dispose().await }))?;
    Ok(cache)
}

/// `registerDeepSeekProvider(ctx, provider, dependencies)`: register the adapter for the
/// route. The retry policy is read per call from `options()` (the original re-registers
/// on a volatile change to republish it).
pub fn register_deepseek_provider(
    ctx: &Context,
    provider: &str,
    hooks: ProviderHooks,
    transport: Arc<dyn MessagesTransport>,
) -> Result<(), String> {
    let llm = ctx.get::<Llm>("llm").ok_or("llm-deepseek: the llm service is unavailable")?;
    let adapter = Arc::new(DeepSeekAdapter::new(ctx, hooks, transport));
    llm.register_adapter(ctx, vec![provider.to_owned()], adapter)?;
    Ok(())
}

#[cfg(test)]
#[path = "provider_tests.rs"]
mod tests;
