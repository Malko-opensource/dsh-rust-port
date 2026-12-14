//! One desktop backend attempt, its shared startup, and quiescent teardown.
mod contract;
pub mod error;
pub use error::BackendFailure;

use crate::wire::WireText;
use std::collections::VecDeque;
use std::future::{poll_fn, Future, IntoFuture};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::Poll;
use tokio::runtime::Handle;
use tokio::sync::watch;

pub type BackendResult = Result<(), BackendFailure>;
pub type HostFuture = Pin<Box<dyn Future<Output = BackendResult> + Send + 'static>>;
pub type FailureCallback = Arc<dyn Fn(BackendFailure) + Send + Sync>;

pub trait BackendHost: Send + Sync + 'static {
    fn start(self: Arc<Self>) -> HostFuture;
    fn stop(self: Arc<Self>) -> HostFuture;
}

#[derive(Clone, Debug)]
pub enum BackendState {
    Starting,
    Ready,
    Error {
        message: WireText,
        failure: BackendFailure,
    },
}

impl BackendState {
    pub fn phase(&self) -> &'static str {
        match self {
            Self::Starting => contract::STARTING_PHASE,
            Self::Ready => contract::READY_PHASE,
            Self::Error { .. } => contract::ERROR_PHASE,
        }
    }
    fn error(failure: BackendFailure) -> Result<Self, BackendFailure> {
        let message = failure.try_desktop_state_message()?;
        Ok(Self::Error { message, failure })
    }
}

/// Clones observe the same hot operation, even when all original waiters are dropped.
#[derive(Clone)]
pub struct Operation(Arc<watch::Sender<Option<BackendResult>>>);

impl Operation {
    fn pending() -> Self {
        Self(Arc::new(watch::channel(None).0))
    }
    fn settled(result: BackendResult) -> Self {
        Self(Arc::new(watch::channel(Some(result)).0))
    }
    fn finish(&self, result: BackendResult) {
        self.0.send_replace(Some(result));
    }
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    pub async fn wait(&self) -> BackendResult {
        let mut rx = self.0.subscribe();
        let done = rx
            .wait_for(Option::is_some)
            .await
            .expect("operation retains its sender");
        done.as_ref().expect("settled operation").clone()
    }
}

impl IntoFuture for Operation {
    type Output = BackendResult;
    type IntoFuture = HostFuture;
    fn into_future(self) -> HostFuture {
        Box::pin(async move { self.wait().await })
    }
}

struct Attempt<H> {
    cancelled: bool,
    failure: Option<BackendFailure>,
    host: Option<Arc<H>>,
    cleanup: Option<Operation>,
    // A native factory may run concurrently with stop(). Match JS's synchronous
    // create / install / enter-start turn before letting cleanup inspect the host.
    creating: Option<Operation>,
}
type AttemptRef<H> = Arc<Mutex<Attempt<H>>>;

struct State<H> {
    current: BackendState,
    attempt: Option<AttemptRef<H>>,
    pending: Option<Operation>,
    stopping: Option<Operation>,
    closed: bool,
    events: VecDeque<BackendState>,
    publishing: bool,
}
impl<H> State<H> {
    fn update(&mut self, value: BackendState) {
        if !self.closed {
            self.current = value.clone();
            self.events.push_back(value);
        }
    }
    fn owns(&self, attempt: &AttemptRef<H>) -> bool {
        self.attempt
            .as_ref()
            .is_some_and(|a| Arc::ptr_eq(a, attempt))
    }
}

struct Owner<H> {
    state: Mutex<State<H>>,
    runtime: Handle,
    create: Box<dyn Fn(FailureCallback) -> Result<Arc<H>, BackendFailure> + Send + Sync>,
    publish: Box<dyn Fn(BackendState) + Send + Sync>,
}

pub struct Controller<H>(Arc<Owner<H>>);
impl<H> Clone for Controller<H> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

