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

/// The aborting side of one signal.
#[derive(Clone)]
pub struct AbortController {
    sender: Arc<watch::Sender<Option<AbortReason>>>,
}

impl Default for AbortController {
    fn default() -> Self {
        Self::new()
    }
}

impl AbortController {
    pub fn new() -> Self {
        Self {
            sender: Arc::new(watch::channel(None).0),
        }
    }

    pub fn signal(&self) -> AbortSignal {
        AbortSignal {
            receiver: self.sender.subscribe(),
        }
    }

    /// Abort with `reason` unless already aborted (the first reason wins).
    pub fn abort(&self, reason: AbortReason) {
        self.sender.send_if_modified(|current| {
            if current.is_some() {
                return false;
            }
            *current = Some(reason);
            true
        });
    }
}

/// The observing side: cloneable, checkable, awaitable.
#[derive(Clone)]
pub struct AbortSignal {
    receiver: watch::Receiver<Option<AbortReason>>,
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

    /// The first of `signals` to abort, with its reason (`AbortSignal.any`).
    pub fn any(signals: Vec<AbortSignal>) -> AbortSignal {
        let controller = AbortController::new();
        let fused = controller.signal();
        if let Some(reason) = signals.iter().find_map(AbortSignal::reason) {
            controller.abort(reason);
            return fused;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return fused;
        };
        let watcher = controller.clone();
        runtime.spawn(async move {
            let waits = signals
                .iter()
                .map(|signal| Box::pin(signal.wait()))
                .collect::<Vec<_>>();
            if waits.is_empty() {
                return;
            }
            let closed = watcher.sender.closed();
            tokio::select! {
                (reason, _, _) = futures_select_all(waits) => watcher.abort(reason),
                _ = closed => {}
            }
        });
        fused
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
            let closed = controller.sender.closed();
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

/// Await the first of several futures (a minimal `select_all`, no extra crate).
async fn futures_select_all<F>(futures: Vec<std::pin::Pin<Box<F>>>) -> (F::Output, usize, ())
where
    F: std::future::Future,
{
    let mut futures = futures;
    std::future::poll_fn(move |cx| {
        for (index, future) in futures.iter_mut().enumerate() {
            if let std::task::Poll::Ready(output) = future.as_mut().poll(cx) {
                return std::task::Poll::Ready((output, index, ()));
            }
        }
        std::task::Poll::Pending
    })
    .await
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
}
