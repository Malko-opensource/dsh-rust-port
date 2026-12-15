//! The bindings of the subagent family to the session-host package
//! (plugins/session_host).
//!
//! - [`SessionQueryPlugin`]: the `sessionQuery` service the profiles'
//!   `@deepseek-ai/dsh-session-query-sqlite` row provides (`observeSession`
//!   only), served through `subagent::plugin`.
//! - [`observer`]: `sessionQuery.observeSession` for [`SpineHost::with_observer`];
//!   `SESSION_QUERY_*` codes pass through, so corrupt or conflicting logs
//!   list as `corrupt` diagnostics.
//! - [`with_identity_unit`]: the `subagent` identity unit a Host that mounts
//!   `dsh-subagent` adds to its projection registry.
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::session_host::session_query::observe::SessionObserver;
use crate::plugins::subagent::interim_host::{Observation, ObserveSession, QueryFailure};
use crate::plugins::subagent::projection::{IdentityState, SubagentIdentityProjection};
use crate::projection_cache::ProjectionRegistry;
use std::sync::Arc;

struct Adapter(Arc<dyn SessionObserver>);

impl ObserveSession for Adapter {
    fn observe(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<Observation, QueryFailure>> {
        let observed = self.0.observe_session(id, signal);
        Box::pin(async move {
            match observed.await {
                Ok(observation) => Ok(Observation {
                    header: observation.header,
                    events: observation.events,
                    inherited_event_count: observation.inherited_event_count,
                    projections: observation.projections.map(|values| values.into_iter().collect()),
                }),
                Err(error) => Err(QueryFailure { code: Some(error.code.into()), message: error.message }),
            }
        })
    }
}

/// The session host's observer as the subagent host's `sessionQuery`.
pub fn observer(session_observer: Arc<dyn SessionObserver>) -> Arc<dyn ObserveSession> {
    Arc::new(Adapter(session_observer))
}

/// The `sessionQuery` service over the session host's observer, for
/// `ctx.provide("sessionQuery", ..)` where the session host is composed.
pub fn session_query_service(
    session_observer: Arc<dyn SessionObserver>,
) -> Arc<crate::plugins::subagent::interim_host::SessionQueryService> {
    Arc::new(crate::plugins::subagent::interim_host::SessionQueryService(observer(session_observer)))
}

/// `registry` plus the subagent identity unit.
pub fn with_identity_unit(registry: ProjectionRegistry) -> ProjectionRegistry {
    registry.with_native(Arc::new(crate::projection_cache::native::subagent_identity(
        SubagentIdentityProjection,
        IdentityState::view,
    )))
}

/// The `sessionQuery` service of `@deepseek-ai/dsh-session-query-sqlite`
/// as far as this build ports it: `observeSession` over the session host's
/// cold/live reads of `sessionPersistence`, with the projection values of
/// every client-visible unit registered on `sessionProjections` (the
/// subagent catalog among them). The full-text engine is not ported, so
/// only a row that never opens it (`openAt: never`, as the shipped bundle
/// configures it) is served; any other `openAt` (the schema default is
/// `startup`) fails the row instead of serving a service without search.
pub struct SessionQueryPlugin;

pub const SESSION_QUERY_PACKAGE: &str = "@deepseek-ai/dsh-session-query-sqlite";

impl crate::plugin_host::Plugin for SessionQueryPlugin {
    fn name(&self) -> &str {
        SESSION_QUERY_PACKAGE
    }
    fn inject(&self) -> crate::plugin_host::fiber::Inject {
        crate::plugin_host::fiber::Inject::required(&["sessionPersistence", "sessionProjections"])
    }
    fn apply(&self, ctx: &crate::plugin_host::Context, config: serde_json::Value) -> Result<(), String> {
        use crate::plugin_host::registries::projections::SessionProjections;
        check_session_query_config(&config)?;
        use crate::plugins::session_host::SessionHost;
        use crate::plugins::session_persistence_jsonl::SessionPersistence;
        let persistence = ctx
            .get::<SessionPersistence>("sessionPersistence")
            .ok_or("the sessionPersistence service is unavailable")?;
        let projections = ctx
            .get::<SessionProjections>("sessionProjections")
            .ok_or("the sessionProjections service is unavailable")?;
        let mut host = SessionHost::new(persistence.store.clone());
        host.live = Some(persistence.live.clone());
        host.projections = Some(ProjectionRegistry::configured(|_| false).with_live(projections));
        ctx.provide("sessionQuery", session_query_service(Arc::new(host)), None)?;
        Ok(())
    }
}

/// The row's config as far as this build serves it: `path` is a string
/// (required by the original schema) and `openAt` is `never`.
fn check_session_query_config(config: &serde_json::Value) -> Result<(), String> {
    if !config.get("path").is_some_and(serde_json::Value::is_string) {
        return Err(format!("{SESSION_QUERY_PACKAGE}: config.path must be a string"));
    }
    match config.get("openAt").map(|open| open.as_str()) {
        Some(Some("never")) => Ok(()),
        Some(Some(open)) => Err(format!(
            "{SESSION_QUERY_PACKAGE}: openAt \"{open}\" needs the SQLite full-text search engine, which this build does not port (only openAt: never is served)"
        )),
        None => Err(format!(
            "{SESSION_QUERY_PACKAGE}: openAt \"startup\" (the default) needs the SQLite full-text search engine, which this build does not port (only openAt: never is served)"
        )),
        Some(None) => Err(format!("{SESSION_QUERY_PACKAGE}: config.openAt must be a string")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::session_host::session_query::observe::{ObserveError, SessionObservation};
    use serde_json::json;

    struct Failing(&'static str);
    impl SessionObserver for Failing {
        fn observe_session(&self, _id: &str, _signal: Signal) -> BoxFuture<'static, Result<SessionObservation, ObserveError>> {
            let code = self.0;
            Box::pin(async move { Err(ObserveError { code, message: format!("{code} happened") }) })
        }
    }

    struct Found;
    impl SessionObserver for Found {
        fn observe_session(&self, id: &str, _signal: Signal) -> BoxFuture<'static, Result<SessionObservation, ObserveError>> {
            let id = id.to_owned();
            Box::pin(async move {
                Ok(SessionObservation {
                    header: json!({ "id": id }),
                    events: Vec::new(),
                    inherited_event_count: 2,
                    projections: Some([("subagentCatalog".to_owned(), json!([]))].into_iter().collect()),
                })
            })
        }
    }

    #[tokio::test]
    async fn observe_errors_keep_their_codes() {
        let adapted = observer(Arc::new(Failing("SESSION_QUERY_CORRUPT_SESSION")));
        let error = adapted.observe("s1", crate::plugin_host::registries::never()).await.err().unwrap();
        assert_eq!(error.code.as_deref(), Some("SESSION_QUERY_CORRUPT_SESSION"));
        assert_eq!(error.message, "SESSION_QUERY_CORRUPT_SESSION happened");
        let found = observer(Arc::new(Found)).observe("s1", crate::plugin_host::registries::never()).await.unwrap();
        assert_eq!(found.header, json!({ "id": "s1" }));
        assert_eq!(found.inherited_event_count, 2);
        assert_eq!(found.projections.unwrap()["subagentCatalog"], json!([]));
    }

    #[test]
    fn the_identity_unit_registers() {
        let _registry = with_identity_unit(ProjectionRegistry::configured(|_| false));
    }
}
