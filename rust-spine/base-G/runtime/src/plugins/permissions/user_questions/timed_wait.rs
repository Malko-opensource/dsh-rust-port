//! Foreground question lifetime and Client claims
//! (packages/interaction/user-questions/src/timed-wait.ts). Durable question
//! state stays in the projection.
//!
//! The original's `attach` is an async generator; here it is a [`WaitClaim`]
//! stream. Like the generator, it takes its claim on the first `recv` (an
//! unpolled stream holds nothing), yields one remaining-duration frame, then
//! ends when the claim ends. As the generator's abort listener does, the
//! stream's cancellation releases the claim the moment it fires, whether or
//! not the consumer polls again. Dropping it is the consumer returning,
//! which releases the claim.
use super::QuestionError;
use crate::plugin_host::registries::Signal;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;

struct State {
    claims: HashSet<u64>,
    next_claim: u64,
    timer: Option<JoinHandle<()>>,
    parent: Option<JoinHandle<()>>,
    reason: Option<QuestionError>,
}

/// One live foreground wait, counted by the Host only while no answer UI
/// holds it (`TimedQuestionWait`).
pub struct TimedQuestionWait {
    pub deadline: Instant,
    timeout: QuestionError,
    aborted: watch::Sender<bool>,
    state: Mutex<State>,
}

impl TimedQuestionWait {
    /// A wait expiring at `deadline` while unclaimed, cancelled with `parent`.
    pub fn new(deadline: Instant, parent: Option<Signal>, timeout: QuestionError) -> Arc<Self> {
        let (aborted, _) = watch::channel(false);
        let wait = Arc::new(Self {
            deadline,
            timeout,
            aborted,
            state: Mutex::new(State {
                claims: HashSet::new(),
                next_claim: 0,
                timer: None,
                parent: None,
                reason: None,
            }),
        });
        match parent {
            Some(parent) if *parent.borrow() => wait.close(QuestionError::aborted(None)),
            Some(mut parent) => {
                let owner = Arc::downgrade(&wait);
                let watcher = tokio::spawn(async move {
                    if parent.wait_for(|aborted| *aborted).await.is_ok() {
                        if let Some(wait) = owner.upgrade() {
                            wait.close(QuestionError::aborted(None));
                        }
                    }
                });
                wait.state.lock().unwrap().parent = Some(watcher);
                wait.schedule();
            }
            None => wait.schedule(),
        }
        wait
    }

    /// Cancellation shared with the foreground waterfall, not with the turn.
    pub fn signal(&self) -> Signal {
        self.aborted.subscribe()
    }

    pub fn is_aborted(&self) -> bool {
        *self.aborted.borrow()
    }

    /// Why the wait ended, once it did.
    pub fn reason(&self) -> Option<QuestionError> {
        self.state.lock().unwrap().reason.clone()
    }

    /// Settles when the wait is cancelled, expires, or is closed.
    pub async fn done(&self) {
        let mut signal = self.aborted.subscribe();
        let _ = signal.wait_for(|aborted| *aborted).await;
    }

    /// Whether a host timer is armed (the original's live `setTimeout`).
    pub fn timer_armed(&self) -> bool {
        self.state.lock().unwrap().timer.as_ref().is_some_and(|timer| !timer.is_finished())
    }

    fn schedule(self: &Arc<Self>) {
        let mut state = self.state.lock().unwrap();
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        if self.is_aborted() || !state.claims.is_empty() {
            return;
        }
        let owner: Weak<Self> = Arc::downgrade(self);
        let deadline = self.deadline;
        state.timer = Some(tokio::spawn(async move {
            tokio::time::sleep_until(deadline).await;
            if let Some(wait) = owner.upgrade() {
                // A claim taken after this timer fired but before it was
                // aborted holds the wait: recheck under the lock.
                let timeout = wait.timeout.clone();
                wait.settle(timeout, true);
            }
        }));
    }

    fn release(self: &Arc<Self>, claim: u64) {
        let removed = self.state.lock().unwrap().claims.remove(&claim);
        if removed {
            self.schedule();
        }
    }

    /// Hold the wait for one answer UI until its stream closes or the
    /// question settles (`attach`). The claim is taken on the first `recv`.
    pub fn attach(self: &Arc<Self>, signal: Signal) -> WaitClaim {
        WaitClaim { source: Source::Wait(self.clone()), signal, phase: Phase::Fresh, watcher: None }
    }

    /// Release `claim` as soon as `signal` fires (the generator's abort
    /// listener, registered before its first yield).
    fn watch_release(self: &Arc<Self>, claim: u64, signal: &Signal) -> JoinHandle<()> {
        let owner = Arc::downgrade(self);
        let mut signal = signal.clone();
        tokio::spawn(async move {
            if signal.wait_for(|aborted| *aborted).await.is_ok() {
                if let Some(wait) = owner.upgrade() {
                    wait.release(claim);
                }
            }
        })
    }

    /// Take a claim unless the wait or `signal` ended; an unclaimed wait
    /// past its deadline expires instead.
    fn claim(self: &Arc<Self>, signal: &Signal) -> Option<u64> {
        if *signal.borrow() {
            return None;
        }
        let claim = {
            let mut state = self.state.lock().unwrap();
            if state.reason.is_some() {
                return None;
            }
            if state.claims.is_empty() && Instant::now() >= self.deadline {
                drop(state);
                self.close(self.timeout.clone());
                return None;
            }
            let claim = state.next_claim;
            state.next_claim += 1;
            state.claims.insert(claim);
            claim
        };
        self.schedule();
        Some(claim)
    }

