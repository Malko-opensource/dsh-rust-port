//! packages/llm/llm-deepseek-account/tests/{provider,account-quota,account-signout,
//! account-tasks}.spec.ts over the scripted transport and the account stub.
use super::*;
use crate::plugin_host::registries::agents::ModelSelection;
use crate::plugin_host::registries::AgentHandle;
use crate::plugins::llm_deepseek::auth::tests::{AccountStub, Planes};
use crate::plugins::llm_deepseek::auth::{AuthKind as Kind, Candidate};
use crate::plugins::llm_deepseek::testkit::*;
use serde_json::json;
use std::sync::atomic::Ordering;

/// A test `agents` registry (`{ list: () => [...] }`).
pub(crate) struct ListedAgents(pub Vec<AgentRef>);

/// A running agent whose latest request used `provider`; records its cancellations.
pub(crate) struct FakeAgent {
    ctx: Context,
    provider: &'static str,
    pub cancelled: Mutex<Vec<(String, bool)>>,
}

impl AgentHandle for FakeAgent {
    fn id(&self) -> String {
        self.provider.into()
    }
    fn header(&self) -> Value {
        Value::Null
    }
    fn cwd(&self) -> String {
        "/".into()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        Ok(0)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, _: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        Vec::new()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Running
    }
    fn model_current(&self) -> Option<ModelSelection> {
        // The selection moved on after the request; the bound request context decides.
        Some(ModelSelection { provider: "another-route".into(), model: "deepseek-flash".into(), reasoning_effort: None })
    }
    fn request_context(&self) -> Option<Value> {
        Some(serde_json::json!({"provider": self.provider, "model": "deepseek-flash"}))
    }
    fn cancel(&self, cause: CancelCause, keep_inbox: bool) -> Result<(), String> {
        let reason = match cause {
            CancelCause::Hook { reason } => reason,
            _ => "other".into(),
        };
        self.cancelled.lock().unwrap().push((reason, keep_inbox));
        Ok(())
    }
}

fn route(transport: &Arc<FakeTransport>, listing: &Arc<FakeListing>) -> Route {
    Route { name: "@deepseek-ai/dsh-llm-deepseek-account", apply, transport: transport.clone(), listing: Some(listing.clone()) }
}

struct Mounted {
    ctx: Context,
    llm: Arc<crate::plugin_host::registries::llm::Llm>,
    transport: Arc<FakeTransport>,
    signed_out: tokio::sync::watch::Sender<bool>,
    stub: Arc<AccountStub>,
    account_task: Arc<FakeAgent>,
    api_key_task: Arc<FakeAgent>,
    fiber: Arc<crate::plugin_host::Fiber>,
}

const SIGNED_OUT: (&str, bool) = ("deepseek-account/signed-out", true);

/// account-signout.spec.ts `route()`: an account whose sign-out the test drives, one running
/// account task and one running API-key task, the account route; the listing fails fast.
fn mounted(token: Option<&'static str>, agents: bool, listing: Arc<FakeListing>) -> Mounted {
    let (signed_out, signal) = tokio::sync::watch::channel(false);
    let stub = Arc::new(AccountStub {
        token: Box::new(move |_| token.map(str::to_owned)),
        asked: Mutex::default(),
        rejected: Arc::default(),
        signed_out: signal,
    });
    let (ctx, llm) = host(Planes { account: Some(stub.clone()), ..Planes::default() });
    let account_task = Arc::new(FakeAgent { ctx: ctx.clone(), provider: PROVIDER, cancelled: Mutex::default() });
    let api_key_task = Arc::new(FakeAgent { ctx: ctx.clone(), provider: "deepseek-official", cancelled: Mutex::default() });
    if agents {
        let list: Vec<AgentRef> = vec![account_task.clone(), api_key_task.clone()];
        ctx.provide("agents", Arc::new(ListedAgents(list)), None).unwrap();
    }
    let transport = Arc::new(FakeTransport::default());
    let fiber = mount(&ctx, route(&transport, &listing), json!({}), None);
    Mounted { ctx, llm, transport, signed_out, stub, account_task, api_key_task, fiber }
}

fn cancelled(agent: &FakeAgent) -> Vec<(String, bool)> {
    agent.cancelled.lock().unwrap().clone()
}

fn signed_out_list(count: usize) -> Vec<(String, bool)> {
    vec![(SIGNED_OUT.0.to_owned(), SIGNED_OUT.1); count]
}

async fn finish(m: &Mounted) -> Value {
    finish_of(&collect(&m.ctx, &m.llm, PROVIDER, "deepseek-flash", messages()).await)
}

// ---------------------------------------------------------------- account-quota.spec.ts

