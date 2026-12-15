//! Abort signals with reasons and fused deadlines (the parts of the original
//! `AbortSignal` / `AbortSignal.any` and `@deepseek-ai/dsh-timeout`
//! (`deadline`, `clampTimeout`, `timeoutOf`, `MAX_TIMER_DELAY_MS`) the shell
//! and job packages use).
//!
//! A signal aborts once; its first reason wins, so a fused deadline reports a
//! single first cause exactly as `AbortSignal.any` adopts the reason of the
//! source that aborted first.
use crate::plugin_host::registries::Signal as RegistrySignal;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// Largest delay a Node timer accepts (`MAX_TIMER_DELAY_MS`).
pub const MAX_TIMER_DELAY_MS: f64 = 2_147_483_647.0;

/// Why a signal aborted.
#[derive(Clone, Debug, PartialEq)]
pub enum AbortReason {
    /// A capability-owned deadline elapsed (`TimeoutReason`).
    Timeout { code: String, timeout_ms: f64 },
    /// Any other cancellation; the text is the reason as the original would print it.
    Other(String),
}

impl AbortReason {
    /// `String(reason)` of the original reason value.
    pub fn display(&self) -> String {
        match self {
            Self::Timeout { code, timeout_ms } => {
                format!("TimeoutReason: {code} after {}ms", js_number(*timeout_ms))
            }
            Self::Other(text) => text.clone(),
        }
    }
}

/// One abort state: its reason and the signals fused from it.
struct Shared {
    sender: watch::Sender<Option<AbortReason>>,
    /// [`AbortSignal::any`] and [`AbortSignal::follow`] signals following
    /// this one; they abort with it, synchronously, as JavaScript's
    /// `AbortSignal.any` does: with this signal's reason, or with their own
    /// fixed reason ([`AbortSignal::follow`]).
    dependents: std::sync::Mutex<Vec<(std::sync::Weak<Shared>, Option<AbortReason>)>>,
    /// The states a fused signal follows, kept alive while it lives (an
    /// intermediate fusion nobody holds still forwards).
    _sources: Vec<Arc<Shared>>,
}

impl Shared {
    fn new(sources: Vec<Arc<Shared>>) -> Arc<Self> {
        Arc::new(Self {
            sender: watch::channel(None).0,
            dependents: Default::default(),
            _sources: sources,
        })
    }

    /// Abort with `reason` unless already aborted (the first reason wins),
    /// then abort the dependents with the same reason.
    fn abort(&self, reason: AbortReason) {
        let first = self.sender.send_if_modified(|current| {
            if current.is_some() {
                return false;
            }
            *current = Some(reason.clone());
            true
        });
        if !first {
            return;
        }
        let dependents = std::mem::take(&mut *self.dependents.lock().unwrap());
        for (dependent, own) in dependents {
            if let Some(dependent) = dependent.upgrade() {
                dependent.abort(own.unwrap_or_else(|| reason.clone()));
            }
        }
    }
}

/// The aborting side of one signal.
#[derive(Clone)]
pub struct AbortController {
    shared: Arc<Shared>,
}

impl Default for AbortController {
    fn default() -> Self {
        Self::new()
    }
}

impl AbortController {
    pub fn new() -> Self {
        Self { shared: Shared::new(Vec::new()) }
    }

    pub fn signal(&self) -> AbortSignal {
        AbortSignal {
            receiver: self.shared.sender.subscribe(),
            shared: self.shared.clone(),
        }
    }

    /// Abort with `reason` unless already aborted (the first reason wins).
    pub fn abort(&self, reason: AbortReason) {
        self.shared.abort(reason);
    }
}

/// The observing side: cloneable, checkable, awaitable.
#[derive(Clone)]
pub struct AbortSignal {
    receiver: watch::Receiver<Option<AbortReason>>,
    shared: Arc<Shared>,
}

impl std::fmt::Debug for AbortSignal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AbortSignal({:?})", self.reason())
    }
}

impl AbortSignal {
    /// A signal that never aborts (`new AbortController().signal`).
    pub fn never() -> Self {
        AbortController::new().signal()
    }

    pub fn aborted(&self) -> bool {
        self.receiver.borrow().is_some()
    }

    pub fn reason(&self) -> Option<AbortReason> {
        self.receiver.borrow().clone()
    }

    /// Resolve with the reason once aborted; never when the controller is gone unaborted.
    pub async fn wait(&self) -> AbortReason {
        let mut receiver = self.receiver.clone();
        let reason = match receiver.wait_for(Option::is_some).await {
            Ok(reason) => reason.clone(),
            Err(_) => None,
        };
        match reason {
            Some(reason) => reason,
            None => std::future::pending().await,
        }
    }

