//! `LocalFileSystem.watch` off Windows: chokidar (`watch(root, { ignoreInitial:
//! true, depth: 0, ignored })`, which runs on Node `fs.watch`) over the
//! `notify` crate's native backend (FSEvents, inotify, kqueue). Windows keeps
//! the native chokidar emulation in `crate::local_watch`.
//!
//! Shape kept from the original:
//! - the watched root is the target directory, or the file's parent;
//! - depth 0: the root and its direct entries, never deeper;
//! - a directory target invalidates on any entry event, a file target only on
//!   events naming the file itself;
//! - a missing root watches nothing (chokidar's fallback is ignored by the
//!   file filter), as the Windows emulation does;
//! - every backend error is reported through `changed(error)`.
//!
//! Event names (`add`, `change`, `unlink`, ...) are not part of the callback,
//! so they are not reconstructed; read-only access events never invalidate.
//!
//! Close is awaited as chokidar's `close()` is: when it returns, no callback
//! is running, none follows, and the backend has released the native watch.
//! Dropping a `notify` watcher promises neither (inotify's destructor only
//! queues its shutdown), so a [`Gate`] stops the callbacks and a [`Released`]
//! guard inside the handler reports the backend's release: every backend
//! drops its handler only after it removed its watches (inotify: after the
//! descriptor is closed; FSEvents: when its stream is released).
//!
//! The backend's destructor runs on a helper thread, never on the backend's
//! own event thread (FSEvents joins its run-loop thread). A callback that
//! closes its own watch is on that thread: its close returns once admission
//! is shut, and the native release completes after the callback returns
//! (known difference: the original's close promise can still be awaited
//! there; a synchronous close cannot wait for its own caller).
use super::service::{FsError, FsErrorCode, WatchCallback, WatchClose};
use notify::{EventKind, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, ThreadId};

/// Admission of backend callbacks: closed once, it admits none, and closing
/// waits for the callbacks already running (except one on the closing thread,
/// which is the caller itself).
#[derive(Default)]
struct Gate {
    state: Mutex<GateState>,
    settled: Condvar,
}

#[derive(Default)]
struct GateState {
    closed: bool,
    running: Vec<ThreadId>,
}

impl Gate {
    /// Run one callback unless the gate is closed.
    fn run(&self, callback: impl FnOnce()) {
        let me = thread::current().id();
        {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                return;
            }
            state.running.push(me);
        }
        struct Leave<'a>(&'a Gate, ThreadId);
        impl Drop for Leave<'_> {
            fn drop(&mut self) {
                let mut state = self.0.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                if let Some(at) = state.running.iter().position(|id| *id == self.1) {
                    state.running.remove(at);
                }
                self.0.settled.notify_all();
            }
        }
        let _leave = Leave(self, me);
        callback();
    }

    /// Admit no further callback and wait for the running ones; true when
    /// the caller is itself a running callback.
    fn close(&self) -> bool {
        let me = thread::current().id();
        let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        state.closed = true;
        while state.running.iter().any(|id| *id != me) {
            state = self.settled.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        state.running.contains(&me)
    }
}

/// Dropped with the backend's event handler: the backend released its watch.
/// It also holds the handler's reference to the change callback and lets go
/// of it before signalling, so when close returns the backend holds nothing
/// of the caller's (a separate capture could drop after the signal).
struct Released {
    report: Option<WatchCallback>,
    _signal: std::sync::mpsc::Sender<()>,
}

impl Released {
    fn report(&self, error: Option<String>) {
        if let Some(report) = &self.report {
            report(error);
        }
    }
}

impl Drop for Released {
    fn drop(&mut self) {
        // Runs before the fields drop: the callback goes, then the signal.
        self.report.take();
    }
}