    /// Release timers, parent cancellation, and all Client claims (`close`).
    pub fn close(&self, reason: QuestionError) {
        self.settle(reason, false);
    }

    /// The one first-settlement transition: the reason and the aborted flag
    /// are published together under the state lock, and only once. An
    /// expiry (`unclaimed_only`) yields to any claim held at that moment.
    fn settle(&self, reason: QuestionError, unclaimed_only: bool) {
        let mut state = self.state.lock().unwrap();
        if state.reason.is_some() || (unclaimed_only && !state.claims.is_empty()) {
            return;
        }
        state.reason = Some(reason);
        self.aborted.send_replace(true);
        let tasks = [state.timer.take(), state.parent.take()];
        drop(state);
        for task in tasks.into_iter().flatten() {
            task.abort();
        }
    }
}

enum Phase {
    Fresh,
    Held(u64),
    Done,
}

/// The first-iteration step of `attachWait`: validate the caller, then
/// find its wait (none ends the stream).
type Find = Box<dyn FnOnce() -> Result<Option<Arc<TimedQuestionWait>>, QuestionError> + Send>;

/// Which wait a claim stream holds: a known one, one looked up on the first
/// `recv` (`attachWait`), or none.
enum Source {
    None,
    Wait(Arc<TimedQuestionWait>),
    Lookup(Find),
}

/// One answer UI's claim on a wait (the original's `attach` iterator).
pub struct WaitClaim {
    source: Source,
    signal: Signal,
    phase: Phase,
    /// Releases the claim when the stream's signal fires.
    watcher: Option<JoinHandle<()>>,
}

impl WaitClaim {
    /// A stream with no wait behind it: it ends at once.
    pub fn ended() -> Self {
        Self { source: Source::None, signal: crate::plugin_host::registries::never(), phase: Phase::Done, watcher: None }
    }

    /// A stream whose caller check and wait lookup run on the first `recv`,
    /// as the original generator's body runs on its first iteration.
    pub fn lookup(
        find: impl FnOnce() -> Result<Option<Arc<TimedQuestionWait>>, QuestionError> + Send + 'static,
        signal: Signal,
    ) -> Self {
        Self { source: Source::Lookup(Box::new(find)), signal, phase: Phase::Fresh, watcher: None }
    }

    fn wait(&mut self) -> Result<Option<Arc<TimedQuestionWait>>, QuestionError> {
        if let Source::Lookup(_) = self.source {
            let Source::Lookup(find) = std::mem::replace(&mut self.source, Source::None) else { unreachable!() };
            if let Some(wait) = find()? {
                self.source = Source::Wait(wait);
            }
        }
        Ok(match &self.source {
            Source::Wait(wait) => Some(wait.clone()),
            _ => None,
        })
    }

    fn finish(&mut self, wait: &Arc<TimedQuestionWait>, claim: u64) {
        self.phase = Phase::Done;
        if let Some(watcher) = self.watcher.take() {
            watcher.abort();
        }
        wait.release(claim);
    }

    /// The first call takes the claim and yields the remaining milliseconds;
    /// the next resolves `None` when the claim ends (stream cancelled, or the
    /// wait settled), releasing it. A looked-up stream's first call fails
    /// when its caller is no longer the exact live agent (`CALLER_NOT_LIVE`),
    /// then ends.
    pub async fn recv(&mut self) -> Result<Option<u64>, QuestionError> {
        if let Phase::Done = self.phase {
            return Ok(None);
        }
        let wait = match self.wait() {
            Ok(Some(wait)) => wait,
            Ok(None) => {
                self.phase = Phase::Done;
                return Ok(None);
            }
            Err(error) => {
                self.phase = Phase::Done;
                return Err(error);
            }
        };
        Ok(match self.phase {
            Phase::Done => None,
            Phase::Fresh => match wait.claim(&self.signal) {
                Some(claim) => {
                    self.phase = Phase::Held(claim);
                    self.watcher = Some(wait.watch_release(claim, &self.signal));
                    Some(wait.deadline.saturating_duration_since(Instant::now()).as_millis() as u64)
                }
                None => {
                    self.phase = Phase::Done;
                    None
                }
            },
            Phase::Held(claim) => {
                let mut ended = wait.aborted.subscribe();
                let mut signal = self.signal.clone();
                tokio::select! {
                    _ = signal.wait_for(|aborted| *aborted) => {}
                    _ = ended.wait_for(|aborted| *aborted) => {}
                }
                self.finish(&wait, claim);
                None
            }
        })
    }
}

impl Drop for WaitClaim {
    fn drop(&mut self) {
        if let Some(watcher) = self.watcher.take() {
            watcher.abort();
        }
        if let (Phase::Held(claim), Source::Wait(wait)) = (&self.phase, &self.source) {
            wait.release(*claim);
        }
    }
}

impl Drop for TimedQuestionWait {
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap();
        for task in [state.timer.take(), state.parent.take()].into_iter().flatten() {
            task.abort();
        }
    }
}
