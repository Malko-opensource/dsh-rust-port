//! The `llm` service (packages/llm/llm): provider adapters and the
//! `llm/stream` waterfall around every model call.
//!
//! Chunks are the original `StreamChunk` JSON objects. A stream is pulled one
//! chunk at a time; adapter failures become one terminal `finish` chunk with
//! an `error` or `aborted` reason, as `adapterFailureChunk` does.
use super::Signal;
use crate::plugin_host::{BoxFuture, Context, Effect, Event};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// A pull-based chunk stream.
pub trait ChunkStream: Send {
    /// The next chunk; `None` ends the stream.
    fn next(&mut self) -> BoxFuture<'_, Option<Value>>;
}

pub type BoxStream = Box<dyn ChunkStream>;

/// One model call (`GenerateOptions`): provider, model, call config,
/// messages and tools, as the request waterfall left them.
#[derive(Clone)]
pub struct GenerateOptions {
    pub provider: String,
    pub model: String,
    /// The whole options object as the original serializes it.
    pub body: Value,
    pub session_id: String,
    pub signal: Signal,
}

/// What an adapter reports about one model (`LlmResolvedModelInfo`).
#[derive(Clone, Debug, Default)]
pub struct ModelInfo {
    pub context_window: Option<u64>,
    /// `toolUpdate`: `unsupported`, `in-history` or `addition-only`.
    pub tool_update: Option<String>,
    pub system_updates_in_history: bool,
    /// Adapter defaults for the call config.
    pub defaults: Value,
    /// The registration's resolved retry policy (`retryPolicy`), if any.
    pub retry_policy: Option<Value>,
    /// `inputModalities` (`text`, `image`, ...), when the adapter declares them.
    pub input_modalities: Option<Vec<String>>,
    /// `defaultMaxTokens`: materialized when a call omits `maxTokens`.
    pub default_max_tokens: Option<u64>,
    /// `reasoning`: the selectable efforts; `None` when the model has none.
    pub reasoning: Option<ReasoningInfo>,
}

/// `LlmModelReasoningInfo`: effort ids from least to greatest, and the
/// effort materialized when a call omits one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReasoningInfo {
    pub efforts: Vec<String>,
    pub default_effort: Option<String>,
}

/// `LlmCallConfig` request controls (ask 19): the route plus optional
/// `reasoningEffort` and `maxTokens`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallConfig {
    pub provider: String,
    pub model: String,
    pub reasoning_effort: Option<String>,
    pub max_tokens: Option<u64>,
}

