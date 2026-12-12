//! `src/index.ts`: `SessionResources`, one lazily acquired resource per live Agent
//! activation with serialized operations. Synchronous port: acquisition runs on its
//! own thread (it is Session-owned and outlives a cancelled caller), callers block
//! until their turn, and cancellation uses the CUA port's [`AbortSignal`].
//!
//! Host needs: `is_live(agent)` answers `ctx.agents.get(agent.id) === agent`; the
//! Host calls [`SessionResources::owner_disposed`] when an Agent's scope is disposed
//! (the original's `agent.ctx.effect` cleanup); `warn` is `ctx.logger.warn`. A caller
//! abort whose reason has code [`DISPOSED_REASON`] is the original's `{ kind: 'disposed' }`.
//! Abort reasons are always errors here, so `operationCanceled` (non-`Error` reasons)
//! has no counterpart.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use indexmap::IndexMap;

use super::browser_session_error;
use crate::experimental::cua::abort::{AbortController, AbortSignal};
use crate::experimental::cua::native_error::NativeError;

/// The abort reason code of an Agent handle's disposal (`{ kind: 'disposed' }`).
pub const DISPOSED_REASON: &str = "disposed";

/// One exact live Agent activation (never merely a durable Session id).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AgentKey {
    pub id: String,
    pub instance: u64,
}

type CloseFn = Box<dyn FnOnce() -> Result<(), NativeError> + Send>;

/// `OwnedSessionResource<T>`: the provider's handle and its quiescent cleanup.
pub struct OwnedSessionResource<T> {
    pub value: T,
    pub close: CloseFn,
}

type OpenFn<T> =
    dyn Fn(&AgentKey, &AbortSignal) -> Result<OwnedSessionResource<T>, NativeError> + Send + Sync;

/// `SessionResourceOptions<T>`.
pub struct SessionResourceOptions<T> {
    /// Provider name in lifecycle diagnostics.
    pub label: String,
    /// Reserve one existing browser for at most one live Session.
    pub exclusive: bool,
    /// Acquire one resource; fail only after rolling back partial acquisition.
    pub open: Arc<OpenFn<T>>,
}

/// A value settled once; waiters may stop early on a signal.
struct Settle<V> {
    value: Mutex<Option<V>>,
    changed: Condvar,
}

