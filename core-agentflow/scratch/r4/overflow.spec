<<<<
use super::repeat_tool_reminder::js_stringify;
====
use super::repeat_tool_reminder::{instance_of, js_stringify};
>>>>
<<<<
use crate::plugin_host::registries::agents::{
    AgentDisposed, AgentPreStep, PreStep, PreStepDecision, PreStepNext,
};
====
use crate::plugin_host::events::Next;
use crate::plugin_host::registries::agents::{
    AgentDisposed, AgentPreStep, AgentRequestError, AgentStatus, PreStep, PreStepDecision,
    PreStepNext, RequestError, RequestErrorAction,
};
>>>>
<<<<
pub struct Engine {
    ctx: Context,
    pub config: ResolvedConfig,
    warned: Mutex<HashSet<String>>,
    options: AgentOptions,
}
====
pub struct Engine {
    ctx: Context,
    pub config: ResolvedConfig,
    warned: Mutex<HashSet<String>>,
    options: AgentOptions,
    /// Overflow recoveries per agent instance in the current sequence
    /// (`overflowRetries`, a `WeakMap<Agent, number>`).
    overflow_retries: Mutex<std::collections::HashMap<(String, usize), f64>>,
}

/// `CONTEXT_WINDOW_EXCEEDED_CODE`.
pub const CONTEXT_WINDOW_EXCEEDED_CODE: &str = "CONTEXT_WINDOW_EXCEEDED";
>>>>
<<<<
    /// `compactIfNeeded(agent, 'pressure', signal)`.
====
    /// `compactIfNeeded(agent, 'context-overflow', signal)`: land the
    /// model-free pass, then summarize everything that can be summarized
    /// (retain nothing), bypassing the pressure threshold.
    pub async fn compact_overflow(&self, agent: &AgentRef, signal: &Signal) -> Result<Option<CompactionResult>, CompactionError> {
        let session = session_of(agent)?;
        let Some(header) = request_header(&session.events()?) else {
            return Ok(None);
        };
        if route_of(&header["config"]).is_none() {
            return Ok(None);
        }
        if let Some(pruner) = self.ctx.get::<ToolResultPruner>("toolResultPruner") {
            pruner.prune_session(agent)?;
        }
        let measurement = measure_events(&session.events()?, None)?;
        let view = SessionView::of(&*session)?;
        let Some((start, end)) = select_compactable_range(&view, &measurement, 0.0)? else {
            return Ok(None);
        };
        self.compact_region(agent, start, end, Some(signal)).await.map(Some)
    }

    fn replace_generation(agent: &AgentRef) -> Result<u64, String> {
        Ok(SessionSurface::of_events(&session_of(agent)?.events()?)?.replace_generation)
    }

    /// The `agent/request-error` overflow recovery (index.ts:240): compact
    /// the routed session and retry, at most `maxOverflowRetries` times per
    /// sequence, and only when the surface was actually replaced.
    async fn on_request_error(
        self: Arc<Self>,
        input: Arc<RequestError>,
        next: Next<Option<RequestErrorAction>>,
    ) -> Result<Option<RequestErrorAction>, String> {
        let aborted = |signal: &Signal| *signal.borrow();
        if input.failure["code"] != CONTEXT_WINDOW_EXCEEDED_CODE || aborted(&input.signal) {
            return next().await;
        }
        let agent = &input.agent;
        let Some(header) = request_header(&session_of(agent)?.events()?) else {
            return next().await;
        };
        let Some((provider, model)) = route_of(&header["config"]) else {
            return next().await;
        };
        let policy = resolve_target_policy(&self.config, &provider, &model);
        let key = (agent.id(), instance_of(agent));
        let retries = self.overflow_retries.lock().unwrap().get(&key).copied().unwrap_or(0.0);
        if retries >= policy.max_overflow_retries {
            return next().await;
        }
        let generation = Self::replace_generation(agent)?;
        match self.compact_overflow(agent, &input.signal).await {
            Err(error) => {
                if !aborted(&input.signal) && Self::replace_generation(agent)? > generation {
                    self.ctx.warn(format!(
                        "context-overflow compaction failed after durable surface progress: {}; retrying from the replacement surface",
                        error.message
                    ));
                    self.overflow_retries.lock().unwrap().insert(key, retries + 1.0);
                    return Ok(Some(RequestErrorAction::Retry));
                }
                self.ctx.warn(format!(
                    "context-overflow compaction failed: {}; {}",
                    error.message,
                    if aborted(&input.signal) {
                        "cancellation prevents retry"
                    } else {
                        "preserving the original request error"
                    }
                ));
                next().await
            }
            Ok(_) => {
                if aborted(&input.signal) || Self::replace_generation(agent)? <= generation {
                    return next().await;
                }
                self.overflow_retries.lock().unwrap().insert(key, retries + 1.0);
                Ok(Some(RequestErrorAction::Retry))
            }
        }
    }

    /// `compactIfNeeded(agent, 'pressure', signal)`.
>>>>
<<<<
            warned: Mutex::default(),
            options: AgentOptions::default(),
        });
====
            warned: Mutex::default(),
            options: AgentOptions::default(),
            overflow_retries: Mutex::default(),
        });
>>>>
<<<<
        let disposed = Arc::downgrade(&engine);
====
        // Overflow recovery (index.ts:229-289): an idle agent or a
        // successful response starts a fresh recovery sequence.
        let idle = Arc::downgrade(&engine);
        ctx.on::<AgentStatus>(Arc::new(move |agent: &AgentRef, status: &str| {
            if let Some(engine) = idle.upgrade().filter(|_| status == "idle") {
                engine.overflow_retries.lock().unwrap().remove(&(agent.id(), instance_of(agent)));
            }
        }))?;
        let answered = Arc::downgrade(&engine);
        super::interim_host::on_session_event(ctx, move |agent: &AgentRef, event: &Value| {
            if let Some(engine) = answered.upgrade().filter(|_| event["type"] == "assistant/message") {
                engine.overflow_retries.lock().unwrap().remove(&(agent.id(), instance_of(agent)));
            }
        })?;
        let overflow = engine.clone();
        ctx.on::<AgentRequestError>(Arc::new(
            move |input: Arc<RequestError>, next: Next<Option<RequestErrorAction>>| {
                Box::pin(overflow.clone().on_request_error(input, next))
                    as BoxFuture<'static, Result<Option<RequestErrorAction>, String>>
            },
        ))?;
        let disposed = Arc::downgrade(&engine);
>>>>
