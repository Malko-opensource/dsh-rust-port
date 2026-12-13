//! One transport lifetime (generation.ts): owned work tracked through
//! settlement, cancellation shared by the transport and that work, and
//! confirmed closure within the cleanup budget. Also `withDeadline`
//! (deadline.ts) and the transport factory (transport.ts).
use super::config::{Config, TransportConfig};
use super::diagnostic::timeout;
use crate::plugins::mcp::wire::client::{Callback, Client};
use crate::plugins::mcp::wire::error::ErrorValue;
use crate::plugins::mcp::wire::http::HttpTransport;
use crate::plugins::mcp::wire::signal::AbortSignal;
use crate::plugins::mcp::wire::stdio::{default_environment, merge_env, StdioParams, StdioTransport};
use crate::plugins::mcp::wire::transport::{Events, SendOptions, Transport, TransportKind};
use crate::plugins::mcp::wire::BoxFuture;
use serde_json::Value;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;

/// `McpCloseResult`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CloseResult {
    pub close_confirmed: bool,
    pub cleanup_error: Option<String>,
}

impl CloseResult {
    pub fn confirmed() -> Self {
        Self {
            close_confirmed: true,
            cleanup_error: None,
        }
    }

    pub fn clean(&self) -> bool {
        self.close_confirmed && self.cleanup_error.is_none()
    }

    pub fn to_json(&self) -> Value {
        let mut value = serde_json::json!({"closeConfirmed": self.close_confirmed});
        if let Some(error) = &self.cleanup_error {
            value["cleanupError"] = Value::String(error.clone());
        }
        value
    }
}

/// `withDeadline(promise, remainingMs, message)`.
pub async fn with_deadline<T>(
    future: impl Future<Output = Result<T, ErrorValue>>,
    remaining_ms: f64,
    message: &str,
) -> Result<T, ErrorValue> {
    let wait = Duration::from_millis(remaining_ms.max(1.0).min(super::config::MAX_TIMER_DELAY_MS) as u64);
    tokio::select! {
        outcome = future => outcome,
        _ = tokio::time::sleep(wait) => Err(timeout(message)),
    }
}

/// `scrubbedParentEnv()` with the active proxy policy: the scrubbed
/// environment with `proxyEnvironmentForChild()` laid over it.
pub fn scrubbed_parent_env_with(policy: Option<&crate::plugins::mcp::wire::proxy::Policy>) -> Vec<(String, String)> {
    let mut env = scrubbed_parent_env();
    if let Some(policy) = policy {
        for (name, value) in crate::plugins::mcp::wire::proxy::child_overlay(policy, &crate::plugins::mcp::wire::proxy::process_lookup) {
            env.retain(|(key, _)| *key != name);
            if let Some(value) = value {
                env.push((name, value));
            }
        }
    }
    env
}

/// `scrubbedParentEnv()` of the subprocess seam: the ambient environment
/// minus credential-shaped (`KEY|PASSWORD|SECRET|TOKEN`) and `DSH_*` names.
pub fn scrubbed_parent_env() -> Vec<(String, String)> {
    std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(key, _)| {
            let upper = key.to_uppercase();
            !["KEY", "PASSWORD", "SECRET", "TOKEN"].iter().any(|word| upper.contains(word)) && !upper.starts_with("DSH_")
        })
        .collect()
}

/// `createTransport(config)`.
pub fn create_transport(config: &Config) -> Result<Arc<dyn Transport>, ErrorValue> {
    match &config.transport {
        TransportConfig::Stdio { command, args, env, cwd } => {
            let child = merge_env(scrubbed_parent_env_with(config.proxy.as_ref()), env);
            Ok(StdioTransport::new(StdioParams {
                command: command.clone(),
                args: args.clone(),
                env: merge_env(default_environment(), &child),
                cwd: cwd.clone(),
                stderr_ignore: false,
            }))
        }
        // Known difference: the passive OAuth client is not ported, so every
        // entry point (activation, manager probe) refuses OAuth here.
        TransportConfig::Http { oauth: Some(_), .. } => Err(ErrorValue::plain(format!(
            "mcp-client({}): MCP OAuth is not supported by this runtime",
            config.server_name
        ))),
        TransportConfig::Http { url, headers, .. } => Ok(HttpTransport::new(url, headers.clone(), config.proxy.clone())?),
    }
}

