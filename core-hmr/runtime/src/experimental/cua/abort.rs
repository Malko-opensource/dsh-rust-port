//! `AbortController`/`AbortSignal` for the synchronous consent port: a signal
//! is aborted once with a reason, and `AbortSignal.any` combines sources.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::native_error::NativeError;

/// Global abort order, so a combined signal keeps the reason that aborted it first.
static ABORT_ORDER: AtomicU64 = AtomicU64::new(0);

/// Serializes aborts with reason scans: a scan is a consistent snapshot, so a source that
/// aborted earlier than an observed one can never be missed, and a combined signal's
/// reason (the minimum order) never changes once observed.
static ABORT_SNAPSHOT: Mutex<()> = Mutex::new(());

fn snapshot() -> std::sync::MutexGuard<'static, ()> {
    ABORT_SNAPSHOT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Default)]
struct Source {
    /// The abort reason and its position in [`ABORT_ORDER`].
    reason: Mutex<Option<(u64, NativeError)>>,
    changed: Condvar,
}

/// The reason `controller.abort()` gives without one (`DOMException` `AbortError`).
pub fn abort_error() -> NativeError {
    NativeError {
        code: "AbortError".into(),
        message: "This operation was aborted".into(),
    }
}

/// One abortable source.
#[derive(Clone, Default)]
pub struct AbortController {
    source: Arc<Source>,
}

impl AbortController {
    pub fn new() -> Self {
        Self::default()
    }

    /// The controller's signal.
    pub fn signal(&self) -> AbortSignal {
        AbortSignal {
            sources: vec![Arc::clone(&self.source)],
            fixed: None,
        }
    }

    /// Abort with `reason`; the first reason wins.
    pub fn abort(&self, reason: NativeError) {
        let _snapshot = snapshot();
        let mut current = self.source.reason.lock().expect("abort lock");
        if current.is_none() {
            *current = Some((ABORT_ORDER.fetch_add(1, Ordering::SeqCst), reason));
            self.source.changed.notify_all();
        }
    }
}

/// An abort signal over one or more sources (`AbortSignal.any`).
#[derive(Clone, Default)]
pub struct AbortSignal {
    sources: Vec<Arc<Source>>,
    /// The reason of a signal that was already aborted when `any` combined it.
    fixed: Option<NativeError>,
}

impl AbortSignal {
    /// A signal that never aborts.
    pub fn never() -> Self {
        Self::default()
    }

    /// `AbortSignal.any(signals)`: already aborted with the first aborted input's reason
    /// (in input order), otherwise later with the reason of the source that aborts first.
    /// The reason never changes once the combined signal is aborted.
    /// All inputs are read under one snapshot, so inputs aborting during construction
    /// cannot make a later input's reason win over an earlier one's.
    pub fn any(signals: &[&AbortSignal]) -> Self {
        let _snapshot = snapshot();
        Self {
            sources: signals
                .iter()
                .flat_map(|signal| signal.sources.iter().cloned())
                .collect(),
            fixed: signals
                .iter()
                .find_map(|signal| signal.reason_in_snapshot()),
        }
    }

    pub fn reason(&self) -> Option<NativeError> {
        if let Some(reason) = &self.fixed {
            return Some(reason.clone());
        }
        let _snapshot = snapshot();
        self.reason_in_snapshot()
    }

    /// The reason, read while the caller holds the snapshot lock.
    fn reason_in_snapshot(&self) -> Option<NativeError> {
        if let Some(reason) = &self.fixed {
            return Some(reason.clone());
        }
        self.sources
            .iter()
            .filter_map(|source| source.reason.lock().expect("abort lock").clone())
            .min_by_key(|(order, _)| *order)
            .map(|(_, reason)| reason)
    }

    pub fn aborted(&self) -> bool {
        self.reason().is_some()
    }

    /// `throwIfAborted()`.
    ///
    /// # Errors
    /// The abort reason.
    pub fn throw_if_aborted(&self) -> Result<(), NativeError> {
        self.reason().map_or(Ok(()), Err)
    }

    /// Block until aborted or `timeout` passes; returns whether it aborted.
    pub fn wait(&self, timeout: Duration) -> bool {
        let until = Instant::now() + timeout;
        loop {
            if self.aborted() {
                return true;
            }
            let now = Instant::now();
            if now >= until {
                return false;
            }
            match self.sources.first() {
                Some(source) if self.sources.len() == 1 => {
                    let guard = source.reason.lock().expect("abort lock");
                    if guard.is_none() {
                        let _ = source.changed.wait_timeout(guard, until - now);
                    }
                }
                _ => std::thread::sleep((until - now).min(Duration::from_millis(2))),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(code: &str) -> NativeError {
        NativeError {
            code: code.into(),
            message: code.into(),
        }
    }

    // Codex b3: the combined reason is the one that aborted it first, and stays.
    #[test]
    fn any_keeps_the_reason_that_aborted_it_first() {
        let (first, second) = (AbortController::new(), AbortController::new());
        let combined = AbortSignal::any(&[&first.signal(), &second.signal()]);
        second.abort(reason("second"));
        assert_eq!(combined.reason().unwrap().code, "second");
        first.abort(reason("first"));
        assert_eq!(combined.reason().unwrap().code, "second");
        let later = AbortSignal::any(&[&first.signal(), &second.signal()]);
        assert_eq!(
            later.reason().unwrap().code,
            "first",
            "input order when already aborted"
        );
        assert!(AbortSignal::never().reason().is_none());
    }

    // Codex b5: with inputs [A, B], A aborting before B wins even when both abort while
    // `any` is being built (one snapshot of all inputs).
    #[test]
    fn any_snapshots_all_inputs_at_once() {
        for _ in 0..2000 {
            let (a, b) = (AbortController::new(), AbortController::new());
            let (sa, sb) = (a.signal(), b.signal());
            let aborting = std::thread::spawn(move || {
                a.abort(reason("a"));
                b.abort(reason("b"));
            });
            let combined = AbortSignal::any(&[&sa, &sb]);
            aborting.join().unwrap();
            assert_eq!(combined.reason().unwrap().code, "a");
        }
    }
}
