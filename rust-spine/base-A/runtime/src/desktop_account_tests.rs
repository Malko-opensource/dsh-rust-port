//! The desktop's `deepseekAccount` adapter: the request credential of the
//! stored grant (deepseek-account/src/index.ts `resolveToken`,
//! `resolveRequestCredential`, `rejectToken`/`expireCredential`).
use super::*;
use crate::plugin_host::{Root, RootFacts};
use crate::plugins::credentials::{
    CredentialInfo, CredentialProvider, CredentialRecordEntry, CredentialRecordInfo, Mutate, ResolvedCredential,
};
use serde_json::json;
use std::collections::HashMap;

/// `credentials` holding one record map.
#[derive(Default)]
struct Records(Mutex<HashMap<String, CredentialRecord>>);

fn unsupported<T: Send + 'static>() -> BoxFuture<'static, Result<T, String>> {
    Box::pin(async { Err("unsupported".into()) })
}

impl CredentialProvider for Arc<Records> {
    fn resolve(&self, _: &str) -> BoxFuture<'static, Result<Option<ResolvedCredential>, String>> {
        unsupported()
    }
    fn describe(&self, _: &str) -> BoxFuture<'static, Result<CredentialInfo, String>> {
        unsupported()
    }
    fn set(&self, _: &str, _: &str) -> BoxFuture<'static, Result<(), String>> {
        unsupported()
    }
    fn unset(&self, _: &str) -> BoxFuture<'static, Result<(), String>> {
        unsupported()
    }
    fn read_record(&self, key: &str) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>> {
        let record = self.0.lock().unwrap().get(key).cloned();
        Box::pin(async move { Ok(record) })
    }
    fn describe_record(&self, _: &str) -> BoxFuture<'static, Result<CredentialRecordInfo, String>> {
        unsupported()
    }
    fn list_records(&self) -> BoxFuture<'static, Result<Vec<CredentialRecordEntry>, String>> {
        unsupported()
    }
    fn modify_record(&self, _: &str, _: Mutate) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>> {
        unsupported()
    }
    fn delete_record(&self, key: &str) -> BoxFuture<'static, Result<(), String>> {
        self.0.lock().unwrap().remove(key);
        Box::pin(async { Ok(()) })
    }
}

fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

fn grant_record(token: &str, issuer: &str) -> CredentialRecord {
    CredentialRecord::Grant { payload: json!({"version": 1, "token": token, "issuer": issuer}) }
}

/// The plugin mounted over `records` with `config`; the provided services.
fn mount(records: &Arc<Records>, config: Value) -> (Context, Arc<DesktopAccount>, Arc<DeepSeekAccountService>) {
    let ctx = root();
    ctx.provide("credentials", Arc::new(Credentials(Arc::new(records.clone()))), None).unwrap();
    DesktopAccountPlugin.apply(&ctx, config).unwrap();
    let account = ctx.get::<DesktopAccount>("desktopAccount").unwrap();
    let service = ctx.get::<DeepSeekAccountService>("deepseekAccount").unwrap();
    (ctx, account, service)
}

fn stored(token: &str, issuer: &str) -> Arc<Records> {
    let records = Arc::new(Records::default());
    records.0.lock().unwrap().insert(ACCOUNT_KEY.into(), grant_record(token, issuer));
    records
}

async fn header(service: &DeepSeekAccountService, url: &str) -> Result<Option<Vec<(String, String)>>, String> {
    Ok(service.0.resolve_request_credential(url).await?.map(|credential| credential.headers))
}

#[tokio::test]
async fn releases_the_stored_grant_only_for_the_inference_origin() {
    let (_ctx, _account, service) = mount(&stored("tok-1", "https://platform.deepseek.com"), Value::Null);
    let released = header(&service, "https://api.deepseek.com/anthropic/v1/messages").await.unwrap();
    assert_eq!(released, Some(vec![("x-dsh-auth-token".to_owned(), "tok-1".to_owned())]));
    for url in [
        "https://other.deepseek.com/v1/messages",
        "http://api.deepseek.com/v1/messages",
        "https://user:secret@api.deepseek.com/v1/messages",
    ] {
        assert_eq!(header(&service, url).await.unwrap(), None, "{url}");
    }
    assert!(header(&service, "not a url").await.is_err(), "an invalid destination throws as new URL does");
}

#[tokio::test]
async fn signed_out_development_and_loopback_grants_release_nothing() {
    let (_ctx, _account, service) = mount(&Arc::new(Records::default()), Value::Null);
    assert_eq!(header(&service, "https://api.deepseek.com/v1").await.unwrap(), None, "signed out");
    let (_ctx, _account, service) = mount(&stored("dsh_mock_1", "https://platform.deepseek.com"), Value::Null);
    assert_eq!(header(&service, "https://api.deepseek.com/v1").await.unwrap(), None, "development grant");
    let (_ctx, _account, service) = mount(&stored("tok", "http://127.0.0.1:3000"), Value::Null);
    assert_eq!(header(&service, "https://api.deepseek.com/v1").await.unwrap(), None, "loopback issuer at the official API");
}

