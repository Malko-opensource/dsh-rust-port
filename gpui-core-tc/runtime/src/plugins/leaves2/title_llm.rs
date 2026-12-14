//! `@deepseek-ai/dsh-session-title-llm` (packages/session/session-title-llm):
//! the shared execution policy for model-backed session-title providers.
//!
//! A provider supplies its system prompt, its user input with the source
//! message seqs it represents, and its reasoning selector; this module owns
//! the route (an explicit pair, else the logged request route), the input
//! byte bound, the output-token cap, the end-to-end deadline, cancellation,
//! the exact `session/title-llm-request` record and stream assembly.
//!
//! Known differences:
//! - The port's cancellation signals carry no reason, so a caller abort
//!   fails with `This operation was aborted` (the DOM default), not the
//!   caller's own abort reason.
//! - The original's `prepareCall` pins the adapter generation it resolved;
//!   the port's `Llm::stream` looks the route up again at dispatch.
use crate::plugin_host::registries::llm::{CallConfig, GenerateOptions, Llm, ModelInfo};
use crate::plugin_host::Context;
use crate::plugins::agentflow::assembler::BlockAssembler;
use crate::plugins::session::session_title::ProviderRequest;
use serde_json::{json, Map, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

pub const PACKAGE: &str = "@deepseek-ai/dsh-session-title-llm";
/// Capability-owned timeout reason code for auxiliary title requests.
pub const SESSION_TITLE_TIMEOUT_CODE: &str = "SESSION_TITLE_TIMEOUT";
/// `MAX_TIMER_DELAY_MS` (dsh-timeout).
pub const MAX_TIMER_DELAY_MS: f64 = 2_147_483_647.0;

/// Validated immutable execution controls (`ResolvedSessionTitleLlmConfig`).
#[derive(Clone, Debug, PartialEq)]
pub struct TitleLlmConfig {
    pub max_input_bytes: u64,
    pub max_output_tokens: u64,
    pub timeout_ms: u64,
    /// The explicit `{provider, model}` pair, when configured.
    pub route: Option<(String, String)>,
}

const CONFIG_KEYS: [&str; 5] = ["maxInputBytes", "maxOutputTokens", "timeoutMs", "provider", "model"];

fn positive_integer(map: &Map<String, Value>, name: &str) -> Result<u64, String> {
    match map.get(name).and_then(Value::as_f64) {
        Some(n) if n.is_finite() && n.fract() == 0.0 && n > 0.0 && n <= 9_007_199_254_740_991.0 => Ok(n as u64),
        _ => Err(format!("session-title-llm: {name} must be a positive integer")),
    }
}

/// `resolveSessionTitleLlmConfig(config)`: validate and detach the controls.
pub fn resolve_config(config: &Value) -> Result<TitleLlmConfig, String> {
    let Value::Object(map) = config else {
        return Err("session-title-llm: configuration is required".into());
    };
    if let Some(key) = map.keys().find(|key| !CONFIG_KEYS.contains(&key.as_str())) {
        return Err(format!("session-title-llm: unknown config key \"{key}\""));
    }
    let max_input_bytes = positive_integer(map, "maxInputBytes")?;
    let max_output_tokens = positive_integer(map, "maxOutputTokens")?;
    let timeout_ms = positive_integer(map, "timeoutMs")?;
    if timeout_ms as f64 > MAX_TIMER_DELAY_MS {
        return Err(format!("session-title-llm: timeoutMs must not exceed {}", MAX_TIMER_DELAY_MS as u64));
    }
    // A present key is supplied, whatever its value (`!== undefined`).
    let provider = map.get("provider");
    let model = map.get("model");
    let route = match (provider, model) {
        (None, None) => None,
        (Some(_), None) | (None, Some(_)) => {
            return Err("session-title-llm: provider and model must be supplied together".into())
        }
        (Some(provider), Some(model)) => match (provider.as_str(), model.as_str()) {
            (Some(provider), Some(model)) if !provider.is_empty() && !model.is_empty() => {
                Some((provider.to_owned(), model.to_owned()))
            }
            _ => return Err("session-title-llm: provider and model overrides must be non-empty strings".into()),
        },
    };
    Ok(TitleLlmConfig { max_input_bytes, max_output_tokens, timeout_ms, route })
}

/// Provider-owned reasoning selection for the captured route.
pub type EffortSelector = Arc<dyn Fn(&ModelInfo) -> Option<String> + Send + Sync>;

/// `SessionTitleLlmPreparedRequest`.
#[derive(Clone)]
pub struct PreparedRequest {
    pub system: String,
    pub input: String,
    pub message_seqs: Vec<u64>,
    pub select_reasoning_effort: EffortSelector,
}

/// `SessionTitleLlmResponse`: assembled blocks, the terminal finish
/// (`stop`, `tool-calls` or `max-tokens`) and the exact route.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleLlmResponse {
    pub blocks: Vec<Value>,
    pub finish: Value,
    pub model: Value,
}