/// An `LlmError` (or the abort) of the catalog and call-config queries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LlmFailure {
    /// `NO_ADAPTER`, `UNSUPPORTED_REASONING_EFFORT`, `INVALID_CATALOG`,
    /// `MODEL_INFO_FAILED` (an adapter's own failure) or `ABORTED`.
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for LlmFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl LlmFailure {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

pub trait Adapter: Send + Sync {
    fn model_info(&self, provider: &str, model: &str) -> Result<ModelInfo, String>;
    fn stream(&self, options: GenerateOptions) -> BoxStream;
    /// Route-owned request-image pricing (`imageRequestPricing`, ask 14);
    /// synchronous and without I/O. The default declares none.
    fn image_request_pricing(
        &self,
        _provider: &str,
        _model: &str,
    ) -> Option<Box<dyn ImageRequestPricing>> {
        None
    }
    /// `listModels(provider)`: the route's catalog, `LlmModelInfo` objects
    /// (`provider`, `id`, `name`, optional `description`, `inputModalities`,
    /// `badge`). The default lists none.
    fn list_models(&self, _provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

/// `LlmImageRequestPricing`.
pub trait ImageRequestPricing {
    /// One price (`LlmImageRequestPrice`) per image occurrence, aligned by
    /// index with `images` (surface image blocks in request order).
    fn price_images(&self, images: &[Value]) -> Vec<Value>;
}

/// Resolves a durable file reference to the read-only path the current
/// execution environment can read (`fileReadPath`).
pub type FileReadPath = Arc<dyn Fn(&Value) -> Option<String> + Send + Sync>;

/// `fileHandleText(ref, readonlyPath)` (llm content.ts): the text one file
/// occurrence contributes to a provider request.
pub fn file_handle_text(file: &Value, readonly_path: Option<&str>) -> String {
    let quoted = |text: &str| serde_json::to_string(text).unwrap_or_default();
    let id = file["attachmentId"].as_str().unwrap_or_default();
    let digest: String = id.chars().skip("sha256:".len()).take(8).collect();
    let bytes = match &file["bytes"] {
        Value::Number(number) => number
            .as_f64()
            .map_or_else(|| number.to_string(), crate::scalar_ops::number_text),
        other => other.to_string(),
    };
    let identity = format!(
        "File {} ({bytes} bytes, sha256:{digest})",
        quoted(file["name"].as_str().unwrap_or_default())
    );
    match readonly_path {
        None => format!("[{identity} was uploaded, but the current execution environment cannot access a readable path. Report that limitation if its contents are needed; do not claim to have read it.]"),
        Some(path) => format!("[{identity}: verbatim read-only copy saved at {}. Read that path with your file tools when its contents are needed; copy it to a writable location before modifying it. When delegating file work, include this saved path in the delegation prompt; only subagents sharing this execution environment can read it.]", quoted(path)),
    }
}

pub type StreamNext = Box<dyn FnOnce() -> BoxStream + Send>;

/// `llm/stream` (waterfall): listeners may observe, replace or wrap the stream.
pub struct LlmStream;
impl Event for LlmStream {
    const NAME: &'static str = "llm/stream";
    type Listener = dyn Fn(Arc<GenerateOptions>, StreamNext) -> BoxStream + Send + Sync;
}

/// A stream that yields fixed chunks.
pub struct Chunks(pub std::collections::VecDeque<Value>);

impl ChunkStream for Chunks {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        let item = self.0.pop_front();
        Box::pin(async move { item })
    }
}

/// The `type` of the chunk that throws out of an `llm/stream` waterfall.
const THROWN: &str = "llm/stream-thrown";

/// The error channel of `llm/stream` middleware: a stream that ends with
/// this chunk throws `message` out of the stream (the original's rejected
/// iteration), instead of finishing the attempt with a provider failure.
/// The agent loop settles the started attempt and fails the turn with it,
/// without `agent/request-error`. Wrapping middleware passes it on as any
/// other chunk.
pub fn thrown_chunk(message: &str) -> Value {
    json!({"type": THROWN, "message": message})
}

/// The message of a [`thrown_chunk`].
pub fn thrown_error(chunk: &Value) -> Option<String> {
    (chunk["type"] == THROWN).then(|| chunk["message"].as_str().unwrap_or_default().to_owned())
}

/// The terminal chunk for an adapter failure.
pub fn failure_chunk(message: &str, code: &str, aborted: bool) -> Value {
    let failure = json!({"message": message, "code": code});
    json!({
        "type": "finish",
        "reason": if aborted {
            json!({"kind": "aborted", "failure": failure})
        } else {
            json!({"kind": "error", "failure": failure})
        },
    })
}

struct Registration {
    id: u64,
    providers: Vec<String>,
    adapter: Arc<dyn Adapter>,
}

#[derive(Default)]
pub struct Llm {
    adapters: Mutex<Vec<Registration>>,
    next: Mutex<u64>,
    file_read_path: Mutex<Option<FileReadPath>>,
}

impl Llm {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Register `adapter` for `providers`; a later registration of a route
    /// shadows an earlier one until it is withdrawn.
    pub fn register_adapter(
        self: &Arc<Self>,
        ctx: &Context,
        providers: Vec<String>,
        adapter: Arc<dyn Adapter>,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        self.adapters.lock().unwrap().push(Registration {
            id,
            providers,
            adapter,
        });
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.adapters.lock().unwrap().retain(|entry| entry.id != id);
            }
        })
    }

    fn adapter(&self, provider: &str) -> Result<Arc<dyn Adapter>, String> {
        self.adapters
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|entry| entry.providers.iter().any(|known| known == provider))
            .map(|entry| entry.adapter.clone())
            .ok_or_else(|| format!("no LLM adapter is registered for provider \"{provider}\""))
    }

    /// `llm.imageRequestPricing(provider, model)` (ask 14): `None` when the
    /// route is unregistered or declares none (callers price durable history
    /// whose route may be gone).
    pub fn image_request_pricing(
        &self,
        provider: &str,
        model: &str,
    ) -> Option<Box<dyn ImageRequestPricing>> {
        self.adapter(provider)
            .ok()?
            .image_request_pricing(provider, model)
    }

    /// `llm.fileRequestText(ref)` (ask 14): the handle text one durable
    /// file occurrence contributes to every request here.
    pub fn file_request_text(&self, file: &Value) -> String {
        let resolver = self.file_read_path.lock().unwrap().clone();
        let path = resolver.and_then(|resolve| resolve(file));
        file_handle_text(file, path.as_deref())
    }

    /// Install the attachments/fs path mapping that `fileRequestText`
    /// consults (the original reads `attachments.fileHostPath` and
    /// `fs.processPathFromHostPath`); withdrawn with `ctx`.
    pub fn set_file_read_path(
        self: &Arc<Self>,
        ctx: &Context,
        resolve: FileReadPath,
    ) -> Result<Effect, String> {
        *self.file_read_path.lock().unwrap() = Some(resolve);
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                *this.file_read_path.lock().unwrap() = None;
            }
        })
    }

    pub fn has_provider(&self, provider: &str) -> bool {
        self.adapter(provider).is_ok()
    }

    pub fn model_info(&self, provider: &str, model: &str) -> Result<ModelInfo, String> {
        self.adapter(provider)?.model_info(provider, model)
    }

    fn registration(&self, provider: &str) -> Result<Arc<dyn Adapter>, LlmFailure> {
        self.adapter(provider).map_err(|_| {
            LlmFailure::new("NO_ADAPTER", format!("no adapter registered for provider \"{provider}\""))
        })
    }

    /// `llm.listModels(provider)` (ask 19): the route's catalog, checked as
    /// the original does (provider, non-empty unique id and name, string
    /// description), else `INVALID_CATALOG`.
    pub fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<Value>, LlmFailure>> {
        let adapter = match self.registration(provider) {
            Ok(adapter) => adapter,
            Err(failure) => return Box::pin(async move { Err(failure) }),
        };
        let listed = adapter.list_models(provider);
        let provider = provider.to_owned();
        Box::pin(async move {
            let models = listed
                .await
                .map_err(|error| LlmFailure::new("MODEL_INFO_FAILED", error))?;
            let mut seen = std::collections::HashSet::new();
            for model in &models {
                let text = |key: &str| model.get(key).and_then(Value::as_str).filter(|text| !text.is_empty());
                let valid = model.get("provider").and_then(Value::as_str) == Some(provider.as_str())
                    && text("name").is_some()
                    && model.get("description").map_or(true, Value::is_string)
                    && text("id").is_some_and(|id| seen.insert(id.to_owned()));
                if !valid {
                    return Err(LlmFailure::new(
                        "INVALID_CATALOG",
                        format!("adapter returned invalid or duplicate model metadata for provider \"{provider}\""),
                    ));
                }
            }
            Ok(models)
        })
    }

    /// `llm.isModelInCatalog(provider, model)` (ask 19): `false` for an
    /// unregistered route or a catalog without the model; a catalog failure
    /// is returned unchanged.
    pub fn is_model_in_catalog(&self, provider: &str, model: &str) -> BoxFuture<'static, Result<bool, LlmFailure>> {
        if self.adapter(provider).is_err() {
            return Box::pin(async { Ok(false) });
        }
        let listed = self.list_models(provider);
        let model = model.to_owned();
        Box::pin(async move {
            Ok(listed.await?.iter().any(|entry| entry.get("id").and_then(Value::as_str) == Some(model.as_str())))
        })
    }

    /// `llm.resolveModelInfo(provider, model, signal)` (ask 19).
    pub fn resolve_model_info(&self, provider: &str, model: &str, signal: &Signal) -> Result<ModelInfo, LlmFailure> {
        aborted(signal)?;
        let info = self
            .registration(provider)?
            .model_info(provider, model)
            .map_err(|error| LlmFailure::new("MODEL_INFO_FAILED", error))?;
        aborted(signal)?;
        Ok(info)
    }

    /// `llm.resolveCallConfig(config, signal)` (ask 19, llm index.ts:893):
    /// validate the call's controls against the exact model and materialize
    /// the adapter defaults (`defaultMaxTokens`, the default effort). An
    /// effort the model does not offer, or any effort for a model without
    /// reasoning, is `UNSUPPORTED_REASONING_EFFORT`; nothing is clamped.
    pub fn resolve_call_config(&self, config: &CallConfig, signal: &Signal) -> Result<CallConfig, LlmFailure> {
        let info = self.resolve_model_info(&config.provider, &config.model, signal)?;
        let mut resolved = config.clone();
        if resolved.max_tokens.is_none() {
            resolved.max_tokens = info.default_max_tokens;
        }
        let unsupported = |effort: &str| {
            LlmFailure::new(
                "UNSUPPORTED_REASONING_EFFORT",
                format!(
                    "provider \"{}\" model \"{}\" does not support reasoning effort \"{effort}\"",
                    config.provider, config.model
                ),
            )
        };
        match &info.reasoning {
            None => {
                if let Some(requested) = &config.reasoning_effort {
                    return Err(unsupported(requested));
                }
            }
            Some(reasoning) => {
                if let Some(effective) = config.reasoning_effort.clone().or_else(|| reasoning.default_effort.clone()) {
                    if !reasoning.efforts.contains(&effective) {
                        return Err(unsupported(&effective));
                    }
                    resolved.reasoning_effort = Some(effective);
                }
            }
        }
        Ok(resolved)
    }

    /// Stream one call through the `llm/stream` waterfall.
    pub fn stream(self: &Arc<Self>, ctx: &Context, options: GenerateOptions) -> BoxStream {
        crate::debug_assert_host_thread!();
        let options = Arc::new(options);
        let this = self.clone();
        let inner_options = options.clone();
        let mut next: StreamNext = Box::new(move || match this.adapter(&inner_options.provider) {
            Ok(adapter) => adapter.stream((*inner_options).clone()),
            Err(error) => Box::new(Chunks([failure_chunk(&error, "NO_ADAPTER", false)].into())),
        });
        for listener in ctx
            .listeners_for::<LlmStream>(&options.session_id)
            .into_iter()
            .rev()
        {
            let options = options.clone();
            let rest = next;
            next = Box::new(move || listener(options, rest));
        }
        next()
    }
}

