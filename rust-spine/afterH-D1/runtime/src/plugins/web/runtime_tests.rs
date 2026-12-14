//! Ports of packages/web/web/tests/web.spec.ts. The "live provider
//! selection" case is a known difference (no volatile configuration in the
//! Rust host): a changed selection applies on remount.
use super::*;
use crate::plugin_host::fiber::FiberState;
use crate::plugin_host::{Root, RootFacts};
use std::collections::HashMap;

type Asked = Arc<Mutex<Vec<Option<String>>>>;

struct Search {
    id: &'static str,
    available: bool,
    content: &'static str,
    title: Option<&'static str>,
    ready: Option<(bool, Asked)>,
    seen_signal: Option<Arc<Mutex<Vec<bool>>>>,
}

fn search(id: &'static str, available: bool, content: &'static str) -> Search {
    Search {
        id,
        available,
        content,
        title: None,
        ready: None,
        seen_signal: None,
    }
}

impl WebSearchProvider for Search {
    fn id(&self) -> String {
        self.id.into()
    }
    fn title(&self) -> Option<String> {
        self.title.map(Into::into)
    }
    fn available(&self) -> bool {
        self.available
    }
    fn ready(&self, llm_provider: Option<String>) -> Option<ReadyFuture> {
        let (ready, asked) = self.ready.clone()?;
        asked.lock().unwrap().push(llm_provider);
        Some(Box::pin(async move { Ok(ready) }))
    }
    fn search(
        &self,
        _request: WebSearchRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<WebSearchResult, WebError>> {
        if let Some(seen) = &self.seen_signal {
            seen.lock().unwrap().push(signal.is_some());
        }
        let content = self.content.to_owned();
        Box::pin(async move { Ok(result(&content)) })
    }
}

struct Fetch {
    id: &'static str,
    available: bool,
    content: &'static str,
    ready: Option<(bool, Asked)>,
}

fn fetch(id: &'static str, available: bool, content: &'static str) -> Fetch {
    Fetch {
        id,
        available,
        content,
        ready: None,
    }
}

impl WebFetchProvider for Fetch {
    fn id(&self) -> String {
        self.id.into()
    }
    fn available(&self) -> bool {
        self.available
    }
    fn ready(&self, llm_provider: Option<String>) -> Option<ReadyFuture> {
        let (ready, asked) = self.ready.clone()?;
        asked.lock().unwrap().push(llm_provider);
        Some(Box::pin(async move { Ok(ready) }))
    }
    fn fetch(
        &self,
        _request: WebFetchRequest,
        _signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<WebFetchResult, WebError>> {
        let content = self.content.to_owned();
        Box::pin(async move {
            Ok(WebFetchResult {
                url: "https://example.com".into(),
                status_code: 200,
                body: WebFetchBody::Text { content },
                truncated: false,
            })
        })
    }
}

fn result(content: &str) -> WebSearchResult {
    WebSearchResult {
        content: Some(content.into()),
        sources: vec![],
        truncated: false,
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

fn mount(config: Value) -> (Context, Arc<WebRuntime>) {
    let ctx = root();
    let fiber = ctx.plugin(Arc::new(WebPlugin), config, Default::default()).unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let web = ctx.get::<WebRuntime>("web").unwrap();
    (ctx, web)
}

fn reg_search(ctx: &Context, web: &Arc<WebRuntime>, provider: Search) -> Result<Effect, WebError> {
    web.register_search_provider(ctx, Arc::new(provider))
}

fn reg_fetch(ctx: &Context, web: &Arc<WebRuntime>, provider: Fetch) -> Result<Effect, WebError> {
    web.register_fetch_provider(ctx, Arc::new(provider))
}

fn q(llm: Option<&str>) -> WebSearchRequest {
    WebSearchRequest {
        query: "q".into(),
        max_results: None,
        llm_provider: llm.map(Into::into),
    }
}

async fn content(web: &WebRuntime, llm: Option<&str>) -> Result<String, String> {
    match web.search(q(llm), None).await {
        Ok(result) => Ok(result.content.unwrap_or_default()),
        Err(error) => Err(error.code.unwrap_or_default()),
    }
}

fn ids(list: &Value, kind: &str) -> Vec<String> {
    list[kind]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap().to_owned())
        .collect()
}

fn count_changes(ctx: &Context) -> (Arc<Mutex<usize>>, Effect) {
    let changes = Arc::new(Mutex::new(0usize));
    let counter = changes.clone();
    let effect = ctx
        .on::<WebProvidersChanged>(Arc::new(move || {
            *counter.lock().unwrap() += 1;
            Ok(())
        }))
        .unwrap();
    (changes, effect)
}

// ---- registration ----

#[tokio::test]
async fn registers_a_search_provider_and_unregisters_it_via_the_returned_disposer() {
    let (ctx, web) = mount(json!({}));
    let dispose = reg_search(&ctx, &web, search("exa", true, "exa")).unwrap();
    assert_eq!(content(&web, None).await, Ok("exa".into()));
    dispose.dispose();
    assert_eq!(content(&web, None).await, Err("WEB_PROVIDER_UNAVAILABLE".into()));
}

#[tokio::test]
async fn throws_web_duplicate_provider_on_a_duplicate_search_id() {
    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("exa", true, "a")).unwrap();
    let Err(error) = reg_search(&ctx, &web, search("exa", true, "b")) else {
        panic!("duplicate accepted")
    };
    assert_eq!(error.code.as_deref(), Some("WEB_DUPLICATE_PROVIDER"));
    assert_eq!(error.message, "a web provider with id \"exa\" is already registered");
}

#[tokio::test]
async fn keeps_search_and_fetch_id_namespaces_independent() {
    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("same", true, "s")).unwrap();
    reg_fetch(&ctx, &web, fetch("same", true, "f")).unwrap();
}

/// A plugin that registers one search provider on its own fiber.
struct Contributor(&'static str, Option<&'static str>);

impl Plugin for Contributor {
    fn name(&self) -> &str {
        "contributor"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["web"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let web = ctx.get::<WebRuntime>("web").unwrap();
        let mut provider = search(self.0, true, self.0);
        provider.title = self.1;
        web.register_search_provider(ctx, Arc::new(provider))
            .map(|_| ())
            .map_err(|error| error.message)
    }
}

#[tokio::test]
async fn disposes_provider_registrations_when_the_contributing_fiber_is_disposed() {
    let (ctx, web) = mount(json!({}));
    let fiber = ctx
        .plugin(Arc::new(Contributor("exa", None)), json!({}), Default::default())
        .unwrap();
    assert_eq!(content(&web, None).await, Ok("exa".into()));
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert_eq!(content(&web, None).await, Err("WEB_PROVIDER_UNAVAILABLE".into()));
}

// ---- listing ----

#[tokio::test]
async fn lists_registered_providers_per_capability_in_registration_order() {
    let (ctx, web) = mount(json!({}));
    let mut titled = search("exa", false, "exa");
    titled.title = Some("Exa");
    reg_search(&ctx, &web, titled).unwrap();
    reg_search(&ctx, &web, search("perplexity", true, "p")).unwrap();
    reg_fetch(&ctx, &web, fetch("http", true, "h")).unwrap();
    assert_eq!(
        web.list_providers(),
        json!({"search": [{"id": "exa", "title": "Exa"}, {"id": "perplexity"}], "fetch": [{"id": "http"}]})
    );
}

#[tokio::test]
async fn emits_providers_changed_once_after_each_registration_and_each_disposal() {
    let (ctx, web) = mount(json!({}));
    let observed: Arc<Mutex<Vec<Vec<String>>>> = Arc::default();
    let (sink, reader) = (observed.clone(), web.clone());
    let _listener = ctx
        .on::<WebProvidersChanged>(Arc::new(move || {
            sink.lock().unwrap().push(ids(&reader.list_providers(), "fetch"));
            Ok(())
        }))
        .unwrap();
    let dispose = reg_fetch(&ctx, &web, fetch("http", true, "h")).unwrap();
    assert_eq!(*observed.lock().unwrap(), vec![vec!["http".to_owned()]]);
    dispose.dispose();
    assert_eq!(*observed.lock().unwrap(), vec![vec!["http".to_owned()], vec![]]);
}

#[tokio::test]
async fn does_not_emit_for_a_rejected_duplicate_registration() {
    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("exa", true, "a")).unwrap();
    let (changes, _listener) = count_changes(&ctx);
    assert!(reg_search(&ctx, &web, search("exa", true, "b")).is_err());
    assert_eq!(*changes.lock().unwrap(), 0);
}

#[tokio::test]
async fn contains_a_failing_listener_so_later_listeners_run_and_registration_commits() {
    let (ctx, web) = mount(json!({}));
    let _failing = ctx
        .on::<WebProvidersChanged>(Arc::new(|| Err("sync listener failure".to_owned())))
        .unwrap();
    let _panicking = ctx
        .on::<WebProvidersChanged>(Arc::new(|| -> Result<(), String> { panic!("listener panic") }))
        .unwrap();
    let (later, _listener) = count_changes(&ctx);
    reg_fetch(&ctx, &web, fetch("http", true, "h")).unwrap();
    assert_eq!(*later.lock().unwrap(), 1);
    assert_eq!(web.list_providers()["fetch"], json!([{"id": "http"}]));
}

#[tokio::test]
async fn removes_a_contributing_fibers_providers_from_the_list_and_announces_it() {
    let (ctx, web) = mount(json!({}));
    let (changes, _listener) = count_changes(&ctx);
    let fiber = ctx
        .plugin(Arc::new(Contributor("custom", Some("Custom"))), json!({}), Default::default())
        .unwrap();
    assert_eq!(web.list_providers()["search"], json!([{"id": "custom", "title": "Custom"}]));
    assert_eq!(*changes.lock().unwrap(), 1);
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert_eq!(web.list_providers()["search"], json!([]));
    assert_eq!(*changes.lock().unwrap(), 2);
}

// ---- execution resolution ----

#[tokio::test]
async fn resolution_errors() {
    let (_ctx, web) = mount(json!({}));
    assert_eq!(content(&web, None).await, Err("WEB_PROVIDER_UNAVAILABLE".into()));

    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("exa", false, "exa")).unwrap();
    assert_eq!(content(&web, None).await, Err("WEB_PROVIDER_UNAVAILABLE".into()));

