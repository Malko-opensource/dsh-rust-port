//! packages/llm/llm-deepseek/src/listing-cache.ts: a credential-scoped `/models` cache with
//! single-flight loads, background refresh, and last-known-good retention.
use super::config::ListingSettings;
use super::listing::ModelListing;
use super::LlmError;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub type Headers = Vec<(String, String)>;
/// `credential(url)`: the headers carrying the route's credential for `url`, or `None`.
pub type CredentialFn = Arc<dyn Fn(String) -> BoxFuture<'static, Result<Option<Headers>, String>> + Send + Sync>;
/// `load(url, headers, signal)`; the loader owns the `timeout_ms` request deadline.
pub type LoadFn =
    Arc<dyn Fn(String, Headers, f64, Signal) -> BoxFuture<'static, Result<ModelListing, LlmError>> + Send + Sync>;

/// `ListingCacheDependencies`.
#[derive(Clone)]
pub struct Dependencies {
    /// Latest route configuration for automatic refresh; `None` stops following the listing.
    pub settings: Arc<dyn Fn() -> Result<Option<ListingSettings>, String> + Send + Sync>,
    pub credential: CredentialFn,
    pub load: LoadFn,
    /// Wall clock in milliseconds.
    pub now: Arc<dyn Fn() -> f64 + Send + Sync>,
    pub info: Arc<dyn Fn(String) + Send + Sync>,
    pub warn: Arc<dyn Fn(String) + Send + Sync>,
    pub changed: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
}

/// `ListingView`.
#[derive(Clone, Debug, PartialEq)]
pub struct ListingView {
    pub authenticated: bool,
    pub listing: Option<Arc<ModelListing>>,
}

#[derive(Default)]
struct State {
    scope: Option<String>,
    listing: Option<Arc<ModelListing>>,
    settled_at: Option<f64>,
    /// The in-flight load: its generation and its completion.
    inflight: Option<(u64, watch::Receiver<bool>)>,
    request: Option<Arc<watch::Sender<bool>>>,
    generation: u64,
    failing: bool,
    closed: bool,
    timer: Option<JoinHandle<()>>,
    pending: Vec<JoinHandle<()>>,
}

/// `ModelListingCache`: one route's listing cache; each endpoint and credential pair has its
/// own scope.
pub struct ModelListingCache {
    me: Weak<ModelListingCache>,
    deps: Dependencies,
    state: Mutex<State>,
}

/// `serializeAuthHeaders(headers)`: hash input only.
pub fn serialize_auth_headers(headers: &[(String, String)]) -> String {
    let mut entries: Vec<_> = headers.iter().collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    let pairs: Vec<[&str; 2]> = entries.into_iter().map(|(k, v)| [k.as_str(), v.as_str()]).collect();
    serde_json::to_string(&pairs).unwrap_or_default()
}