#[tokio::test]
async fn reports_a_balance_rejection_as_account_quota_and_expires_a_rejected_token() {
    let m = mounted(Some("account-token"), true, FakeListing::failing());
    m.transport.answer(vec![Err(failure("QUOTA", Some(402)))]);
    assert_eq!(finish(&m).await["failure"]["code"], "ACCOUNT_QUOTA");
    // In-band balance failure (a stream error finish).
    m.transport.answer(vec![Ok(Some(json!({"type": "finish", "reason": {"kind": "error", "failure": {"message": "Insufficient balance", "code": "QUOTA"}}})))]);
    assert_eq!(finish(&m).await["failure"]["code"], "ACCOUNT_QUOTA");
    m.transport.answer(vec![Err(failure("AUTH", Some(401)))]);
    assert_eq!(finish(&m).await["failure"]["code"], "ACCOUNT_TOKEN_INVALID");
    assert_eq!(*m.stub.rejected.lock().unwrap(), ["account-token"]);
    // The account token travels in its own header to the route's deployment.
    let sent = m.transport.sent();
    assert_eq!(sent[0].credential, [("x-dsh-auth-token".to_owned(), "account-token".to_owned())]);
    assert_eq!(*m.stub.asked.lock().unwrap().last().unwrap(), "https://api.deepseek.com/anthropic");
    assert!(cancelled(&m.account_task).is_empty());
}

#[tokio::test]
async fn without_a_sign_in_a_request_fails_with_sign_in_required() {
    let m = mounted(None, true, FakeListing::failing());
    let reason = finish(&m).await;
    assert_eq!(reason["failure"]["code"], "ACCOUNT_SIGN_IN_REQUIRED");
    assert_eq!(reason["failure"]["message"], SIGN_IN_REQUIRED);
    assert!(m.transport.sent().is_empty());
    // Discovery hides every model without a sign-in.
    assert_eq!(m.llm.list_models(PROVIDER).await.unwrap(), Vec::<Value>::new());
}

// ---------------------------------------------------------------- account-signout.spec.ts

#[tokio::test]
async fn a_sign_out_ends_the_open_request_and_the_running_account_tasks() {
    for unload in [false, true] {
        let m = mounted(Some("account-token"), true, FakeListing::failing());
        m.transport.hold.store(true, Ordering::SeqCst);
        let (ctx, llm) = (m.ctx.clone(), m.llm.clone());
        let pending = tokio::spawn(async move { finish_of(&collect(&ctx, &llm, PROVIDER, "deepseek-flash", messages()).await) });
        while m.transport.sent().is_empty() {
            tokio::task::yield_now().await;
        }
        if unload {
            m.fiber.stop_and_settle(&m.ctx).await;
        }
        for listener in m.ctx.listeners::<AccountSignedOut>() {
            listener();
        }
        assert_eq!(cancelled(&m.account_task), signed_out_list(usize::from(!unload)));
        m.signed_out.send_replace(true);
        let reason = pending.await.unwrap();
        assert_eq!(reason["kind"], "error");
        assert_eq!(reason["failure"]["code"], "ACCOUNT_SIGN_IN_REQUIRED");
        assert_eq!(reason["failure"]["message"], SIGNED_OUT_MID_REQUEST);
        // The request that carried the signed-out token ends the tasks itself.
        assert_eq!(cancelled(&m.account_task), signed_out_list(if unload { 1 } else { 2 }));
        assert!(cancelled(&m.api_key_task).is_empty());
    }
}

#[tokio::test]
async fn a_sign_out_without_agents_still_ends_the_open_request() {
    let m = mounted(Some("account-token"), false, FakeListing::failing());
    m.transport.hold.store(true, Ordering::SeqCst);
    let (ctx, llm) = (m.ctx.clone(), m.llm.clone());
    let pending = tokio::spawn(async move { finish_of(&collect(&ctx, &llm, PROVIDER, "deepseek-flash", messages()).await) });
    while m.transport.sent().is_empty() {
        tokio::task::yield_now().await;
    }
    m.signed_out.send_replace(true);
    assert_eq!(pending.await.unwrap()["failure"]["code"], "ACCOUNT_SIGN_IN_REQUIRED");
}

#[tokio::test]
async fn a_request_signed_out_before_dispatch_is_not_sent() {
    let m = mounted(Some("account-token"), true, FakeListing::failing());
    m.signed_out.send_replace(true);
    assert_eq!(finish(&m).await["failure"]["message"], SIGNED_OUT_MID_REQUEST);
    assert!(m.transport.sent().is_empty());
    assert_eq!(cancelled(&m.account_task), signed_out_list(1));
}

#[tokio::test]
async fn a_failure_after_the_sign_out_is_the_sign_out_without_rejecting_the_token() {
    let m = mounted(Some("account-token"), true, FakeListing::failing());
    let fire = m.signed_out.clone();
    *m.transport.on_send.lock().unwrap() = Some(Box::new(move || {
        fire.send_replace(true);
    }));
    m.transport.answer(vec![Err(failure("AUTH", Some(401)))]);
    assert_eq!(finish(&m).await["failure"]["code"], "ACCOUNT_SIGN_IN_REQUIRED");
    assert!(m.stub.rejected.lock().unwrap().is_empty());
    assert_eq!(cancelled(&m.account_task), signed_out_list(1));
}