/// A rejection with its identity: `code` (`NO_ADAPTER`, a finish failure
/// code, [`SESSION_TITLE_TIMEOUT_CODE`], ...) and the deadline of a timeout.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleLlmError {
    pub message: String,
    pub code: Option<String>,
    pub timeout_ms: Option<u64>,
}

impl TitleLlmError {
    fn plain(message: impl Into<String>) -> Self {
        Self { message: message.into(), code: None, timeout_ms: None }
    }
    fn coded(message: impl Into<String>, code: impl Into<String>) -> Self {
        Self { message: message.into(), code: Some(code.into()), timeout_ms: None }
    }
    fn aborted() -> Self {
        Self::plain("This operation was aborted")
    }
    fn timeout(timeout_ms: u64) -> Self {
        Self {
            message: format!("{SESSION_TITLE_TIMEOUT_CODE} after {timeout_ms}ms"),
            code: Some(SESSION_TITLE_TIMEOUT_CODE.into()),
            timeout_ms: Some(timeout_ms),
        }
    }
}

impl std::fmt::Display for TitleLlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// `deadline(request.signal, timeoutMs, SESSION_TITLE_TIMEOUT_CODE)`: the
/// first of the caller's abort and the timer wins; the composed signal is
/// what the adapter sees.
struct Deadline {
    caller: watch::Receiver<bool>,
    at: tokio::time::Instant,
    timeout_ms: u64,
    composed: watch::Sender<bool>,
}

impl Deadline {
    fn new(caller: watch::Receiver<bool>, timeout_ms: u64) -> Self {
        Self {
            caller,
            at: tokio::time::Instant::now() + Duration::from_millis(timeout_ms),
            timeout_ms,
            composed: watch::channel(false).0,
        }
    }
    /// `signal.throwIfAborted()` of the composed signal.
    fn check(&self) -> Result<(), TitleLlmError> {
        if *self.caller.borrow() {
            let _ = self.composed.send(true);
            return Err(TitleLlmError::aborted());
        }
        if tokio::time::Instant::now() >= self.at {
            let _ = self.composed.send(true);
            return Err(TitleLlmError::timeout(self.timeout_ms));
        }
        Ok(())
    }
    /// Await `work` unless the caller aborts or the deadline passes first.
    async fn guard<T>(&mut self, work: impl std::future::Future<Output = T>) -> Result<T, TitleLlmError> {
        let mut caller = self.caller.clone();
        let outcome = tokio::select! {
            biased;
            _ = caller.wait_for(|aborted| *aborted) => Err(TitleLlmError::aborted()),
            _ = tokio::time::sleep_until(self.at) => Err(TitleLlmError::timeout(self.timeout_ms)),
            value = work => Ok(value),
        };
        if outcome.is_err() {
            let _ = self.composed.send(true);
        }
        outcome
    }
}

fn route_of(config: &TitleLlmConfig, request: &ProviderRequest) -> Result<(String, String), TitleLlmError> {
    if let Some(route) = &config.route {
        return Ok(route.clone());
    }
    let route = request.route.as_ref().ok_or_else(|| {
        TitleLlmError::plain(
            "session-title-llm: no logged request route is available; configure provider and model together",
        )
    })?;
    Ok((
        route["provider"].as_str().unwrap_or_default().to_owned(),
        route["model"].as_str().unwrap_or_default().to_owned(),
    ))
}

