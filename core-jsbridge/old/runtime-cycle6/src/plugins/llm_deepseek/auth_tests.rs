//! packages/account/deepseek-auth/tests/{destinations,candidates,authorize}.spec.ts.
use super::*;
use crate::launch_environment::{Layer, Snapshot, Source, CONTEXT_KEY};
use crate::plugin_host::context::Scope;
use crate::plugin_host::{Fiber, Root, RootFacts};
use crate::plugins::credentials::{
    CredentialInfo, CredentialProvider, CredentialRecordEntry, CredentialRecordInfo, Credentials, Mutate,
    ResolvedCredential,
};
use std::collections::HashMap;

/// A `credentials` stand-in over fixed values (harness.ts `stored`); `fail` rejects reads.
pub(crate) struct Stored(pub HashMap<String, String>, pub Option<String>);

type Record = crate::plugins::credentials::CredentialRecord;

impl CredentialProvider for Stored {
    fn resolve(&self, reference: &str) -> BoxFuture<'static, Result<Option<ResolvedCredential>, String>> {
        let out = match &self.1 {
            Some(failure) => Err(failure.clone()),
            None => Ok(self.0.get(reference).map(|value| ResolvedCredential { value: value.clone(), source: "file".into() })),
        };
        Box::pin(async move { out })
    }
    fn describe(&self, reference: &str) -> BoxFuture<'static, Result<CredentialInfo, String>> {
        let configured = self.0.get(reference).is_some_and(|value| !value.is_empty());
        Box::pin(async move { Ok(CredentialInfo { configured, source: None, writable: true, masked: None }) })
    }
    fn set(&self, _: &str, _: &str) -> BoxFuture<'static, Result<(), String>> {
        Box::pin(async { Err("unsupported".into()) })
    }
    fn unset(&self, _: &str) -> BoxFuture<'static, Result<(), String>> {
        Box::pin(async { Err("unsupported".into()) })
    }
    fn read_record(&self, _: &str) -> BoxFuture<'static, Result<Option<Record>, String>> {
        Box::pin(async { Ok(None) })
    }
    fn describe_record(&self, _: &str) -> BoxFuture<'static, Result<CredentialRecordInfo, String>> {
        Box::pin(async { Err("unsupported".into()) })
    }
    fn list_records(&self) -> BoxFuture<'static, Result<Vec<CredentialRecordEntry>, String>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn modify_record(&self, _: &str, _: Mutate) -> BoxFuture<'static, Result<Option<Record>, String>> {
        Box::pin(async { Err("unsupported".into()) })
    }
    fn delete_record(&self, _: &str) -> BoxFuture<'static, Result<(), String>> {
        Box::pin(async { Ok(()) })
    }
}

/// account-stub.ts: releases `x-dsh-auth-token` for each destination the policy answers.
pub(crate) struct AccountStub {
    pub token: Box<dyn Fn(&str) -> Option<String> + Send + Sync>,
    pub asked: Mutex<Vec<String>>,
    pub rejected: Arc<Mutex<Vec<String>>>,
    pub signed_out: Signal,
}

impl AccountStub {
    pub fn new(token: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            token: Box::new(token),
            asked: Mutex::default(),
            rejected: Arc::default(),
            signed_out: crate::plugin_host::registries::never(),
        })
    }
}

impl DeepSeekAccount for AccountStub {
    fn resolve_request_credential(&self, url: &str) -> BoxFuture<'static, Result<Option<AccountCredential>, String>> {
        self.asked.lock().unwrap().push(url.to_owned());
        let token = (self.token)(url).filter(|token| !token.is_empty());
        let rejected = self.rejected.clone();
        let revoked = self.signed_out.clone();
        Box::pin(async move {
            Ok(token.map(|token| {
                let header = token.clone();
                let reject: Reject = Arc::new(move || {
                    rejected.lock().unwrap().push(token.clone());
                    Box::pin(async {})
                });
                AccountCredential {
                    headers: vec![("x-dsh-auth-token".into(), header)],
                    revoked: Some(revoked),
                    reject,
                }
            }))
        })
    }
}