fn aborted(signal: &Signal) -> Result<(), LlmFailure> {
    if *signal.borrow() {
        return Err(LlmFailure::new("ABORTED", "This operation was aborted"));
    }
    Ok(())
}

#[cfg(test)]
mod call_config_tests {
    use super::*;
    use crate::plugin_host::{Root, RootFacts};
    use std::collections::HashMap;

    struct Route(Vec<Value>);
    impl Adapter for Route {
        fn model_info(&self, _provider: &str, model: &str) -> Result<ModelInfo, String> {
            match model {
                "r" => Ok(ModelInfo {
                    default_max_tokens: Some(512),
                    reasoning: Some(ReasoningInfo {
                        efforts: vec!["low".into(), "high".into()],
                        default_effort: Some("high".into()),
                    }),
                    input_modalities: Some(vec!["text".into(), "image".into()]),
                    ..ModelInfo::default()
                }),
                "broken" => Err("lookup failed".into()),
                _ => Ok(ModelInfo::default()),
            }
        }
        fn stream(&self, _options: GenerateOptions) -> BoxStream {
            Box::new(Chunks(Default::default()))
        }
        fn list_models(&self, _provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
            let models = self.0.clone();
            Box::pin(async move { Ok(models) })
        }
    }

    fn routed(models: Vec<Value>) -> (Context, Arc<Llm>) {
        let ctx = Root::new(RootFacts {
            home: std::env::temp_dir(),
            cwd: "/".into(),
            env: HashMap::new(),
            platform: "darwin",
            resolve_package: Box::new(|_| None),
        });
        let llm = Llm::new();
        llm.register_adapter(&ctx, vec!["p".into()], Arc::new(Route(models))).unwrap();
        (ctx, llm)
    }