fn scope_of(url: &str, headers: &[(String, String)]) -> String {
    let digest = Sha256::digest(serialize_auth_headers(headers).as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{url}\n{hex}")
}

impl ModelListingCache {
    pub fn new(deps: Dependencies) -> Arc<Self> {
        Arc::new_cyclic(|me| Self { me: me.clone(), deps, state: Mutex::default() })
    }

    /// `current()`: the last published view, without I/O.
    pub fn current(&self) -> ListingView {
        let state = self.state.lock().unwrap();
        ListingView { authenticated: state.scope.is_some(), listing: state.listing.clone() }
    }

    /// `view(settings, signal)`: the view for the current credential. The first access of a
    /// scope waits for its load; later accesses refresh a stale listing in the background.
    /// `signal` abandons this wait only.
    pub async fn view(&self, settings: &ListingSettings, signal: Option<Signal>) -> Result<ListingView, LlmError> {
        let headers = (self.deps.credential)(settings.url.clone()).await.map_err(LlmError::foreign)?;
        if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
            return Err(LlmError::aborted());
        }
        let wait = {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                drop(state);
                return Ok(self.current());
            }
            let scope = headers.as_ref().map(|headers| scope_of(&settings.url, headers));
            if scope != state.scope {
                Self::rescope(&mut state, scope);
            }
            match &headers {
                None => None,
                Some(headers) => {
                    if state.settled_at.is_none() {
                        Some(self.start(&mut state, settings, headers))
                    } else {
                        if (self.deps.now)() - state.settled_at.unwrap_or_default() >= settings.max_age_ms {
                            self.start(&mut state, settings, headers);
                        }
                        None
                    }
                }
            }
        };
        if let Some(mut done) = wait {
            let mut signal = signal;
            tokio::select! {
                _ = done.wait_for(|done| *done) => {}
                _ = async {
                    match signal.as_mut() {
                        Some(signal) => super::fired(signal).await,
                        None => std::future::pending().await,
                    }
                } => return Err(LlmError::aborted()),
            }
        }
        Ok(self.current())
    }

    /// `invalidate()`: discard the listing and abort any in-flight load.
    pub fn invalidate(&self) {
        let mut state = self.state.lock().unwrap();
        let scope = state.scope.clone();
        Self::rescope(&mut state, scope);
    }

    /// `dispose()`: stop automatic refresh and abort loads; resolves when every admitted load
    /// and refresh has settled.
    pub async fn dispose(&self) {
        let pending = {
            let mut state = self.state.lock().unwrap();
            state.closed = true;
            state.generation += 1;
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
            if let Some(request) = &state.request {
                request.send_replace(true);
            }
            std::mem::take(&mut state.pending)
        };
        for task in pending {
            let _ = task.await;
        }
    }

    fn rescope(state: &mut State, scope: Option<String>) {
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        if let Some(request) = &state.request {
            request.send_replace(true);
        }
        state.scope = scope;
        state.listing = None;
        state.settled_at = None;
        state.inflight = None;
        state.failing = false;
        state.generation += 1;
    }

    fn notify(&self) {
        if let Err(error) = (self.deps.changed)() {
            (self.deps.warn)(format!("model listing change notification failed (Error: {error}); reload the model catalog"));
        }
    }

    fn start(&self, state: &mut State, settings: &ListingSettings, headers: &Headers) -> watch::Receiver<bool> {
        if let Some((_, done)) = &state.inflight {
            return done.clone();
        }
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        state.generation += 1;
        let generation = state.generation;
        let (abort, signal) = watch::channel(false);
        let abort = Arc::new(abort);
        state.request = Some(abort.clone());
        let (finished, done) = watch::channel(false);
        state.inflight = Some((generation, done.clone()));
        let load = (self.deps.load)(settings.url.clone(), headers.clone(), settings.timeout_ms, signal);
        let me = self.me.clone();
        let settings = settings.clone();
        let task = tokio::spawn(async move {
            // `deadline(request.signal, timeoutMs, LISTING_TIMEOUT)`: the request deadline.
            let limit = Duration::from_secs_f64(settings.timeout_ms.max(0.0) / 1000.0);
            let result = tokio::select! {
                result = load => result,
                _ = tokio::time::sleep(limit) => {
                    abort.send_replace(true);
                    Err(LlmError::new(
                        format!(
                            "DeepSeek model listing request to {} timed out after {} ms",
                            settings.url,
                            crate::scalar_ops::number_text(settings.timeout_ms)
                        ),
                        "TIMEOUT",
                    ))
                }
            };
            if let Some(cache) = me.upgrade() {
                cache.settle(generation, &settings, result);
            }
            finished.send_replace(true);
        });
        state.pending.retain(|task| !task.is_finished());
        state.pending.push(task);
        done
    }

    fn settle(&self, generation: u64, settings: &ListingSettings, result: Result<ModelListing, LlmError>) {
        let mut notify = false;
        {
            let mut state = self.state.lock().unwrap();
            if generation == state.generation {
                match result {
                    Ok(listing) => {
                        notify = state.listing.as_deref() != Some(&listing);
                        let count = listing.entries.len();
                        let skipped = listing.skipped;
                        state.listing = Some(Arc::new(listing));
                        state.settled_at = Some((self.deps.now)());
                        state.failing = false;
                        (self.deps.info)(format!(
                            "model listing from {} loaded {count} model(s), skipped {skipped} row(s)",
                            settings.url
                        ));
                    }
                    Err(error) => {
                        if !state.failing {
                            let fallback = if state.listing.is_none() { "using the bundled catalog" } else { "keeping the previous catalog" };
                            (self.deps.warn)(format!("model listing from {} failed ({}); {fallback}", settings.url, error.js_string()));
                        }
                        state.settled_at = Some((self.deps.now)());
                        state.failing = true;
                    }
                }
            }
            if state.inflight.as_ref().is_some_and(|(id, _)| *id == generation) {
                state.inflight = None;
            }
            if generation == state.generation {
                self.schedule(&mut state, settings);
            }
        }
        if notify {
            self.notify();
        }
    }

    fn schedule(&self, state: &mut State, settings: &ListingSettings) {
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        if state.closed || settings.max_age_ms == 0.0 {
            return;
        }
        let age = state.settled_at.map_or(0.0, |at| (self.deps.now)() - at);
        let delay = (settings.max_age_ms - age).max(1.0).min(crate::scalar_declarations::port_time_source_dde61db91d08::C_MAX_TIMER_DELAY_MS);
        let me = self.me.clone();
        let settings = settings.clone();
        state.timer = Some(tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(delay as u64)).await;
            let Some(cache) = me.upgrade() else { return };
            // The refresh joins `pending` in the same step that starts it, so a disposal
            // either sees it or finds the cache closed first.
            let mut state = cache.state.lock().unwrap();
            state.timer = None;
            if state.closed {
                return;
            }
            let me = cache.me.clone();
            let refresh = tokio::spawn(async move {
                if let Some(cache) = me.upgrade() {
                    cache.refresh(settings).await;
                }
            });
            state.pending.retain(|task| !task.is_finished());
            state.pending.push(refresh);
        }));
    }

    async fn refresh(&self, previous: ListingSettings) {
        let mut settings = previous;
        let outcome: Result<(), String> = async {
            let Some(next) = (self.deps.settings)().map_err(|error| format!("Error: {error}"))? else {
                self.invalidate();
                self.notify();
                return Err(String::new());
            };
            settings = next;
            let was_authenticated = self.current().authenticated;
            self.view(&settings, None).await.map_err(|error| error.js_string())?;
            if self.state.lock().unwrap().closed {
                return Err(String::new());
            }
            if was_authenticated && !self.current().authenticated {
                self.notify();
            }
            Ok(())
        }
        .await;
        let mut state = self.state.lock().unwrap();
        match outcome {
            Ok(()) => {}
            // Stopped following, or closed: nothing more to schedule.
            Err(error) if error.is_empty() => return,
            Err(error) => {
                if state.closed {
                    return;
                }
                if !state.failing {
                    (self.deps.warn)(format!(
                        "model listing refresh failed ({error}); keeping the previous catalog; check listing configuration and credentials"
                    ));
                }
                state.failing = true;
                state.settled_at = Some((self.deps.now)());
            }
        }
        if state.inflight.is_none() {
            self.schedule(&mut state, &settings);
        }
    }
}

#[cfg(test)]
#[path = "listing_cache_tests.rs"]
mod tests;