/// Planes of one test context (harness.ts `Planes`).
#[derive(Default)]
pub(crate) struct Planes {
    pub environment: Vec<(&'static str, &'static str)>,
    pub stored: Option<Vec<(&'static str, &'static str)>>,
    pub account: Option<Arc<dyn DeepSeekAccount>>,
}

pub(crate) fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

pub(crate) fn provide_planes(ctx: &Context, planes: Planes) {
    let snapshot = Snapshot::from_layers(
        [Layer {
            source: Source::Process,
            path: None,
            values: planes.environment.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
        }],
        false,
    );
    ctx.provide(CONTEXT_KEY, Arc::new(snapshot), None).unwrap();
    if let Some(stored) = planes.stored {
        let values = stored.into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        ctx.provide("credentials", Arc::new(Credentials(Arc::new(Stored(values, None)))), None).unwrap();
    }
    if let Some(account) = planes.account {
        ctx.provide("deepseekAccount", Arc::new(DeepSeekAccountService(account)), None).unwrap();
    }
}

fn mount(planes: Planes) -> (Context, Arc<DeepSeekAuth>) {
    let ctx = root();
    provide_planes(&ctx, planes);
    ctx.plugin(Arc::new(DeepSeekAuthPlugin), Value::Null, Scope::default()).unwrap();
    let auth = ctx.get::<DeepSeekAuth>("deepseekAuth").unwrap();
    (ctx, auth)
}

fn request() -> AuthRequest {
    AuthRequest::new(
        "web-test",
        &[AuthKind::Account, AuthKind::ApiKey],
        Destination::Path("/v1/tools/search".into()),
    )
}

fn billed(kind: AuthKind) -> AuthRequest {
    AuthRequest { billing: Some(Billing::Only(kind)), ..request() }
}

fn summary(entries: &[Candidate]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| match entry {
            Candidate::Ready { kind, endpoint, .. } => format!("{} {endpoint}", kind.as_str()),
            Candidate::Unresolved { kind, unresolved, .. } => format!("{} !{unresolved}", kind.as_str()),
        })
        .collect()
}

fn connect(ctx: &Context, auth: &Arc<DeepSeekAuth>, kind: AuthKind, route: &str, base: &str) {
    let base = base.to_owned();
    let dispose = auth.connect(kind, route, Arc::new(move || Ok(AuthConnection::at(base.clone())))).unwrap();
    ctx.effect(dispose).unwrap();
}

const OFFICIAL: &str = "https://api.deepseek.com/v1/tools/search";
const ROUTE: &str = "https://route.deepseek.test/anthropic";
const ACCOUNT: &str = "https://account.deepseek.test/anthropic";

// ---------------------------------------------------------------- destinations.spec.ts

#[test]
fn offers_a_kind_for_a_url_under_the_origin_of_its_deployment() {
    let (ctx, auth) = mount(Planes::default());
    connect(&ctx, &auth, AuthKind::ApiKey, "deepseek-official", ROUTE);
    let url = "https://route.deepseek.test/anthropic/v1/models";
    let request = AuthRequest { destination: Destination::Url(url.into()), ..billed(AuthKind::ApiKey) };
    assert_eq!(summary(&auth.candidates(&request)), [format!("api-key {url}")]);
}

#[test]
fn offers_no_kind_outside_the_deployment_or_with_embedded_credentials() {
    for url in [
        "https://other.deepseek.test/anthropic/v1/models",
        "http://route.deepseek.test/anthropic/v1/models",
        "https://user:secret@route.deepseek.test/anthropic/v1/models",
    ] {
        let (ctx, auth) = mount(Planes::default());
        connect(&ctx, &auth, AuthKind::ApiKey, "deepseek-official", ROUTE);
        let request = AuthRequest { destination: Destination::Url(url.into()), ..billed(AuthKind::ApiKey) };
        assert_eq!(auth.candidates(&request), [], "{url}");
    }
}