#[tokio::test]
async fn a_private_inference_origin_needs_a_grant_of_the_configured_platform() {
    let config = json!({"inferenceOrigin": "https://gateway.deepseek.test", "platformOrigin": "https://platform.deepseek.test"});
    let (_ctx, _account, service) = mount(&stored("tok", "https://platform.deepseek.test/"), config.clone());
    assert!(header(&service, "https://gateway.deepseek.test/v1").await.unwrap().is_some());
    let (_ctx, _account, service) = mount(&stored("tok", "https://platform.deepseek.com"), config);
    assert_eq!(header(&service, "https://gateway.deepseek.test/v1").await.unwrap(), None);
}

#[tokio::test]
async fn an_invalid_record_is_a_storage_failure() {
    let records = Arc::new(Records::default());
    records.0.lock().unwrap().insert(ACCOUNT_KEY.into(), CredentialRecord::ApiKey { key: Some("k".into()), env: None });
    let (_ctx, _account, service) = mount(&records, Value::Null);
    assert_eq!(header(&service, "https://api.deepseek.com/v1").await.unwrap_err(), "account: storage");
    let records = Arc::new(Records::default());
    records.0.lock().unwrap().insert(ACCOUNT_KEY.into(), CredentialRecord::Grant { payload: json!({"version": 2, "token": "t", "issuer": "https://platform.deepseek.com"}) });
    let (_ctx, _account, service) = mount(&records, Value::Null);
    assert_eq!(header(&service, "https://api.deepseek.com/v1").await.unwrap_err(), "account: storage");
}

#[tokio::test]
async fn a_rejected_grant_is_removed_and_signs_out_once() {
    let records = stored("tok-1", "https://platform.deepseek.com");
    let (ctx, _account, service) = mount(&records, Value::Null);
    let events = Arc::new(Mutex::new(Vec::new()));
    for (name, events) in [("signed-out", events.clone()), ("session-expired", events.clone())] {
        let listener: Arc<dyn Fn() + Send + Sync> = Arc::new(move || events.lock().unwrap().push(name));
        if name == "signed-out" {
            ctx.on::<AccountSignedOut>(listener).unwrap();
        } else {
            ctx.on::<SessionExpired>(listener).unwrap();
        }
    }
    let credential = service.0.resolve_request_credential("https://api.deepseek.com/v1").await.unwrap().unwrap();
    let revoked = credential.revoked.clone().unwrap();
    // A replaced grant is not the one the destination refused.
    records.0.lock().unwrap().insert(ACCOUNT_KEY.into(), grant_record("tok-2", "https://platform.deepseek.com"));
    (credential.reject)().await;
    assert!(records.0.lock().unwrap().contains_key(ACCOUNT_KEY), "a newer grant stays");
    assert!(!*revoked.borrow());
    records.0.lock().unwrap().insert(ACCOUNT_KEY.into(), grant_record("tok-1", "https://platform.deepseek.com"));
    (credential.reject)().await;
    assert!(!records.0.lock().unwrap().contains_key(ACCOUNT_KEY), "the refused grant is removed");
    assert!(*revoked.borrow(), "credentials of the removed grant are revoked");
    assert_eq!(*events.lock().unwrap(), ["session-expired", "signed-out"]);
    // The next sign-in generation starts unrevoked.
    records.0.lock().unwrap().insert(ACCOUNT_KEY.into(), grant_record("tok-3", "https://platform.deepseek.com"));
    let next = service.0.resolve_request_credential("https://api.deepseek.com/v1").await.unwrap().unwrap();
    assert!(!*next.revoked.unwrap().borrow());
}

#[tokio::test]
async fn running_task_reports_answer_until_disposed_and_unload_closes() {
    let (ctx, account, service) = mount(&stored("tok", "https://platform.deepseek.com"), Value::Null);
    assert!(!account.has_running_account_tasks());
    let dispose = service.0.register_running_task_report(Arc::new(|| true));
    assert!(account.has_running_account_tasks());
    dispose();
    assert!(!account.has_running_account_tasks());
    ctx.dispose_all().await;
    assert_eq!(header(&service, "https://api.deepseek.com/v1").await.unwrap(), None, "a closed account releases nothing");
}

#[test]
fn config_origins_follow_the_original_schema() {
    let defaults = AccountConfig::resolve(&Value::Null).unwrap();
    assert_eq!(defaults, AccountConfig { origin: "https://platform.deepseek.com".into(), inference_origin: "https://api.deepseek.com".into() });
    assert!(AccountConfig::resolve(&json!({"platformOrigin": "http://localhost:3000"})).is_err());
    let loopback = AccountConfig::resolve(&json!({"platformOrigin": "http://localhost:3000", "allowLoopbackHttp": true})).unwrap();
    assert_eq!(loopback.origin, "http://localhost:3000");
    assert!(AccountConfig::resolve(&json!({"inferenceOrigin": "https://api.deepseek.com/v1"})).is_err());
    assert!(AccountConfig::resolve(&json!({"platformOrigin": "https://platform.deepseek.com/path"})).is_err());
}