/// The forms a backend may report one path in: as given, and canonical
/// (FSEvents reports real paths, e.g. `/private/var/...` for `/var/...`).
fn forms(path: &Path) -> Vec<PathBuf> {
    let mut forms = vec![path.to_owned()];
    if let Ok(real) = std::fs::canonicalize(path) {
        if real != path {
            forms.push(real);
        }
    } else if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        // A missing file: canonicalize its parent.
        if let Ok(real) = std::fs::canonicalize(parent) {
            let real = real.join(name);
            if real != path {
                forms.push(real);
            }
        }
    }
    forms
}

/// Whether one reported entry invalidates the watch (`ignored` + the `all` filter).
fn relevant(directory: bool, roots: &[PathBuf], targets: &[PathBuf], entry: &Path) -> bool {
    if directory {
        roots.iter().any(|root| entry == root || entry.parent() == Some(root.as_path()))
    } else {
        targets.iter().any(|target| entry == target)
    }
}

/// Start watching; returns after the backend watch is installed.
pub fn open(path: &str, directory: bool, changed: WatchCallback) -> Result<WatchClose, FsError> {
    let path = PathBuf::from(path);
    let root = if directory {
        path.clone()
    } else {
        path.parent().map_or_else(|| path.clone(), Path::to_path_buf)
    };
    if !root.is_dir() {
        return Ok(Box::new(|| Ok(())));
    }
    let roots = forms(&root);
    let targets = forms(&path);
    let gate = Arc::new(Gate::default());
    let admitted = gate.clone();
    let (release, released) = std::sync::mpsc::channel();
    let release = Released { report: Some(changed.clone()), _signal: release };
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        let _ = &release;
        match result {
        Ok(event) => {
            if matches!(event.kind, EventKind::Access(_)) {
                return;
            }
            if event.paths.iter().any(|entry| relevant(directory, &roots, &targets, entry)) {
                admitted.run(|| release.report(None));
            }
        }
        Err(error) => admitted.run(|| release.report(Some(error.to_string()))),
        }
    })
    .map_err(|error| FsError::new(error.to_string(), FsErrorCode::IoError))?;
    if let Err(error) = watcher.watch(&root, RecursiveMode::NonRecursive) {
        let message = error.to_string();
        changed(Some(message.clone()));
        return Err(FsError::new(message, FsErrorCode::IoError));
    }
    Ok(Box::new(move || {
        let reentrant = gate.close();
        let dropper = thread::spawn(move || drop(watcher));
        if reentrant {
            // This thread is the backend's event thread: its teardown
            // finishes after this callback returns.
            return Ok(());
        }
        let _ = dropper.join();
        // Ok or disconnected: either way the handler (and guard) is gone.
        let _ = released.recv();
        Ok(())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    fn scratch_dir(prefix: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::Builder::new().prefix(prefix).tempdir_in(crate::plugins::fs::test_scratch()).unwrap();
        let path = dunce::canonicalize(dir.path()).unwrap();
        (dir, path)
    }

    /// watch.spec.ts: the returned close awaits the native watcher's
    /// closure. The backend holds the handler (and its callback) until it
    /// released the watch; when close returns, only the caller's reference
    /// to the callback is left.
    #[test]
    fn close_returns_after_the_backend_released_the_watch() {
        let (_dir, root) = scratch_dir("watch-release-");
        for _ in 0..5 {
            let changed: WatchCallback = Arc::new(|_| {});
            let close = open(&root.to_string_lossy(), true, changed.clone()).unwrap();
            assert_eq!(Arc::strong_count(&changed), 2);
            close().unwrap();
            assert_eq!(Arc::strong_count(&changed), 1, "close returned before the backend released the watch");
        }
    }

    /// The release guard lets go of the callback before it signals: inotify
    /// drops the handler on its own thread, so a close that wakes on the
    /// signal must find the callback already released (Linux CI saw a strong
    /// count of 2 when the callback was a separate capture).
    #[test]
    fn the_release_signal_follows_the_callback_release() {
        let changed: WatchCallback = Arc::new(|_| {});
        let (signal, released) = mpsc::channel();
        let guard = Released { report: Some(changed.clone()), _signal: signal };
        let dropper = thread::spawn(move || drop(guard));
        let _ = released.recv();
        assert_eq!(Arc::strong_count(&changed), 1, "signalled before the callback was released");
        dropper.join().unwrap();
    }

    /// A change callback that closes its own watch through the real close
    /// handle returns (FSEvents' teardown joins the very thread the callback
    /// runs on), and the watch reports nothing afterwards.
    #[test]
    fn a_callback_can_close_its_own_watch() {
        let (_dir, root) = scratch_dir("watch-self-close-");
        let slot: Arc<Mutex<Option<WatchClose>>> = Arc::new(Mutex::new(None));
        let (done_tx, done) = mpsc::channel();
        let done_tx = Mutex::new(done_tx);
        let own = slot.clone();
        let changed: WatchCallback = Arc::new(move |_| {
            let close = own.lock().unwrap().take();
            let result = close.map(|close| close());
            let _ = done_tx.lock().unwrap().send(result);
        });
        *slot.lock().unwrap() = Some(open(&root.to_string_lossy(), true, changed.clone()).unwrap());
        let mut closed = None;
        for round in 0..50 {
            std::fs::write(root.join(format!("touch-{round}")), "x").unwrap();
            if let Ok(result) = done.recv_timeout(Duration::from_millis(200)) {
                closed = result;
                break;
            }
        }
        assert_eq!(closed, Some(Ok(())), "the callback's own close did not return");
        // The backend lets go of the handler once the callback has returned.
        for _ in 0..100 {
            if Arc::strong_count(&changed) == 1 {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(Arc::strong_count(&changed), 1);
        assert!(done.try_recv().is_err(), "a callback ran after close");
    }

    /// Close returns only after a running callback finished, and no callback
    /// runs after it; a callback that closes its own watch does not deadlock.
    #[test]
    fn close_waits_for_running_callbacks() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::mpsc;
        use std::time::Duration;
        let gate = Arc::new(Gate::default());
        let calls = Arc::new(AtomicUsize::new(0));
        let (entered_tx, entered) = mpsc::channel();
        let (release_tx, release) = mpsc::channel::<()>();
        let running = {
            let (gate, calls) = (gate.clone(), calls.clone());
            thread::spawn(move || {
                gate.run(|| {
                    entered_tx.send(()).unwrap();
                    release.recv().unwrap();
                    calls.fetch_add(1, Ordering::SeqCst);
                })
            })
        };
        entered.recv().unwrap();
        let (closed_tx, closed) = mpsc::channel();
        let closer = {
            let gate = gate.clone();
            thread::spawn(move || {
                gate.close();
                closed_tx.send(()).unwrap();
            })
        };
        assert!(closed.recv_timeout(Duration::from_millis(200)).is_err(), "close returned while a callback ran");
        release_tx.send(()).unwrap();
        closed.recv_timeout(Duration::from_secs(5)).expect("close settles");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        gate.run(|| {
            calls.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(calls.load(Ordering::SeqCst), 1, "no callback after close");
        running.join().unwrap();
        closer.join().unwrap();
        let inner = Arc::new(Gate::default());
        let reentrant = inner.clone();
        inner.run(move || {
            assert!(reentrant.close(), "a callback's close is reentrant");
        });
    }

    #[test]
    fn depth_zero_and_the_file_filter() {
        let root = vec![PathBuf::from("/w")];
        let file = vec![PathBuf::from("/w/selected")];
        assert!(relevant(true, &root, &file, Path::new("/w")));
        assert!(relevant(true, &root, &file, Path::new("/w/child")));
        assert!(!relevant(true, &root, &file, Path::new("/w/child/deeper")));
        assert!(relevant(false, &root, &file, Path::new("/w/selected")));
        assert!(!relevant(false, &root, &file, Path::new("/w/Selected")));
        assert!(!relevant(false, &root, &file, Path::new("/w")));
    }
}
