//! packages/llm/llm-deepseek-api-key/tests/{discovery,listing,config}.spec.ts and the
//! route-credential / official-route-turn cases of llm-deepseek, over the scripted transport.
use super::*;
use crate::plugin_host::registries::llm::CallConfig;
use crate::plugins::llm_deepseek::auth::tests::Planes;
use crate::plugins::llm_deepseek::auth::{Authorization, Candidate};
use crate::plugins::llm_deepseek::testkit::*;
use serde_json::json;

fn route(transport: &Arc<FakeTransport>, listing: Option<&Arc<FakeListing>>) -> Route {
    Route { name: "@deepseek-ai/dsh-llm-deepseek-api-key", apply, transport: transport.clone(), listing: listing.cloned() }
}

fn keyed(key: &'static str) -> Planes {
    Planes { environment: vec![("DEEPSEEK_API_KEY", key)], ..Planes::default() }
}

const LISTING: &str = r#"{"data":[
  {"id":"deepseek-v4-pro","name":"DeepSeek-V4-Pro","context_window":1048576,"max_output_tokens":393216,"input_modalities":["text"],"api_capabilities":{"anthropic_messages":{}}},
  {"id":"deepseek-v5","api_capabilities":{"anthropic_messages":{}}},
  {"id":"deepseek-next","client_requirements":{"deepseek-harness":{"min_version":"9.0.0"}},"api_capabilities":{"anthropic_messages":{}},
   "client_metadata":{"deepseek-harness":{"badge":{"text":"Soon","tone":"info"}}}}
]}"#;

#[tokio::test]
async fn hides_models_without_an_api_key() {
    for planes in [Planes::default(), keyed("")] {
        let (ctx, llm) = host(planes);
        let listing = FakeListing::with(serde_json::from_str(LISTING).unwrap());
        mount(&ctx, route(&Arc::default(), Some(&listing)), json!({}), None);
        assert_eq!(llm.list_models(PROVIDER).await.unwrap(), Vec::<Value>::new());
        assert_eq!(listing.count(), 0, "no listing request without a credential");
    }
}

#[tokio::test]
async fn advertises_configured_models_with_an_api_key() {
    let (ctx, llm) = host(keyed("fixture-api-key"));
    mount(&ctx, route(&Arc::default(), None), json!({"models": [{"id": "configured-model"}]}), None);
    assert_eq!(
        llm.list_models(PROVIDER).await.unwrap(),
        [json!({"provider": "deepseek-official", "id": "configured-model", "name": "configured-model", "inputModalities": ["text"]})]
    );
}

#[tokio::test]
async fn reports_malformed_credentials_under_the_settings_namespace() {
    for (entry, owner) in [(None, "llm-deepseek-api-key"), (Some("llm-deepseek"), "llm-deepseek")] {
        let (ctx, llm) = host(keyed("invalid\nheader"));
        mount(&ctx, route(&Arc::default(), None), json!({"models": [{"id": "m"}]}), entry);
        let failure = llm.list_models(PROVIDER).await.unwrap_err();
        assert!(
            failure.message.starts_with(&format!(
                "{owner}: the API key resolved from DEEPSEEK_API_KEY contains characters no HTTP header can carry"
            )),
            "{}",
            failure.message
        );
    }
}

#[tokio::test]
async fn connects_its_route_key_reference_and_deployment() {
    let (ctx, _llm) = host(Planes {
        environment: vec![("DEEPSEEK_API_KEY", "default-key"), ("ROUTE_KEY", "fixture-api-key")],
        ..Planes::default()
    });
    let auth = ctx.get::<DeepSeekAuth>("deepseekAuth").unwrap();
    let search = AuthRequest {
        billing: Some(Billing::Only(AuthKind::ApiKey)),
        ..AuthRequest::new("web-test", &[AuthKind::ApiKey], Destination::Path("/v1/tools/search".into()))
    };
    let fiber = mount(
        &ctx,
        route(&Arc::default(), None),
        json!({"baseURL": "https://route.deepseek.test/anthropic", "apiKeyEnv": "ROUTE_KEY"}),
        None,
    );
    assert_eq!(auth.route_kind(Some(PROVIDER)), Some(AuthKind::ApiKey));
    let released: Authorization = auth.authorize(&search, None).await.unwrap().unwrap();
    assert_eq!(released.endpoint, "https://route.deepseek.test/v1/tools/search");
    assert_eq!(released.reference.as_deref(), Some("ROUTE_KEY"));
    assert_eq!(released.headers, [("authorization".to_owned(), "Bearer fixture-api-key".to_owned())]);
    fiber.stop_and_settle(&ctx).await;
    assert_eq!(auth.route_kind(Some(PROVIDER)), None);
    let released = auth.authorize(&search, None).await.unwrap().unwrap();
    assert_eq!(
        (released.endpoint.as_str(), released.reference.as_deref()),
        ("https://api.deepseek.com/v1/tools/search", Some("DEEPSEEK_API_KEY"))
    );
    assert!(matches!(&auth.candidates(&search)[0], Candidate::Ready { .. }));
}

