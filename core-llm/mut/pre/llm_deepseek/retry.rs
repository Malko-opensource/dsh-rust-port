//! `@deepseek-ai/dsh-llm-retry` (packages/llm/llm-retry/src/index.ts): provider-routed
//! normal or unbounded model-request recovery on the agent loop's `agent/request-error`
//! waterfall. Each scheduled retry is durable (`llm/retry`) before its cancellable wait;
//! `llm/retry-started` follows a completed wait. The chain position lives in the
//! `llmRetry` session projection, so a resumed Session continues its budget.
use super::fired;
use crate::plugin_host::events::Next;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentRequestError, RequestError, RequestErrorAction};
use crate::plugin_host::registries::projections::{ProjectionDefinition, ProjectionHandle, SessionProjections};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context};
use crate::scalar_ops::number_text;
use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;

/// One chain's position: `(retry, retryId)`.
pub type RetryState = IndexMap<String, (u64, String)>;

/// The `llmRetry` projection.
pub struct RetryProjection;

impl ProjectionDefinition for RetryProjection {
    type State = RetryState;
    fn key(&self) -> &'static str {
        "llmRetry"
    }
    fn state_version(&self) -> u32 {
        1
    }
    fn init(&self, _header: &Value, _inherited: u64) -> RetryState {
        RetryState::new()
    }
    fn apply(&self, state: &mut RetryState, event: &Value) {
        match event["type"].as_str() {
            Some("step/start" | "turn/end") => state.clear(),
            Some("llm/retry") => {
                let data = &event["data"];
                let key = retry_state_key(data["provider"].as_str().unwrap_or_default(), data["policyKey"].as_str().unwrap_or_default());
                let retry = data["retry"].as_u64().unwrap_or_default();
                let id = data["retryId"].as_str().unwrap_or_default().to_owned();
                if state.get(&key).is_some_and(|(at, known)| *at == retry && *known == id) {
                    return;
                }
                state.insert(key, (retry, id));
            }
            _ => {}
        }
    }
}

/// `ResolvedRetryPolicy`, read from the registration's policy object.
#[derive(Clone, Debug, PartialEq)]
pub struct Policy {
    pub always: bool,
    pub max_retries: u64,
    pub retryable_codes: Vec<String>,
    pub initial_delay_ms: f64,
    pub max_delay_ms: f64,
    pub jitter_ratio: f64,
}

impl Policy {
    pub fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            always: value["mode"].as_str()? == "always",
            max_retries: value["maxRetries"].as_u64().unwrap_or_default(),
            retryable_codes: value["retryableCodes"]
                .as_array()
                .map(|codes| codes.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default(),
            initial_delay_ms: value["initialDelayMs"].as_f64()?,
            max_delay_ms: value["maxDelayMs"].as_f64()?,
            jitter_ratio: value["jitterRatio"].as_f64()?,
        })
    }

    /// `retryPolicyKey(policy)`.
    pub fn key(&self) -> String {
        let timing = format!(
            "{},{},{}",
            number_text(self.initial_delay_ms),
            number_text(self.max_delay_ms),
            number_text(self.jitter_ratio)
        );
        if self.always {
            return format!("[\"always\",{timing}]");
        }
        let mut codes = self.retryable_codes.clone();
        codes.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        let codes = serde_json::to_string(&codes).unwrap_or_default();
        format!("[\"normal\",{},{codes},{timing}]", self.max_retries)
    }

    /// `localDelay(config, retry, random)`.
    pub fn local_delay(&self, retry: u64, random: f64) -> f64 {
        let exponent = retry.saturating_sub(1).min(1024) as i32;
        let exponential = (self.initial_delay_ms * 2f64.powi(exponent)).min(self.max_delay_ms);
        let jitter = 1.0 - self.jitter_ratio + 2.0 * self.jitter_ratio * random;
        (exponential * jitter).min(self.max_delay_ms)
    }
}

/// `retryStateKey(provider, policyKey)`.
pub fn retry_state_key(provider: &str, policy_key: &str) -> String {
    serde_json::to_string(&[provider, policy_key]).unwrap_or_default()
}