/// `terminalFinish(finish)`: operational failures reject with their code.
fn terminal_finish(finish: Value) -> Result<Value, TitleLlmError> {
    match finish["kind"].as_str() {
        Some("stop" | "tool-calls" | "max-tokens") => Ok(finish),
        Some("error" | "aborted") => Err(TitleLlmError {
            message: finish["failure"]["message"].as_str().unwrap_or_default().to_owned(),
            code: finish["failure"]["code"].as_str().map(str::to_owned),
            timeout_ms: None,
        }),
        _ => Err(TitleLlmError::plain(format!("unreachable variant in FinishReason: {finish}"))),
    }
}

/// `executeSessionTitleLlm(ctx, config, request, titleProvider, prepared)`.
pub async fn execute(
    ctx: &Context,
    config: &TitleLlmConfig,
    request: &ProviderRequest,
    title_provider: &str,
    prepared: &PreparedRequest,
) -> Result<TitleLlmResponse, TitleLlmError> {
    if *request.signal.borrow() {
        return Err(TitleLlmError::aborted());
    }
    if prepared.message_seqs.is_empty() {
        return Err(TitleLlmError::plain("session-title-llm: at least one source message is required"));
    }
    let input_bytes = prepared.input.len() as u64;
    if input_bytes > config.max_input_bytes {
        return Err(TitleLlmError::plain(format!(
            "session-title-llm: input is {input_bytes} bytes, exceeding maxInputBytes {}",
            config.max_input_bytes
        )));
    }
    let (provider, model) = route_of(config, request)?;
    let route = json!({"provider": provider, "model": model});
    let messages = vec![crate::plugins::agentflow::user_message(
        vec![json!({"type": "text", "text": prepared.input})],
        json!({"kind": "dsh-session-title-llm"}),
    )];
    let mut deadline = Deadline::new(request.signal.clone(), config.timeout_ms);
    let max_tokens = config.max_output_tokens;
    let llm = ctx.get::<Llm>("llm").ok_or_else(|| TitleLlmError::plain("the llm service is unavailable"))?;
    // `ctx.llm.prepareCall({...route, maxTokens}, signal, selector)`.
    let signal = deadline.composed.subscribe();
    let failure = |error: crate::plugin_host::registries::llm::LlmFailure| TitleLlmError::coded(error.message, error.code);
    let info = llm.resolve_model_info(&provider, &model, &signal).map_err(failure)?;
    let effort = (prepared.select_reasoning_effort)(&info);
    let call = llm
        .resolve_call_config(
            &CallConfig {
                provider: provider.clone(),
                model: model.clone(),
                reasoning_effort: effort,
                max_tokens: Some(max_tokens),
            },
            &signal,
        )
        .map_err(failure)?;
    deadline.check()?;
    let mut body = Map::new();
    body.insert("provider".into(), json!(call.provider));
    body.insert("model".into(), json!(call.model));
    if let Some(max) = call.max_tokens {
        body.insert("maxTokens".into(), json!(max));
    }
    if let Some(effort) = &call.reasoning_effort {
        body.insert("reasoningEffort".into(), json!(effort));
    }
    body.insert("messages".into(), json!(messages));
    body.insert("system".into(), json!(prepared.system));
    body.insert("sessionId".into(), json!(request.agent.id()));
    body.insert("purpose".into(), json!("session-title"));
    let options = GenerateOptions {
        provider: call.provider.clone(),
        model: call.model.clone(),
        body: Value::Object(body),
        session_id: request.agent.id(),
        signal,
    };
    let mut record = Map::new();
    record.insert("titleProvider".into(), json!(title_provider));
    record.insert("messageSeqs".into(), json!(prepared.message_seqs));
    record.insert("route".into(), route.clone());
    record.insert("system".into(), json!(prepared.system));
    record.insert("messages".into(), json!(messages));
    record.insert("maxTokens".into(), json!(max_tokens));
    if let Some(effort) = &call.reasoning_effort {
        record.insert("reasoningEffort".into(), json!(effort));
    }
    request
        .agent
        .append("session/title-llm-request", Value::Object(record), None, false)
        .map_err(TitleLlmError::plain)?;
    deadline.check()?;
    let mut stream = llm.stream(ctx, options);
    let mut assembler = BlockAssembler::default();
    loop {
        let next = deadline.guard(stream.next()).await?;
        let Some(chunk) = next else { break };
        deadline.check()?;
        assembler.push(&chunk).map_err(TitleLlmError::plain)?;
    }
    deadline.check()?;
    let finish = terminal_finish(assembler.finish())?;
    let blocks = assembler.blocks().map_err(TitleLlmError::plain)?;
    Ok(TitleLlmResponse { blocks, finish, model: route })
}