/// The session transport as the generation wraps it: `start` refuses a
/// cancelled generation and records that the transport started.
struct Tracked {
    inner: Arc<dyn Transport>,
    lifetime: AbortSignal,
    started: Arc<AtomicBool>,
}

impl Transport for Tracked {
    fn kind(&self) -> TransportKind {
        self.inner.kind()
    }
    fn start(&self, events: Events) -> BoxFuture<'static, Result<(), ErrorValue>> {
        if let Some(reason) = self.lifetime.reason() {
            return Box::pin(async move { Err(reason) });
        }
        self.started.store(true, Ordering::SeqCst);
        self.inner.start(events)
    }
    fn send(&self, message: Value, options: SendOptions) -> BoxFuture<'static, Result<(), ErrorValue>> {
        self.inner.send(message, options)
    }
    fn close(&self) -> BoxFuture<'static, Result<(), ErrorValue>> {
        self.inner.close()
    }
    fn session_id(&self) -> Option<String> {
        self.inner.session_id()
    }
    fn set_protocol_version(&self, version: &str) {
        self.inner.set_protocol_version(version)
    }
    fn probe_sibling(&self) -> Option<Arc<dyn Transport>> {
        self.inner.probe_sibling()
    }
    fn dispose(&self) -> BoxFuture<'static, ()> {
        self.inner.dispose()
    }
    fn close_requested(&self) -> AbortSignal {
        self.inner.close_requested()
    }
    fn per_request_stream(&self) -> bool {
        self.inner.per_request_stream()
    }
}

/// `McpGeneration`.
pub struct Generation {
    pub client: Client,
    pub lifetime: AbortSignal,
    close_timeout_ms: f64,
    diagnostic: Arc<dyn Fn(&ErrorValue) -> String + Send + Sync>,
    pending: Arc<watch::Sender<usize>>,
    transport: Mutex<Option<Arc<dyn Transport>>>,
    started: Arc<AtomicBool>,
    close_observed: Arc<AtomicBool>,
    closed: Arc<watch::Sender<bool>>,
    closing: Mutex<Option<watch::Receiver<Option<CloseResult>>>>,
}

impl Generation {
    pub fn new(client: Client, close_timeout_ms: f64, diagnostic: Arc<dyn Fn(&ErrorValue) -> String + Send + Sync>) -> Arc<Self> {
        Arc::new(Self {
            client,
            lifetime: AbortSignal::new(),
            close_timeout_ms,
            diagnostic,
            pending: Arc::new(watch::channel(0).0),
            transport: Mutex::default(),
            started: Arc::default(),
            close_observed: Arc::default(),
            closed: Arc::new(watch::channel(false).0),
            closing: Mutex::default(),
        })
    }

    /// `run(operation, timeoutMs)`: track the work through settlement; the
    /// caller is released by cancellation or the deadline.
    pub async fn run<T, F, Fut>(&self, operation: F, timeout_ms: Option<f64>) -> Result<T, ErrorValue>
    where
        F: FnOnce(AbortSignal) -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, ErrorValue>> + Send + 'static,
        T: Send + 'static,
    {
        let signal = self.lifetime.clone();
        self.pending.send_modify(|count| *count += 1);
        let pending = self.pending.clone();
        let task = crate::plugins::mcp::wire::runtime::spawn(async move {
            let outcome = match signal.reason() {
                Some(reason) => Err(reason),
                None => operation(signal).await,
            };
            pending.send_modify(|count| *count -= 1);
            outcome
        });
        let lifetime = self.lifetime.clone();
        let interrupted = async move {
            tokio::select! {
                biased;
                reason = lifetime.wait() => Err(reason),
                outcome = task => outcome.unwrap_or_else(|error| Err(ErrorValue::plain(error.to_string()))),
            }
        };
        match timeout_ms {
            None => interrupted.await,
            Some(ms) => with_deadline(interrupted, ms, "MCP operation timed out").await,
        }
    }