    /// The first of `signals` to abort, with its reason (`AbortSignal.any`):
    /// the fused signal aborts within the source's `abort` call, so the
    /// first source to abort gives the reason and every read after it sees
    /// the abort.
    pub fn any(signals: Vec<AbortSignal>) -> AbortSignal {
        let controller = AbortController {
            shared: Shared::new(signals.iter().map(|signal| signal.shared.clone()).collect()),
        };
        let fused = controller.signal();
        if let Some(reason) = signals.iter().find_map(AbortSignal::reason) {
            controller.abort(reason);
            return fused;
        }
        for signal in &signals {
            signal.register(&controller, None);
        }
        // A source another thread aborted while the fused signal registered.
        if let Some(reason) = signals.iter().find_map(AbortSignal::reason) {
            controller.abort(reason);
        }
        fused
    }

    /// A signal that aborts with `reason` within `source`'s abort (the
    /// synchronous counterpart of [`Self::from_registry`] for a source that
    /// already is an [`AbortSignal`], under the reason the caller reports).
    pub fn follow(source: &AbortSignal, reason: AbortReason) -> AbortSignal {
        let controller = AbortController { shared: Shared::new(vec![source.shared.clone()]) };
        let fused = controller.signal();
        if source.aborted() {
            controller.abort(reason);
            return fused;
        }
        source.register(&controller, Some(reason.clone()));
        // Another thread aborted the source while this one registered.
        if source.aborted() {
            controller.abort(reason);
        }
        fused
    }

    /// Make `controller` a dependent of this signal (aborted within its abort).
    fn register(&self, controller: &AbortController, reason: Option<AbortReason>) {
        let mut dependents = self.shared.dependents.lock().unwrap();
        dependents.retain(|(dependent, _)| dependent.strong_count() > 0);
        dependents.push((Arc::downgrade(&controller.shared), reason));
    }

    /// Bridge the tool registry's boolean cancellation into a reasoned signal.
    pub fn from_registry(signal: &RegistrySignal, reason: &str) -> AbortSignal {
        let controller = AbortController::new();
        let fused = controller.signal();
        if *signal.borrow() {
            controller.abort(AbortReason::Other(reason.to_owned()));
            return fused;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return fused;
        };
        let mut upstream = signal.clone();
        let reason = reason.to_owned();
        runtime.spawn(async move {
            let closed = controller.shared.sender.closed();
            tokio::select! {
                result = upstream.wait_for(|value| *value) => {
                    if result.is_ok() {
                        controller.abort(AbortReason::Other(reason));
                    }
                }
                _ = closed => {}
            }
        });
        fused
    }

    /// The boolean view the job registry's waits take.
    pub fn to_registry(&self) -> RegistrySignal {
        let (sender, receiver) = watch::channel(self.aborted());
        if !self.aborted() {
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                let signal = self.clone();
                runtime.spawn(async move {
                    tokio::select! {
                        _ = signal.wait() => { let _ = sender.send(true); }
                        _ = sender.closed() => {}
                    }
                });
            } else {
                std::mem::forget(sender);
            }
        } else {
            std::mem::forget(sender);
        }
        receiver
    }
}

/// A fused deadline: upstream cancellation or the timer, first cause wins
/// (`deadline(upstream, timeoutMs, code)`). Dropping it clears the timer.
pub struct Deadline {
    pub signal: AbortSignal,
    timer: Option<tokio::task::JoinHandle<()>>,
}

impl Drop for Deadline {
    fn drop(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.abort();
        }
    }
}

