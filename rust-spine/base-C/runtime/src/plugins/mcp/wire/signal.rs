//! `AbortController` / `AbortSignal` with a reason, as the original's
//! generation lifetimes, probes and tool calls use them. `any` links the
//! combined signal to its sources weakly, so a long-lived source does not
//! retain the signals combined from it.
use super::error::{ErrorKind, ErrorValue};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

struct Inner {
    reason: Mutex<Option<ErrorValue>>,
    fired: watch::Sender<bool>,
    dependents: Mutex<Vec<Weak<Inner>>>,
}

/// An abort signal; clones observe the same controller.
#[derive(Clone)]
pub struct AbortSignal(Arc<Inner>);

impl Default for AbortSignal {
    fn default() -> Self {
        Self::new()
    }
}

fn fire(inner: &Arc<Inner>, reason: ErrorValue) {
    {
        let mut held = inner.reason.lock().unwrap();
        if held.is_some() {
            return;
        }
        *held = Some(reason.clone());
    }
    inner.fired.send_replace(true);
    let dependents = std::mem::take(&mut *inner.dependents.lock().unwrap());
    for dependent in dependents {
        if let Some(dependent) = dependent.upgrade() {
            fire(&dependent, reason.clone());
        }
    }
}

impl AbortSignal {
    /// A fresh controller's signal (`new AbortController()`).
    pub fn new() -> Self {
        Self(Arc::new(Inner {
            reason: Mutex::new(None),
            fired: watch::channel(false).0,
            dependents: Mutex::new(Vec::new()),
        }))
    }

    /// Abort with `reason`; later calls keep the first reason.
    pub fn abort(&self, reason: ErrorValue) {
        fire(&self.0, reason);
    }

    pub fn aborted(&self) -> bool {
        self.0.reason.lock().unwrap().is_some()
    }

    pub fn reason(&self) -> Option<ErrorValue> {
        self.0.reason.lock().unwrap().clone()
    }

    /// `signal.throwIfAborted()`.
    pub fn throw_if_aborted(&self) -> Result<(), ErrorValue> {
        match self.reason() {
            Some(reason) => Err(reason),
            None => Ok(()),
        }
    }

    /// Resolve with the reason once aborted.
    pub async fn wait(&self) -> ErrorValue {
        let mut receiver = self.0.fired.subscribe();
        loop {
            if let Some(reason) = self.reason() {
                return reason;
            }
            if receiver.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    }

    /// `AbortSignal.any([...])`: aborts with the first source's reason.
    pub fn any(sources: &[AbortSignal]) -> AbortSignal {
        let combined = AbortSignal::new();
        if let Some(reason) = sources.iter().find_map(AbortSignal::reason) {
            combined.abort(reason);
            return combined;
        }
        for source in sources {
            let mut dependents = source.0.dependents.lock().unwrap();
            dependents.retain(|weak| weak.strong_count() > 0);
            dependents.push(Arc::downgrade(&combined.0));
        }
        // A source may have fired between the check and the link.
        if let Some(reason) = sources.iter().find_map(AbortSignal::reason) {
            combined.abort(reason);
        }
        combined
    }

    /// `AbortSignal.timeout(ms)`.
    pub fn timeout(ms: u64) -> AbortSignal {
        let signal = AbortSignal::new();
        let target = Arc::downgrade(&signal.0);
        super::runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
            if let Some(target) = target.upgrade() {
                fire(
                    &target,
                    ErrorValue::named("TimeoutError", "The operation was aborted due to timeout", ErrorKind::Plain),
                );
            }
        });
        signal
    }

    /// Bridge a host cancellation signal (`watch::Receiver<bool>`).
    pub fn from_watch(mut receiver: watch::Receiver<bool>, reason: ErrorValue) -> AbortSignal {
        let signal = AbortSignal::new();
        if *receiver.borrow() {
            signal.abort(reason);
            return signal;
        }
        let target = Arc::downgrade(&signal.0);
        super::runtime::spawn(async move {
            if receiver.wait_for(|value| *value).await.is_ok() {
                if let Some(target) = target.upgrade() {
                    fire(&target, reason);
                }
            }
        });
        signal
    }

    pub fn same(&self, other: &AbortSignal) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
