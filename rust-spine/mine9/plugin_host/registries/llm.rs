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
    ) -> Option<Arc<dyn ImageRequestPricing>> {
        None
    }
}

/// `LlmImageRequestPricing`.
pub trait ImageRequestPricing: Send + Sync {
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
    ) -> Option<Arc<dyn ImageRequestPricing>> {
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