fn panic_failure(payload: Box<dyn std::any::Any + Send>) -> BackendFailure {
    if let Some(failure) = payload.downcast_ref::<BackendFailure>() {
        return failure.clone();
    }
    let message = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("desktop backend panicked");
    BackendFailure::error(message)
}

// Rust panics from a synchronous adapter or a polled future correspond to
// exceptions at the TypeScript lifecycle boundary.
async fn guarded<F: Future<Output = BackendResult>>(call: impl FnOnce() -> F) -> BackendResult {
    let mut future = Box::pin(catch_unwind(AssertUnwindSafe(call)).map_err(panic_failure)?);
    let mut suspended = false;
    let result = poll_fn(|cx| {
        let next = catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(cx)))
            .unwrap_or_else(|payload| Poll::Ready(Err(panic_failure(payload))));
        suspended |= next.is_pending();
        next
    })
    .await;
    // Awaiting an already fulfilled host promise still yields to failures, stop
    // or close queued by that host in the same turn.
    if !suspended {
        tokio::task::yield_now().await;
    }
    result
}

struct Cleanup<H> {
    attempt: AttemptRef<H>,
    creating: Option<Operation>,
    done: Operation,
}
impl<H: BackendHost> Cleanup<H> {
    // Reserve synchronously. User callbacks may call start/stop before the
    // deferred host.stop() has taken its first step.
    fn reserve(attempt: &AttemptRef<H>) -> (Operation, Option<Self>) {
        let mut data = attempt.lock().unwrap();
        if let Some(op) = &data.cleanup {
            return (op.clone(), None);
        }
        let done = Operation::pending();
        data.cleanup = Some(done.clone());
        let job = Self {
            attempt: attempt.clone(),
            creating: data.creating.clone(),
            done: done.clone(),
        };
        (done, Some(job))
    }
    fn launch(self, runtime: &Handle) {
        runtime.spawn(async move {
            if let Some(creating) = self.creating {
                let _ = creating.await;
            }
            let host = self.attempt.lock().unwrap().host.clone();
            let result = match host {
                Some(host) => guarded(|| host.stop()).await,
                None => Ok(()),
            };
            self.done.finish(result);
        });
    }
}

