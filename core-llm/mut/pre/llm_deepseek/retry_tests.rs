//! packages/llm/llm-retry/tests/{retry,persistence,initialization}.spec.ts at the
//! `agent/request-error` boundary (the agent loop's own retry loop is the spine's), plus the
//! policy key and backoff recorded from the original (fixtures/retry.json).
use super::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::events::waterfall;
use crate::plugins::context::testkit::{provide_projections, root_at, scratch, Clock, TestAgent};
use serde_json::json;

struct Harness {
    ctx: Context,
    agent: Arc<TestAgent>,
    fiber: Arc<crate::plugin_host::Fiber>,
    _dir: tempfile::TempDir,
}

struct WithInternals(Internals);
impl Plugin for WithInternals {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-llm-retry"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["sessionProjections"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        apply(ctx, &config, self.0.clone())
    }
}

fn harness(random: f64) -> Harness {
    let dir = scratch("llm-retry");
    let ctx = root_at(dir.path(), Default::default());
    provide_projections(&ctx);
    let internals = Internals { random: Arc::new(move || random) };
    let fiber = ctx.plugin(Arc::new(WithInternals(internals)), Value::Null, Scope::default()).unwrap();
    assert_eq!(fiber.error(), None);
    let agent = TestAgent::with("s-1", &Clock::at(0.0), "/".into(), Some(ctx.clone()));
    Harness { ctx, agent, fiber, _dir: dir }
}

fn normal(max_retries: u64, initial: f64, max: f64, jitter: f64) -> Value {
    json!({"mode": "normal", "maxRetries": max_retries,
           "retryableCodes": ["EMPTY_RESPONSE", "INVALID_TOOL_ARGUMENTS", "RATE_LIMIT", "SERVER", "TIMEOUT", "TRANSPORT"],
           "initialDelayMs": initial, "maxDelayMs": max, "jitterRatio": jitter})
}

fn always(initial: f64, max: f64, jitter: f64) -> Value {
    json!({"mode": "always", "initialDelayMs": initial, "maxDelayMs": max, "jitterRatio": jitter})
}

impl Harness {
    fn input(&self, provider: &str, policy: Option<Value>, failure: Value, signal: Signal) -> Arc<RequestError> {
        Arc::new(RequestError {
            agent: self.agent.clone(),
            turn: 1,
            step: 1,
            provider: provider.into(),
            failure,
            retry_policy: policy,
            signal,
        })
    }

    async fn fail(&self, provider: &str, policy: Option<Value>, failure: Value) -> Option<RequestErrorAction> {
        let input = self.input(provider, policy, failure, crate::plugin_host::registries::never());
        waterfall(self.ctx.listeners::<AgentRequestError>(), input, delegate_none()).await.unwrap()
    }

    fn events(&self, kind: &str) -> Vec<Value> {
        self.agent.snapshot().iter().filter(|event| event["type"] == kind).map(|event| event["data"].clone()).collect()
    }

    fn state(&self) -> RetryState {
        let projections = self.ctx.get::<SessionProjections>("sessionProjections").unwrap();
        projections.register(&self.ctx, RetryProjection).unwrap().state_of(self.agent.as_ref())
    }
}

fn delegate_none() -> Next<Option<RequestErrorAction>> {
    Box::new(|| Box::pin(async { Ok(None) }))
}

fn code(code: &str) -> Value {
    json!({"message": format!("{code} failure"), "code": code})
}