/// A uniform sample in `[0, 1)` (`Math.random`).
fn sample() -> f64 {
    let random = uuid::Uuid::new_v4();
    let mut bits = [0; 8];
    bits[2..].copy_from_slice(&random.as_bytes()[..6]);
    u64::from_be_bytes(bits) as f64 / (1u64 << 48) as f64
}

fn validate_config(config: &Value) -> Result<(), String> {
    let Some(key) = config.as_object().and_then(|config| config.keys().next()) else {
        return Ok(());
    };
    if key == "retryPolicy" {
        return Err("llm-retry: retryPolicy belongs under each provider configuration".into());
    }
    Err(format!("llm-retry: unknown key \"{key}\""))
}

/// `RetryInternals`: deterministic hooks for tests.
#[derive(Clone)]
pub struct Internals {
    pub random: Arc<dyn Fn() -> f64 + Send + Sync>,
}

impl Default for Internals {
    fn default() -> Self {
        Self { random: Arc::new(sample) }
    }
}

/// Marks one admitted recovery settled when dropped.
struct Settled(watch::Sender<bool>);

impl Drop for Settled {
    fn drop(&mut self) {
        self.0.send_replace(true);
    }
}

struct Retry {
    ctx: Context,
    handle: ProjectionHandle<RetryProjection>,
    random: Arc<dyn Fn() -> f64 + Send + Sync>,
    lifetime: watch::Sender<bool>,
    active: Mutex<Vec<watch::Receiver<bool>>>,
}

/// Wait `delay_ms` unless either signal fires first; `false` when cancelled.
async fn cancellable_delay(delay_ms: f64, mut signal: Signal, mut lifetime: Signal) -> bool {
    if *signal.borrow() || *lifetime.borrow() {
        return false;
    }
    // setTimeout truncates fractional milliseconds and raises values below one.
    let wait = Duration::from_millis((delay_ms as u64).max(1));
    tokio::select! {
        _ = tokio::time::sleep(wait) => true,
        _ = fired(&mut signal) => false,
        _ = fired(&mut lifetime) => false,
    }
}

fn num(value: f64) -> Value {
    serde_json::from_str(&number_text(value)).unwrap_or(Value::Null)
}

impl Retry {
    fn stopped(&self, signal: &Signal) -> bool {
        *signal.borrow() || *self.lifetime.borrow()
    }