    let (ctx, web) = mount(json!({"searchProvider": "missing"}));
    reg_search(&ctx, &web, search("exa", true, "exa")).unwrap();
    let error = web.search(q(None), None).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_PROVIDER_CONFIGURED_MISSING"));
    assert_eq!(error.message, "configured web provider \"missing\" is not registered");

    let (ctx, web) = mount(json!({"searchProvider": "exa"}));
    reg_search(&ctx, &web, search("exa", false, "exa")).unwrap();
    let error = web.search(q(None), None).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_PROVIDER_CONFIGURED_UNAVAILABLE"));
    assert_eq!(error.message, "configured web provider \"exa\" is registered but unavailable");

    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("exa", true, "exa")).unwrap();
    reg_search(&ctx, &web, search("perplexity", true, "p")).unwrap();
    let error = web.search(q(None), None).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_PROVIDER_AMBIGUOUS"));
    assert_eq!(
        error.message,
        "multiple usable web providers are registered (exa, perplexity); configure one explicitly"
    );
}

#[tokio::test]
async fn runs_the_configured_provider_even_when_another_usable_provider_is_registered() {
    let (ctx, web) = mount(json!({"searchProvider": "perplexity"}));
    reg_search(&ctx, &web, search("exa", true, "exa")).unwrap();
    reg_search(&ctx, &web, search("perplexity", true, "perplexity")).unwrap();
    assert_eq!(content(&web, None).await, Ok("perplexity".into()));
}

