//! `retention.ts`: window holds and conservative idle reclamation for one terminal owner. Exactly one owner orders
//! holds, observation, and retryable process cleanup.
use super::types::RemoteFailure;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Duration, Instant};

/// Validated Host timing policy for unattended terminal cleanup, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetentionPolicy {
    pub unattended_timeout_ms: f64,
    pub activity_poll_interval_ms: f64,
    pub cleanup_retry_ms: f64,
}

/// Shell activity (`SubprocessTerminalActivity`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityState {
    Idle,
    Busy,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Activity {
    pub state: ActivityState,
    pub revision: f64,
}

pub type Inspect = Arc<dyn Fn() -> BoxFuture<'static, Result<Activity, String>> + Send + Sync>;
pub type Terminate = Arc<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>;
pub type Failed = Arc<dyn Fn(String) + Send + Sync>;

/// A settling result many callers can await (the original's shared promise).
type Settled = watch::Receiver<Option<Result<(), String>>>;

async fn settled(mut receiver: Settled) -> Result<(), String> {
    match receiver.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err("terminal retention dropped".into()),
    }
}

struct Idle {
    since: Instant,
    revision: f64,
    observed_at: Instant,
}

struct State {
    holders: HashSet<u64>,
    next_holder: u64,
    epoch: u64,
    timer: Option<JoinHandle<()>>,
    observation: Option<Settled>,
    idle: Option<Idle>,
    closing: bool,
    disposed: bool,
    cleanup: Option<Settled>,
}

struct Inner {
    policy: RetentionPolicy,
    inspect: Inspect,
    terminate: Terminate,
    failed: Failed,
    lifetime: watch::Sender<bool>,
    state: Mutex<State>,
    me: Weak<Inner>,
}

/// `TerminalRetention`.
#[derive(Clone)]
pub struct TerminalRetention(Arc<Inner>);

fn millis(ms: f64) -> Duration {
    if ms.is_nan() || ms <= 0.0 {
        Duration::ZERO
    } else {
        Duration::from_secs_f64(ms / 1000.0)
    }
}

impl TerminalRetention {
    /// `new TerminalRetention(policy, inspect, terminate, failed)`: schedules the first observation at once.
    pub fn new(
        policy: RetentionPolicy,
        inspect: Inspect,
        terminate: Terminate,
        failed: Failed,
    ) -> Self {
        let inner = Arc::new_cyclic(|me| Inner {
            policy,
            inspect,
            terminate,
            failed,
            lifetime: watch::channel(false).0,
            state: Mutex::new(State {
                holders: HashSet::new(),
                next_holder: 0,
                epoch: 0,
                timer: None,
                observation: None,
                idle: None,
                closing: false,
                disposed: false,
                cleanup: None,
            }),
            me: me.clone(),
        });
        inner.schedule(0.0);
        Self(inner)
    }

    /// Hold the terminal for one physical Remote stream, independently of screen subscriptions.
    pub fn retain(&self, signal: Signal) -> Hold {
        Hold {
            inner: self.0.clone(),
            signal,
            holder: None,
            step: 0,
        }
    }

    /// Invalidate outstanding idle observations before accepting input.
    pub fn invalidate(&self) {
        self.0.invalidate();
    }

    /// Start or join cleanup; a failure keeps the identity closed and schedules one retry.
    pub fn close(&self) -> BoxFuture<'static, Result<(), String>> {
        let cleanup = self.0.close();
        Box::pin(settled(cleanup))
    }

    /// Stop timers and streams and await both observation and final cleanup.
    pub async fn dispose(&self) -> Result<(), String> {
        let observation = {
            let mut state = self.0.state.lock().unwrap();
            state.disposed = true;
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
            state.observation.clone()
        };
        let closed = settled(self.0.close()).await;
        if let Some(observation) = observation {
            let _ = settled(observation).await;
        }
        closed
    }

    /// Whether a timer is armed (`vi.getTimerCount()` in the original's tests).
    pub fn timer_armed(&self) -> bool {
        self.0.state.lock().unwrap().timer.is_some()
    }
}

impl Inner {
    fn invalidate(&self) {
        let mut state = self.state.lock().unwrap();
        state.epoch += 1;
        state.idle = None;
    }

    fn close(&self) -> Settled {
        let mut state = self.state.lock().unwrap();
        if let Some(cleanup) = &state.cleanup {
            return cleanup.clone();
        }
        state.closing = true;
        state.epoch += 1;
        state.idle = None;
        self.lifetime.send_replace(true);
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        let (done, cleanup) = watch::channel(None);
        state.cleanup = Some(cleanup.clone());
        drop(state);
        let terminate = (self.terminate)();
        let me = self.me.clone();
        tokio::spawn(async move {
            let result = terminate.await;
            if result.is_err() {
                if let Some(inner) = me.upgrade() {
                    inner.state.lock().unwrap().cleanup = None;
                    inner.schedule(inner.policy.cleanup_retry_ms);
                }
            }
            done.send_replace(Some(result));
        });
        cleanup
    }