impl<H: BackendHost> Controller<H> {
    pub fn new(
        runtime: Handle,
        create_host: impl Fn(FailureCallback) -> Result<Arc<H>, BackendFailure> + Send + Sync + 'static,
        publish: impl Fn(BackendState) + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(Owner {
            runtime,
            create: Box::new(create_host),
            publish: Box::new(publish),
            state: Mutex::new(State {
                current: BackendState::Starting,
                attempt: None,
                pending: None,
                stopping: None,
                closed: false,
                events: VecDeque::new(),
                publishing: false,
            }),
        }))
    }

    pub fn state(&self) -> BackendState {
        self.0.state.lock().unwrap().current.clone()
    }

    pub fn host(&self) -> Option<Arc<H>> {
        let state = self.0.state.lock().unwrap();
        if state.closed || !matches!(state.current, BackendState::Ready) {
            return None;
        }
        let attempt = state.attempt.as_ref()?.lock().unwrap();
        if attempt.cancelled {
            None
        } else {
            attempt.host.clone()
        }
    }

    // Serialize observer delivery without holding lifecycle locks across user code.
    fn publish(&self) {
        let mut state = self.0.state.lock().unwrap();
        if state.publishing {
            return;
        }
        state.publishing = true;
        loop {
            let Some(event) = state.events.pop_front() else {
                state.publishing = false;
                return;
            };
            drop(state);
            if let Err(payload) = catch_unwind(AssertUnwindSafe(|| (self.0.publish)(event))) {
                eprintln!("{} {}", contract::LISTENER_FAILED, panic_failure(payload));
            }
            state = self.0.state.lock().unwrap();
        }
    }

    pub fn start<F, Fut>(&self, prepare: F) -> Operation
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = BackendResult> + Send + 'static,
    {
        let mut state = self.0.state.lock().unwrap();
        if state.closed {
            return Operation::settled(Err(BackendFailure::error(contract::CLOSED)));
        }
        if state.stopping.is_some() {
            return Operation::settled(Err(BackendFailure::error(contract::STOPPING)));
        }
        if let Some(pending) = &state.pending {
            return pending.clone();
        }
        if matches!(state.current, BackendState::Ready) {
            return Operation::settled(Ok(()));
        }
        let previous = state
            .attempt
            .as_ref()
            .and_then(|a| a.lock().unwrap().cleanup.clone());
        let attempt = Arc::new(Mutex::new(Attempt {
            cancelled: false,
            failure: None,
            host: None,
            cleanup: previous.clone(),
            creating: None,
        }));
        let done = Operation::pending();
        state.attempt = Some(attempt.clone());
        state.pending = Some(done.clone());
        state.update(BackendState::Starting);
        drop(state);
        self.publish();
        let owner = self.clone();
        let completion = done.clone();
        self.0.runtime.spawn(async move {
            let result = owner.start_attempt(&attempt, previous, prepare).await;
            let result = match result {
                Ok(()) => Ok(()),
                Err(failure) => Err(owner.startup_failed(&attempt, failure).await),
            };
            let mut state = owner.0.state.lock().unwrap();
            if state.pending.as_ref().is_some_and(|p| p.same(&completion)) {
                state.pending = None;
            }
            completion.finish(result);
        });
        done
    }

    async fn start_attempt<F, Fut>(
        &self,
        attempt: &AttemptRef<H>,
        previous: Option<Operation>,
        prepare: F,
    ) -> BackendResult
    where
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = BackendResult> + Send,
    {
        if let Some(previous) = previous {
            previous.await?;
        } else {
            // await previous?.cleanup also suspends when there was no previous attempt.
            tokio::task::yield_now().await;
        }
        {
            let mut data = attempt.lock().unwrap();
            // A concurrent stop can have reserved a new cleanup after start().
            // Keep that reservation, so even a cancelled preparation is cleaned just once.
            if data.cancelled {
                return Ok(());
            }
            data.cleanup = None;
        }
        guarded(prepare).await?;
        let creating = Operation::pending();
        {
            let mut data = attempt.lock().unwrap();
            if data.cancelled {
                return Ok(());
            }
            data.creating = Some(creating.clone());
        }
        let owner = Arc::downgrade(&self.0);
        let identity = Arc::downgrade(attempt);
        let failure_callback: FailureCallback = Arc::new(move |failure| {
            if let (Some(owner), Some(attempt)) = (owner.upgrade(), identity.upgrade()) {
                Controller(owner).failed(&attempt, failure);
            }
        });
        let created = catch_unwind(AssertUnwindSafe(|| (self.0.create)(failure_callback)))
            .map_err(panic_failure)
            .and_then(|v| v);
        let result = match created {
            Ok(host) => {
                attempt.lock().unwrap().host = Some(host.clone());
                let mut start = Box::pin(guarded(|| host.start()));
                let mut first = true;
                poll_fn(|cx| {
                    let result = start.as_mut().poll(cx);
                    if first {
                        first = false;
                        creating.finish(Ok(()));
                    }
                    result
                })
                .await
            }
            Err(failure) => {
                creating.finish(Ok(()));
                Err(failure)
            }
        };
        attempt.lock().unwrap().creating = None;
        result?;
        {
            let mut state = self.0.state.lock().unwrap();
            let data = attempt.lock().unwrap();
            if let Some(failure) = &data.failure {
                return Err(failure.clone());
            }
            if !data.cancelled {
                state.update(BackendState::Ready);
            }
        }
        self.publish();
        Ok(())
    }

    async fn startup_failed(
        &self,
        attempt: &AttemptRef<H>,
        mut failure: BackendFailure,
    ) -> BackendFailure {
        let cancelled = {
            let mut data = attempt.lock().unwrap();
            std::mem::replace(&mut data.cancelled, true)
        };
        let (cleanup, job) = Cleanup::reserve(attempt);
        if let Some(job) = job {
            job.launch(&self.0.runtime);
        }
        if let Err(second) = cleanup.await {
            if !second.same_value(&failure) {
                failure =
                    BackendFailure::aggregate(contract::STARTUP_AND_CLEANUP, vec![failure, second]);
            }
        }
        if !cancelled {
            let event = match BackendState::error(failure.clone()) {
                Ok(event) => event,
                Err(projection) => return projection,
            };
            self.0.state.lock().unwrap().update(event);
            self.publish();
        }
        failure
    }

    fn failed(&self, attempt: &AttemptRef<H>, failure: BackendFailure) {
        let mut state = self.0.state.lock().unwrap();
        if !state.owns(attempt) {
            return;
        }
        {
            let mut data = attempt.lock().unwrap();
            if data.cancelled {
                return;
            }
            data.failure = Some(failure.clone());
            if !matches!(state.current, BackendState::Ready) {
                return;
            }
            data.cancelled = true;
        }
        let (cleanup, job) = Cleanup::reserve(attempt);
        match BackendState::error(failure.clone()) {
            Ok(event) => state.update(event),
            Err(projection) => {
                drop(state);
                if let Some(job) = job {
                    job.launch(&self.0.runtime);
                }
                // The original synchronous onFailure callback throws if even
                // constructing its error state fails, after reserving cleanup.
                std::panic::resume_unwind(Box::new(projection));
            }
        }
        drop(state);
        self.publish();
        if let Some(job) = job {
            job.launch(&self.0.runtime);
        }
        let owner = self.clone();
        let attempt = attempt.clone();
        self.0.runtime.spawn(async move {
            if let Err(second) = cleanup.await {
                let mut state = owner.0.state.lock().unwrap();
                if state.owns(&attempt) {
                    let failure = BackendFailure::aggregate(
                        contract::FAILED_AND_COULD_NOT_STOP,
                        vec![failure, second],
                    );
                    match BackendState::error(failure) {
                        Ok(event) => state.update(event),
                        Err(projection) => {
                            drop(state);
                            std::panic::resume_unwind(Box::new(projection));
                        }
                    }
                }
                drop(state);
                owner.publish();
            }
        });
    }

    pub fn stop(&self) -> Operation {
        self.begin_stop(false)
    }
    pub fn close(&self) -> Operation {
        self.begin_stop(true)
    }

    fn begin_stop(&self, close: bool) -> Operation {
        let mut state = self.0.state.lock().unwrap();
        if close {
            state.closed = true;
            state.events.clear();
        }
        if let Some(stopping) = &state.stopping {
            return stopping.clone();
        }
        let attempt = state.attempt.clone();
        let (cleanup, job) = if let Some(a) = &attempt {
            a.lock().unwrap().cancelled = true;
            let (op, job) = Cleanup::reserve(a);
            (Some(op), job)
        } else {
            (None, None)
        };
        state.update(BackendState::Starting);
        let pending = state.pending.clone();
        let done = Operation::pending();
        state.stopping = Some(done.clone());
        drop(state);
        self.publish();
        if let Some(job) = job {
            job.launch(&self.0.runtime);
        }
        let owner = self.clone();
        let completion = done.clone();
        self.0.runtime.spawn(async move {
            // Both inputs are already running. Observe both before resolving, but
            // only a cleanup rejection rejects stop, like Promise.allSettled.
            let result = match cleanup {
                Some(op) => op.await,
                None => Ok(()),
            };
            if let Some(pending) = pending {
                let _ = pending.await;
            }
            let mut state = owner.0.state.lock().unwrap();
            if result.is_ok() && attempt.as_ref().is_some_and(|a| state.owns(a)) {
                state.attempt = None;
            }
            if state
                .stopping
                .as_ref()
                .is_some_and(|op| op.same(&completion))
            {
                state.stopping = None;
            }
            completion.finish(result);
        });
        done
    }
}

#[cfg(test)]
mod tests;
