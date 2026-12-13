//! After tests/service.spec.ts of packages/terminal/terminal.
use super::*;
use crate::plugin_host::registries::{AgentHandle, AgentStatusKind};
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Owner(String);
impl AgentHandle for Owner {
    fn id(&self) -> String {
        self.0.clone()
    }
    fn header(&self) -> Value {
        serde_json::json!({ "id": self.0 })
    }
    fn cwd(&self) -> String {
        "/work".into()
    }
    fn context(&self) -> Context {
        unreachable!()
    }
    fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        unreachable!()
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, _: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        Vec::new()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

struct Op {
    done: watch::Sender<Option<Result<SendResult, TerminalError>>>,
}
impl SendOperation for Op {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, TerminalError>> {
        let mut done = self.done.subscribe();
        Box::pin(async move { done.wait_for(Option::is_some).await.unwrap().clone().unwrap() })
    }
    fn read_output(&self) -> (String, bool) {
        (String::new(), false)
    }
    fn cancel(&self) -> bool {
        false
    }
}

struct Session {
    pid: Option<i64>,
    fail_close: AtomicBool,
    closes: AtomicUsize,
    op: Mutex<Option<Arc<Op>>>,
}
impl BackendSession for Session {
    fn motd(&self) -> String {
        "hello".into()
    }
    fn pid(&self) -> Option<i64> {
        self.pid
    }
    fn start_send(&self, _: SendRequest) -> Result<Arc<dyn SendOperation>, TerminalError> {
        let op = Arc::new(Op { done: watch::channel(None).0 });
        *self.op.lock().unwrap() = Some(op.clone());
        Ok(op)
    }
    fn read(&self, _: ReadRequest) -> Result<ReadResult, TerminalError> {
        Ok(ReadResult { text: "x".into(), total_lines: 1.0, line_begin: 0.0, line_end: 1.0, truncated: false })
    }
    fn signal(&self, _: &str) -> BoxFuture<'static, Result<i64, TerminalError>> {
        Box::pin(async { Ok(7) })
    }
    fn status(&self) -> SessionStatus {
        SessionStatus::Running
    }
    fn close(&self, _: &str) -> BoxFuture<'static, Result<(), TerminalError>> {
        self.closes.fetch_add(1, Ordering::SeqCst);
        let fail = self.fail_close.load(Ordering::SeqCst);
        Box::pin(async move {
            tokio::task::yield_now().await;
            if fail {
                Err(TerminalError::error("close failed"))
            } else {
                Ok(())
            }
        })
    }
}