#[tokio::test]
async fn fails_a_model_listing_whose_credential_store_cannot_be_read() {
    let (ctx, llm) = host(Planes::default());
    ctx.provide(
        "credentials",
        Arc::new(crate::plugins::credentials::Credentials(Arc::new(crate::plugins::llm_deepseek::auth::tests::Stored(
            Default::default(),
            Some("credential store unreadable".into()),
        )))),
        None,
    )
    .unwrap();
    mount(&ctx, route(&Arc::default(), None), json!({"models": [{"id": "configured-model"}]}), None);
    assert_eq!(llm.list_models(PROVIDER).await.unwrap_err().message, "credential store unreadable");
}

/// official-route-turn / route-credential: one model request carries the route's key in
/// `x-api-key`, the request identity headers, and the materialized defaults.
#[tokio::test]
async fn a_turn_sends_the_route_key_and_streams_the_answer() {
    let (ctx, llm) = host(keyed(" fixture-api-key "));
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, route(&transport, Some(&FakeListing::failing())), json!({"reasoningEffort": "low"}), None);
    let chunks = collect(&ctx, &llm, PROVIDER, "deepseek-flash", messages()).await;
    assert_eq!(chunks, text_response().into_iter().filter_map(|chunk| chunk.unwrap()).collect::<Vec<_>>());
    let sent = transport.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].base_url, "https://api.deepseek.com/anthropic");
    assert_eq!(sent[0].credential, [("x-api-key".to_owned(), "fixture-api-key".to_owned())]);
    assert_eq!(sent[0].session_id.as_deref(), Some("s-1"));
    assert!(!sent[0].compaction);
    assert_eq!(sent[0].body["model"], "deepseek-flash");
    assert_eq!(sent[0].body["max_tokens"], 256000);
    assert_eq!(sent[0].body["messages"][0]["content"][0]["text"], "Example");
    // The resolved call config materializes this route's defaults (llm resolveCallConfig).
    let (_tx, signal) = tokio::sync::watch::channel(false);
    let call = CallConfig { provider: PROVIDER.into(), model: "deepseek-flash".into(), ..CallConfig::default() };
    let resolved = llm.resolve_call_config(&call, &signal).unwrap();
    assert_eq!((resolved.reasoning_effort.as_deref(), resolved.max_tokens), (Some("low"), Some(256_000)));
}

#[tokio::test]
async fn a_turn_without_a_key_fails_with_the_routes_missing_credential() {
    let (ctx, llm) = host(Planes::default());
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, route(&transport, None), json!({"apiKeyEnv": "ROUTE_KEY", "models": [{"id": "m"}]}), None);
    let finish = finish_of(&collect(&ctx, &llm, PROVIDER, "m", messages()).await);
    assert_eq!(finish["kind"], "error");
    assert_eq!(finish["failure"]["code"], "MISSING_CREDENTIAL");
    assert_eq!(
        finish["failure"]["message"],
        "llm-deepseek: no API key for provider route \"deepseek-official\"; store ROUTE_KEY through the credentials service (the web Models page writes it), or export ROUTE_KEY in the launching environment"
    );
    assert!(transport.sent().is_empty());
}

