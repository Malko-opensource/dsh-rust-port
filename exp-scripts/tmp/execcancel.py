import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/environment/mod.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:90],s.count(old))
    s=s.replace(old,new)
rep('''/// An exec's cancellation (`AbortSignal`): `cancel` wakes every exec listening on it at once.
#[derive(Clone, Debug, Default)]
pub struct ExecCancel(Arc<(Mutex<bool>, std::sync::Condvar)>);

impl ExecCancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        let mut cancelled = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        *cancelled = true;
        self.0 .1.notify_all();
    }

    pub fn is_cancelled(&self) -> bool {
        *self.0 .0.lock().unwrap_or_else(|e| e.into_inner())
    }
}''','''/// The reason of an `AbortSignal` aborted without one (`DOMException` `AbortError`).
pub const ABORTED: &str = "This operation was aborted";

/// An exec's cancellation (`AbortSignal`): the first `cancel` sets its reason (the message the exec fails with,
/// `asError(signal.reason)`) and wakes every exec listening on it at once.
#[derive(Clone, Debug, Default)]
pub struct ExecCancel(Arc<(Mutex<Option<String>>, std::sync::Condvar)>);

impl ExecCancel {
    pub fn new() -> Self {
        Self::default()
    }

    /// `controller.abort()`: the default reason.
    pub fn cancel(&self) {
        self.cancel_with(ABORTED);
    }

    /// `controller.abort(reason)` with the reason's message; a later call keeps the first reason.
    pub fn cancel_with(&self, reason: impl Into<String>) {
        let mut slot = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(reason.into());
        }
        self.0 .1.notify_all();
    }

    pub fn is_cancelled(&self) -> bool {
        self.reason().is_some()
    }

    pub fn reason(&self) -> Option<String> {
        self.0 .0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}''')
rep('''    if options
        .cancel
        .as_ref()
        .is_some_and(ExecCancel::is_cancelled)
    {
        return Err("This operation was aborted".into());
    }''','''    // `signal.throwIfAborted()`: an exec started after its run ended rejects with the reason.
    if let Some(reason) = options.cancel.as_ref().and_then(ExecCancel::reason) {
        return Err(reason);
    }''')
rep('''    // The abort listener stays registered until `close` (the child exited and both pipes closed). It waits on the
    // cancellation's condition with the close flag, both changed under the cancellation's lock, so a cancellation
    // before close always fails the exec and none after it does. Its escalation runs on its own timer, so a
    // descendant holding a pipe open is still killed after the grace period.
    let closed = Arc::new(AtomicBool::new(false));
    let watcher = options.cancel.clone().map(|cancel| {
        let closed = Arc::clone(&closed);
        let failure = Arc::clone(&failure);
        let grace = Duration::from_millis(options.kill_grace_ms);
        std::thread::spawn(move || -> Option<std::thread::JoinHandle<()>> {
            let (lock, condition) = &*cancel.0;
            let mut cancelled = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if *cancelled {
                    fail(&failure, "This operation was aborted".into());
                    drop(cancelled);''','''    // The abort listener stays registered until `close` (the child exited and both pipes closed). Which came first,
    // the cancellation or the close, is decided under the cancellation's lock: `close` marks the exec closed only
    // while no reason is set, and the listener honours a close before a reason, so a cancellation before close
    // always fails the exec (with its reason) and none after it does. Its escalation runs on its own timer, so a
    // descendant holding a pipe open is still killed after the grace period.
    let closed = Arc::new(AtomicBool::new(false));
    let watcher = options.cancel.clone().map(|cancel| {
        let closed = Arc::clone(&closed);
        let failure = Arc::clone(&failure);
        let grace = Duration::from_millis(options.kill_grace_ms);
        std::thread::spawn(move || -> Option<std::thread::JoinHandle<()>> {
            let (lock, condition) = &*cancel.0;
            let mut reason = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if closed.load(Ordering::SeqCst) {
                    return None;
                }
                if let Some(message) = reason.clone() {
                    fail(&failure, message);
                    drop(reason);''')
rep('''                if closed.load(Ordering::SeqCst) {
                    return None;
                }
                cancelled = condition.wait(cancelled).unwrap_or_else(|e| e.into_inner());
            }''','''                reason = condition.wait(reason).unwrap_or_else(|e| e.into_inner());
            }''')
rep('''    if let Some(cancel) = &options.cancel {
        let _held = cancel.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        closed.store(true, Ordering::SeqCst);
        cancel.0 .1.notify_all();
    }''','''    if let Some(cancel) = &options.cancel {
        let reason = cancel.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        if reason.is_none() {
            closed.store(true, Ordering::SeqCst);
        }
        cancel.0 .1.notify_all();
    }''')
open(p,'w').write(s)
