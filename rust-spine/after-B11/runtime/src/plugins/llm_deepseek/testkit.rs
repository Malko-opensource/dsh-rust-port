//! Test doubles for the route plugins: a root with `llm` and `deepseekAuth`, a scripted
//! Messages transport (the original tests' mocked `fetch`), and a scripted listing loader.
use super::auth::tests::{provide_planes, root, Planes};
use super::auth::DeepSeekAuthPlugin;
use super::listing::{parse_model_listing, ModelListing};
use super::listing_cache::{Headers, LoadFn};
use super::provider::{Exchange, MessagesSource, MessagesTransport};
use super::LlmError;
use crate::deepseek_messages::ProviderFailure;
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::llm::{GenerateOptions, Llm};
use crate::plugin_host::{BoxFuture, Context, Fiber};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// One recorded Messages request.
#[derive(Clone, Debug)]
pub struct Sent {
    pub base_url: String,
    pub body: Value,
    pub headers: Vec<(String, String)>,
    pub credential: Vec<(String, String)>,
    pub session_id: Option<String>,
    pub compaction: bool,
}

pub type Script = Vec<Result<Option<Value>, ProviderFailure>>;

/// A transport answering each request with the next script.
#[derive(Default)]
pub struct FakeTransport {
    pub sent: Mutex<Vec<Sent>>,
    pub scripts: Mutex<VecDeque<Script>>,
    /// Hold each response open until its credential is revoked or its caller aborts (the
    /// transport then ends it as `MessagesStream` does: `ABORTED`).
    pub hold: std::sync::atomic::AtomicBool,
    /// Runs when a request is sent (the mocked `fetch` body).
    pub on_send: Mutex<Option<Box<dyn Fn() + Send>>>,
}

struct Scripted(VecDeque<Result<Option<Value>, ProviderFailure>>, Option<(Option<crate::plugin_host::registries::Signal>, crate::plugin_host::registries::Signal)>);

impl MessagesSource for Scripted {
    fn next(&mut self) -> BoxFuture<'_, Result<Option<Value>, ProviderFailure>> {
        if let Some((revoked, cancellation)) = self.1.take() {
            return Box::pin(async move {
                let mut cancellation = cancellation;
                match revoked {
                    Some(mut revoked) => tokio::select! {
                        _ = super::fired(&mut revoked) => {}
                        _ = super::fired(&mut cancellation) => {}
                    },
                    None => super::fired(&mut cancellation).await,
                }
                Err(ProviderFailure::new("ABORTED", "DeepSeek Messages request aborted"))
            });
        }
        let next = self.0.pop_front().unwrap_or(Ok(None));
        Box::pin(async move { next })
    }
}

fn pairs(map: &reqwest::header::HeaderMap) -> Vec<(String, String)> {
    map.iter().map(|(k, v)| (k.as_str().to_owned(), v.to_str().unwrap_or_default().to_owned())).collect()
}

impl MessagesTransport for FakeTransport {
    fn open(&self, exchange: Exchange) -> Result<Box<dyn MessagesSource>, ProviderFailure> {
        self.sent.lock().unwrap().push(Sent {
            base_url: exchange.base_url.clone(),
            body: serde_json::from_str(exchange.payload.body().get()).unwrap(),
            headers: pairs(&exchange.headers),
            credential: pairs(&exchange.credential),
            session_id: exchange.session_id.clone(),
            compaction: exchange.compaction,
        });
        if let Some(on_send) = &*self.on_send.lock().unwrap() {
            on_send();
        }
        if self.hold.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(Box::new(Scripted(VecDeque::new(), Some((exchange.revoked, exchange.cancellation)))));
        }
        let script = self.scripts.lock().unwrap().pop_front().unwrap_or_else(text_response);
        Ok(Box::new(Scripted(script.into(), None)))
    }
}

impl FakeTransport {
    pub fn answer(&self, script: Script) {
        self.scripts.lock().unwrap().push_back(script);
    }
    pub fn sent(&self) -> Vec<Sent> {
        self.sent.lock().unwrap().clone()
    }
}