struct FakeBackend {
    kind: &'static str,
    sessions: Mutex<Vec<Arc<Session>>>,
    gate: Mutex<Option<watch::Receiver<bool>>>,
    fail: Mutex<Option<TerminalError>>,
}
impl Backend for FakeBackend {
    fn r#type(&self) -> String {
        self.kind.into()
    }
    fn spawn(&self, spec: BackendSpawnSpec) -> BoxFuture<'static, Result<Arc<dyn BackendSession>, TerminalError>> {
        let session = Arc::new(Session { pid: (spec.r#type != "nopid").then_some(42), fail_close: AtomicBool::new(false), closes: AtomicUsize::new(0), op: Mutex::default() });
        self.sessions.lock().unwrap().push(session.clone());
        let gate = self.gate.lock().unwrap().clone();
        let fail = self.fail.lock().unwrap().clone();
        Box::pin(async move {
            if let Some(mut gate) = gate {
                let _ = gate.wait_for(|open| *open).await;
            }
            match fail {
                Some(error) => Err(error),
                None => Ok(session as Arc<dyn BackendSession>),
            }
        })
    }
}

fn backend(kind: &'static str) -> Arc<FakeBackend> {
    Arc::new(FakeBackend { kind, sessions: Mutex::default(), gate: Mutex::default(), fail: Mutex::default() })
}

type Disposers = Arc<Mutex<Vec<(String, Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>)>>>;

fn service(live: Arc<Mutex<HashSet<String>>>) -> (Arc<TerminalSessionService>, Disposers) {
    let disposers: Disposers = Arc::default();
    let registered = disposers.clone();
    let service = TerminalSessionService::new(OwnerHooks {
        live: Arc::new(move |owner: &AgentRef| live.lock().unwrap().contains(&owner.id())),
        on_dispose: Arc::new(move |owner: &AgentRef, dispose| registered.lock().unwrap().push((owner.id(), dispose))),
    });
    (service, disposers)
}

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

fn request(kind: &str, name: Option<&str>) -> SpawnRequest {
    SpawnRequest { r#type: kind.into(), name: name.map(String::from), cwd: None }
}

fn code(error: TerminalError) -> String {
    error.code.unwrap_or(error.name)
}

#[test]
fn publishes_after_spawn_fences_owners_and_rejects_conflicts() {
    run(async {
        let live = Arc::new(Mutex::new(HashSet::from(["a".to_string(), "b".to_string()])));
        let (service, disposers) = service(live.clone());
        let bash = backend("bash");
        let registration = service.register_backend(bash.clone()).unwrap();
        assert_eq!(code(service.register_backend(backend("bash")).err().unwrap()), "DUPLICATE_BACKEND");
        assert_eq!(service.register_backend(backend("")).err().unwrap().message, "pty backend type must be non-empty");
        let a: AgentRef = Arc::new(Owner("a".into()));
        let b: AgentRef = Arc::new(Owner("b".into()));
        let ghost: AgentRef = Arc::new(Owner("ghost".into()));
        let spawned = service.spawn(&a, request("bash", Some("dev")), None).await.unwrap();
        assert_eq!(spawned, SessionSnapshot { session_id: "pty-1".into(), name: Some("dev".into()), r#type: "bash".into(), pid: Some(42), status: SessionStatus::Running, motd: Some("hello".into()) });
        assert_eq!(disposers.lock().unwrap().len(), 1, "one owner cleanup per owner");
        service.spawn(&a, request("bash", None), None).await.unwrap();
        assert_eq!(disposers.lock().unwrap().len(), 1);
        assert_eq!(code(service.spawn(&a, request("bash", Some("dev")), None).await.unwrap_err()), "DUPLICATE_NAME");
        assert_eq!(service.spawn(&a, request("bash", Some("")), None).await.unwrap_err().message, "PTY session name must be non-empty");
        assert_eq!(code(service.spawn(&a, request("zsh", None), None).await.unwrap_err()), "NO_BACKEND");
        let not_live = service.spawn(&ghost, request("bash", None), None).await.unwrap_err();
        assert_eq!((not_live.message.as_str(), code(not_live.clone()).as_str()), ("agent \"ghost\" is not the registered PTY owner", "OWNER_NOT_LIVE"));
        assert_eq!(code(service.read(&b, "pty-1", ReadRequest::default()).unwrap_err()), "FOREIGN_SESSION");
        assert_eq!(code(service.read(&a, "pty-9", ReadRequest::default()).unwrap_err()), "NO_SESSION");
        assert_eq!(service.read(&a, "pty-1", ReadRequest::default()).unwrap().text, "x");
        assert_eq!(service.signal(&a, "pty-1", "SIGINT").await.unwrap(), 7);
        let op = service.start_send(&a, "pty-1", SendRequest { text: "ls".into(), submit: true, signal: None }).ok().unwrap();
        assert_eq!(code(service.start_send(&a, "pty-1", SendRequest { text: "ls".into(), submit: true, signal: None }).err().unwrap()), "SEND_ACTIVE");
        bash.sessions.lock().unwrap()[0].op.lock().unwrap().as_ref().unwrap().done.send_replace(Some(Ok(SendResult { viewport: String::new(), wait_reason: WaitReason::InferredIdle, session_status: SessionStatus::Running, truncated: false })));
        op.done().await.unwrap();
        // No yield: the release is ordered before `done` settles for the caller (index.ts:231).
        assert!(service.start_send(&a, "pty-1", SendRequest { text: "ls".into(), submit: true, signal: None }).is_ok(), "a settled send frees the session");
        assert_eq!(service.list(&a).len(), 2);
        assert!(service.list(&b).is_empty());
        assert!(service.has_owner_activity(&a) && !service.has_owner_activity(&b));
        // Kill is idempotent: a joined close reports false, then the id is gone.
        let (first, second) = tokio::join!(service.kill(&a, "pty-1", "model request"), service.kill(&a, "pty-1", "model request"));
        assert_eq!((first.unwrap(), second.unwrap()), (true, false));
        assert_eq!(code(service.kill(&a, "pty-1", "again").await.unwrap_err()), "NO_SESSION");
        // Owner disposal closes the owner's sessions and refuses later spawns.
        let (_, dispose) = disposers.lock().unwrap().remove(0);
        dispose().await;
        assert!(service.list(&a).is_empty());
        assert_eq!(code(service.spawn(&a, request("bash", None), None).await.unwrap_err()), "OWNER_NOT_LIVE");
        registration.dispose();
        assert!(service.list_backends().is_empty());
        let _ = live;
    });
}

#[test]
fn concurrent_names_are_reserved_and_a_spawn_whose_owner_disappears_rolls_back() {
    run(async {
        let live = Arc::new(Mutex::new(HashSet::from(["a".to_string()])));
        let (service, _disposers) = service(live.clone());
        let bash = backend("bash");
        let (open, gate) = watch::channel(false);
        *bash.gate.lock().unwrap() = Some(gate);
        service.register_backend(bash.clone()).unwrap();
        let a: AgentRef = Arc::new(Owner("a".into()));
        let first = service.spawn(&a, request("bash", Some("dev")), None);
        let second = service.spawn(&a, request("bash", Some("dev")), None);
        let mut first = Box::pin(first);
        assert!(futures_poll(&mut first).await.is_none());
        let second = second.await.unwrap_err();
        assert_eq!(second.message, "PTY session name \"dev\" is already being created");
        live.lock().unwrap().clear();
        open.send_replace(true);
        let failed = first.await.unwrap_err();
        assert_eq!(code(failed), "OWNER_NOT_LIVE");
        assert_eq!(bash.sessions.lock().unwrap()[0].closes.load(Ordering::SeqCst), 1, "unpublished session rolled back");
        assert!(!service.has_owner_activity(&a));
    });
}

#[test]
fn caller_cancellation_wins_and_rollback_failures_are_reported() {
    run(async {
        let live = Arc::new(Mutex::new(HashSet::from(["a".to_string()])));
        let (service, _disposers) = service(live.clone());
        let bash = backend("bash");
        service.register_backend(bash.clone()).unwrap();
        let a: AgentRef = Arc::new(Owner("a".into()));
        let (abort, signal) = watch::channel(true);
        assert_eq!(service.spawn(&a, request("bash", None), Some(signal)).await.unwrap_err().name, "AbortError");
        drop(abort);
        *bash.fail.lock().unwrap() = Some(TerminalError::backend_cleanup(TerminalError::error("boom"), TerminalError::error("leak")));
        let failure = service.spawn(&a, request("bash", None), None).await.unwrap_err();
        assert_eq!((failure.name.as_str(), code(failure.clone()).as_str()), ("TerminalBackendCleanupError", "CLEANUP_FAILED"));
        assert!(service.has_owner_activity(&a), "a cleanup failure keeps the reservation for disposal to report");
        let disposal = service.dispose_all().await.unwrap_err();
        assert_eq!(disposal.message, "failed to clean up PTY lifecycle");
        assert_eq!(disposal.errors[0].message, "failed to roll back unpublished PTY setup");
        assert_eq!(disposal.errors[0].errors[0].message, "leak");
        assert_eq!(code(service.spawn(&a, request("bash", None), None).await.unwrap_err()), "SERVICE_DISPOSING");
    });
}

#[test]
fn service_disposal_attempts_every_close_and_aggregates_failures() {
    run(async {
        let live = Arc::new(Mutex::new(HashSet::from(["a".to_string(), "b".to_string()])));
        let (service, _disposers) = service(live);
        let bash = backend("nopid");
        service.register_backend(bash.clone()).unwrap();
        let a: AgentRef = Arc::new(Owner("a".into()));
        let b: AgentRef = Arc::new(Owner("b".into()));
        let spawned = service.spawn(&a, request("nopid", None), None).await.unwrap();
        assert_eq!(spawned.pid, None);
        service.spawn(&b, request("nopid", None), None).await.unwrap();
        bash.sessions.lock().unwrap()[0].fail_close.store(true, Ordering::SeqCst);
        let error = service.dispose_all().await.unwrap_err();
        assert_eq!(error.errors[0].message, "failed to close 1 PTY session(s)");
        assert_eq!(bash.sessions.lock().unwrap()[1].closes.load(Ordering::SeqCst), 1);
        assert_eq!(service.list(&a).len(), 1, "a failed close keeps its record");
        assert!(service.list(&b).is_empty());
        assert!(service.list_backends().is_empty());
    });
}

/// Poll a future once.
async fn futures_poll<F: std::future::Future + Unpin>(future: &mut F) -> Option<F::Output> {
    use std::task::Poll;
    std::future::poll_fn(|cx| match std::pin::Pin::new(&mut *future).poll(cx) {
        Poll::Ready(value) => Poll::Ready(Some(value)),
        Poll::Pending => Poll::Ready(None),
    })
    .await
}
