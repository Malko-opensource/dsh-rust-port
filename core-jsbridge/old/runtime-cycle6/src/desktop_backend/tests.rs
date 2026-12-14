use crate::desktop_backend as backend;
#[path = "scenarios.rs"]
mod scenarios;

#[tokio::test(flavor = "current_thread")]
async fn original_lifecycle_and_failure_identity() {
    let traces = scenarios::traces().await;
    // First nine traces follow the nine pinned regression cases. Additional
    // traces cover distinct/same errors, failed coercion and dropped caller handles.
    assert_eq!(
        traces.as_object().unwrap().len(),
        super::contract::SOURCE_CASES.len() + 4
    );
    assert_eq!(
        traces["shared"]["checks"],
        serde_json::json!([true, true, true])
    );
    assert_eq!(traces["closeChild"]["stops"], 1);
    assert_eq!(traces["closePrepare"]["creates"], 0);
    assert_eq!(
        traces["cleanupBeforeRetry"]["checks"],
        serde_json::json!([true, 1, true])
    );
    assert_eq!(
        traces["failureAtReadiness"]["events"],
        serde_json::json!(["starting", "error:immediate failure"])
    );
    assert_eq!(
        traces["stickyCleanup"]["checks"],
        serde_json::json!([true, true, true])
    );
    assert_eq!(traces["sameError"]["checks"][0], true);
    assert_eq!(traces["distinctErrors"]["checks"][0], false);
}

#[tokio::test(flavor = "current_thread")]
async fn immediate_host_readiness_yields_to_its_queued_fatal_callback() {
    use backend::*;
    use std::sync::{Arc, Mutex};
    struct Early {
        failure: FailureCallback,
    }
    impl BackendHost for Early {
        fn start(self: Arc<Self>) -> HostFuture {
            tokio::spawn(async move {
                (self.failure)(BackendFailure::error("same turn"));
            });
            Box::pin(async { Ok(()) })
        }
        fn stop(self: Arc<Self>) -> HostFuture {
            Box::pin(async { Ok(()) })
        }
    }
    let phases = Arc::new(Mutex::new(vec![]));
    let trace = phases.clone();
    let owner = Controller::new(
        tokio::runtime::Handle::current(),
        |failure| Ok(Arc::new(Early { failure })),
        move |state| trace.lock().unwrap().push(state.phase()),
    );
    let error = owner.start(|| async { Ok(()) }).await.unwrap_err();
    assert_eq!(error.message_string(), "same turn");
    assert_eq!(*phases.lock().unwrap(), ["starting", "error"]);
}

#[tokio::test(flavor = "current_thread")]
async fn a_reentrant_close_inside_create_enters_and_stops_the_returned_host_once() {
    use backend::*;
    use std::sync::{Arc, Mutex};
    struct Child(Arc<Mutex<Vec<&'static str>>>);
    impl BackendHost for Child {
        fn start(self: Arc<Self>) -> HostFuture {
            Box::pin(async move {
                self.0.lock().unwrap().push("start");
                Ok(())
            })
        }
        fn stop(self: Arc<Self>) -> HostFuture {
            Box::pin(async move {
                self.0.lock().unwrap().push("stop");
                Ok(())
            })
        }
    }
    let reference = Arc::new(Mutex::new(None::<Controller<Child>>));
    let inside = reference.clone();
    let calls = Arc::new(Mutex::new(vec![]));
    let trace = calls.clone();
    let owner = Controller::new(
        tokio::runtime::Handle::current(),
        move |_| {
            drop(inside.lock().unwrap().take().unwrap().close());
            Ok(Arc::new(Child(trace.clone())))
        },
        |_| {},
    );
    *reference.lock().unwrap() = Some(owner.clone());
    owner.start(|| async { Ok(()) }).await.unwrap();
    owner.close().await.unwrap();
    assert_eq!(*calls.lock().unwrap(), ["start", "stop"]);
    assert!(owner.host().is_none());
}

#[tokio::test(flavor = "current_thread")]
async fn throwing_state_listener_cannot_change_factory_error_identity() {
    use backend::*;
    use std::sync::Arc;
    struct Unused;
    impl BackendHost for Unused {
        fn start(self: Arc<Self>) -> HostFuture {
            unreachable!()
        }
        fn stop(self: Arc<Self>) -> HostFuture {
            unreachable!()
        }
    }
    let first = BackendFailure::error("factory failed");
    let expected = first.clone();
    let owner = Controller::<Unused>::new(
        tokio::runtime::Handle::current(),
        move |_| Err(first.clone()),
        |_| panic!("listener failed"),
    );
    assert!(owner
        .start(|| async { Ok(()) })
        .await
        .unwrap_err()
        .same_value(&expected));
    owner.close().await.unwrap();
}