/// A successful text answer.
pub fn text_response() -> Script {
    vec![
        Ok(Some(json!({"type": "block-start", "index": 0, "blockType": "text"}))),
        Ok(Some(json!({"type": "text-delta", "index": 0, "text": "hi"}))),
        Ok(Some(json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}))),
        Ok(Some(json!({"type": "finish", "reason": {"kind": "stop"}}))),
        Ok(None),
    ]
}

/// A provider failure with an HTTP status.
pub fn failure(code: &str, status: Option<u16>) -> ProviderFailure {
    let mut failure = ProviderFailure::new(code, format!("{code} failure"));
    failure.status = status;
    failure
}

/// A listing loader answering from a fixed result and counting loads.
#[derive(Default)]
pub struct FakeListing {
    pub loads: Mutex<Vec<(String, Headers)>>,
    pub answer: Mutex<Option<Result<ModelListing, LlmError>>>,
}

impl FakeListing {
    pub fn with(body: Value) -> Arc<Self> {
        Arc::new(Self { loads: Mutex::default(), answer: Mutex::new(Some(parse_model_listing(&body))) })
    }
    pub fn failing() -> Arc<Self> {
        Arc::new(Self { loads: Mutex::default(), answer: Mutex::new(Some(Err(LlmError::new("not found", "HTTP_404")))) })
    }
    pub fn loader(self: &Arc<Self>) -> LoadFn {
        let me = self.clone();
        Arc::new(move |url, headers, _timeout, _signal| {
            me.loads.lock().unwrap().push((url, headers));
            let answer = me.answer.lock().unwrap().clone().unwrap_or_else(|| Err(LlmError::new("no listing", "HTTP_404")));
            Box::pin(async move { answer })
        })
    }
    pub fn count(&self) -> usize {
        self.loads.lock().unwrap().len()
    }
}

/// A root with `llm`, the launch environment and credential planes, and `deepseekAuth`.
pub fn host(planes: Planes) -> (Context, Arc<Llm>) {
    let ctx = root();
    provide_planes(&ctx, planes);
    let llm = Llm::new();
    ctx.provide("llm", llm.clone(), None).unwrap();
    ctx.plugin(Arc::new(DeepSeekAuthPlugin), Value::Null, Scope::default()).unwrap();
    (ctx, llm)
}

type Apply = fn(&Context, Value, Arc<dyn MessagesTransport>, Option<LoadFn>) -> Result<(), String>;

/// A route plugin over test seams.
pub struct Route {
    pub name: &'static str,
    pub apply: Apply,
    pub transport: Arc<FakeTransport>,
    pub listing: Option<Arc<FakeListing>>,
}

impl Plugin for Route {
    fn name(&self) -> &str {
        self.name
    }
    fn inject(&self) -> Inject {
        Inject::required(&["llm", "deepseekAuth"])
    }
    fn volatile_paths(&self) -> Vec<Vec<String>> {
        vec![Vec::new()]
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        (self.apply)(ctx, config, self.transport.clone(), self.listing.as_ref().map(|listing| listing.loader()))
    }
}

pub fn mount(ctx: &Context, route: Route, config: Value, entry_id: Option<&str>) -> Arc<Fiber> {
    let scope = Scope { entry_id: entry_id.map(str::to_owned), ..Scope::default() };
    let fiber = ctx.plugin(Arc::new(route), config, scope).unwrap();
    assert_eq!(fiber.error(), None);
    fiber
}

/// Pull every chunk of one call.
pub async fn collect(ctx: &Context, llm: &Arc<Llm>, provider: &str, model: &str, body: Value) -> Vec<Value> {
    let (_abort, signal) = tokio::sync::watch::channel(false);
    let mut stream = llm.stream(
        ctx,
        GenerateOptions { provider: provider.into(), model: model.into(), body, session_id: "s-1".into(), signal },
    );
    let mut chunks = Vec::new();
    while let Some(chunk) = stream.next().await {
        chunks.push(chunk);
    }
    chunks
}

/// The terminal failure of a call (`BlockAssembler.finish` for a failed call).
pub fn finish_of(chunks: &[Value]) -> Value {
    chunks.last().cloned().unwrap_or(Value::Null)["reason"].clone()
}

pub fn messages() -> Value {
    json!({"messages": [{"role": "user", "content": [{"type": "text", "text": "Example"}]}]})
}
