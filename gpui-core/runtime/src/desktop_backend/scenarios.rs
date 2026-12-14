//! Gates and observable traces for the Windows comparison with the pinned TypeScript class.
use super::backend::*;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    Arc, Mutex,
};
use tokio::sync::watch;

struct Gate<T>(watch::Sender<Option<T>>);
impl<T: Clone> Gate<T> {
    fn new() -> Self {
        Self(watch::channel(None).0)
    }
    fn set(&self, value: T) {
        self.0.send_replace(Some(value));
    }
    async fn wait(&self) -> T {
        let mut rx = self.0.subscribe();
        let value = rx.wait_for(Option::is_some).await.unwrap();
        value.as_ref().unwrap().clone()
    }
}
struct Probe {
    started: Gate<()>,
    ready: Gate<BackendResult>,
    stopping: Gate<()>,
    exited: Gate<BackendResult>,
    starts: AtomicUsize,
    stops: AtomicUsize,
}
impl BackendHost for Probe {
    fn start(self: Arc<Self>) -> HostFuture {
        self.starts.fetch_add(1, SeqCst);
        self.started.set(());
        Box::pin(async move { self.ready.wait().await })
    }
    fn stop(self: Arc<Self>) -> HostFuture {
        self.stops.fetch_add(1, SeqCst);
        self.stopping.set(());
        Box::pin(async move { self.exited.wait().await })
    }
}
struct Case {
    owner: Controller<Probe>,
    host: Arc<Probe>,
    events: Arc<Mutex<Vec<String>>>,
    callbacks: Arc<Mutex<Vec<FailureCallback>>>,
    prepares: Arc<AtomicUsize>,
}
impl Case {
    fn new() -> Self {
        let host = Arc::new(Probe {
            started: Gate::new(),
            ready: Gate::new(),
            stopping: Gate::new(),
            exited: Gate::new(),
            starts: 0.into(),
            stops: 0.into(),
        });
        let callbacks = Arc::new(Mutex::new(vec![]));
        let events = Arc::new(Mutex::new(vec![]));
        let owner = Controller::new(
            tokio::runtime::Handle::current(),
            {
                let host = host.clone();
                let callbacks = callbacks.clone();
                move |f| {
                    callbacks.lock().unwrap().push(f);
                    Ok(host.clone())
                }
            },
            {
                let events = events.clone();
                move |state| {
                    let event = match state {
                        BackendState::Error { failure, .. } => {
                            format!("error:{}", failure.message_string())
                        }
                        _ => state.phase().into(),
                    };
                    events.lock().unwrap().push(event);
                }
            },
        );
        Self {
            owner,
            host,
            events,
            callbacks,
            prepares: Arc::new(AtomicUsize::new(0)),
        }
    }
    fn start(&self) -> Operation {
        let count = self.prepares.clone();
        self.owner.start(move || async move {
            count.fetch_add(1, SeqCst);
            Ok(())
        })
    }
    fn fail(&self, index: usize, error: BackendFailure) {
        let callback = self.callbacks.lock().unwrap()[index].clone();
        callback(error);
    }
    fn facts(&self, checks: Value) -> Value {
        json!({"events":self.events.lock().unwrap().clone(),"creates":self.callbacks.lock().unwrap().len(),
            "starts":self.host.starts.load(SeqCst),"stops":self.host.stops.load(SeqCst),
            "prepares":self.prepares.load(SeqCst),"checks":checks})
    }
}
fn reason(result: BackendResult) -> String {
    result
        .err()
        .map(|f| f.message_string())
        .unwrap_or_else(|| "ok".into())
}

