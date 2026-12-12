import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/environment/mod.rs'; s=open(p).read()
def rep(a,b):
    global s
    assert a in s, a[:70]
    s=s.replace(a,b,1)
rep("""    pub cancel: Option<Arc<AtomicBool>>,
}""","""    pub cancel: Option<ExecCancel>,
}

/// An exec's cancellation (`AbortSignal`): `cancel` wakes every exec listening on it at once.
#[derive(Clone, Default)]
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
}""")
rep("""    if options
        .cancel
        .as_ref()
        .is_some_and(|c| c.load(Ordering::SeqCst))
    {""","""    if options.cancel.as_ref().is_some_and(ExecCancel::is_cancelled) {""")
a=s.index("    // The abort listener stays registered until the pipes close (`close`)")
b=s.index("    let status = status?;\n    if let Some(message) = failure.lock()")
s=s[:a]+"""    // The abort listener stays registered until `close` (the child exited and both pipes closed). It waits on the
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
                    drop(cancelled);
                    signal_tree(pid, false);
                    return Some(std::thread::spawn(move || {
                        std::thread::sleep(grace);
                        signal_tree(pid, true);
                    }));
                }
                if closed.load(Ordering::SeqCst) {
                    return None;
                }
                cancelled = condition
                    .wait(cancelled)
                    .unwrap_or_else(|e| e.into_inner());
            }
        })
    });
    let status = child.wait().map_err(|e| e.to_string());
    let out = stdout.join().unwrap_or_default();
    let err = stderr.join().unwrap_or_default();
    // `close`: remove the listener.
    if let Some(cancel) = &options.cancel {
        let _held = cancel.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        closed.store(true, Ordering::SeqCst);
        cancel.0 .1.notify_all();
    }
    // `finally { await escalation }`.
    if let Some(escalation) = watcher.and_then(|w| w.join().ok().flatten()) {
        let _ = escalation.join();
    }
"""+s[b:]
rep("""#[cfg(not(unix))]
fn signal_tree(pid: u32, _kill: bool) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])""","""/// Windows: `child.kill(signal)` terminates the direct child only, as Node does there.
#[cfg(not(unix))]
fn signal_tree(pid: u32, _kill: bool) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])""")
open(p,'w').write(s)
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/environment/tests.rs'; s=open(p).read()
s=s.replace("""    let cancel = Arc::new(AtomicBool::new(false));
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 200,
        cancel: Some(Arc::clone(&cancel)),
        ..ExecOptions::default()
    };
    let setter = Arc::clone(&cancel);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        setter.store(true, Ordering::SeqCst);
    });""","""    let cancel = ExecCancel::new();
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 200,
        cancel: Some(cancel.clone()),
        ..ExecOptions::default()
    };
    let setter = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        setter.cancel();
    });""")
s+='''
// daemon.ts `exec`: the abort listener is removed only at `close`, so a cancellation that lands while the child is
// finishing still fails the exec; a cancellation before the start refuses it.
#[cfg(unix)]
#[test]
fn exec_honours_a_cancellation_until_close() {
    let cancel = ExecCancel::new();
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 10,
        cancel: Some(cancel.clone()),
        ..ExecOptions::default()
    };
    // The child closes its output, then lingers briefly: the cancellation arrives before close.
    let setter = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        setter.cancel();
    });
    let result = exec(&["sh", "-c", "exec >/dev/null 2>&1; sleep 0.3"], &options);
    assert_eq!(result.unwrap_err(), "This operation was aborted");
    assert_eq!(
        exec(&["true"], &options).unwrap_err(),
        "This operation was aborted"
    );
    let fresh = ExecOptions {
        max_bytes: 1024,
        cancel: Some(ExecCancel::new()),
        ..ExecOptions::default()
    };
    assert_eq!(exec(&["true"], &fresh).unwrap().exit_code, Some(0));
}
'''
open(p,'w').write(s)