#[tokio::test]
async fn ignores_unusable_providers_and_registration_order_when_auto_selecting() {
    for order in [["exa", "perplexity"], ["perplexity", "exa"]] {
        let (ctx, web) = mount(json!({}));
        for id in order {
            reg_search(&ctx, &web, search(id, id == "perplexity", id)).unwrap();
        }
        assert_eq!(content(&web, None).await, Ok("perplexity".into()));
    }
}

fn mount_deepseek(messages: bool, api: bool, config: Value) -> (Context, Arc<WebRuntime>) {
    let (ctx, web) = mount(config);
    reg_search(&ctx, &web, search("deepseek-search-api", api, "api")).unwrap();
    reg_search(&ctx, &web, search("deepseek-official", messages, "messages")).unwrap();
    (ctx, web)
}

#[tokio::test]
async fn deepseek_route_preference() {
    for route in ["deepseek-official", "deepseek-account"] {
        let (_ctx, web) = mount_deepseek(true, true, json!({}));
        assert_eq!(content(&web, Some(route)).await, Ok("messages".into()));
    }
    for route in [Some("openai"), None] {
        let (_ctx, web) = mount_deepseek(true, true, json!({}));
        assert_eq!(content(&web, route).await, Ok("api".into()));
    }
    let (_ctx, web) = mount_deepseek(false, true, json!({}));
    assert_eq!(content(&web, Some("deepseek-official")).await, Ok("api".into()));
    let (_ctx, web) = mount_deepseek(true, false, json!({}));
    assert_eq!(content(&web, Some("openai")).await, Ok("messages".into()));
    let (_ctx, web) = mount_deepseek(true, true, json!({"searchProvider": "deepseek-search-api"}));
    assert_eq!(content(&web, Some("deepseek-official")).await, Ok("api".into()));

    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("deepseek-search-api", true, "api")).unwrap();
    reg_search(&ctx, &web, search("exa", true, "exa")).unwrap();
    assert_eq!(content(&web, Some("deepseek-official")).await, Err("WEB_PROVIDER_AMBIGUOUS".into()));
    assert_eq!(content(&web, Some("openai")).await, Ok("api".into()));
}

