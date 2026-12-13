//! listing-cache.spec.ts: first-use waits, background refresh, retention, and disposal.
//! Time is paused: timers fire only when a test advances it or the runtime idles.
use super::*;
use crate::plugins::llm_deepseek::listing::{Capabilities, ListedFacts, ListingEntry, Requirement};
use tokio::sync::oneshot;

type Settle = oneshot::Sender<Result<ModelListing, LlmError>>;

struct Load {
    token: Option<String>,
    signal: Signal,
    settle: Option<Settle>,
}

struct Harness {
    cache: Arc<ModelListingCache>,
    settings: ListingSettings,
    loads: Arc<Mutex<Vec<Load>>>,
    info: Arc<Mutex<Vec<String>>>,
    warn: Arc<Mutex<Vec<String>>>,
    changed: Arc<Mutex<u32>>,
    clock: Arc<Mutex<f64>>,
    token: Arc<Mutex<Option<String>>>,
    following: Arc<Mutex<bool>>,
    /// While set, credential lookups wait for it to open.
    gate: Arc<Mutex<Option<tokio::sync::watch::Receiver<bool>>>>,
}

fn listing(ids: &[&str]) -> ModelListing {
    ModelListing {
        skipped: 0,
        entries: ids
            .iter()
            .map(|id| ListingEntry {
                id: (*id).into(),
                name: None,
                requirement: Requirement::None,
                capabilities: Capabilities::Usable(ListedFacts {
                    input_modalities: vec!["text".into()],
                    context_window: None,
                    max_output_tokens: None,
                    system_prompt_update: None,
                    tool_update: None,
                }),
                badge: None,
            })
            .collect(),
    }
}

/// `harness(timeoutMs, honorsAbort)`.
fn harness(timeout_ms: f64, honors_abort: bool) -> Harness {
    let loads: Arc<Mutex<Vec<Load>>> = Arc::default();
    let info: Arc<Mutex<Vec<String>>> = Arc::default();
    let warn: Arc<Mutex<Vec<String>>> = Arc::default();
    let changed: Arc<Mutex<u32>> = Arc::default();
    let clock: Arc<Mutex<f64>> = Arc::default();
    let token = Arc::new(Mutex::new(Some("token-a".to_owned())));
    let following = Arc::new(Mutex::new(true));
    let gate: Arc<Mutex<Option<tokio::sync::watch::Receiver<bool>>>> = Arc::default();
    let settings = ListingSettings { url: "https://api.example/models".into(), timeout_ms, max_age_ms: 100.0 };
    let deps = Dependencies {
        settings: {
            let settings = settings.clone();
            let following = following.clone();
            Arc::new(move || Ok(following.lock().unwrap().then(|| settings.clone())))
        },
        credential: {
            let token = token.clone();
            let gate = gate.clone();
            Arc::new(move |_url| {
                let headers = token.lock().unwrap().clone().map(|token| vec![("x-test-token".to_owned(), token)]);
                let gate = gate.lock().unwrap().clone();
                Box::pin(async move {
                    if let Some(mut gate) = gate {
                        let _ = gate.wait_for(|open| *open).await;
                    }
                    Ok(headers)
                })
            })
        },
        load: {
            let loads = loads.clone();
            Arc::new(move |_url, headers: Headers, _timeout, signal: Signal| {
                let (settle, settled) = oneshot::channel();
                loads.lock().unwrap().push(Load {
                    token: headers.iter().find(|(k, _)| k == "x-test-token").map(|(_, v)| v.clone()),
                    signal: signal.clone(),
                    settle: Some(settle),
                });
                let mut signal = signal;
                Box::pin(async move {
                    if honors_abort {
                        tokio::select! {
                            result = settled => result.unwrap_or_else(|_| Err(LlmError::new("dropped", "ABORTED"))),
                            _ = crate::plugins::llm_deepseek::fired(&mut signal) => Err(LlmError::new("aborted", "ABORTED")),
                        }
                    } else {
                        settled.await.unwrap_or_else(|_| Err(LlmError::new("dropped", "ABORTED")))
                    }
                })
            })
        },
        now: {
            let clock = clock.clone();
            Arc::new(move || *clock.lock().unwrap())
        },
        info: {
            let info = info.clone();
            Arc::new(move |message| info.lock().unwrap().push(message))
        },
        warn: {
            let warn = warn.clone();
            Arc::new(move |message| warn.lock().unwrap().push(message))
        },
        changed: {
            let changed = changed.clone();
            Arc::new(move || {
                *changed.lock().unwrap() += 1;
                Ok(())
            })
        },
    };
    Harness { cache: ModelListingCache::new(deps), settings, loads, info, warn, changed, clock, token, following, gate }
}