#[cfg(test)]
pub(crate) mod tests {
    //! packages/session/session-title-llm/tests/llm.spec.ts
    use super::*;
    use crate::plugin_host::registries::llm::{Adapter, BoxStream, Chunks, ChunkStream, ReasoningInfo, LlmStream, StreamNext};
    use crate::plugin_host::registries::AgentRef;
    use crate::plugin_host::BoxFuture;
    use crate::plugins::context::testkit::{self, Clock, TestAgent};
    use crate::plugins::session::session_title::TitleUserMessage;
    use std::collections::HashMap;
    use std::sync::Mutex;

    pub(crate) struct Recording {
        pub script: Vec<Value>,
        pub efforts: Option<Vec<String>>,
        pub requests: Arc<Mutex<Vec<Value>>>,
        pub on_dispatch: Option<Arc<dyn Fn() + Send + Sync>>,
    }

    impl Adapter for Recording {
        fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo {
                reasoning: self.efforts.clone().map(|efforts| ReasoningInfo { efforts, default_effort: None }),
                ..ModelInfo::default()
            })
        }
        fn stream(&self, options: GenerateOptions) -> BoxStream {
            if let Some(hook) = &self.on_dispatch {
                hook();
            }
            self.requests.lock().unwrap().push(options.body.clone());
            Box::new(Chunks(self.script.clone().into()))
        }
    }

    /// Waits until its signal fires, then ends (a cooperative adapter).
    struct Cooperative;
    struct Waiting(watch::Receiver<bool>);
    impl ChunkStream for Waiting {
        fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
            Box::pin(async move {
                let _ = self.0.wait_for(|aborted| *aborted).await;
                Some(json!({"type": "finish", "reason": {"kind": "aborted", "failure": {"message": "This operation was aborted", "code": "ABORTED"}}}))
            })
        }
    }
    impl Adapter for Cooperative {
        fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo::default())
        }
        fn stream(&self, options: GenerateOptions) -> BoxStream {
            Box::new(Waiting(options.signal))
        }
    }

    /// Succeeds after `delay`.
    struct Delayed(u64);
    struct Later(u64, std::collections::VecDeque<Value>, bool);
    impl ChunkStream for Later {
        fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
            Box::pin(async move {
                if !self.2 {
                    tokio::time::sleep(Duration::from_millis(self.0)).await;
                    self.2 = true;
                }
                self.1.pop_front()
            })
        }
    }
    impl Adapter for Delayed {
        fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo::default())
        }
        fn stream(&self, _: GenerateOptions) -> BoxStream {
            Box::new(Later(self.0, script().into(), false))
        }
    }

    pub(crate) fn script() -> Vec<Value> {
        vec![
            json!({"type": "block-start", "index": 0, "blockType": "text"}),
            json!({"type": "text-delta", "index": 0, "text": "  五个字标题  "}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ]
    }

    fn config(overrides: Value) -> TitleLlmConfig {
        let mut base = json!({"maxInputBytes": 1_000, "maxOutputTokens": 32, "timeoutMs": 1_000});
        for (key, value) in overrides.as_object().unwrap() {
            base[key] = value.clone();
        }
        resolve_config(&base).unwrap()
    }

    pub(crate) struct Harness {
        pub ctx: Context,
        pub llm: Arc<Llm>,
        pub requests: Arc<Mutex<Vec<Value>>>,
        _dir: tempfile::TempDir,
    }

    pub(crate) fn harness() -> Harness {
        let dir = testkit::scratch("title-llm");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        let llm = Llm::new();
        ctx.provide("llm", llm.clone(), None).unwrap();
        Harness { ctx, llm, requests: Arc::default(), _dir: dir }
    }

    impl Harness {
        pub(crate) fn adapter(&self, provider: &str, script: Vec<Value>, efforts: Option<&[&str]>) {
            self.llm
                .register_adapter(
                    &self.ctx,
                    vec![provider.into()],
                    Arc::new(Recording {
                        script,
                        efforts: efforts.map(|e| e.iter().map(|s| (*s).to_owned()).collect()),
                        requests: self.requests.clone(),
                        on_dispatch: None,
                    }),
                )
                .unwrap();
        }
        fn requests(&self) -> Vec<Value> {
            self.requests.lock().unwrap().clone()
        }
    }

    struct Request {
        agent: Arc<TestAgent>,
        request: ProviderRequest,
        _cancel: watch::Sender<bool>,
    }

    fn request(header_max_tokens: Option<u64>, routed: bool) -> (Request, watch::Sender<bool>) {
        let agent = TestAgent::new(&format!("title-call-{}", uuid::Uuid::new_v4()), &Clock::at(0.0));
        agent.push("turn/start", json!({"turn": 1}));
        if let Some(max) = header_max_tokens {
            agent.push(
                "request/header",
                json!({"header": {"config": {"provider": "current-route", "model": "current-model", "maxTokens": max}}, "reason": "initial"}),
            );
        }
        let first = agent.user_message("first prompt", json!({"kind": "user"}));
        let second = agent.user_message("第二个问题", json!({"kind": "user"}));
        agent.push("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}));
        let (cancel, signal) = watch::channel(false);
        let request = ProviderRequest {
            agent: agent.clone() as AgentRef,
            messages: vec![
                TitleUserMessage { seq: first, text: "first prompt".into() },
                TitleUserMessage { seq: second, text: "第二个问题".into() },
            ],
            route: routed.then(|| json!({"provider": "current-route", "model": "current-model"})),
            current_title: None,
            signal,
        };
        (Request { agent, request, _cancel: cancel.clone() }, cancel)
    }

    fn prepared(request: &ProviderRequest) -> PreparedRequest {
        PreparedRequest {
            system: "Exact provider system prompt".into(),
            input: "Exact provider user input".into(),
            message_seqs: request.messages.iter().map(|m| m.seq).collect(),
            select_reasoning_effort: Arc::new(|_| None),
        }
    }

    fn floor() -> EffortSelector {
        Arc::new(|model: &ModelInfo| model.reasoning.as_ref().and_then(|r| r.efforts.first().cloned()))
    }

    fn ceiling() -> EffortSelector {
        Arc::new(|model: &ModelInfo| model.reasoning.as_ref().and_then(|r| r.efforts.last().cloned()))
    }

    fn logged(agent: &TestAgent) -> Option<Value> {
        agent
            .snapshot()
            .iter()
            .rev()
            .find(|event| event["type"] == "session/title-llm-request")
            .map(|event| event["data"].clone())
    }

    #[tokio::test]
    async fn dispatches_the_prepared_system_and_input_logs_attribution_and_forwards_the_selector() {
        let h = harness();
        let (r, _cancel) = request(None, true);
        let seen = Arc::new(Mutex::new(false));
        let watcher = r.agent.clone();
        let flag = seen.clone();
        h.llm
            .register_adapter(
                &h.ctx,
                vec!["current-route".into()],
                Arc::new(Recording {
                    script: script(),
                    efforts: Some(vec!["off".into(), "low".into(), "high".into(), "max".into()]),
                    requests: h.requests.clone(),
                    on_dispatch: Some(Arc::new(move || {
                        *flag.lock().unwrap() = logged(&watcher).is_some();
                    })),
                }),
            )
            .unwrap();
        let prepared = PreparedRequest {
            system: "Provider-owned system instruction".into(),
            input: "Provider-owned user payload with 第二个问题".into(),
            select_reasoning_effort: floor(),
            ..prepared(&r.request)
        };
        let result = execute(&h.ctx, &config(json!({})), &r.request, "test-title-provider", &prepared).await.unwrap();
        assert_eq!(result.blocks, [json!({"type": "text", "text": "  五个字标题  "})]);
        assert_eq!(result.finish, json!({"kind": "stop"}));
        assert_eq!(result.model, json!({"provider": "current-route", "model": "current-model"}));
        assert!(*seen.lock().unwrap(), "the request was not logged before dispatch");
        let requests = h.requests();
        assert_eq!(requests.len(), 1);
        let options = &requests[0];
        assert_eq!(options["provider"], "current-route");
        assert_eq!(options["model"], "current-model");
        assert_eq!(options["maxTokens"], 32);
        assert_eq!(options["sessionId"], json!(r.agent.id));
        assert_eq!(options["purpose"], "session-title");
        assert_eq!(options["reasoningEffort"], "off");
        assert_eq!(options["system"], json!(prepared.system));
        assert_eq!(options["messages"][0]["content"][0]["text"], json!(prepared.input));
        assert_eq!(options["messages"][0]["source"], json!({"kind": "dsh-session-title-llm"}));
        assert_eq!(options["messages"][0]["role"], "user");
        assert_eq!(
            logged(&r.agent).unwrap(),
            json!({
                "titleProvider": "test-title-provider",
                "messageSeqs": prepared.message_seqs,
                "route": {"provider": "current-route", "model": "current-model"},
                "system": prepared.system,
                "messages": options["messages"],
                "maxTokens": 32,
                "reasoningEffort": "off",
            })
        );
    }

    #[tokio::test]
    async fn forwards_a_different_valid_reasoning_selector() {
        let h = harness();
        h.adapter("current-route", script(), Some(&["off", "low", "high", "max"]));
        let (r, _cancel) = request(None, true);
        let prepared = PreparedRequest { select_reasoning_effort: ceiling(), ..prepared(&r.request) };
        execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared).await.unwrap();
        let options = &h.requests()[0];
        let logged = logged(&r.agent).unwrap();
        assert_eq!((options["maxTokens"].clone(), logged["maxTokens"].clone()), (json!(32), json!(32)));
        assert_eq!((options["reasoningEffort"].clone(), logged["reasoningEffort"].clone()), (json!("max"), json!("max")));
    }

    #[tokio::test]
    async fn keeps_the_title_output_cap_independent_of_the_conversation_cap() {
        for header in [8, 4_096] {
            let h = harness();
            h.adapter("current-route", script(), None);
            let (r, _cancel) = request(Some(header), true);
            let result = execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared(&r.request)).await.unwrap();
            assert_eq!(result.model, json!({"provider": "current-route", "model": "current-model"}));
            assert_eq!(h.requests()[0]["maxTokens"], 32);
            assert_eq!(logged(&r.agent).unwrap()["maxTokens"], 32);
        }
    }

    #[tokio::test]
    async fn enforces_the_exact_multibyte_input_byte_limit_before_logging_or_dispatch() {
        let h = harness();
        h.adapter("current-route", script(), None);
        let (r, _cancel) = request(None, true);
        let input = "标题输入：\"番茄\"";
        let bytes = input.len() as u64;
        assert!(bytes > input.chars().count() as u64);
        let prepared = PreparedRequest { input: input.into(), ..prepared(&r.request) };
        let error = execute(&h.ctx, &config(json!({"maxInputBytes": bytes - 1})), &r.request, "p", &prepared)
            .await
            .unwrap_err();
        assert_eq!(error.message, format!("session-title-llm: input is {bytes} bytes, exceeding maxInputBytes {}", bytes - 1));
        assert!(h.requests().is_empty());
        assert!(logged(&r.agent).is_none());
        let result = execute(&h.ctx, &config(json!({"maxInputBytes": bytes})), &r.request, "p", &prepared).await.unwrap();
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(h.requests().len(), 1);
    }

    #[tokio::test]
    async fn rejects_an_unregistered_route_before_recording_or_dispatching() {
        let h = harness();
        let streamed = Arc::new(Mutex::new(0));
        let count = streamed.clone();
        h.ctx
            .on::<LlmStream>(Arc::new(move |_options: Arc<GenerateOptions>, next: StreamNext| {
                *count.lock().unwrap() += 1;
                next()
            }))
            .unwrap();
        let (r, _cancel) = request(None, true);
        let error = execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared(&r.request)).await.unwrap_err();
        assert_eq!(error.code.as_deref(), Some("NO_ADAPTER"));
        assert_eq!(error.message, "no adapter registered for provider \"current-route\"");
        assert_eq!(*streamed.lock().unwrap(), 0);
        assert!(logged(&r.agent).is_none());
    }

    #[tokio::test]
    async fn sends_no_effort_when_the_selector_leaves_it_unset() {
        let h = harness();
        h.adapter("current-route", script(), Some(&["off", "low"]));
        let (r, _cancel) = request(None, true);
        execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared(&r.request)).await.unwrap();
        assert!(h.requests()[0].get("reasoningEffort").is_none());
        assert!(logged(&r.agent).unwrap().get("reasoningEffort").is_none());
    }

    #[tokio::test]
    async fn uses_paired_explicit_overrides_and_bounds_the_final_input() {
        let h = harness();
        h.adapter("explicit-route", script(), None);
        let explicit = json!({"provider": "explicit-route", "model": "explicit-model"});
        let (oversized, _c1) = request(None, true);
        let prepared_long = PreparedRequest { input: "x".repeat(21), ..prepared(&oversized.request) };
        let mut overrides = explicit.clone();
        overrides["maxInputBytes"] = json!(20);
        let error = execute(&h.ctx, &config(overrides), &oversized.request, "p", &prepared_long).await.unwrap_err();
        assert!(error.message.contains("bytes, exceeding maxInputBytes"));
        assert!(h.requests().is_empty());
        assert!(logged(&oversized.agent).is_none());
        let (within, _c2) = request(None, true);
        let prepared_long = PreparedRequest { input: "x".repeat(21), ..prepared(&within.request) };
        execute(&h.ctx, &config(explicit), &within.request, "p", &prepared_long).await.unwrap();
        assert_eq!(h.requests()[0]["provider"], "explicit-route");
        assert_eq!(h.requests()[0]["model"], "explicit-model");
    }

    #[test]
    fn requires_every_execution_limit_and_a_complete_optional_route_pair() {
        let base = json!({"maxInputBytes": 1_000, "maxOutputTokens": 32, "timeoutMs": 1_000});
        let with = |key: &str, value: Value| {
            let mut config = base.clone();
            config[key] = value;
            config
        };
        let error = |config: Value| resolve_config(&config).unwrap_err();
        for config in [Value::Null, json!("invalid")] {
            assert!(error(config).contains("configuration is required"));
        }
        assert!(error(with("extra", json!(true))).contains("unknown config key \"extra\""));
        assert_eq!(error(with("maxInputBytes", json!(0))), "session-title-llm: maxInputBytes must be a positive integer");
        assert_eq!(error(with("maxOutputTokens", json!(1.5))), "session-title-llm: maxOutputTokens must be a positive integer");
        assert_eq!(error(with("timeoutMs", json!(0))), "session-title-llm: timeoutMs must be a positive integer");
        assert!(error(with("provider", json!("only-provider"))).contains("provider and model must be supplied together"));
        assert!(error(with("model", json!("only-model"))).contains("provider and model must be supplied together"));
        for (provider, model) in [(json!(""), json!("model")), (json!("provider"), json!("")), (json!(1), json!("model")), (json!("provider"), json!(1))] {
            let mut config = with("provider", provider);
            config["model"] = model;
            assert!(error(config).contains("overrides must be non-empty strings"));
        }
        assert_eq!(
            error(with("timeoutMs", json!(2_147_483_648u64))),
            "session-title-llm: timeoutMs must not exceed 2147483647"
        );
        // Recorded from the original: null counts as supplied.
        assert!(error(with("provider", Value::Null)).contains("provider and model must be supplied together"));
        let mut nulls = with("provider", Value::Null);
        nulls["model"] = Value::Null;
        assert!(error(nulls).contains("overrides must be non-empty strings"));
        assert!(resolve_config(&base).is_ok());
    }

    #[tokio::test]
    async fn rejects_an_absent_route_empty_attribution_and_pre_aborted_caller() {
        let h = harness();
        h.adapter("current-route", script(), None);
        let config = config(json!({}));
        let (unrouted, _c1) = request(None, false);
        let error = execute(&h.ctx, &config, &unrouted.request, "p", &prepared(&unrouted.request)).await.unwrap_err();
        assert!(error.message.contains("no logged request route"));
        let (empty, _c2) = request(None, true);
        let none = PreparedRequest { message_seqs: vec![], ..prepared(&empty.request) };
        let error = execute(&h.ctx, &config, &empty.request, "p", &none).await.unwrap_err();
        assert!(error.message.contains("at least one source message"));
        let (aborted, cancel) = request(None, true);
        cancel.send_replace(true);
        let error = execute(&h.ctx, &config, &aborted.request, "p", &prepared(&aborted.request)).await.unwrap_err();
        assert_eq!(error.message, "This operation was aborted");
        assert!(h.requests().is_empty());
    }

    #[tokio::test]
    async fn preserves_terminal_failure_details() {
        for (reason, message, code) in [
            (json!({"kind": "error", "failure": {"message": "provider failed", "code": "SERVER"}}), "provider failed", "SERVER"),
            (json!({"kind": "aborted", "failure": {"message": "provider aborted", "code": "ABORTED"}}), "provider aborted", "ABORTED"),
        ] {
            let h = harness();
            h.adapter("current-route", vec![json!({"type": "finish", "reason": reason})], None);
            let (r, _cancel) = request(None, true);
            let error = execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared(&r.request)).await.unwrap_err();
            assert_eq!((error.message.as_str(), error.code.as_deref()), (message, Some(code)));
            assert!(logged(&r.agent).is_some());
        }
    }

    #[tokio::test]
    async fn returns_max_tokens_and_tool_calls_finishes_for_provider_interpretation() {
        let h = harness();
        h.adapter(
            "current-route",
            vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": "partial title"}),
                json!({"type": "finish", "reason": {"kind": "max-tokens"}}),
            ],
            None,
        );
        let (r, _cancel) = request(None, true);
        let result = execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared(&r.request)).await.unwrap();
        assert_eq!(result.finish, json!({"kind": "max-tokens"}));
        assert_eq!(result.blocks, [json!({"type": "text", "text": "partial title"})]);

        let h = harness();
        h.adapter(
            "current-route",
            vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": "text beside a tool call"}),
                json!({"type": "block-start", "index": 1, "blockType": "tool-call"}),
                json!({"type": "tool-call-delta", "index": 1, "id": "title-tool", "name": "unexpected", "argumentsDelta": "{}"}),
                json!({"type": "finish", "reason": {"kind": "tool-calls"}}),
            ],
            None,
        );
        let (r, _cancel) = request(None, true);
        let result = execute(&h.ctx, &config(json!({})), &r.request, "p", &prepared(&r.request)).await.unwrap();
        assert_eq!(result.finish, json!({"kind": "tool-calls"}));
        assert_eq!(
            result.blocks,
            [
                json!({"type": "text", "text": "text beside a tool call"}),
                json!({"type": "tool-call", "id": "title-tool", "name": "unexpected", "arguments": "{}"}),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn aborts_a_cooperative_model_stream_at_the_configured_deadline() {
        let h = harness();
        h.llm.register_adapter(&h.ctx, vec!["current-route".into()], Arc::new(Cooperative)).unwrap();
        let (r, _cancel) = request(None, true);
        let error = execute(&h.ctx, &config(json!({"timeoutMs": 10})), &r.request, "p", &prepared(&r.request))
            .await
            .unwrap_err();
        assert_eq!(error.code.as_deref(), Some(SESSION_TITLE_TIMEOUT_CODE));
        assert_eq!(error.timeout_ms, Some(10));
    }

    #[tokio::test(start_paused = true)]
    async fn rejects_a_successful_stream_that_completes_after_the_deadline() {
        let h = harness();
        h.llm.register_adapter(&h.ctx, vec!["current-route".into()], Arc::new(Delayed(20))).unwrap();
        let (r, _cancel) = request(None, true);
        let error = execute(&h.ctx, &config(json!({"timeoutMs": 10})), &r.request, "p", &prepared(&r.request))
            .await
            .unwrap_err();
        assert_eq!((error.code.as_deref(), error.timeout_ms), (Some(SESSION_TITLE_TIMEOUT_CODE), Some(10)));
    }

    #[tokio::test]
    async fn propagates_caller_cancellation_through_the_composed_request_signal() {
        let h = harness();
        h.llm.register_adapter(&h.ctx, vec!["current-route".into()], Arc::new(Cooperative)).unwrap();
        let (r, cancel) = request(None, true);
        let ctx = h.ctx.clone();
        let config = config(json!({}));
        let prepared = prepared(&r.request);
        let mut pending = Box::pin(execute(&ctx, &config, &r.request, "p", &prepared));
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(waker);
        assert!(std::future::Future::poll(pending.as_mut(), &mut cx).is_pending());
        cancel.send_replace(true);
        let error = pending.await.unwrap_err();
        assert_eq!(error.message, "This operation was aborted");
    }
}