#[test]
fn marks_a_kind_unresolved_for_a_destination_that_is_no_url() {
    let (_ctx, auth) = mount(Planes::default());
    let request = AuthRequest { destination: Destination::Url("not a url".into()), ..billed(AuthKind::ApiKey) };
    assert_eq!(summary(&auth.candidates(&request)), ["api-key !connection"]);
}

#[test]
fn the_unconnected_account_deployment_is_the_official_api_or_deepseek_base_url() {
    for environment in [vec![], vec![("DEEPSEEK_BASE_URL", "")]] {
        let (_ctx, auth) = mount(Planes { environment, ..Planes::default() });
        assert_eq!(summary(&auth.candidates(&billed(AuthKind::Account))), [format!("account {OFFICIAL}")]);
    }
    let (_ctx, auth) =
        mount(Planes { environment: vec![("DEEPSEEK_BASE_URL", "https://gateway.deepseek.test/anthropic")], ..Planes::default() });
    assert_eq!(
        summary(&auth.candidates(&billed(AuthKind::Account))),
        ["account https://gateway.deepseek.test/v1/tools/search"]
    );
    // The API key stays at the official API.
    assert_eq!(summary(&auth.candidates(&billed(AuthKind::ApiKey))), [format!("api-key {OFFICIAL}")]);
}

#[test]
fn an_invalid_deepseek_base_url_leaves_the_account_deployment_unresolved() {
    for value in ["not a url", "ftp://gateway.deepseek.test", "https://user:secret@gateway.deepseek.test"] {
        let (_ctx, auth) = mount(Planes { environment: vec![("DEEPSEEK_BASE_URL", value)], ..Planes::default() });
        let entries = auth.candidates(&billed(AuthKind::Account));
        assert!(
            matches!(&entries[..], [Candidate::Unresolved { kind: AuthKind::Account, unresolved: "deployment", error }] if !error.is_empty()),
            "{value}"
        );
    }
}

// ---------------------------------------------------------------- candidates.spec.ts

#[test]
fn billing_order_while_both_model_routes_are_connected() {
    use AuthKind::*;
    let cases: [(Option<Billing>, Option<&str>, &[AuthKind]); 8] = [
        (Some(Billing::Only(ApiKey)), None, &[ApiKey]),
        (Some(Billing::Only(ApiKey)), Some("deepseek-account"), &[ApiKey]),
        (Some(Billing::Only(Account)), Some("deepseek-official"), &[Account]),
        (Some(Billing::Auto), Some("deepseek-official"), &[ApiKey]),
        (Some(Billing::Auto), Some("deepseek-account"), &[Account, ApiKey]),
        (Some(Billing::Auto), Some("moonshotai"), &[ApiKey, Account]),
        (Some(Billing::Auto), None, &[ApiKey, Account]),
        (None, None, &[ApiKey, Account]),
    ];
    for (billing, route, kinds) in cases {
        let (ctx, auth) = mount(Planes::default());
        connect(&ctx, &auth, ApiKey, "deepseek-official", ROUTE);
        connect(&ctx, &auth, Account, "deepseek-account", ACCOUNT);
        let request = AuthRequest { billing, route: route.map(str::to_owned), ..request() };
        let got: Vec<_> = auth.candidates(&request).iter().map(Candidate::kind).collect();
        assert_eq!(got, kinds, "{billing:?} {route:?}");
    }
}

#[test]
fn a_conversation_on_the_connected_account_route_tries_the_sign_in_first() {
    let (ctx, auth) = mount(Planes::default());
    connect(&ctx, &auth, AuthKind::Account, "deepseek-account", ACCOUNT);
    let request = AuthRequest { route: Some("deepseek-account".into()), ..request() };
    assert_eq!(
        summary(&auth.candidates(&request)),
        ["account https://account.deepseek.test/v1/tools/search".to_owned(), format!("api-key {OFFICIAL}")]
    );
}