pub async fn traces() -> Value {
    let mut cases = serde_json::Map::new();
    let f = Case::new();
    let first = f.start();
    let shared = first.same(&f.start());
    f.host.started.wait().await;
    let absent = f.owner.host().is_none();
    f.host.ready.set(Ok(()));
    first.await.unwrap();
    let ready = Arc::ptr_eq(&f.owner.host().unwrap(), &f.host);
    f.start().await.unwrap();
    f.host.exited.set(Ok(()));
    f.owner.close().await.unwrap();
    cases.insert("shared".into(), f.facts(json!([shared, absent, ready])));

    let f = Case::new();
    let preparing = Arc::new(Gate::new());
    let prepared = Arc::new(Gate::new());
    let start = f.owner.start({
        let preparing = preparing.clone();
        let prepared = prepared.clone();
        move || async move {
            preparing.set(());
            prepared.wait().await;
            Ok(())
        }
    });
    preparing.wait().await;
    let close = f.owner.close();
    let closed = reason(f.start().await);
    prepared.set(());
    start.await.unwrap();
    close.await.unwrap();
    cases.insert("closePrepare".into(), f.facts(json!([closed])));

    let f = Case::new();
    let start = f.start();
    f.host.started.wait().await;
    let close = f.owner.close();
    let shared = close.same(&f.owner.close());
    f.host.stopping.wait().await;
    let err = BackendFailure::error("stopped");
    f.host.ready.set(Err(err.clone()));
    f.host.exited.set(Ok(()));
    let identity = start.await.unwrap_err().same_value(&err);
    close.await.unwrap();
    cases.insert(
        "closeChild".into(),
        f.facts(json!([shared, identity, f.owner.host().is_none()])),
    );

    let f = Case::new();
    let invalid = BackendFailure::error("invalid profile");
    let rejected = f
        .owner
        .start({
            let e = invalid.clone();
            move || async move { Err(e) }
        })
        .await
        .unwrap_err();
    let actual = match f.owner.state() {
        BackendState::Error { failure, .. } => failure.same_value(&invalid),
        _ => false,
    };
    f.host.ready.set(Ok(()));
    f.start().await.unwrap();
    f.host.exited.set(Ok(()));
    f.owner.close().await.unwrap();
    cases.insert(
        "prepareFailure".into(),
        f.facts(json!([rejected.same_value(&invalid), actual])),
    );

    let f = Case::new();
    let start = f.start();
    f.host.started.wait().await;
    let error = BackendFailure::error("plugin failed");
    f.host.ready.set(Err(error.clone()));
    f.host.stopping.wait().await;
    f.host.exited.set(Ok(()));
    let rejected = start.await.unwrap_err();
    f.owner.close().await.unwrap();
    cases.insert(
        "startupFailure".into(),
        f.facts(json!([rejected.same_value(&error)])),
    );

    let f = Case::new();
    f.host.ready.set(Ok(()));
    f.start().await.unwrap();
    f.fail(0, BackendFailure::error("transport failed"));
    let unavailable = f.owner.host().is_none();
    f.host.stopping.wait().await;
    let retry = f.start();
    tokio::task::yield_now().await;
    let before = f.prepares.load(SeqCst);
    f.host.exited.set(Ok(()));
    retry.await.unwrap();
    f.fail(0, BackendFailure::error("late previous child"));
    let ready = f.owner.host().is_some();
    f.owner.close().await.unwrap();
    cases.insert(
        "cleanupBeforeRetry".into(),
        f.facts(json!([unavailable, before, ready])),
    );

    let f = Case::new();
    let start = f.start();
    f.host.started.wait().await;
    let immediate = BackendFailure::error("immediate failure");
    f.host.ready.set(Ok(()));
    f.fail(0, immediate.clone());
    f.host.stopping.wait().await;
    f.host.exited.set(Ok(()));
    let identity = start.await.unwrap_err().same_value(&immediate);
    cases.insert("failureAtReadiness".into(), f.facts(json!([identity])));

    let f = Case::new();
    f.host.ready.set(Ok(()));
    f.start().await.unwrap();
    let stop = f.owner.stop();
    let shared = stop.same(&f.owner.stop());
    f.host.stopping.wait().await;
    f.fail(0, BackendFailure::error("stopped"));
    let rejected = reason(f.start().await);
    f.host.exited.set(Ok(()));
    stop.await.unwrap();
    f.start().await.unwrap();
    f.owner.close().await.unwrap();
    cases.insert("intentionalStop".into(), f.facts(json!([shared, rejected])));

    let f = Case::new();
    f.host.ready.set(Ok(()));
    f.start().await.unwrap();
    f.fail(0, BackendFailure::error("fatal"));
    f.host.stopping.wait().await;
    let exit = BackendFailure::error("child did not exit");
    // Replace the attempt while cleanup is pending so its stale observer cannot publish.
    let retry = f.start();
    f.host.exited.set(Err(exit.clone()));
    let r1 = retry.await.unwrap_err();
    let r2 = f.start().await.unwrap_err();
    let r3 = f.owner.close().await.unwrap_err();
    cases.insert(
        "stickyCleanup".into(),
        f.facts(json!([
            r1.same_value(&exit),
            r2.same_value(&exit),
            r3.same_value(&exit)
        ])),
    );

    for same in [false, true] {
        let f = Case::new();
        let start = f.start();
        f.host.started.wait().await;
        let first = BackendFailure::error("failed");
        let second = if same {
            first.clone()
        } else {
            BackendFailure::error("failed")
        };
        f.host.ready.set(Err(first.clone()));
        f.host.stopping.wait().await;
        f.host.exited.set(Err(second));
        let result = start.await.unwrap_err();
        let message = result.message_string();
        cases.insert(
            if same { "sameError" } else { "distinctErrors" }.into(),
            f.facts(json!([result.same_value(&first), message])),
        );
    }

    let f = Case::new();
    drop(f.start());
    f.host.started.wait().await;
    f.host.ready.set(Ok(()));
    f.start().await.unwrap();
    let ready = f.owner.host().is_some();
    let fatal = BackendFailure::error("fatal");
    f.fail(0, fatal);
    f.host.stopping.wait().await;
    f.host.exited.set(Err(BackendFailure::error("teardown")));
    loop {
        if f.events.lock().unwrap().len() >= 4 {
            break;
        }
        tokio::task::yield_now().await;
    }
    let rejected = reason(f.owner.close().await);
    cases.insert("hotReadyFailure".into(), f.facts(json!([ready, rejected])));
    let f = Case::new();
    let invalid = BackendFailure::object(vec![("toString", BackendFailure::boolean(true))]);
    let thrown = invalid.clone();
    let result = f
        .owner
        .start(move || async move { Err(thrown) })
        .await
        .unwrap_err();
    cases.insert(
        "badProjection".into(),
        f.facts(json!([
            result.message_string(),
            f.owner.state().phase(),
            result.same_value(&invalid)
        ])),
    );
    Value::Object(cases)
}