/// `deadline(upstream, timeoutMs, code)`; a non-positive timeout forwards only the upstream.
pub fn deadline(upstream: Option<&AbortSignal>, timeout_ms: f64, code: &str) -> Result<Deadline, String> {
    if timeout_ms <= 0.0 {
        return Ok(Deadline {
            signal: upstream.cloned().unwrap_or_else(AbortSignal::never),
            timer: None,
        });
    }
    assert_timer_delay(timeout_ms, "deadline timeoutMs")?;
    let controller = AbortController::new();
    let signal = controller.signal();
    if let Some(reason) = upstream.and_then(AbortSignal::reason) {
        controller.abort(reason);
        return Ok(Deadline { signal, timer: None });
    }
    let upstream = upstream.cloned();
    let code = code.to_owned();
    let timer = tokio::runtime::Handle::current().spawn(async move {
        let upstream_wait = async {
            match &upstream {
                Some(signal) => signal.wait().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            reason = upstream_wait => controller.abort(reason),
            _ = tokio::time::sleep(node_delay(timeout_ms)) => controller.abort(AbortReason::Timeout { code, timeout_ms }),
        }
    });
    Ok(Deadline {
        signal,
        timer: Some(timer),
    })
}

/// `timeoutOf(signal, code)`: the timeout reason when this code's deadline fired first.
pub fn timeout_of(signal: &AbortSignal, code: &str) -> Option<f64> {
    match signal.reason() {
        Some(AbortReason::Timeout {
            code: fired,
            timeout_ms,
        }) if fired == code => Some(timeout_ms),
        _ => None,
    }
}

fn assert_timer_delay(timeout_ms: f64, name: &str) -> Result<(), String> {
    if !timeout_ms.is_finite() || timeout_ms <= 0.0 || timeout_ms > MAX_TIMER_DELAY_MS {
        return Err(format!(
            "{name} must be a positive finite number no greater than {}",
            MAX_TIMER_DELAY_MS as u64
        ));
    }
    Ok(())
}

/// `clampTimeout(requested, default, max, name)`.
pub fn clamp_timeout(requested: Option<f64>, default: f64, max: f64, name: &str) -> Result<f64, String> {
    if let Some(requested) = requested {
        if !requested.is_finite() || requested <= 0.0 {
            return Err(format!("{name} must be a positive finite number"));
        }
    }
    Ok(requested.unwrap_or(default).min(max))
}

/// Node truncates fractional timer delays and clamps below 1 ms.
pub fn node_delay(ms: f64) -> Duration {
    let millis = if (1.0..=MAX_TIMER_DELAY_MS).contains(&ms) {
        ms as u64
    } else {
        1
    };
    Duration::from_millis(millis)
}

/// JavaScript `String(number)` for the finite values these packages print.
pub fn js_number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if value == value.trunc() && value.abs() < 1e21 {
        return format!("{}", value as i128);
    }
    let text = format!("{value}");
    text
}

/// `JSON.stringify(number)`: non-finite numbers print as `null`.
pub fn json_number(value: f64) -> String {
    if value.is_finite() {
        js_number(value)
    } else {
        "null".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn deadline_reports_the_first_cause_only() {
        let upstream = AbortController::new();
        let fused = deadline(Some(&upstream.signal()), 20.0, "BASH_TIMEOUT").unwrap();
        let reason = fused.signal.wait().await;
        assert_eq!(timeout_of(&fused.signal, "BASH_TIMEOUT"), Some(20.0));
        upstream.abort(AbortReason::Other("late".into()));
        assert_eq!(fused.signal.reason(), Some(reason));

        let upstream = AbortController::new();
        let fused = deadline(Some(&upstream.signal()), 10_000.0, "BASH_TIMEOUT").unwrap();
        upstream.abort(AbortReason::Other("caller".into()));
        fused.signal.wait().await;
        assert_eq!(timeout_of(&fused.signal, "BASH_TIMEOUT"), None);
        assert!(fused.signal.aborted());
    }

    #[test]
    fn clamp_timeout_matches_the_original() {
        assert_eq!(clamp_timeout(None, 120_000.0, 600_000.0, "t"), Ok(120_000.0));
        assert_eq!(clamp_timeout(Some(900_000.0), 120_000.0, 600_000.0, "t"), Ok(600_000.0));
        assert_eq!(
            clamp_timeout(Some(0.0), 1.0, 2.0, "bash-local: request.timeoutMs"),
            Err("bash-local: request.timeoutMs must be a positive finite number".into())
        );
        assert!(deadline(None, 3e9, "X").is_err());
    }

    #[tokio::test]
    async fn any_adopts_the_first_reason() {
        let a = AbortController::new();
        let b = AbortController::new();
        let fused = AbortSignal::any(vec![a.signal(), b.signal()]);
        b.abort(AbortReason::Other("b".into()));
        assert_eq!(fused.wait().await, AbortReason::Other("b".into()));
    }

    /// `AbortSignal.any` aborts within its source's abort: a read right
    /// after it sees the abort before any task has run, nested fusions
    /// follow, and the first source to abort keeps its reason.
    #[test]
    fn any_aborts_with_its_first_source_synchronously() {
        let a = AbortController::new();
        let b = AbortController::new();
        let fused = AbortSignal::any(vec![a.signal(), b.signal(), AbortSignal::never()]);
        let nested = AbortSignal::any(vec![fused.clone()]);
        assert!(!fused.aborted());
        b.abort(AbortReason::Other("b".into()));
        a.abort(AbortReason::Other("a".into()));
        assert_eq!(fused.reason(), Some(AbortReason::Other("b".into())));
        assert_eq!(nested.reason(), Some(AbortReason::Other("b".into())));
        // An intermediate fusion nobody holds still forwards.
        let c = AbortController::new();
        let outer = AbortSignal::any(vec![AbortSignal::any(vec![c.signal()])]);
        c.abort(AbortReason::Other("c".into()));
        assert_eq!(outer.reason(), Some(AbortReason::Other("c".into())));
    }
}