    /// `connect(config, timeoutMs)`.
    pub async fn connect(self: &Arc<Self>, config: &Config, timeout_ms: Option<f64>) -> Result<(), ErrorValue> {
        self.lifetime.throw_if_aborted()?;
        let inner = create_transport(config)?;
        let tracked: Arc<dyn Transport> = Arc::new(Tracked {
            inner,
            lifetime: self.lifetime.clone(),
            started: self.started.clone(),
        });
        *self.transport.lock().unwrap() = Some(tracked.clone());
        let observed = self.close_observed.clone();
        let closed = self.closed.clone();
        let observer: Callback = Arc::new(move || {
            observed.store(true, Ordering::SeqCst);
            closed.send_replace(true);
        });
        let client = self.client.clone();
        let this = self.clone();
        self.run(
            move |signal| async move {
                let timeout = timeout_ms.map(|ms| ms.max(1.0) as u64);
                client.connect(tracked, timeout, Some(signal), Some(observer)).await?;
                this.assert_open()
            },
            timeout_ms,
        )
        .await
    }

    /// `assertOpen()`.
    pub fn assert_open(&self) -> Result<(), ErrorValue> {
        self.lifetime.throw_if_aborted()?;
        if self.close_observed.load(Ordering::SeqCst) {
            return Err(ErrorValue::local("MCP transport closed", "MCP_CONNECTION_CLOSED"));
        }
        Ok(())
    }

    /// The default closure reason.
    pub fn closed_reason() -> ErrorValue {
        ErrorValue::local("MCP connection closed", "MCP_CONNECTION_CLOSED")
    }

    /// `close(reason)`: the first call decides the reason; later calls share its result.
    pub async fn close(self: &Arc<Self>, reason: Option<ErrorValue>) -> CloseResult {
        let mut receiver = {
            let mut closing = self.closing.lock().unwrap();
            match closing.as_ref() {
                Some(receiver) => receiver.clone(),
                None => {
                    let (sender, receiver) = watch::channel(None);
                    *closing = Some(receiver.clone());
                    let this = self.clone();
                    let reason = reason.unwrap_or_else(Self::closed_reason);
                    crate::plugins::mcp::wire::runtime::spawn(async move {
                        let result = this.finish(reason).await;
                        sender.send_replace(Some(result));
                    });
                    receiver
                }
            }
        };
        loop {
            if let Some(result) = receiver.borrow_and_update().clone() {
                return result;
            }
            if receiver.changed().await.is_err() {
                return CloseResult::default();
            }
        }
    }

    async fn finish(self: &Arc<Self>, reason: ErrorValue) -> CloseResult {
        self.lifetime.abort(reason);
        let cleanup_error: Arc<Mutex<Option<String>>> = Arc::default();
        let work = {
            let this = self.clone();
            let cleanup_error = cleanup_error.clone();
            async move {
                let outcome = if this.client.transport().is_none() {
                    let transport = this.transport.lock().unwrap().clone();
                    match transport {
                        Some(transport) => transport.close().await,
                        None => Ok(()),
                    }
                } else {
                    this.client.close().await
                };
                if let Err(error) = outcome {
                    *cleanup_error.lock().unwrap() = Some((this.diagnostic)(&error));
                }
                let mut pending = this.pending.subscribe();
                let _ = pending.wait_for(|count| *count == 0).await;
                if this.started.load(Ordering::SeqCst) && !this.close_observed.load(Ordering::SeqCst) {
                    let mut closed = this.closed.subscribe();
                    let _ = closed.wait_for(|value| *value).await;
                }
                Ok::<(), ErrorValue>(())
            }
        };
        match with_deadline(work, self.close_timeout_ms, "MCP cleanup did not settle").await {
            Ok(()) => CloseResult {
                close_confirmed: true,
                cleanup_error: cleanup_error.lock().unwrap().clone(),
            },
            Err(error) => CloseResult {
                close_confirmed: self.transport.lock().unwrap().is_none() || self.close_observed.load(Ordering::SeqCst),
                cleanup_error: Some(cleanup_error.lock().unwrap().clone().unwrap_or_else(|| (self.diagnostic)(&error))),
            },
        }
    }
}