    fn schedule(&self, delay: f64) {
        let mut state = self.state.lock().unwrap();
        if state.disposed || state.timer.is_some() {
            return;
        }
        if !state.closing && (!state.holders.is_empty() || self.policy.unattended_timeout_ms == 0.0)
        {
            return;
        }
        let me = self.me.clone();
        let due = Instant::now() + millis(delay);
        state.timer = Some(tokio::spawn(async move {
            tokio::time::sleep_until(due).await;
            let Some(inner) = me.upgrade() else { return };
            let closing = {
                let mut state = inner.state.lock().unwrap();
                state.timer = None;
                state.closing
            };
            if closing {
                let failed = inner.failed.clone();
                let cleanup = inner.close();
                if let Err(error) = settled(cleanup).await {
                    failed(error);
                }
                return;
            }
            inner.observe();
        }));
    }

    fn observe(&self) {
        let epoch = {
            let state = self.state.lock().unwrap();
            if state.observation.is_some() {
                return;
            }
            state.epoch
        };
        let (done, observation) = watch::channel(None);
        self.state.lock().unwrap().observation = Some(observation);
        let me = self.me.clone();
        let inspect = (self.inspect)();
        tokio::spawn(async move {
            let activity = inspect.await.unwrap_or(Activity {
                state: ActivityState::Unknown,
                revision: 0.0,
            });
            let Some(inner) = me.upgrade() else { return };
            let close = {
                let mut state = inner.state.lock().unwrap();
                if state.disposed
                    || state.closing
                    || !state.holders.is_empty()
                    || epoch != state.epoch
                {
                    false
                } else {
                    let now = Instant::now();
                    if activity.state != ActivityState::Idle {
                        state.idle = None;
                        false
                    } else {
                        let poll = millis(inner.policy.activity_poll_interval_ms * 2.0);
                        let fresh = match &state.idle {
                            Some(idle) => {
                                idle.revision != activity.revision || now - idle.observed_at > poll
                            }
                            None => true,
                        };
                        if fresh {
                            state.idle = Some(Idle {
                                since: now,
                                observed_at: now,
                                revision: activity.revision,
                            });
                        } else if let Some(idle) = state.idle.as_mut() {
                            idle.observed_at = now;
                        }
                        let since = state.idle.as_ref().unwrap().since;
                        now - since >= millis(inner.policy.unattended_timeout_ms)
                    }
                }
            };
            if close {
                if let Err(error) = settled(inner.close()).await {
                    (inner.failed)(error);
                }
            }
            let closing = {
                let mut state = inner.state.lock().unwrap();
                state.observation = None;
                state.closing
            };
            done.send_replace(Some(Ok(())));
            if !closing {
                inner.schedule(inner.policy.activity_poll_interval_ms);
            }
        });
    }

    fn release(&self, holder: u64) {
        let removed = self.state.lock().unwrap().holders.remove(&holder);
        if !removed {
            return;
        }
        self.invalidate();
        self.schedule(0.0);
    }
}

/// One window hold (`retain`'s stream): the acknowledgement, then open until cancellation or terminal closure.
pub struct Hold {
    inner: Arc<Inner>,
    signal: Signal,
    holder: Option<(u64, JoinHandle<()>)>,
    step: u8,
}

impl Hold {
    /// `Some(Ok(()))` for the `retained` acknowledgement, then `None` when the hold ends; `Some(Err)` when the hold
    /// cannot start (the cancellation reason, or `terminal/unavailable` while closing).
    pub async fn next(&mut self) -> Option<Result<(), HoldError>> {
        match self.step {
            0 => {
                self.step = 1;
                if *self.signal.borrow() {
                    self.step = 2;
                    return Some(Err(HoldError::Aborted));
                }
                let holder = {
                    let mut state = self.inner.state.lock().unwrap();
                    if state.closing || state.disposed {
                        self.step = 2;
                        return Some(Err(HoldError::Remote(RemoteFailure::Unavailable(
                            "Terminal is closing or unavailable".into(),
                        ))));
                    }
                    state.next_holder += 1;
                    let holder = state.next_holder;
                    state.holders.insert(holder);
                    holder
                };
                self.inner.invalidate();
                if let Some(timer) = self.inner.state.lock().unwrap().timer.take() {
                    timer.abort();
                }
                let mut signal = self.signal.clone();
                let mut lifetime = self.inner.lifetime.subscribe();
                let me = Arc::downgrade(&self.inner);
                let watcher = tokio::spawn(async move {
                    tokio::select! {
                        _ = async {
                            if signal.wait_for(|aborted| *aborted).await.is_err() {
                                std::future::pending::<()>().await;
                            }
                        } => {}
                        _ = lifetime.wait_for(|ended| *ended) => {}
                    }
                    if let Some(inner) = me.upgrade() {
                        inner.release(holder);
                    }
                });
                self.holder = Some((holder, watcher));
                Some(Ok(()))
            }
            1 => {
                self.step = 2;
                if let Some((_, watcher)) = self.holder.as_mut() {
                    let _ = watcher.await;
                }
                if let Some((holder, _)) = self.holder.take() {
                    self.inner.release(holder);
                }
                None
            }
            _ => None,
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some((holder, watcher)) = self.holder.take() {
            watcher.abort();
            self.inner.release(holder);
        }
    }
}

/// Why a hold could not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoldError {
    /// The stream's signal was already aborted (`signal.throwIfAborted()`).
    Aborted,
    Remote(RemoteFailure),
}