    async fn recover(
        self: Arc<Self>,
        input: Arc<RequestError>,
        next: Next<Option<RequestErrorAction>>,
    ) -> Result<Option<RequestErrorAction>, String> {
        let Some(policy) = input.retry_policy.as_ref().and_then(Policy::from_json) else {
            return next().await;
        };
        // Downstream recovery runs at most once.
        let mut next = Some(next);
        let mut delegate = move || {
            let next = next.take();
            async move {
                match next {
                    Some(next) => next().await,
                    None => Ok(None),
                }
            }
        };
        if self.stopped(&input.signal) {
            return Ok(None);
        }
        let code = input.failure["code"].as_str().unwrap_or_default();
        if policy.always {
            // The loop and plugin lifetime stay open until delegated recovery settles; an
            // abort then wins before the decision or fallback can mutate later state.
            let downstream = delegate().await;
            if self.stopped(&input.signal) {
                return Ok(None);
            }
            match downstream {
                Err(error) => self.ctx.warn(format!(
                    "llm-retry: provider \"{}\" always policy ignored a downstream recovery failure: {error}",
                    input.provider
                )),
                Ok(Some(RequestErrorAction::Retry)) => return Ok(Some(RequestErrorAction::Retry)),
                Ok(None) => {}
            }
        } else if !policy.retryable_codes.iter().any(|known| known == code) {
            return delegate().await;
        }
        let policy_key = policy.key();
        let state = self.handle.state_of(input.agent.as_ref());
        let previous = state.get(&retry_state_key(&input.provider, &policy_key)).cloned();
        let previous_retry = previous.as_ref().map_or(0, |(retry, _)| *retry);
        if !policy.always && previous_retry >= policy.max_retries {
            return delegate().await;
        }
        let retry = previous_retry + 1;
        let retry_id = previous.map_or_else(|| uuid::Uuid::new_v4().to_string(), |(_, id)| id);
        let retry_after = input.failure["providerRetryAfterMs"].as_f64().filter(|delay| delay.is_finite() && *delay > 0.0);
        let delay_ms = match retry_after {
            Some(delay) if delay > policy.max_delay_ms => {
                if !policy.always {
                    return delegate().await;
                }
                policy.local_delay(retry, (self.random)())
            }
            Some(delay) => delay,
            None => policy.local_delay(retry, (self.random)()),
        };
        let mut data = Map::new();
        data.insert("retryId".into(), retry_id.clone().into());
        data.insert("turn".into(), input.turn.into());
        data.insert("step".into(), input.step.into());
        data.insert("provider".into(), input.provider.clone().into());
        data.insert("mode".into(), if policy.always { "always" } else { "normal" }.into());
        data.insert("policyKey".into(), policy_key.into());
        data.insert("retry".into(), retry.into());
        if !policy.always {
            data.insert("maxRetries".into(), policy.max_retries.into());
        }
        data.insert("delayMs".into(), num(delay_ms));
        data.insert("failure".into(), input.failure.clone());
        input.agent.append("llm/retry", Value::Object(data), None, false)?;
        if !cancellable_delay(delay_ms, input.signal.clone(), self.lifetime.subscribe()).await {
            return Ok(None);
        }
        let mut started = Map::new();
        started.insert("retryId".into(), retry_id.into());
        started.insert("turn".into(), input.turn.into());
        started.insert("step".into(), input.step.into());
        started.insert("retry".into(), retry.into());
        input.agent.append("llm/retry-started", Value::Object(started), None, false)?;
        Ok(Some(RequestErrorAction::Retry))
    }
}

/// `apply(ctx, config, internals)`.
pub fn apply(ctx: &Context, config: &Value, internals: Internals) -> Result<(), String> {
    validate_config(config)?;
    let projections = ctx.get::<SessionProjections>("sessionProjections").ok_or("llm-retry: sessionProjections is unavailable")?;
    let handle = projections.register(ctx, RetryProjection)?;
    let (lifetime, _) = watch::channel(false);
    let retry = Arc::new(Retry { ctx: ctx.clone(), handle, random: internals.random, lifetime, active: Mutex::default() });
    let listener = retry.clone();
    ctx.on::<AgentRequestError>(Arc::new(move |input: Arc<RequestError>, next: Next<Option<RequestErrorAction>>| {
        // A waterfall may have captured this callback before its registration was removed:
        // after disposal it must not enter a downstream policy.
        if *listener.lifetime.borrow() {
            return Box::pin(async { Ok(None) }) as BoxFuture<'static, Result<Option<RequestErrorAction>, String>>;
        }
        let (done, settled) = watch::channel(false);
        {
            let mut active = listener.active.lock().unwrap();
            active.retain(|settled| !*settled.borrow());
            active.push(settled);
        }
        // Settled when the recovery completes or its future is dropped (a cancelled caller).
        let guard = Settled(done);
        let operation = listener.clone().recover(input, next);
        Box::pin(async move {
            let _guard = guard;
            operation.await
        })
    }))?;
    let draining = retry.clone();
    ctx.effect_async(move || {
        Box::pin(async move {
            draining.lifetime.send_replace(true);
            let active = std::mem::take(&mut *draining.active.lock().unwrap());
            for mut settled in active {
                let _ = settled.wait_for(|done| *done).await;
            }
        })
    })?;
    Ok(())
}

/// The `@deepseek-ai/dsh-llm-retry` plugin.
pub struct RetryPlugin;

impl Plugin for RetryPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-llm-retry"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents", "sessionProjections"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        apply(ctx, &config, Internals::default())
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