#[tokio::test]
async fn leaves_running_tasks_alone_after_failures_while_signed_in() {
    for (failed, code) in [(failure("SERVER", Some(500)), "SERVER"), (failure("AUTH", Some(401)), "ACCOUNT_TOKEN_INVALID")] {
        let m = mounted(Some("account-token"), true, FakeListing::failing());
        m.transport.answer(vec![Err(failed)]);
        assert_eq!(finish(&m).await["failure"]["code"], code);
        assert!(cancelled(&m.account_task).is_empty());
    }
}

// ---------------------------------------------------------------- account-tasks.spec.ts

#[tokio::test]
async fn sign_out_and_sign_in_guidance_follow_the_route_lifetime() {
    let m = mounted(Some("account-token"), true, FakeListing::failing());
    let guided = Arc::new(Mutex::new(0));
    let count = guided.clone();
    m.ctx.on::<ModelSignInRequired>(Arc::new(move || *count.lock().unwrap() += 1)).unwrap();
    let agent: AgentRef = m.account_task.clone();
    for listener in m.ctx.listeners::<AgentError>() {
        listener(&agent, 0, 0, SIGN_IN_REQUIRED);
        listener(&agent, 0, 0, "some other failure");
    }
    assert_eq!(*guided.lock().unwrap(), 1);
    m.fiber.stop_and_settle(&m.ctx).await;
    for listener in m.ctx.listeners::<AccountSignedOut>() {
        listener();
    }
    assert!(cancelled(&m.account_task).is_empty(), "the listener left with its owner");
}

// ---------------------------------------------------------------- provider.spec.ts

const LISTING: &str = r#"{"data":[
  {"id":"deepseek-flash","name":"DeepSeek-V4.1-Flash","context_window":1048576,"max_output_tokens":393216,"input_modalities":["text","image"],
   "api_capabilities":{"anthropic_messages":{"system_prompt_update":"in-history"}},
   "client_metadata":{"deepseek-harness":{"badge":{"text":"New","tone":"info"}}}},
  {"id":"deepseek-v5","api_capabilities":{"anthropic_messages":{}}}
]}"#;

#[tokio::test]
async fn resolves_listed_capabilities_badges_and_refuses_unservable_models() {
    let listing = FakeListing::with(serde_json::from_str(LISTING).unwrap());
    let m = mounted(Some("account-token"), true, listing.clone());
    let models = m.llm.list_models(PROVIDER).await.unwrap();
    assert_eq!(
        models,
        [json!({"provider": PROVIDER, "id": "deepseek-flash", "name": "DeepSeek-V4.1-Flash", "inputModalities": ["text", "image"],
                "badge": {"text": "New", "tone": "info"}})]
    );
    let loads = listing.loads.lock().unwrap().clone();
    assert_eq!(loads[0].0, "https://api.deepseek.com/models");
    assert_eq!(loads[0].1, [("x-dsh-auth-token".to_owned(), "account-token".to_owned())]);
    let info = m.llm.model_info(PROVIDER, "deepseek-flash").unwrap();
    assert_eq!(info.default_max_tokens, Some(256_000));
    assert_eq!(info.context_window, Some(1_048_576));
    assert_eq!(finish(&m).await["kind"], "stop");
    let refused = finish_of(&collect(&m.ctx, &m.llm, PROVIDER, "deepseek-v5", messages()).await);
    assert_eq!(refused["failure"]["code"], "MODEL_UNSUPPORTED");
    assert_eq!(m.transport.sent().len(), 1);
}

#[tokio::test]
async fn falls_back_to_the_bundled_catalog_when_the_listing_fails() {
    let m = mounted(Some("account-token"), true, FakeListing::failing());
    let ids: Vec<String> = m.llm.list_models(PROVIDER).await.unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(ids, ["deepseek-flash", "deepseek-v4-pro"]);
}

#[tokio::test]
async fn applies_model_overrides() {
    let (ctx, llm) = host(Planes { account: Some(AccountStub::new(|_| Some("t".into()))), ..Planes::default() });
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, route(&transport, &FakeListing::failing()), json!({"modelOverrides": {"deepseek-flash": {"name": "Flash"}}}), None);
    assert_eq!(llm.list_models(PROVIDER).await.unwrap()[0]["name"], "Flash");
    let fiber = ctx
        .plugin(Arc::new(route(&transport, &FakeListing::failing())), json!({"models": []}), crate::plugin_host::context::Scope::default())
        .unwrap();
    assert!(fiber.error().unwrap().starts_with("llm-deepseek-account: models is no longer configurable"));
}

#[tokio::test]
async fn connects_its_route_and_deployment_for_other_consumers() {
    let m = mounted(Some("account-token"), true, FakeListing::failing());
    let auth = m.ctx.get::<DeepSeekAuth>("deepseekAuth").unwrap();
    assert_eq!(auth.route_kind(Some(PROVIDER)), Some(Kind::Account));
    let search = AuthRequest::new("web-test", &[Kind::Account], Destination::Path("/v1/tools/search".into()));
    assert!(matches!(&auth.candidates(&search)[..], [Candidate::Ready { endpoint, .. }] if endpoint == "https://api.deepseek.com/v1/tools/search"));
    m.fiber.stop_and_settle(&m.ctx).await;
    assert_eq!(auth.route_kind(Some(PROVIDER)), None);
}
