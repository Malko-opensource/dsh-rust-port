//! The invocation context (ask 30): the original's AsyncLocalStorage
//! identity of "who started this work", carried across awaits and spawned
//! tasks, so a listener runs as the appender that produced its event rather
//! than as whoever happened to deliver it.
//!
//! An `Invocation` is an opaque id in a tokio task-local. Everything here
//! runs on the runtime thread (thread policy): `spawn` re-scopes a task on
//! the current runtime and never crosses to another thread.
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};

tokio::task_local! {
    static CURRENT: u64;
}

static NEXT: AtomicU64 = AtomicU64::new(0);

/// An invocation identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Invocation(pub u64);

impl Invocation {
    /// A new identity, distinct from every earlier one in this process.
    pub fn fresh() -> Self {
        Self(NEXT.fetch_add(1, Ordering::Relaxed) + 1)
    }

    /// The invocation the current task runs under, if any.
    pub fn current() -> Option<Self> {
        CURRENT
            .try_with(|id| *id)
            .ok()
            .filter(|id| *id != 0)
            .map(Self)
    }

    /// Run `fut` under `self`.
    pub async fn scope<F: Future>(self, fut: F) -> F::Output {
        CURRENT.scope(self.0, fut).await
    }

    /// Run synchronous `f` under `invocation`; `None` runs it with no
    /// invocation (an enclosing one is masked, not inherited).
    pub fn sync_scope<R>(invocation: Option<Self>, f: impl FnOnce() -> R) -> R {
        CURRENT.sync_scope(invocation.map_or(0, |Self(id)| id), f)
    }

    /// Spawn `fut` on the current runtime under the caller's invocation
    /// (captured now), as an async continuation keeps its async context.
    pub fn spawn<F>(fut: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        // The initiator (ask 13) is async context too.
        let initiator = super::initiator::Initiator::captured();
        let fut = async move {
            match initiator {
                Some(initiator) => super::initiator::CURRENT.scope(initiator, fut).await,
                None => fut.await,
            }
        };
        match Self::current() {
            Some(Self(id)) => tokio::spawn(CURRENT.scope(id, fut)),
            None => tokio::spawn(fut),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn spawn_and_sync_scope_carry_the_invocation() {
        assert_eq!(Invocation::current(), None);
        let id = Invocation::fresh();
        let seen = id
            .scope(async {
                let inner = Invocation::spawn(async { Invocation::current() });
                inner.await.unwrap()
            })
            .await;
        assert_eq!(seen, Some(id));
        let other = Invocation::fresh();
        assert_ne!(other, id);
        assert_eq!(
            Invocation::sync_scope(Some(other), Invocation::current),
            Some(other)
        );
        assert_eq!(Invocation::sync_scope(None, Invocation::current), None);
        let masked = id
            .scope(async { Invocation::sync_scope(None, Invocation::current) })
            .await;
        assert_eq!(
            masked, None,
            "sync_scope(None) inherited the enclosing invocation"
        );
    }
}