impl Harness {
    fn view(&self, signal: Option<Signal>) -> tokio::task::JoinHandle<Result<ListingView, LlmError>> {
        let cache = self.cache.clone();
        let settings = self.settings.clone();
        tokio::spawn(async move { cache.view(&settings, signal).await })
    }
    fn settle(&self, index: usize, result: Result<ModelListing, LlmError>) {
        let settle = self.loads.lock().unwrap()[index].settle.take().unwrap();
        let _ = settle.send(result);
    }
    fn load_count(&self) -> usize {
        self.loads.lock().unwrap().len()
    }
    fn advance(&self, ms: f64) {
        *self.clock.lock().unwrap() += ms;
    }
}

async fn flush() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

fn view_of(listing: Option<ModelListing>) -> ListingView {
    ListingView { authenticated: true, listing: listing.map(Arc::new) }
}

#[tokio::test(start_paused = true)]
async fn reports_an_unauthenticated_view_without_loading() {
    let h = harness(60_000.0, true);
    *h.token.lock().unwrap() = None;
    assert_eq!(h.view(None).await.unwrap().unwrap(), ListingView { authenticated: false, listing: None });
    assert_eq!(h.load_count(), 0);
}

#[tokio::test(start_paused = true)]
async fn shares_one_first_load_between_concurrent_callers() {
    let h = harness(60_000.0, true);
    let first = h.view(None);
    let second = h.view(None);
    flush().await;
    assert_eq!(h.load_count(), 1);
    h.settle(0, Ok(listing(&["a"])));
    assert_eq!(first.await.unwrap().unwrap(), view_of(Some(listing(&["a"]))));
    assert_eq!(second.await.unwrap().unwrap(), view_of(Some(listing(&["a"]))));
    assert_eq!(h.cache.current(), view_of(Some(listing(&["a"]))));
    assert_eq!(*h.info.lock().unwrap(), ["model listing from https://api.example/models loaded 1 model(s), skipped 0 row(s)"]);
}

#[tokio::test(start_paused = true)]
async fn bounds_the_first_wait_by_the_request_deadline() {
    let h = harness(5.0, true);
    assert_eq!(h.view(None).await.unwrap().unwrap(), view_of(None));
    assert!(*h.loads.lock().unwrap()[0].signal.borrow());
    let warn = h.warn.lock().unwrap().clone();
    assert_eq!(warn.len(), 1);
    assert!(warn[0].contains("using the bundled catalog") && warn[0].contains("timed out after 5 ms"), "{warn:?}");
}

#[tokio::test(start_paused = true)]
async fn abandons_only_the_callers_wait_when_its_signal_aborts() {
    let h = harness(60_000.0, true);
    let (abort, signal) = tokio::sync::watch::channel(false);
    let waiting = h.view(Some(signal));
    flush().await;
    abort.send_replace(true);
    assert_eq!(waiting.await.unwrap().unwrap_err().code, "ABORTED");
    assert!(!*h.loads.lock().unwrap()[0].signal.borrow());
    h.settle(0, Ok(listing(&["a"])));
    flush().await;
    assert_eq!(h.view(None).await.unwrap().unwrap(), view_of(Some(listing(&["a"]))));
    // A caller whose signal is already aborted is refused.
    let (abort, signal) = tokio::sync::watch::channel(false);
    abort.send_replace(true);
    assert_eq!(h.view(Some(signal)).await.unwrap().unwrap_err().code, "ABORTED");
}