    fn call(model: &str, effort: Option<&str>, max: Option<u64>) -> CallConfig {
        CallConfig {
            provider: "p".into(),
            model: model.into(),
            reasoning_effort: effort.map(str::to_owned),
            max_tokens: max,
        }
    }

    /// Ask 19 (llm index.ts:893-950): defaults materialize, explicit
    /// controls stay, unsupported efforts reject with the original text.
    #[test]
    fn resolve_call_config_validates_and_materializes_defaults() {
        let (_ctx, llm) = routed(vec![]);
        let (_tx, signal) = tokio::sync::watch::channel(false);
        assert_eq!(
            llm.resolve_call_config(&call("r", None, None), &signal).unwrap(),
            call("r", Some("high"), Some(512))
        );
        assert_eq!(
            llm.resolve_call_config(&call("r", Some("low"), Some(9)), &signal).unwrap(),
            call("r", Some("low"), Some(9))
        );
        let failure = llm.resolve_call_config(&call("r", Some("max"), None), &signal).unwrap_err();
        assert_eq!(failure.code, "UNSUPPORTED_REASONING_EFFORT");
        assert_eq!(failure.message, "provider \"p\" model \"r\" does not support reasoning effort \"max\"");
        assert_eq!(
            llm.resolve_call_config(&call("plain", Some("low"), None), &signal).unwrap_err().code,
            "UNSUPPORTED_REASONING_EFFORT"
        );
        assert_eq!(llm.resolve_call_config(&call("plain", None, None), &signal).unwrap(), call("plain", None, None));
        let missing = CallConfig { provider: "q".into(), ..call("r", None, None) };
        let failure = llm.resolve_call_config(&missing, &signal).unwrap_err();
        assert_eq!((failure.code, failure.message.as_str()), ("NO_ADAPTER", "no adapter registered for provider \"q\""));
        assert_eq!(llm.resolve_call_config(&call("broken", None, None), &signal).unwrap_err().code, "MODEL_INFO_FAILED");
        let info = llm.resolve_model_info("p", "r", &signal).unwrap();
        assert_eq!(info.input_modalities, Some(vec!["text".to_owned(), "image".to_owned()]));
        let (abort, signal) = tokio::sync::watch::channel(false);
        abort.send_replace(true);
        assert_eq!(llm.resolve_call_config(&call("r", None, None), &signal).unwrap_err().code, "ABORTED");
    }

