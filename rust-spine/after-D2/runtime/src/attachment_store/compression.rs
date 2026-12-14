use super::{Result, StoreFailure};
#[path = "compression_contract.rs"]
mod contract;
use crate::error_classes::NativeCause;
use std::{
    collections::VecDeque,
    fmt,
    future::Future,
    io,
    sync::{Arc, Mutex},
};

#[derive(Debug)]
pub struct CompressionError {
    pub cause: NativeCause,
}
impl fmt::Display for CompressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(contract::REJECTION)
    }
}
impl std::error::Error for CompressionError {}
pub fn compression_failure(reason: NativeCause) -> NativeCause {
    if reason.is_error() {
        reason
    } else {
        NativeCause::from_error(CompressionError { cause: reason })
    }
}
pub(super) fn normalize(e: StoreFailure) -> StoreFailure {
    match e {
        StoreFailure::Rejected(reason) => StoreFailure::Rejected(compression_failure(reason)),
        other => other,
    }
}

pub(super) type Start = Box<dyn FnOnce(Slot) + Send>;
#[derive(Default)]
struct State {
    active: usize,
    waiting: VecDeque<Start>,
}
pub struct CompressionLimiter {
    pub concurrency: usize,
    state: Mutex<State>,
}
pub(super) struct Slot(Arc<CompressionLimiter>);
impl Drop for Slot {
    fn drop(&mut self) {
        let next = {
            let mut state = self.0.state.lock().unwrap();
            if let Some(next) = state.waiting.pop_front() {
                next
            } else {
                state.active -= 1;
                return;
            }
        };
        next(Self(self.0.clone()));
    }
}
impl CompressionLimiter {
    pub fn new(concurrency: usize) -> Self {
        Self {
            concurrency,
            state: Mutex::default(),
        }
    }
    pub(super) fn submit(self: &Arc<Self>, jobs: impl IntoIterator<Item = Start>) {
        let ready = {
            let mut state = self.state.lock().unwrap();
            state.waiting.extend(jobs);
            let count = state.waiting.len().min(self.concurrency - state.active);
            state.active += count;
            state.waiting.drain(..count).collect::<Vec<_>>()
        };
        for start in ready {
            start(Slot(self.clone()));
        }
    }
    // Register eagerly, matching Promise construction. Dropping a caller's
    // future does not cancel an already queued compression.
    pub fn run<F, T>(
        self: &Arc<Self>,
        task: impl FnOnce() -> F + Send + 'static,
    ) -> impl Future<Output = Result<T>>
    where
        F: Future<Output = Result<T>> + Send + 'static,
        T: Send + 'static,
    {
        let (finish, result) = tokio::sync::oneshot::channel();
        let start: Start = Box::new(move |slot| {
            tokio::spawn(async move {
                let outcome = task().await.map_err(normalize);
                drop(slot);
                let _ = finish.send(outcome);
            });
        });
        self.submit([start]);
        async move { result.await.map_err(io::Error::other)? }
    }
}
