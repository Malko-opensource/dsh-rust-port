//! The initiating agent (ask 13): `agents.currentInitiator()`,
//! `withInitiator(agent, op)` and `withoutInitiator(op)`. The agent loop's
//! driver runs under its own agent, so tool calls, listeners and requests
//! below it read that agent; detached work inherits it through
//! [`super::Invocation::spawn`]. Runtime thread only (thread policy).
use std::future::Future;
use std::sync::Arc;

tokio::task_local! {
    pub(super) static CURRENT: Option<Arc<str>>;
}

/// `ctx.agents` initiator attribution, by agent id.
pub struct Initiator;

impl Initiator {
    /// The agent id whose work this task runs, if any (`currentInitiator`).
    pub fn current() -> Option<String> {
        CURRENT
            .try_with(|id| id.as_deref().map(str::to_owned))
            .ok()
            .flatten()
    }

    /// Run `fut` as work initiated by agent `id` (`withInitiator`).
    pub async fn with<F: Future>(id: &str, fut: F) -> F::Output {
        CURRENT.scope(Some(Arc::from(id)), fut).await
    }

    /// Run `fut` with any inherited initiator hidden (`withoutInitiator`).
    pub async fn without<F: Future>(fut: F) -> F::Output {
        CURRENT.scope(None, fut).await
    }

    /// Run synchronous `f` under `id` (`None` hides an inherited one).
    pub fn sync_scope<R>(id: Option<&str>, f: impl FnOnce() -> R) -> R {
        CURRENT.sync_scope(id.map(Arc::from), f)
    }

    pub(super) fn captured() -> Option<Option<Arc<str>>> {
        CURRENT.try_with(Clone::clone).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_host::Invocation;

    /// Ask 13: the initiator flows into spawned work and can be hidden.
    #[tokio::test]
    async fn initiator_scopes_and_flows_into_spawned_work() {
        assert_eq!(Initiator::current(), None);
        let seen = Initiator::with("a1", async {
            let spawned = Invocation::spawn(async { Initiator::current() });
            let hidden = Initiator::without(async { Initiator::current() }).await;
            (Initiator::current(), spawned.await.unwrap(), hidden)
        })
        .await;
        assert_eq!(seen, (Some("a1".into()), Some("a1".into()), None));
        assert_eq!(
            Initiator::sync_scope(Some("b"), Initiator::current),
            Some("b".into())
        );
    }
}