#[tokio::test]
async fn runs_the_selected_provider_and_propagates_the_signal() {
    let (ctx, web) = mount(json!({}));
    let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
    let mut provider = search("exa", true, "answer");
    provider.seen_signal = Some(seen.clone());
    reg_search(&ctx, &web, provider).unwrap();
    let (_abort, signal) = tokio::sync::watch::channel(false);
    let result = web.search(q(None), Some(signal)).await.unwrap();
    assert_eq!(result.content.as_deref(), Some("answer"));
    assert_eq!(*seen.lock().unwrap(), vec![true]);
}

// ---- search readiness ----

fn ready(id: &'static str, available: bool, answer: bool, asked: &Asked) -> Search {
    let mut provider = search(id, available, id);
    provider.ready = Some((answer, asked.clone()));
    provider
}

#[tokio::test]
async fn search_readiness_follows_selection() {
    let asked: Asked = Arc::default();
    let (ctx, web) = mount(json!({"searchProvider": "deepseek"}));
    reg_search(&ctx, &web, ready("deepseek", true, false, &asked)).unwrap();
    assert_eq!(web.search_ready(Some("deepseek-official")).await, Ok(false));
    assert_eq!(*asked.lock().unwrap(), vec![Some("deepseek-official".to_owned())]);

    let (deepseek, other): (Asked, Asked) = Default::default();
    let (ctx, web) = mount(json!({"searchProvider": "exa"}));
    reg_search(&ctx, &web, ready("exa", true, true, &other)).unwrap();
    reg_search(&ctx, &web, ready("deepseek", true, false, &deepseek)).unwrap();
    assert_eq!(web.search_ready(Some("deepseek-official")).await, Ok(true));
    assert!(deepseek.lock().unwrap().is_empty());

    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, ready("usable", true, false, &other)).unwrap();
    reg_search(&ctx, &web, ready("unusable", false, true, &other)).unwrap();
    assert_eq!(web.search_ready(None).await, Ok(false));

    let (legacy, api): (Asked, Asked) = Default::default();
    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, ready("deepseek-official", true, false, &legacy)).unwrap();
    reg_search(&ctx, &web, ready("deepseek-search-api", true, true, &api)).unwrap();
    assert_eq!(web.search_ready(Some("deepseek-official")).await, Ok(false));
    assert_eq!(web.search_ready(Some("other")).await, Ok(true));
    assert_eq!(web.search_ready(None).await, Ok(true));
    assert_eq!(*legacy.lock().unwrap(), vec![Some("deepseek-official".to_owned())]);
    assert_eq!(*api.lock().unwrap(), vec![Some("other".to_owned()), None]);

    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("plain", true, "plain")).unwrap();
    assert_eq!(web.search_ready(Some("deepseek-official")).await, Ok(true));
}

#[tokio::test]
async fn search_readiness_answers_true_when_selection_fails() {
    let none: Asked = Arc::default();
    let cases: Vec<(Value, Vec<Search>)> = vec![
        (json!({}), vec![]),
        (json!({"searchProvider": "missing"}), vec![ready("other", true, false, &none)]),
        (json!({"searchProvider": "down"}), vec![ready("down", false, false, &none)]),
        (json!({}), vec![ready("a", true, false, &none), ready("b", true, false, &none)]),
    ];
    for (config, providers) in cases {
        let (ctx, web) = mount(config);
        for provider in providers {
            reg_search(&ctx, &web, provider).unwrap();
        }
        assert_eq!(web.search_ready(Some("deepseek-official")).await, Ok(true));
        let error = web.search(q(None), None).await.unwrap_err();
        assert_eq!(error.name, "WebError");
    }
    assert!(none.lock().unwrap().is_empty());
}

