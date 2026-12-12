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