#[tokio::test]
async fn provider_failures_reach_the_finish_chunk_unchanged() {
    let (ctx, llm) = host(keyed("fixture-api-key"));
    let transport = Arc::new(FakeTransport::default());
    transport.answer(vec![Err(failure("QUOTA", Some(402)))]);
    mount(&ctx, route(&transport, None), json!({"models": [{"id": "m"}]}), None);
    let finish = finish_of(&collect(&ctx, &llm, PROVIDER, "m", messages()).await);
    assert_eq!(finish, json!({"kind": "error", "failure": {"message": "QUOTA failure", "code": "QUOTA", "status": 402}}));
}

/// listing.spec.ts: the official route follows `/models` at the official origin with the
/// route key, offers the listed models, keeps badges, and refuses gated models before any
/// inference request.
#[tokio::test]
async fn follows_the_official_listing_and_refuses_gated_models() {
    let (ctx, llm) = host(keyed("fixture-api-key"));
    let transport = Arc::new(FakeTransport::default());
    let listing = FakeListing::with(serde_json::from_str(LISTING).unwrap());
    mount(&ctx, route(&transport, Some(&listing)), json!({}), None);
    let models = llm.list_models(PROVIDER).await.unwrap();
    assert_eq!(models.iter().map(|m| m["id"].as_str().unwrap()).collect::<Vec<_>>(), ["deepseek-v4-pro"]);
    let loads = listing.loads.lock().unwrap().clone();
    assert_eq!(loads.len(), 1);
    assert_eq!(loads[0].0, "https://api.deepseek.com/models");
    assert_eq!(loads[0].1, [("x-api-key".to_owned(), "fixture-api-key".to_owned())]);
    for (model, code) in [("deepseek-v5", "MODEL_UNSUPPORTED"), ("deepseek-next", "CLIENT_UPGRADE_REQUIRED")] {
        let finish = finish_of(&collect(&ctx, &llm, PROVIDER, model, messages()).await);
        assert_eq!(finish["failure"]["code"], code, "{model}");
    }
    assert!(transport.sent().is_empty());
    // A model the listing does not name is still requested (requests stay unrestricted).
    collect(&ctx, &llm, PROVIDER, "custom-model", messages()).await;
    assert_eq!(transport.sent().len(), 1);
}

#[tokio::test]
async fn a_customized_catalog_or_endpoint_does_not_follow_the_listing() {
    for config in [json!({"models": [{"id": "custom"}]}), json!({"baseURL": "https://gateway.example/anthropic"})] {
        let (ctx, llm) = host(keyed("fixture-api-key"));
        let listing = FakeListing::with(serde_json::from_str(LISTING).unwrap());
        mount(&ctx, route(&Arc::default(), Some(&listing)), config.clone(), None);
        assert!(!llm.list_models(PROVIDER).await.unwrap().is_empty());
        assert_eq!(listing.count(), 0, "{config}");
    }
}

#[tokio::test]
async fn a_volatile_change_that_stops_following_discards_the_listing() {
    let (ctx, llm) = host(keyed("fixture-api-key"));
    let listing = FakeListing::with(serde_json::from_str(LISTING).unwrap());
    let fiber = mount(&ctx, route(&Arc::default(), Some(&listing)), json!({}), None);
    llm.list_models(PROVIDER).await.unwrap();
    llm.list_models(PROVIDER).await.unwrap();
    assert_eq!(listing.count(), 1);
    use crate::plugin_host::fiber::ConfigUpdate;
    assert_eq!(fiber.update_config(&ctx, json!({"models": [{"id": "custom"}]})), ConfigUpdate::Kept);
    assert_eq!(llm.list_models(PROVIDER).await.unwrap()[0]["id"], "custom");
    assert_eq!(fiber.update_config(&ctx, json!({})), ConfigUpdate::Kept);
    llm.list_models(PROVIDER).await.unwrap();
    assert_eq!(listing.count(), 2, "restoring the built-in catalog reloads the listing");
}

#[tokio::test]
async fn rejects_an_invalid_configuration_at_load() {
    let (ctx, _llm) = host(Planes::default());
    let fiber = ctx
        .plugin(Arc::new(route(&Arc::default(), None)), json!({"maxTokens": 0}), crate::plugin_host::context::Scope::default())
        .unwrap();
    assert_eq!(fiber.error().as_deref(), Some("llm-deepseek: maxTokens must be a positive safe integer"));
}