// ---- maxResults ----

struct Many(usize);

impl WebSearchProvider for Many {
    fn id(&self) -> String {
        "many".into()
    }
    fn available(&self) -> bool {
        true
    }
    fn search(
        &self,
        _request: WebSearchRequest,
        _signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<WebSearchResult, WebError>> {
        let sources = (0..self.0)
            .map(|index| WebSearchSource::url(format!("https://{index}")))
            .collect();
        Box::pin(async move {
            Ok(WebSearchResult {
                content: None,
                sources,
                truncated: false,
            })
        })
    }
}

#[tokio::test]
async fn max_results_enforcement() {
    for (count, max, kept, truncated) in [(5, Some(2), 2, true), (2, Some(5), 2, false), (7, None, 7, false)] {
        let (ctx, web) = mount(json!({}));
        web.register_search_provider(&ctx, Arc::new(Many(count))).unwrap();
        let mut request = q(None);
        request.max_results = max;
        let result = web.search(request, None).await.unwrap();
        assert_eq!((result.sources.len(), result.truncated), (kept, truncated));
        assert_eq!(result.sources[0].url, "https://0");
    }
}

// ---- fetch ----

#[tokio::test]
async fn fetch_resolves_independently_of_search() {
    let (ctx, web) = mount(json!({}));
    reg_search(&ctx, &web, search("exa", true, "exa")).unwrap();
    reg_search(&ctx, &web, search("perplexity", true, "p")).unwrap();
    reg_fetch(&ctx, &web, fetch("http", true, "page")).unwrap();
    let result = web.fetch(WebFetchRequest { url: "https://example.com".into() }, None).await.unwrap();
    assert_eq!(result.body.content(), "page");

    let (_ctx, web) = mount(json!({}));
    let error = web.fetch(WebFetchRequest { url: "https://example.com".into() }, None).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_PROVIDER_UNAVAILABLE"));
}

#[tokio::test]
async fn fetch_readiness_follows_selection() {
    let (asked, http): (Asked, Asked) = Default::default();
    let (ctx, web) = mount(json!({"fetchProvider": "deepseek"}));
    let mut deepseek = fetch("deepseek", true, "d");
    deepseek.ready = Some((false, asked.clone()));
    let mut plain = fetch("http", true, "h");
    plain.ready = Some((true, http.clone()));
    reg_fetch(&ctx, &web, deepseek).unwrap();
    reg_fetch(&ctx, &web, plain).unwrap();
    assert_eq!(web.fetch_ready(Some("deepseek-official")).await, Ok(false));
    assert_eq!(*asked.lock().unwrap(), vec![Some("deepseek-official".to_owned())]);
    assert!(http.lock().unwrap().is_empty());

    let (ctx, web) = mount(json!({}));
    reg_fetch(&ctx, &web, fetch("http", true, "h")).unwrap();
    assert_eq!(web.fetch_ready(Some("deepseek-official")).await, Ok(true));

    let (ctx, web) = mount(json!({"fetchProvider": "down"}));
    let mut down = fetch("down", false, "d");
    down.ready = Some((false, asked.clone()));
    reg_fetch(&ctx, &web, down).unwrap();
    assert_eq!(web.fetch_ready(Some("deepseek-official")).await, Ok(true));
    let error = web.fetch(WebFetchRequest { url: "https://example.com".into() }, None).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_PROVIDER_CONFIGURED_UNAVAILABLE"));
}

#[test]
fn web_error_carries_its_code() {
    let error = WebError::new("boom", "WEB_INVALID_URL");
    assert_eq!(error.code.as_deref(), Some("WEB_INVALID_URL"));
    assert_eq!(error.name, "WebError");
}

#[test]
fn configuration_and_environment_selection() {
    assert_eq!(
        WebRuntimeConfig::parse(&json!({"searchProvider": "a"})).unwrap(),
        WebRuntimeConfig {
            search_provider: Some("a".into()),
            fetch_provider: None
        }
    );
    assert!(WebRuntimeConfig::parse(&json!({"fetchProvider": 1})).is_err());
}