#[tokio::test(start_paused = true)]
async fn refreshes_a_stale_listing_and_keeps_it_through_a_failing_streak() {
    let h = harness(60_000.0, true);
    let first = h.view(None);
    flush().await;
    h.settle(0, Ok(listing(&["a"])));
    first.await.unwrap().unwrap();
    h.advance(50.0);
    h.view(None).await.unwrap().unwrap();
    assert_eq!(h.load_count(), 1);
    h.advance(50.0);
    assert_eq!(h.view(None).await.unwrap().unwrap(), view_of(Some(listing(&["a"]))));
    assert_eq!(h.load_count(), 2);
    h.settle(1, Err(LlmError::new("down", "SERVER")));
    flush().await;
    assert_eq!(h.warn.lock().unwrap().len(), 1);
    assert!(h.warn.lock().unwrap()[0].contains("keeping the previous catalog"));
    h.advance(100.0);
    h.view(None).await.unwrap().unwrap();
    h.settle(2, Err(LlmError::new("still down", "SERVER")));
    flush().await;
    assert_eq!(h.warn.lock().unwrap().len(), 1);
    h.advance(100.0);
    h.view(None).await.unwrap().unwrap();
    h.settle(3, Ok(listing(&["a", "b"])));
    flush().await;
    assert_eq!(h.cache.current(), view_of(Some(listing(&["a", "b"]))));
    h.advance(100.0);
    h.view(None).await.unwrap().unwrap();
    h.settle(4, Err(LlmError::new("down again", "SERVER")));
    flush().await;
    assert_eq!(h.warn.lock().unwrap().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn rescopes_on_another_credential_and_discards_the_previous_result() {
    let h = harness(60_000.0, true);
    let first = h.view(None);
    flush().await;
    *h.token.lock().unwrap() = Some("token-b".into());
    let second = h.view(None);
    flush().await;
    assert!(*h.loads.lock().unwrap()[0].signal.borrow());
    assert_eq!(h.loads.lock().unwrap()[1].token.as_deref(), Some("token-b"));
    h.settle(1, Ok(listing(&["b"])));
    assert_eq!(second.await.unwrap().unwrap(), view_of(Some(listing(&["b"]))));
    first.await.unwrap().unwrap();
    assert_eq!(h.cache.current(), view_of(Some(listing(&["b"]))));
    *h.token.lock().unwrap() = None;
    assert_eq!(h.view(None).await.unwrap().unwrap(), ListingView { authenticated: false, listing: None });
}

#[tokio::test(start_paused = true)]
async fn aborts_in_flight_work_on_dispose_and_loads_nothing_afterwards() {
    let h = harness(60_000.0, true);
    let waiting = h.view(None);
    flush().await;
    h.cache.dispose().await;
    assert!(*h.loads.lock().unwrap()[0].signal.borrow());
    waiting.await.unwrap().unwrap();
    assert_eq!(h.view(None).await.unwrap().unwrap(), view_of(None));
    assert_eq!(h.load_count(), 1);
    assert!(h.warn.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn drops_a_successful_result_that_settles_after_disposal() {
    let h = harness(60_000.0, false);
    let waiting = h.view(None);
    flush().await;
    let cache = h.cache.clone();
    let disposal = tokio::spawn(async move { cache.dispose().await });
    flush().await;
    h.settle(0, Ok(listing(&["late"])));
    disposal.await.unwrap();
    waiting.await.unwrap().unwrap();
    assert_eq!(h.cache.current().listing, None);
}

#[tokio::test(start_paused = true)]
async fn invalidation_discards_the_listing_and_aborts_an_in_flight_load() {
    let h = harness(60_000.0, true);
    let first = h.view(None);
    flush().await;
    h.settle(0, Ok(listing(&["a"])));
    first.await.unwrap().unwrap();
    h.view(None).await.unwrap().unwrap();
    assert_eq!(h.load_count(), 1);
    h.cache.invalidate();
    assert_eq!(h.cache.current(), view_of(None));
    let second = h.view(None);
    flush().await;
    assert_eq!(h.load_count(), 2);
    h.settle(1, Ok(listing(&["b"])));
    assert_eq!(second.await.unwrap().unwrap(), view_of(Some(listing(&["b"]))));

    let h = harness(60_000.0, false);
    let waiting = h.view(None);
    flush().await;
    h.cache.invalidate();
    assert!(*h.loads.lock().unwrap()[0].signal.borrow());
    h.settle(0, Ok(listing(&["stale"])));
    waiting.await.unwrap().unwrap();
    assert_eq!(h.cache.current().listing, None);
    assert!(h.warn.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn refreshes_automatically_and_notifies_only_on_change() {
    let h = harness(60_000.0, true);
    let first = h.view(None);
    flush().await;
    h.settle(0, Ok(listing(&["a"])));
    first.await.unwrap().unwrap();
    assert_eq!(*h.changed.lock().unwrap(), 1);
    // The timer fires after maxAge and reloads without a read.
    h.advance(100.0);
    tokio::time::sleep(Duration::from_millis(101)).await;
    flush().await;
    assert_eq!(h.load_count(), 2);
    h.settle(1, Ok(listing(&["a"])));
    flush().await;
    assert_eq!(*h.changed.lock().unwrap(), 1, "an identical listing does not notify");
    h.advance(100.0);
    tokio::time::sleep(Duration::from_millis(101)).await;
    flush().await;
    h.settle(2, Ok(listing(&["a", "b"])));
    flush().await;
    assert_eq!(*h.changed.lock().unwrap(), 2);
    // Stop following: the next automatic refresh discards the listing and notifies.
    *h.following.lock().unwrap() = false;
    h.advance(100.0);
    tokio::time::sleep(Duration::from_millis(101)).await;
    flush().await;
    assert_eq!(h.cache.current().listing, None);
    assert_eq!(*h.changed.lock().unwrap(), 3);
    assert_eq!(h.load_count(), 3);
    h.cache.dispose().await;
}

#[tokio::test(start_paused = true)]
async fn zero_max_age_refreshes_on_access_without_an_automatic_loop() {
    let mut h = harness(60_000.0, true);
    h.settings.max_age_ms = 0.0;
    let first = h.view(None);
    flush().await;
    h.settle(0, Ok(listing(&["a"])));
    first.await.unwrap().unwrap();
    tokio::time::sleep(Duration::from_secs(3600)).await;
    flush().await;
    assert_eq!(h.load_count(), 1);
    h.view(None).await.unwrap().unwrap();
    assert_eq!(h.load_count(), 2);
}

#[test]
fn credential_headers_serialize_in_name_order() {
    let headers = vec![("b".to_owned(), "2".to_owned()), ("a".to_owned(), "1".to_owned())];
    assert_eq!(serialize_auth_headers(&headers), r#"[["a","1"],["b","2"]]"#);
}

/// listing-cache.ts "awaits a pending automatic credential lookup on disposal": a refresh
/// admitted by the timer joins `pending`, so disposal awaits it; its late result is dropped.
#[tokio::test(start_paused = true)]
async fn disposal_awaits_an_admitted_automatic_refresh() {
    let h = harness(60_000.0, true);
    let first = h.view(None);
    flush().await;
    h.settle(0, Ok(listing(&["a"])));
    first.await.unwrap().unwrap();
    let (open, gate) = tokio::sync::watch::channel(false);
    *h.gate.lock().unwrap() = Some(gate);
    h.advance(100.0);
    tokio::time::sleep(Duration::from_millis(101)).await;
    flush().await;
    assert_eq!(h.load_count(), 1, "the refresh waits for its credential");
    let cache = h.cache.clone();
    let disposal = tokio::spawn(async move { cache.dispose().await });
    flush().await;
    assert!(!disposal.is_finished(), "disposal waits for the admitted refresh");
    open.send_replace(true);
    disposal.await.unwrap();
    assert_eq!(h.load_count(), 1, "a disposed cache loads nothing");
    assert_eq!(h.cache.current().listing, Some(Arc::new(listing(&["a"]))));
}