#[tokio::test(start_paused = true)]
async fn records_the_scheduled_delay_before_retrying() {
    let h = harness(0.5);
    let policy = normal(2, 500.0, 10_000.0, 0.2);
    assert_eq!(h.fail("mock", Some(policy.clone()), code("SERVER")).await, Some(RequestErrorAction::Retry));
    let retry = h.events("llm/retry");
    assert_eq!(retry.len(), 1);
    let id = retry[0]["retryId"].as_str().unwrap().to_owned();
    assert_eq!(
        retry[0],
        json!({"retryId": id, "turn": 1, "step": 1, "provider": "mock", "mode": "normal",
               "policyKey": "[\"normal\",2,[\"EMPTY_RESPONSE\",\"INVALID_TOOL_ARGUMENTS\",\"RATE_LIMIT\",\"SERVER\",\"TIMEOUT\",\"TRANSPORT\"],500,10000,0.2]",
               "retry": 1, "maxRetries": 2, "delayMs": 500, "failure": code("SERVER")})
    );
    assert_eq!(h.events("llm/retry-started"), [json!({"retryId": id, "turn": 1, "step": 1, "retry": 1})]);
}

#[tokio::test(start_paused = true)]
async fn applies_bounded_exponential_backoff_and_stops_after_the_budget() {
    let h = harness(0.0);
    let policy = normal(2, 100.0, 150.0, 0.5);
    for _ in 0..2 {
        assert_eq!(h.fail("mock", Some(policy.clone()), code("TRANSPORT")).await, Some(RequestErrorAction::Retry));
    }
    assert_eq!(h.fail("mock", Some(policy.clone()), code("TRANSPORT")).await, None);
    let delays: Vec<f64> = h.events("llm/retry").iter().map(|data| data["delayMs"].as_f64().unwrap()).collect();
    // 100 × 2^(n-1), capped at 150, times (1 - 0.5 + 2 × 0.5 × 0).
    assert_eq!(delays, [50.0, 75.0]);
    let events = h.events("llm/retry");
    assert_eq!(events[0]["retryId"], events[1]["retryId"], "one chain keeps its retry id");
    // A new step starts a fresh budget.
    h.agent.push("step/start", json!({}));
    assert_eq!(h.fail("mock", Some(policy), code("TRANSPORT")).await, Some(RequestErrorAction::Retry));
    assert_eq!(h.events("llm/retry").last().unwrap()["retry"], 1);
}

#[tokio::test(start_paused = true)]
async fn accepts_the_zero_delay_lower_jitter_bound() {
    let h = harness(0.0);
    assert_eq!(h.fail("mock", Some(normal(1, 10.0, 10.0, 1.0)), code("SERVER")).await, Some(RequestErrorAction::Retry));
    assert_eq!(h.events("llm/retry")[0]["delayMs"], 0);
}

#[tokio::test(start_paused = true)]
async fn uses_a_bounded_retry_after_verbatim_and_delegates_an_over_cap_instruction() {
    let h = harness(0.5);
    let policy = normal(3, 100.0, 1_000.0, 0.0);
    let mut failure = code("RATE_LIMIT");
    failure["providerRetryAfterMs"] = json!(750);
    assert_eq!(h.fail("mock", Some(policy.clone()), failure.clone()).await, Some(RequestErrorAction::Retry));
    assert_eq!(h.events("llm/retry")[0]["delayMs"], 750);
    failure["providerRetryAfterMs"] = json!(1_001);
    assert_eq!(h.fail("mock", Some(policy), failure.clone()).await, None);
    assert_eq!(h.events("llm/retry").len(), 1);
    // Always mode uses local jittered backoff for an over-cap instruction.
    let h = harness(0.5);
    assert_eq!(h.fail("mock", Some(always(100.0, 1_000.0, 0.0)), failure).await, Some(RequestErrorAction::Retry));
    assert_eq!(h.events("llm/retry")[0]["delayMs"], 100);
    assert!(h.events("llm/retry")[0].get("maxRetries").is_none());
}

#[tokio::test(start_paused = true)]
async fn delegates_non_transient_failures_and_unpoliced_routes() {
    let h = harness(0.5);
    assert_eq!(h.fail("mock", Some(normal(2, 1.0, 1.0, 0.0)), code("AUTH")).await, None);
    assert_eq!(h.fail("mock", None, code("SERVER")).await, None);
    assert!(h.events("llm/retry").is_empty());
}