impl<V: Clone> Settle<V> {
    fn new() -> Self {
        Self {
            value: Mutex::new(None),
            changed: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<V>> {
        self.value
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn set(&self, value: V) {
        *self.lock() = Some(value);
        self.changed.notify_all();
    }

    fn get(&self) -> Option<V> {
        self.lock().clone()
    }

    fn wait(&self) -> V {
        let mut value = self.lock();
        loop {
            if let Some(value) = value.as_ref() {
                return value.clone();
            }
            value = self
                .changed
                .wait(value)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    /// `awaitOperation`: the value, or the signal's reason if it aborts first.
    fn wait_or_abort(&self, signal: &AbortSignal) -> Result<V, NativeError> {
        let mut value = self.lock();
        loop {
            if let Some(value) = value.as_ref() {
                return Ok(value.clone());
            }
            if let Some(reason) = signal.reason() {
                return Err(reason);
            }
            value = self
                .changed
                .wait_timeout(value, Duration::from_millis(5))
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
    }
}

/// The Session's FIFO operation queue (`entry.tail`).
#[derive(Default)]
struct Queue {
    turns: Mutex<(u64, u64)>,
    changed: Condvar,
}

impl Queue {
    fn lock(&self) -> MutexGuard<'_, (u64, u64)> {
        self.turns
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn enqueue(&self) -> u64 {
        let mut turns = self.lock();
        turns.0 += 1;
        turns.0
    }

    fn wait_turn(&self, ticket: u64) {
        let mut turns = self.lock();
        while turns.1 + 1 != ticket {
            turns = self
                .changed
                .wait(turns)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    fn finish(&self) {
        self.lock().1 += 1;
        self.changed.notify_all();
    }

    /// `await entry.tail`: every queued operation has settled.
    fn wait_idle(&self) {
        let mut turns = self.lock();
        while turns.1 != turns.0 {
            turns = self
                .changed
                .wait(turns)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

/// Releases a turn even if the operation panics.
struct Turn<'a>(&'a Queue);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.finish();
    }
}

struct Entry<T> {
    controller: AbortController,
    ready: Settle<Result<T, NativeError>>,
    close: Mutex<Option<CloseFn>>,
    queue: Queue,
    /// `closing`: started once, shared by every closer.
    closing_started: AtomicBool,
    closing: Settle<Result<(), NativeError>>,
}

struct State<T> {
    entries: IndexMap<AgentKey, Arc<Entry<T>>>,
    owners: HashSet<AgentKey>,
    disposed_owners: HashSet<AgentKey>,
    disposing: Option<Arc<Settle<Result<(), NativeError>>>>,
}

type LiveFn = dyn Fn(&AgentKey) -> bool + Send + Sync;
type WarnFn = dyn Fn(&str) + Send + Sync;

/// `SessionResources<T>`: lazily acquires one resource per live Session and serializes
/// its operations. Disposal closes resources before awaiting operations, so transport
/// closure can interrupt work whose upstream API has no abort support.
pub struct SessionResources<T> {
    inner: Arc<Inner<T>>,
}

struct Inner<T> {
    options: SessionResourceOptions<T>,
    is_live: Box<LiveFn>,
    warn: Box<WarnFn>,
    state: Mutex<State<T>>,
}

impl<T> Clone for SessionResources<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T: Clone + Send + Sync + 'static> SessionResources<T> {
    pub fn new(
        options: SessionResourceOptions<T>,
        is_live: impl Fn(&AgentKey) -> bool + Send + Sync + 'static,
        warn: impl Fn(&str) + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                options,
                is_live: Box::new(is_live),
                warn: Box::new(warn),
                state: Mutex::new(State {
                    entries: IndexMap::new(),
                    owners: HashSet::new(),
                    disposed_owners: HashSet::new(),
                    disposing: None,
                }),
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn label(&self) -> &str {
        &self.inner.options.label
    }

    /// `available`: whether this owner can use or acquire the configured browser.
    pub fn available(&self, agent: &AgentKey) -> bool {
        let state = self.state();
        state.disposing.is_none()
            && !state.disposed_owners.contains(agent)
            && (self.inner.is_live)(agent)
            && (state.entries.contains_key(agent)
                || !self.inner.options.exclusive
                || state.entries.is_empty())
    }

    /// `get`: the current activation's resource, acquiring it once when absent.
    /// `signal` stops this caller's wait only; the acquisition stays Session-owned.
    ///
    /// # Errors
    /// `BROWSER_OWNER_NOT_LIVE`, `BROWSER_LOCKED`, the caller's abort reason,
    /// `BROWSER_CLOSED`, or the acquisition's failure.
    pub fn get(&self, agent: &AgentKey, signal: Option<&AbortSignal>) -> Result<T, NativeError> {
        if let Some(signal) = signal {
            signal.throw_if_aborted()?;
        }
        let entry = self.entry(agent)?;
        let resource = match signal {
            None => entry.ready.wait(),
            Some(signal) => entry.ready.wait_or_abort(signal)?,
        }?;
        if let Some(signal) = signal {
            signal.throw_if_aborted()?;
        }
        entry.controller.signal().throw_if_aborted()?;
        Ok(resource)
    }

    /// `run`: run after earlier operations on this Session settle; other Sessions proceed
    /// independently. Cancellation stops this caller's acquisition wait, reaches an active
    /// operation through its signal, and keeps queued work from starting. A caller abort
    /// with code [`DISPOSED_REASON`] retires the owner and closes its browser in the background.
    ///
    /// # Errors
    /// Acquisition, cancellation, or the operation's failure.
    pub fn run<R>(
        &self,
        agent: &AgentKey,
        signal: &AbortSignal,
        operation: impl FnOnce(&T, &AbortSignal) -> Result<R, NativeError>,
    ) -> Result<R, NativeError> {
        signal.throw_if_aborted()?;
        let entry = self.entry(agent)?;
        let combined = AbortSignal::any(&[signal, &entry.controller.signal()]);
        let ticket = entry.queue.enqueue();
        let finished = Arc::new(AtomicBool::new(false));
        self.watch_disposal(agent, &entry, signal, &finished);
        let outcome = (|| {
            entry.queue.wait_turn(ticket);
            let _turn = Turn(&entry.queue);
            combined.throw_if_aborted()?;
            let resource = entry.ready.wait_or_abort(&combined)??;
            combined.throw_if_aborted()?;
            let result = operation(&resource, &combined)?;
            combined.throw_if_aborted()?;
            Ok(result)
        })();
        finished.store(true, Ordering::SeqCst);
        outcome
    }

    /// The `releaseDisposed` abort listener, removed when the call settles.
    fn watch_disposal(
        &self,
        agent: &AgentKey,
        entry: &Arc<Entry<T>>,
        signal: &AbortSignal,
        finished: &Arc<AtomicBool>,
    ) {
        let (resources, agent, entry, signal, finished) = (
            self.clone(),
            agent.clone(),
            Arc::clone(entry),
            signal.clone(),
            Arc::clone(finished),
        );
        std::thread::spawn(move || {
            while !finished.load(Ordering::SeqCst) {
                if !signal.wait(Duration::from_millis(20)) {
                    continue;
                }
                if finished.load(Ordering::SeqCst)
                    || signal
                        .reason()
                        .is_none_or(|reason| reason.code != DISPOSED_REASON)
                {
                    return;
                }
                resources.state().disposed_owners.insert(agent.clone());
                if let Err(error) = resources.close_entry(&agent, &entry) {
                    (resources.inner.warn)(&format!(
                        "{}: browser cleanup during Session cancellation failed: {}",
                        resources.label(),
                        error.message
                    ));
                }
                return;
            }
        });
    }

    /// The Agent scope's disposal (`agent.ctx.effect` cleanup): retire the owner and close
    /// its browser.
    ///
    /// # Errors
    /// The resource's close failure; the entry is then retained.
    pub fn owner_disposed(&self, agent: &AgentKey) -> Result<(), NativeError> {
        let owned = {
            let mut state = self.state();
            state.disposed_owners.insert(agent.clone());
            state.entries.get(agent).cloned()
        };
        if let Some(entry) = owned {
            self.close_entry(agent, &entry)?;
        }
        self.state().owners.remove(agent);
        Ok(())
    }

    /// `dispose`: stop new acquisitions and await every resource and owned operation.
    /// A failed close retains its entry and fails disposal, preserving exclusive ownership.
    /// Repeated calls share the first disposal's outcome.
    ///
    /// # Errors
    /// `BROWSER_CLEANUP_FAILED`, or an owner cleanup's failure.
    pub fn dispose(&self) -> Result<(), NativeError> {
        let (disposing, first, entries) = {
            let mut state = self.state();
            match &state.disposing {
                Some(disposing) => (Arc::clone(disposing), false, Vec::new()),
                None => {
                    let disposing = Arc::new(Settle::new());
                    state.disposing = Some(Arc::clone(&disposing));
                    let entries: Vec<_> = state
                        .entries
                        .iter()
                        .map(|(agent, entry)| (agent.clone(), Arc::clone(entry)))
                        .collect();
                    (disposing, true, entries)
                }
            }
        };
        if !first {
            return disposing.wait();
        }
        let closes: Vec<_> = entries
            .into_iter()
            .map(|(agent, entry)| {
                let resources = self.clone();
                std::thread::spawn(move || resources.close_entry(&agent, &entry))
            })
            .collect();
        let failures: Vec<NativeError> = closes
            .into_iter()
            .filter_map(|close| close.join().unwrap_or_else(|_| Err(panicked())).err())
            .collect();
        let outcome = if failures.is_empty() {
            let owners: Vec<_> = self.state().owners.iter().cloned().collect();
            owners
                .iter()
                .map(|owner| self.owner_disposed(owner))
                .collect::<Vec<_>>()
                .into_iter()
                .collect::<Result<(), _>>()
        } else {
            Err(browser_session_error(
                "BROWSER_CLEANUP_FAILED",
                &format!("{}: browser cleanup failed", self.label()),
            ))
        };
        disposing.set(outcome.clone());
        outcome
    }

    fn entry(&self, agent: &AgentKey) -> Result<Arc<Entry<T>>, NativeError> {
        let mut state = self.state();
        if state.disposing.is_some()
            || state.disposed_owners.contains(agent)
            || !(self.inner.is_live)(agent)
        {
            return Err(browser_session_error(
                "BROWSER_OWNER_NOT_LIVE",
                &format!("{}: Session is not a live browser owner", self.label()),
            ));
        }
        if let Some(current) = state.entries.get(agent) {
            return Ok(Arc::clone(current));
        }
        if self.inner.options.exclusive && !state.entries.is_empty() {
            return Err(browser_session_error(
                "BROWSER_LOCKED",
                &format!(
                    "{}: attached browser is already reserved by another Session",
                    self.label()
                ),
            ));
        }
        state.owners.insert(agent.clone());
        let entry = Arc::new(Entry {
            controller: AbortController::new(),
            ready: Settle::new(),
            close: Mutex::new(None),
            queue: Queue::default(),
            closing_started: AtomicBool::new(false),
            closing: Settle::new(),
        });
        state.entries.insert(agent.clone(), Arc::clone(&entry));
        drop(state);
        // Acquisition can outlive every cancelled caller; later consumers still receive its failure.
        let (resources, acquiring, owner) = (self.clone(), Arc::clone(&entry), agent.clone());
        std::thread::spawn(move || {
            let signal = acquiring.controller.signal();
            let opened = signal
                .throw_if_aborted()
                .and_then(|()| (resources.inner.options.open)(&owner, &signal));
            match opened {
                Ok(resource) => {
                    *acquiring
                        .close
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(resource.close);
                    acquiring.ready.set(Ok(resource.value));
                }
                Err(error) => {
                    // open() owns rollback; a failed acquisition has no remaining resource.
                    let mut state = resources.state();
                    if state
                        .entries
                        .get(&owner)
                        .is_some_and(|current| Arc::ptr_eq(current, &acquiring))
                    {
                        state.entries.shift_remove(&owner);
                    }
                    drop(state);
                    acquiring.ready.set(Err(error));
                }
            }
        });
        Ok(entry)
    }

    /// `closeEntry`: abort admission, await acquisition, close, then await queued work;
    /// the entry is removed only after a successful close. Memoized per entry.
    fn close_entry(&self, agent: &AgentKey, entry: &Arc<Entry<T>>) -> Result<(), NativeError> {
        if entry.closing_started.swap(true, Ordering::SeqCst) {
            return entry.closing.wait();
        }
        entry.controller.abort(browser_session_error(
            "BROWSER_CLOSED",
            &format!("{}: Session browser is closing", self.label()),
        ));
        let closed = match entry.ready.wait() {
            Ok(_) => {
                let close = entry
                    .close
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take();
                close.map_or(Ok(()), |close| close())
            }
            Err(_) => Ok(()),
        };
        entry.queue.wait_idle();
        if closed.is_ok() {
            let mut state = self.state();
            if state
                .entries
                .get(agent)
                .is_some_and(|current| Arc::ptr_eq(current, entry))
            {
                state.entries.shift_remove(agent);
            }
        }
        entry.closing.set(closed.clone());
        closed
    }

    /// Whether acquisition has settled for the Agent's current entry (tests and diagnostics).
    pub fn acquired(&self, agent: &AgentKey) -> bool {
        self.state()
            .entries
            .get(agent)
            .is_some_and(|entry| entry.ready.get().is_some())
    }
}

fn panicked() -> NativeError {
    NativeError {
        code: "Error".into(),
        message: "browser cleanup panicked".into(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;

    use super::*;

    fn plain(message: &str) -> NativeError {
        NativeError {
            code: "Error".into(),
            message: message.into(),
        }
    }

    fn agent(id: &str) -> AgentKey {
        AgentKey {
            id: id.into(),
            instance: 1,
        }
    }

    /// A registry of live Agents (`ctx.agents`).
    #[derive(Clone, Default)]
    struct Agents(Arc<Mutex<HashSet<AgentKey>>>);

    impl Agents {
        fn live(&self, agent: &AgentKey) {
            self.0.lock().unwrap().insert(agent.clone());
        }
        fn unregister(&self, agent: &AgentKey) {
            self.0.lock().unwrap().remove(agent);
        }
    }

    fn resources<T: Clone + Send + Sync + 'static>(
        agents: &Agents,
        exclusive: bool,
        open: impl Fn(&AgentKey, &AbortSignal) -> Result<OwnedSessionResource<T>, NativeError>
            + Send
            + Sync
            + 'static,
    ) -> SessionResources<T> {
        let registry = agents.clone();
        SessionResources::new(
            SessionResourceOptions {
                label: "test".into(),
                exclusive,
                open: Arc::new(open),
            },
            move |agent| registry.0.lock().unwrap().contains(agent),
            |_| {},
        )
    }

    /// The owner fixture's `dispose`: the Agent scope closes its browser, then unregisters.
    fn dispose_owner<T: Clone + Send + Sync + 'static>(
        agents: &Agents,
        resources: &SessionResources<T>,
        owner: &AgentKey,
    ) -> Result<(), NativeError> {
        let outcome = resources.owner_disposed(owner);
        agents.unregister(owner);
        outcome
    }

    fn gate() -> (mpsc::Sender<()>, Arc<Mutex<mpsc::Receiver<()>>>) {
        let (sender, receiver) = mpsc::channel();
        (sender, Arc::new(Mutex::new(receiver)))
    }

    #[test]
    fn acquires_once_and_gives_another_session_a_different_resource() {
        let agents = Agents::default();
        let (a, b) = (agent("a"), agent("b"));
        agents.live(&a);
        agents.live(&b);
        let (opens, closes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (counting, closing) = (Arc::clone(&opens), Arc::clone(&closes));
        let res = resources(&agents, false, move |owner, _| {
            let n = counting.fetch_add(1, Ordering::SeqCst);
            let closing = Arc::clone(&closing);
            Ok(OwnedSessionResource {
                value: format!("{}-{n}", owner.id),
                close: Box::new(move || {
                    closing.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }),
            })
        });
        let handles: Vec<_> = [&a, &a, &b]
            .into_iter()
            .map(|owner| {
                let (res, owner) = (res.clone(), owner.clone());
                std::thread::spawn(move || res.get(&owner, None).unwrap())
            })
            .collect();
        let values: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(values[0], values[1]);
        assert_ne!(values[2], values[0]);
        assert_eq!(opens.load(Ordering::SeqCst), 2);
        dispose_owner(&agents, &res, &a).unwrap();
        assert_eq!(closes.load(Ordering::SeqCst), 1);
        let error = res.get(&a, None).unwrap_err();
        assert_eq!(error.code, "BROWSER_OWNER_NOT_LIVE");
        assert_eq!(error.message, "test: Session is not a live browser owner");
        let resumed = AgentKey {
            id: "a".into(),
            instance: 2,
        };
        agents.live(&resumed);
        assert_ne!(res.get(&resumed, None).unwrap(), values[0]);
        res.dispose().unwrap();
        assert_eq!(closes.load(Ordering::SeqCst), 3);
        assert!(!res.available(&b));
        assert_eq!(
            res.get(&b, None).unwrap_err().code,
            "BROWSER_OWNER_NOT_LIVE"
        );
    }

    #[test]
    fn reserves_an_attached_browser_while_acquisition_or_cleanup_is_pending() {
        let agents = Agents::default();
        let (a, b) = (agent("a"), agent("b"));
        agents.live(&a);
        agents.live(&b);
        let (open_tx, open_rx) = gate();
        let (release_tx, release_rx) = gate();
        let (closing_tx, closing_rx) = mpsc::channel();
        let closing_tx = Mutex::new(closing_tx);
        let res = resources(&agents, true, move |_, _| {
            open_rx.lock().unwrap().recv().unwrap();
            let (release, closing) = (Arc::clone(&release_rx), closing_tx.lock().unwrap().clone());
            Ok(OwnedSessionResource {
                value: (),
                close: Box::new(move || {
                    closing.send(()).unwrap();
                    release.lock().unwrap().recv().unwrap();
                    Ok(())
                }),
            })
        });
        assert!(res.available(&a) && res.available(&b));
        let first = {
            let (res, a) = (res.clone(), a.clone());
            std::thread::spawn(move || res.get(&a, None))
        };
        while res.available(&b) {
            std::thread::yield_now();
        }
        assert!(res.available(&a));
        let locked = res.get(&b, None).unwrap_err();
        assert_eq!(
            (locked.code.as_str(), locked.message.as_str()),
            (
                "BROWSER_LOCKED",
                "test: attached browser is already reserved by another Session"
            )
        );
        open_tx.send(()).unwrap();
        first.join().unwrap().unwrap();
        let disposing = {
            let (agents, res, a) = (agents.clone(), res.clone(), a.clone());
            std::thread::spawn(move || dispose_owner(&agents, &res, &a))
        };
        closing_rx.recv().unwrap();
        assert!(!res.available(&a) && !res.available(&b));
        assert_eq!(res.get(&b, None).unwrap_err().code, "BROWSER_LOCKED");
        release_tx.send(()).unwrap();
        disposing.join().unwrap().unwrap();
        assert!(res.available(&b));
        open_tx.send(()).unwrap();
        res.get(&b, None).unwrap();
        release_tx.send(()).unwrap();
        res.dispose().unwrap();
    }

    #[test]
    fn releases_and_retries_a_failed_acquisition() {
        let agents = Agents::default();
        let (a, b) = (agent("a"), agent("b"));
        agents.live(&a);
        agents.live(&b);
        let (attempts, closes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (counting, closing) = (Arc::clone(&attempts), Arc::clone(&closes));
        let res = resources(&agents, true, move |_, _| {
            if counting.fetch_add(1, Ordering::SeqCst) == 0 {
                return Err(plain("browser unavailable"));
            }
            let closing = Arc::clone(&closing);
            Ok(OwnedSessionResource {
                value: 1,
                close: Box::new(move || {
                    closing.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }),
            })
        });
        let error = res
            .get(&a, Some(&AbortController::new().signal()))
            .unwrap_err();
        assert_eq!(error.message, "browser unavailable");
        assert_eq!(res.get(&b, None).unwrap(), 1, "another Session acquires");
        dispose_owner(&agents, &res, &b).unwrap();
        assert_eq!(res.get(&a, None).unwrap(), 1, "the same owner retries");
        dispose_owner(&agents, &res, &a).unwrap();
        res.dispose().unwrap();
        assert_eq!(closes.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn quiesces_disposal_when_an_in_flight_acquisition_fails() {
        let agents = Agents::default();
        let a = agent("a");
        agents.live(&a);
        let (entered_tx, entered_rx) = mpsc::channel();
        let entered_tx = Mutex::new(entered_tx);
        let (fail_tx, fail_rx) = gate();
        let res = resources::<()>(&agents, false, move |_, _| {
            entered_tx.lock().unwrap().send(()).unwrap();
            fail_rx.lock().unwrap().recv().unwrap();
            Err(plain("launch failed"))
        });
        let acquiring = {
            let (res, a) = (res.clone(), a.clone());
            std::thread::spawn(move || res.get(&a, None))
        };
        entered_rx.recv().unwrap();
        let disposing = {
            let res = res.clone();
            std::thread::spawn(move || res.dispose())
        };
        fail_tx.send(()).unwrap();
        assert_eq!(
            acquiring.join().unwrap().unwrap_err().message,
            "launch failed"
        );
        disposing.join().unwrap().unwrap();
    }

    #[test]
    fn serializes_one_session_and_skips_cancelled_queued_work() {
        let agents = Agents::default();
        let (a, b) = (agent("a"), agent("b"));
        agents.live(&a);
        agents.live(&b);
        let res = resources(&agents, false, |_, _| {
            Ok(OwnedSessionResource {
                value: (),
                close: Box::new(|| Ok(())),
            })
        });
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let first = {
            let (res, a) = (res.clone(), a.clone());
            std::thread::spawn(move || {
                res.run(&a, &AbortSignal::never(), |_, _| {
                    entered_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                    Ok(1)
                })
            })
        };
        entered_rx.recv().unwrap();
        let abort = AbortController::new();
        let queued = Arc::new(AtomicBool::new(false));
        let second = {
            let (res, a, signal, queued) =
                (res.clone(), a.clone(), abort.signal(), Arc::clone(&queued));
            std::thread::spawn(move || {
                res.run(&a, &signal, |_, _| {
                    queued.store(true, Ordering::SeqCst);
                    Ok(2)
                })
            })
        };
        std::thread::sleep(Duration::from_millis(20));
        abort.abort(plain("cancel queued"));
        assert_eq!(res.run(&b, &AbortSignal::never(), |_, _| Ok(3)).unwrap(), 3);
        release_tx.send(()).unwrap();
        assert_eq!(first.join().unwrap().unwrap(), 1);
        assert_eq!(second.join().unwrap().unwrap_err().message, "cancel queued");
        assert!(!queued.load(Ordering::SeqCst));
        assert_eq!(res.run(&a, &AbortSignal::never(), |_, _| Ok(4)).unwrap(), 4);
        res.dispose().unwrap();
    }

    #[test]
    fn cancels_one_caller_while_another_waiter_retains_the_acquisition() {
        for use_run in [false, true] {
            let agents = Agents::default();
            let (a, b) = (agent("a"), agent("b"));
            agents.live(&a);
            agents.live(&b);
            let (entered_tx, entered_rx) = mpsc::channel();
            let entered_tx = Mutex::new(entered_tx);
            let (release_tx, release_rx) = gate();
            let acquisition: Arc<Mutex<Option<AbortSignal>>> = Arc::default();
            let (opens, closes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
            let (seen, counting, closing) = (
                Arc::clone(&acquisition),
                Arc::clone(&opens),
                Arc::clone(&closes),
            );
            let res = resources(&agents, true, move |_, signal| {
                counting.fetch_add(1, Ordering::SeqCst);
                *seen.lock().unwrap() = Some(signal.clone());
                entered_tx.lock().unwrap().send(()).unwrap();
                release_rx.lock().unwrap().recv().unwrap();
                let closing = Arc::clone(&closing);
                Ok(OwnedSessionResource {
                    value: 1,
                    close: Box::new(move || {
                        closing.fetch_add(1, Ordering::SeqCst);
                        Ok(())
                    }),
                })
            });
            let controller = AbortController::new();
            let executed = Arc::new(AtomicBool::new(false));
            let cancelled = {
                let (res, a, signal, executed) = (
                    res.clone(),
                    a.clone(),
                    controller.signal(),
                    Arc::clone(&executed),
                );
                std::thread::spawn(move || {
                    if use_run {
                        res.run(&a, &signal, |value, _| {
                            executed.store(true, Ordering::SeqCst);
                            Ok(*value)
                        })
                    } else {
                        res.get(&a, Some(&signal))
                    }
                })
            };
            entered_rx.recv().unwrap();
            let retained = {
                let (res, a) = (res.clone(), a.clone());
                std::thread::spawn(move || res.get(&a, Some(&AbortController::new().signal())))
            };
            controller.abort(plain("cancel turn"));
            assert_eq!(
                cancelled.join().unwrap().unwrap_err().message,
                "cancel turn"
            );
            assert!(!acquisition.lock().unwrap().as_ref().unwrap().aborted());
            assert!(!res.available(&b));
            assert!(!executed.load(Ordering::SeqCst));
            release_tx.send(()).unwrap();
            assert_eq!(retained.join().unwrap().unwrap(), 1);
            assert_eq!(res.get(&a, None).unwrap(), 1);
            assert_eq!(opens.load(Ordering::SeqCst), 1);
            res.dispose().unwrap();
            assert_eq!(closes.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn retains_a_late_initialization_failure_after_its_caller_cancelled() {
        let agents = Agents::default();
        let (a, b) = (agent("a"), agent("b"));
        agents.live(&a);
        agents.live(&b);
        let (fail_tx, fail_rx) = gate();
        let attempts = Arc::new(AtomicUsize::new(0));
        let counting = Arc::clone(&attempts);
        let res = resources(&agents, true, move |_, _| {
            if counting.fetch_add(1, Ordering::SeqCst) == 0 {
                fail_rx.lock().unwrap().recv().unwrap();
                return Err(plain("late browser startup failed"));
            }
            Ok(OwnedSessionResource {
                value: 1,
                close: Box::new(|| Ok(())),
            })
        });
        let controller = AbortController::new();
        controller.abort(plain("cancel before waiting"));
        // An aborted caller is refused before acquiring; start one that cancels while waiting.
        let waiting = AbortController::new();
        let running = {
            let (res, a, signal) = (res.clone(), a.clone(), waiting.signal());
            std::thread::spawn(move || res.run(&a, &signal, |value, _| Ok(*value)))
        };
        while res.available(&b) {
            std::thread::yield_now();
        }
        waiting.abort(plain("cancel before waiting"));
        assert_eq!(
            running.join().unwrap().unwrap_err().message,
            "cancel before waiting"
        );
        assert_eq!(
            res.run(&a, &controller.signal(), |value, _| Ok(*value))
                .unwrap_err()
                .message,
            "cancel before waiting"
        );
        fail_tx.send(()).unwrap();
        while !res.available(&b) {
            std::thread::yield_now();
        }
        assert_eq!(res.get(&b, None).unwrap(), 1);
        res.dispose().unwrap();
    }

    #[test]
    fn closes_a_late_acquisition_and_waits_for_its_shutdown_during_racing_disposals() {
        let agents = Agents::default();
        let a = agent("a");
        agents.live(&a);
        let (entered_tx, entered_rx) = mpsc::channel();
        let entered_tx = Mutex::new(entered_tx);
        let (release_tx, release_rx) = gate();
        let (close_entered_tx, close_entered_rx) = mpsc::channel();
        let close_entered_tx = Mutex::new(close_entered_tx);
        let (close_release_tx, close_release_rx) = gate();
        let closes = Arc::new(AtomicUsize::new(0));
        let closing = Arc::clone(&closes);
        let res = resources(&agents, false, move |_, _| {
            entered_tx.lock().unwrap().send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
            let (entered, released, closing) = (
                close_entered_tx.lock().unwrap().clone(),
                Arc::clone(&close_release_rx),
                Arc::clone(&closing),
            );
            Ok(OwnedSessionResource {
                value: (),
                close: Box::new(move || {
                    closing.fetch_add(1, Ordering::SeqCst);
                    entered.send(()).unwrap();
                    released.lock().unwrap().recv().unwrap();
                    Ok(())
                }),
            })
        });
        let acquiring = {
            let (res, a) = (res.clone(), a.clone());
            std::thread::spawn(move || res.get(&a, None))
        };
        entered_rx.recv().unwrap();
        let owner_disposal = {
            let (agents, res, a) = (agents.clone(), res.clone(), a.clone());
            std::thread::spawn(move || dispose_owner(&agents, &res, &a))
        };
        let provider_disposals: Vec<_> = (0..2)
            .map(|_| {
                let res = res.clone();
                std::thread::spawn(move || res.dispose())
            })
            .collect();
        release_tx.send(()).unwrap();
        close_entered_rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        assert!(provider_disposals.iter().all(|d| !d.is_finished()));
        close_release_tx.send(()).unwrap();
        owner_disposal.join().unwrap().unwrap();
        for disposal in provider_disposals {
            disposal.join().unwrap().unwrap();
        }
        let error = acquiring.join().unwrap().unwrap_err();
        assert_eq!(
            (error.code.as_str(), error.message.as_str()),
            ("BROWSER_CLOSED", "test: Session browser is closing")
        );
        assert_eq!(closes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn interrupts_resources_before_awaiting_an_operation_that_needs_close() {
        let agents = Agents::default();
        let a = agent("a");
        agents.live(&a);
        let (stopped_tx, stopped_rx) = mpsc::channel();
        let stopped_tx = Mutex::new(stopped_tx);
        let res = resources(&agents, false, move |_, _| {
            let stopped = stopped_tx.lock().unwrap().clone();
            Ok(OwnedSessionResource {
                value: (),
                close: Box::new(move || {
                    stopped.send(()).unwrap();
                    Ok(())
                }),
            })
        });
        let (running_tx, running_rx) = mpsc::channel();
        let call = {
            let (res, a) = (res.clone(), a.clone());
            std::thread::spawn(move || {
                res.run(&a, &AbortSignal::never(), move |_, signal| {
                    running_tx.send(()).unwrap();
                    stopped_rx.recv().unwrap();
                    signal.throw_if_aborted()
                })
            })
        };
        running_rx.recv().unwrap();
        res.dispose().unwrap();
        assert_eq!(call.join().unwrap().unwrap_err().code, "BROWSER_CLOSED");
    }

    #[test]
    fn retains_exclusive_ownership_when_shutdown_fails() {
        let agents = Agents::default();
        let (a, b) = (agent("a"), agent("b"));
        agents.live(&a);
        agents.live(&b);
        let res = resources(&agents, true, |_, _| {
            Ok(OwnedSessionResource {
                value: (),
                close: Box::new(|| Err(plain("close failed"))),
            })
        });
        res.get(&a, None).unwrap();
        assert_eq!(
            dispose_owner(&agents, &res, &a).unwrap_err().message,
            "close failed"
        );
        assert_eq!(res.get(&b, None).unwrap_err().code, "BROWSER_LOCKED");
        let error = res.dispose().unwrap_err();
        assert_eq!(
            (error.code.as_str(), error.message.as_str()),
            ("BROWSER_CLEANUP_FAILED", "test: browser cleanup failed")
        );
        assert_eq!(res.dispose().unwrap_err().code, "BROWSER_CLEANUP_FAILED");
        assert_eq!(
            res.get(&b, None).unwrap_err().code,
            "BROWSER_OWNER_NOT_LIVE"
        );
    }

    #[test]
    fn reports_early_disposal_cleanup_failure_while_retaining_the_resource() {
        let agents = Agents::default();
        let a = agent("early-close-failure");
        agents.live(&a);
        let warnings = Arc::new(Mutex::new(Vec::<String>::new()));
        let seen = Arc::clone(&warnings);
        let (stopped_tx, stopped_rx) = mpsc::channel();
        let stopped_tx = Mutex::new(stopped_tx);
        let registry = agents.clone();
        let res = SessionResources::new(
            SessionResourceOptions {
                label: "early-close".into(),
                exclusive: true,
                open: Arc::new(move |_: &AgentKey, _: &AbortSignal| {
                    let stopped = stopped_tx.lock().unwrap().clone();
                    Ok(OwnedSessionResource {
                        value: (),
                        close: Box::new(move || {
                            stopped.send(()).unwrap();
                            Err(plain("Close failed"))
                        }),
                    })
                }),
            },
            move |agent| registry.0.lock().unwrap().contains(agent),
            move |message| seen.lock().unwrap().push(message.to_owned()),
        );
        let controller = AbortController::new();
        let (entered_tx, entered_rx) = mpsc::channel();
        let running = {
            let (res, a, signal) = (res.clone(), a.clone(), controller.signal());
            std::thread::spawn(move || {
                res.run(&a, &signal, move |_, _| {
                    entered_tx.send(()).unwrap();
                    stopped_rx.recv().unwrap();
                    Ok(())
                })
            })
        };
        entered_rx.recv().unwrap();
        controller.abort(NativeError {
            code: DISPOSED_REASON.into(),
            message: "disposed".into(),
        });
        assert_eq!(running.join().unwrap().unwrap_err().code, DISPOSED_REASON);
        assert!(dispose_owner(&agents, &res, &a).is_err());
        let warned = || {
            warnings
                .lock()
                .unwrap()
                .iter()
                .any(|w| w.contains("cleanup during Session cancellation failed"))
        };
        let until = std::time::Instant::now() + Duration::from_secs(5);
        while !warned() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(warned());
        assert_eq!(res.dispose().unwrap_err().code, "BROWSER_CLEANUP_FAILED");
    }
}