#[test]
fn an_unconnected_route_orders_as_any_other_route() {
    for route in ["deepseek-account", "deepseek-official"] {
        let (_ctx, auth) = mount(Planes::default());
        let request = AuthRequest { route: Some(route.into()), ..request() };
        assert_eq!(summary(&auth.candidates(&request)), [format!("api-key {OFFICIAL}"), format!("account {OFFICIAL}")]);
    }
}

#[test]
fn never_offers_a_kind_the_destination_does_not_accept() {
    let (_ctx, auth) = mount(Planes::default());
    let asr = AuthRequest {
        accepts: vec![AuthKind::ApiKey],
        destination: Destination::Path("/v1/tools/asr".into()),
        ..request()
    };
    assert_eq!(summary(&auth.candidates(&asr)), ["api-key https://api.deepseek.com/v1/tools/asr"]);
    let refused = AuthRequest { accepts: vec![AuthKind::ApiKey], ..billed(AuthKind::Account) };
    assert_eq!(auth.candidates(&refused), []);
}

#[test]
fn route_kind_follows_the_connecting_plugin_lifetime() {
    let (ctx, auth) = mount(Planes::default());
    let kinds = |auth: &DeepSeekAuth| {
        [Some("gateway"), Some("deepseek-account"), Some("deepseek-official"), None].map(|route| auth.route_kind(route))
    };
    assert_eq!(kinds(&auth), [None, None, None, None]);
    connect(&ctx, &auth, AuthKind::ApiKey, "gateway", ROUTE);
    let fiber = account_route(&ctx);
    assert_eq!(kinds(&auth), [Some(AuthKind::ApiKey), Some(AuthKind::Account), None, None]);
    fiber.stop(&ctx);
    assert_eq!(kinds(&auth), [Some(AuthKind::ApiKey), None, None, None]);
}