#[tokio::test(start_paused = true)]
async fn selects_the_budget_by_the_failed_request_provider() {
    let h = harness(0.5);
    let policy = normal(1, 1.0, 1.0, 0.0);
    assert_eq!(h.fail("mock", Some(policy.clone()), code("SERVER")).await, Some(RequestErrorAction::Retry));
    assert_eq!(h.fail("mock", Some(policy.clone()), code("SERVER")).await, None);
    // Another provider (or another policy) has its own chain within the same step.
    assert_eq!(h.fail("other", Some(policy.clone()), code("SERVER")).await, Some(RequestErrorAction::Retry));
    let state = h.state();
    assert_eq!(state.len(), 2);
    assert_eq!(state[&retry_state_key("mock", &Policy::from_json(&policy).unwrap().key())].0, 1);
}

#[tokio::test(start_paused = true)]
async fn always_mode_is_unbounded_and_lets_downstream_recovery_run_first() {
    let h = harness(0.5);
    for retry in 1..=8 {
        assert_eq!(h.fail("mock", Some(always(10.0, 20.0, 0.0)), code("AUTH")).await, Some(RequestErrorAction::Retry));
        assert_eq!(h.events("llm/retry").last().unwrap()["retry"], retry);
    }
    // A downstream retry decision wins without recording a retry of this policy.
    let before = h.events("llm/retry").len();
    let input = h.input("mock", Some(always(10.0, 20.0, 0.0)), code("SERVER"), crate::plugin_host::registries::never());
    let downstream: Next<Option<RequestErrorAction>> = Box::new(|| Box::pin(async { Ok(Some(RequestErrorAction::Retry)) }));
    let action = waterfall(h.ctx.listeners::<AgentRequestError>(), input, downstream).await.unwrap();
    assert_eq!(action, Some(RequestErrorAction::Retry));
    assert_eq!(h.events("llm/retry").len(), before);
    // A downstream failure is ignored and the always fallback still retries.
    let input = h.input("mock", Some(always(10.0, 20.0, 0.0)), code("SERVER"), crate::plugin_host::registries::never());
    let failing: Next<Option<RequestErrorAction>> = Box::new(|| Box::pin(async { Err("downstream broke".to_owned()) }));
    let action = waterfall(h.ctx.listeners::<AgentRequestError>(), input, failing).await.unwrap();
    assert_eq!(action, Some(RequestErrorAction::Retry));
}