    /// Ask 19 (llm index.ts:700-745): catalog membership, an unregistered
    /// route is `false`, an invalid catalog is `INVALID_CATALOG`.
    #[tokio::test]
    async fn catalog_membership_and_validation() {
        let model = |id: &str| json!({"provider": "p", "id": id, "name": id});
        let (_ctx, llm) = routed(vec![model("a"), model("b")]);
        assert!(llm.is_model_in_catalog("p", "b").await.unwrap());
        assert!(!llm.is_model_in_catalog("p", "c").await.unwrap());
        assert!(!llm.is_model_in_catalog("q", "a").await.unwrap());
        assert_eq!(llm.list_models("p").await.unwrap().len(), 2);
        for bad in [
            vec![model("a"), model("a")],
            vec![json!({"provider": "other", "id": "a", "name": "a"})],
            vec![json!({"provider": "p", "id": "", "name": "a"})],
            vec![json!({"provider": "p", "id": "a", "name": "a", "description": 1})],
        ] {
            let (_ctx, llm) = routed(bad);
            assert_eq!(llm.is_model_in_catalog("p", "a").await.unwrap_err().code, "INVALID_CATALOG");
        }
    }
}

#[cfg(test)]
mod request_text_tests {
    use super::*;

    /// Ask 14: the handle text matches fileHandleText in both forms.
    #[test]
    fn file_request_text_matches_the_handle_text() {
        let llm = Llm::new();
        let file =
            json!({"name": "a \"b\".txt", "bytes": 12, "attachmentId": "sha256:0123456789abcdef"});
        assert_eq!(
            llm.file_request_text(&file),
            "[File \"a \\\"b\\\".txt\" (12 bytes, sha256:01234567) was uploaded, but the current execution environment cannot access a readable path. Report that limitation if its contents are needed; do not claim to have read it.]"
        );
        assert!(file_handle_text(&file, Some("/r/a.txt")).starts_with(
            "[File \"a \\\"b\\\".txt\" (12 bytes, sha256:01234567): verbatim read-only copy saved at \"/r/a.txt\". Read that path"
        ));
        assert!(llm.image_request_pricing("none", "m").is_none());
    }
}