struct Connecting(AuthKind, &'static str, &'static str);
impl Plugin for Connecting {
    fn name(&self) -> &str {
        "route"
    }
    fn inject(&self) -> crate::plugin_host::fiber::Inject {
        crate::plugin_host::fiber::Inject::required(&["deepseekAuth"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let auth = ctx.get::<DeepSeekAuth>("deepseekAuth").unwrap();
        connect(ctx, &auth, self.0, self.1, self.2);
        Ok(())
    }
}

fn account_route(ctx: &Context) -> Arc<Fiber> {
    ctx.plugin(Arc::new(Connecting(AuthKind::Account, "deepseek-account", ACCOUNT)), Value::Null, Scope::default()).unwrap()
}

#[test]
fn connections_bind_each_kind_to_its_deployment_and_are_read_per_request() {
    let (ctx, auth) = mount(Planes::default());
    connect(&ctx, &auth, AuthKind::ApiKey, "deepseek-official", ROUTE);
    connect(&ctx, &auth, AuthKind::Account, "deepseek-account", ACCOUNT);
    assert_eq!(
        summary(&auth.candidates(&request())),
        ["api-key https://route.deepseek.test/v1/tools/search", "account https://account.deepseek.test/v1/tools/search"]
    );
    let (ctx, auth) = mount(Planes::default());
    let base = Arc::new(Mutex::new(ROUTE.to_owned()));
    let read = base.clone();
    let dispose = auth
        .connect(AuthKind::ApiKey, "deepseek-official", Arc::new(move || Ok(AuthConnection::at(read.lock().unwrap().clone()))))
        .unwrap();
    ctx.effect(dispose).unwrap();
    *base.lock().unwrap() = "https://next.deepseek.test/anthropic".into();
    assert_eq!(summary(&auth.candidates(&billed(AuthKind::ApiKey))), ["api-key https://next.deepseek.test/v1/tools/search"]);
}

#[test]
fn a_connection_leaves_with_its_plugin() {
    let (ctx, auth) = mount(Planes::default());
    let fiber = ctx
        .plugin(Arc::new(Connecting(AuthKind::ApiKey, "deepseek-official", ROUTE)), Value::Null, Scope::default())
        .unwrap();
    assert_eq!(summary(&auth.candidates(&billed(AuthKind::ApiKey))), ["api-key https://route.deepseek.test/v1/tools/search"]);
    fiber.stop(&ctx);
    assert_eq!(summary(&auth.candidates(&billed(AuthKind::ApiKey))), [format!("api-key {OFFICIAL}")]);
}

#[test]
fn refuses_a_second_connection_of_one_kind() {
    let (ctx, auth) = mount(Planes::default());
    connect(&ctx, &auth, AuthKind::Account, "deepseek-account", ACCOUNT);
    let Err(failure) = auth.connect(AuthKind::Account, "another-account-route", Arc::new(|| Ok(AuthConnection::at(ROUTE)))) else {
        panic!("a second account connection was accepted");
    };
    assert_eq!(failure.code, "DUPLICATE_CONNECTION");
    assert_eq!(failure.message, "deepseek-auth: the account deployment is already connected");
}

#[test]
fn prefers_the_connection_a_request_carries() {
    let (ctx, auth) = mount(Planes::default());
    connect(&ctx, &auth, AuthKind::ApiKey, "deepseek-official", ROUTE);
    let request = AuthRequest {
        connections: vec![(AuthKind::ApiKey, AuthConnection::at("https://own.deepseek.test/api/v1/tools"))],
        ..billed(AuthKind::ApiKey)
    };
    assert_eq!(summary(&auth.candidates(&request)), ["api-key https://own.deepseek.test/v1/tools/search"]);
}

#[test]
fn unresolvable_connected_settings_mark_the_kind_unresolved() {
    let (ctx, auth) = mount(Planes::default());
    let dispose = auth.connect(AuthKind::ApiKey, "deepseek-official", Arc::new(|| Err("settings do not resolve".into()))).unwrap();
    ctx.effect(dispose).unwrap();
    connect(&ctx, &auth, AuthKind::Account, "deepseek-account", "not a url");
    let entries = auth.candidates(&request());
    assert_eq!(
        entries[0],
        Candidate::Unresolved { kind: AuthKind::ApiKey, unresolved: "connection", error: "Error: settings do not resolve".into() }
    );
    assert!(matches!(entries[1], Candidate::Unresolved { kind: AuthKind::Account, unresolved: "connection", .. }));
}

// ---------------------------------------------------------------- authorize.spec.ts

fn header_map(authorization: &Authorization) -> Vec<(&str, &str)> {
    authorization.headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

#[tokio::test]
async fn the_api_key_is_read_under_deepseek_api_key_and_sent_as_a_bearer_token() {
    let (_ctx, auth) = mount(Planes { stored: Some(vec![("DEEPSEEK_API_KEY", " sk-stored ")]), ..Planes::default() });
    let request = billed(AuthKind::ApiKey);
    assert!(auth.configured(&auth.candidates(&request)[0]).await.unwrap());
    let authorization = auth.authorize(&request, None).await.unwrap().unwrap();
    assert_eq!(authorization.kind, AuthKind::ApiKey);
    assert_eq!(authorization.endpoint, OFFICIAL);
    assert_eq!(authorization.reference.as_deref(), Some("DEEPSEEK_API_KEY"));
    assert_eq!(header_map(&authorization), [("authorization", "Bearer sk-stored")]);
    assert!(authorization.revoked.is_none() && authorization.reject.is_none());
}

#[tokio::test]
async fn the_api_key_is_sent_in_the_headers_the_request_names() {
    for (names, expected) in [
        (vec!["x-api-key"], vec![("x-api-key", "sk-stored")]),
        (vec!["x-api-key", "authorization"], vec![("x-api-key", "sk-stored"), ("authorization", "Bearer sk-stored")]),
    ] {
        let (_ctx, auth) = mount(Planes { stored: Some(vec![("DEEPSEEK_API_KEY", "sk-stored")]), ..Planes::default() });
        let request = AuthRequest {
            api_key_headers: Some(names.iter().map(|name| (*name).to_owned()).collect()),
            ..billed(AuthKind::ApiKey)
        };
        assert_eq!(header_map(&auth.authorize(&request, None).await.unwrap().unwrap()), expected);
    }
}

#[tokio::test]
async fn the_api_key_is_read_under_the_reference_of_its_connection() {
    let (ctx, auth) = mount(Planes {
        stored: Some(vec![("DEEPSEEK_API_KEY", "sk-default"), ("ROUTE_KEY", "sk-route")]),
        ..Planes::default()
    });
    let dispose = auth
        .connect(
            AuthKind::ApiKey,
            "deepseek-official",
            Arc::new(|| {
                Ok(AuthConnection {
                    base_url: "https://route.deepseek.test".into(),
                    reference: Some("ROUTE_KEY".into()),
                    owner: None,
                })
            }),
        )
        .unwrap();
    ctx.effect(dispose).unwrap();
    let authorization = auth.authorize(&billed(AuthKind::ApiKey), None).await.unwrap().unwrap();
    assert_eq!(authorization.reference.as_deref(), Some("ROUTE_KEY"));
    assert_eq!(header_map(&authorization), [("authorization", "Bearer sk-route")]);
}

#[tokio::test]
async fn the_launch_environment_answers_only_without_a_credentials_service() {
    let (_ctx, ambient) = mount(Planes { environment: vec![("DEEPSEEK_API_KEY", "sk-ambient")], ..Planes::default() });
    let request = billed(AuthKind::ApiKey);
    assert_eq!(header_map(&ambient.authorize(&request, None).await.unwrap().unwrap()), [("authorization", "Bearer sk-ambient")]);
    let (_ctx, authoritative) =
        mount(Planes { environment: vec![("DEEPSEEK_API_KEY", "sk-ambient")], stored: Some(vec![]), ..Planes::default() });
    assert!(!authoritative.configured(&authoritative.candidates(&request)[0]).await.unwrap());
    assert!(authoritative.authorize(&request, None).await.unwrap().is_none());
}

#[tokio::test]
async fn refuses_an_unusable_key_naming_its_owner_and_reference_never_the_key() {
    for (value, owner, message) in [
        (
            "   ",
            None,
            "web-test: the API key resolved from DEEPSEEK_API_KEY is blank; set DEEPSEEK_API_KEY to the raw key (the web Models page writes it) or export it in the launching environment",
        ),
        (
            "sk-你好",
            Some("llm-deepseek"),
            "llm-deepseek: the API key resolved from DEEPSEEK_API_KEY contains characters no HTTP header can carry; set DEEPSEEK_API_KEY to the raw key alone (the web Models page writes it)",
        ),
    ] {
        let (_ctx, auth) = mount(Planes { stored: Some(vec![("DEEPSEEK_API_KEY", value)]), ..Planes::default() });
        let request = AuthRequest {
            connections: vec![(
                AuthKind::ApiKey,
                AuthConnection { base_url: "https://api.deepseek.com".into(), reference: None, owner: owner.map(str::to_owned) },
            )],
            ..billed(AuthKind::ApiKey)
        };
        let failure = auth.authorize(&request, None).await.err().unwrap();
        assert_eq!((failure.code, failure.message.as_str()), ("INVALID_CREDENTIAL", message));
    }
}

#[tokio::test]
async fn starts_no_read_for_a_cancelled_lookup() {
    let (_ctx, auth) = mount(Planes { stored: Some(vec![("DEEPSEEK_API_KEY", "sk-stored")]), ..Planes::default() });
    let (abort, signal) = tokio::sync::watch::channel(false);
    abort.send_replace(true);
    assert_eq!(auth.authorize(&billed(AuthKind::ApiKey), Some(&signal)).await.err().unwrap().code, "ABORTED");
}

#[tokio::test]
async fn the_account_sign_in_is_absent_without_the_account_service() {
    let (_ctx, auth) = mount(Planes::default());
    let request = billed(AuthKind::Account);
    assert!(!auth.configured(&auth.candidates(&request)[0]).await.unwrap());
    assert!(auth.authorize(&request, None).await.unwrap().is_none());
}

#[tokio::test]
async fn the_account_sign_in_is_what_the_account_service_releases() {
    let (signed_out, signal) = tokio::sync::watch::channel(false);
    let stub = Arc::new(AccountStub {
        token: Box::new(|_| Some("account-token".into())),
        asked: Mutex::default(),
        rejected: Arc::default(),
        signed_out: signal,
    });
    let (_ctx, auth) = mount(Planes { account: Some(stub.clone()), ..Planes::default() });
    let request = billed(AuthKind::Account);
    assert!(auth.configured(&auth.candidates(&request)[0]).await.unwrap());
    let authorization = auth.authorize(&request, None).await.unwrap().unwrap();
    assert_eq!((authorization.kind, authorization.endpoint.as_str()), (AuthKind::Account, OFFICIAL));
    assert_eq!(header_map(&authorization), [("x-dsh-auth-token", "account-token")]);
    signed_out.send_replace(true);
    assert!(*authorization.revoked.clone().unwrap().borrow());
    assert_eq!(*stub.asked.lock().unwrap(), [OFFICIAL, OFFICIAL]);
    (authorization.reject.unwrap())().await;
    assert_eq!(*stub.rejected.lock().unwrap(), ["account-token"]);
}

#[tokio::test]
async fn the_account_sign_in_is_absent_while_nothing_is_released_and_cancelled_lookups_read_nothing() {
    let stub = AccountStub::new(|_| None);
    let (_ctx, auth) = mount(Planes { account: Some(stub.clone()), ..Planes::default() });
    let request = billed(AuthKind::Account);
    assert!(auth.authorize(&request, None).await.unwrap().is_none());
    stub.asked.lock().unwrap().clear();
    let (abort, signal) = tokio::sync::watch::channel(false);
    abort.send_replace(true);
    assert_eq!(auth.authorize(&request, Some(&signal)).await.err().unwrap().code, "ABORTED");
    assert!(stub.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn authorize_releases_the_first_kind_with_a_credential_without_reading_a_later_one() {
    let stub = AccountStub::new(|_| Some("account-token".into()));
    let (_ctx, auth) =
        mount(Planes { stored: Some(vec![("DEEPSEEK_API_KEY", "sk-stored")]), account: Some(stub.clone()), ..Planes::default() });
    assert_eq!(auth.authorize(&request(), None).await.unwrap().unwrap().kind, AuthKind::ApiKey);
    assert!(stub.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn authorize_moves_to_the_next_kind_and_releases_nothing_when_none_has_one() {
    let (_ctx, with_account) =
        mount(Planes { stored: Some(vec![]), account: Some(AccountStub::new(|_| Some("account-token".into()))), ..Planes::default() });
    assert_eq!(with_account.authorize(&request(), None).await.unwrap().unwrap().kind, AuthKind::Account);
    let (_ctx, empty) = mount(Planes { stored: Some(vec![]), ..Planes::default() });
    assert!(empty.authorize(&request(), None).await.unwrap().is_none());
}

#[tokio::test]
async fn authorize_stops_at_an_unresolved_kind() {
    let stub = AccountStub::new(|_| Some("account-token".into()));
    let (ctx, auth) = mount(Planes { account: Some(stub.clone()), ..Planes::default() });
    let dispose = auth.connect(AuthKind::ApiKey, "deepseek-official", Arc::new(|| Err("settings do not resolve".into()))).unwrap();
    ctx.effect(dispose).unwrap();
    let stopped = auth.authorize(&request(), None).await.err().unwrap();
    assert_eq!(stopped.code, "UNRESOLVED_CONNECTION");
    assert!(stopped.message.contains("the api-key connection does not resolve: Error: settings do not resolve"));
    assert!(stub.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn authorize_propagates_a_credential_store_failure() {
    let (ctx, auth) = mount(Planes::default());
    ctx.provide("credentials", Arc::new(Credentials(Arc::new(Stored(HashMap::new(), Some("store unreadable".into()))))), None)
        .unwrap();
    let failure = auth.authorize(&billed(AuthKind::ApiKey), None).await.err().unwrap();
    assert_eq!(failure.message, "store unreadable");
}