#[tokio::test(start_paused = true)]
async fn cancellation_during_backoff_wins_without_opening_another_attempt() {
    let h = harness(0.5);
    let (abort, signal) = tokio::sync::watch::channel(false);
    let input = h.input("mock", Some(normal(2, 5_000.0, 5_000.0, 0.0)), code("SERVER"), signal);
    let pending = waterfall(h.ctx.listeners::<AgentRequestError>(), input, delegate_none());
    let task = tokio::spawn(pending);
    tokio::task::yield_now().await;
    assert_eq!(h.events("llm/retry").len(), 1, "the retry is durable before its wait");
    abort.send_replace(true);
    assert_eq!(task.await.unwrap().unwrap(), None);
    assert!(h.events("llm/retry-started").is_empty());
    // An already-cancelled request is not recovered.
    let (abort, signal) = tokio::sync::watch::channel(false);
    abort.send_replace(true);
    let input = h.input("mock", Some(normal(2, 1.0, 1.0, 0.0)), code("SERVER"), signal);
    assert_eq!(waterfall(h.ctx.listeners::<AgentRequestError>(), input, delegate_none()).await.unwrap(), None);
    assert_eq!(h.events("llm/retry").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn disposal_aborts_and_drains_a_captured_backoff() {
    let h = harness(0.5);
    let listeners = h.ctx.listeners::<AgentRequestError>();
    let input = h.input("mock", Some(normal(2, 60_000.0, 60_000.0, 0.0)), code("SERVER"), crate::plugin_host::registries::never());
    let task = tokio::spawn(waterfall(listeners.clone(), input, delegate_none()));
    tokio::task::yield_now().await;
    h.fiber.stop_and_settle(&h.ctx).await;
    assert_eq!(task.await.unwrap().unwrap(), None);
    assert!(h.events("llm/retry-started").is_empty());
    // A callback captured before disposal does not enter downstream policy, even for a
    // route without a policy (which an active plugin delegates at once).
    let input = h.input("mock", None, code("AUTH"), crate::plugin_host::registries::never());
    let entered = Arc::new(Mutex::new(false));
    let flag = entered.clone();
    let downstream: Next<Option<RequestErrorAction>> = Box::new(move || {
        *flag.lock().unwrap() = true;
        Box::pin(async { Ok(Some(RequestErrorAction::Retry)) })
    });
    assert_eq!(waterfall(listeners, input, downstream).await.unwrap(), None);
    assert!(!*entered.lock().unwrap());
}

#[test]
fn the_projection_keeps_its_state_when_a_recorded_retry_is_applied_again() {
    let projection = RetryProjection;
    let mut state = projection.init(&Value::Null, 0);
    let event = json!({"type": "llm/retry", "data": {"provider": "mock", "policyKey": "k", "retry": 1, "retryId": "r"}});
    projection.apply(&mut state, &event);
    let once = state.clone();
    projection.apply(&mut state, &event);
    assert_eq!(state, once);
    assert_eq!(state[&retry_state_key("mock", "k")], (1, "r".to_owned()));
    projection.apply(&mut state, &json!({"type": "turn/end", "data": {}}));
    assert!(state.is_empty());
}

#[test]
fn rejects_executor_config() {
    assert_eq!(
        validate_config(&json!({"retryPolicy": {}})).unwrap_err(),
        "llm-retry: retryPolicy belongs under each provider configuration"
    );
    assert_eq!(validate_config(&json!({"other": 1})).unwrap_err(), "llm-retry: unknown key \"other\"");
    assert!(validate_config(&json!({})).is_ok() && validate_config(&Value::Null).is_ok());
}

/// Policy keys and local delays equal the original's for the recorded policies.
#[test]
fn policy_key_and_delay_match_the_original() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("fixtures/retry.json")).unwrap();
    for case in &cases {
        let resolved = crate::plugins::llm_deepseek::config::js_numbers(
            crate::llm_retry::Policy::resolve(Some(case["config"].clone()).filter(|config| !config.is_null())).unwrap().to_json(),
        );
        let sorted = crate::plugins::llm_deepseek::config::tests::sorted_codes;
        assert_eq!(sorted(resolved.clone()), sorted(case["policy"].clone()));
        let policy = Policy::from_json(&resolved).unwrap();
        assert_eq!(policy.key(), case["policyKey"].as_str().unwrap());
        for delay in case["delays"].as_array().unwrap() {
            let got = policy.local_delay(delay[0].as_u64().unwrap(), delay[1].as_f64().unwrap());
            assert_eq!(got, delay[2].as_f64().unwrap(), "{delay}");
        }
    }
}

/// A recovery whose future the caller drops (a cancelled turn) still settles, so
/// disposal does not wait for it forever.
#[tokio::test(start_paused = true)]
async fn disposal_does_not_wait_for_a_dropped_recovery() {
    let h = harness(0.5);
    let input = h.input("mock", Some(normal(2, 60_000.0, 60_000.0, 0.0)), code("SERVER"), crate::plugin_host::registries::never());
    let task = tokio::spawn(waterfall(h.ctx.listeners::<AgentRequestError>(), input, delegate_none()));
    tokio::task::yield_now().await;
    task.abort();
    let _ = task.await;
    let settled = tokio::time::timeout(std::time::Duration::from_secs(3600), h.fiber.stop_and_settle(&h.ctx)).await;
    assert!(settled.is_ok(), "disposal waited for a dropped recovery");
}
