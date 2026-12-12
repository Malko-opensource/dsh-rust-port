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
//! is running and none follows. Dropping a `notify` watcher does not promise
//! that (inotify's destructor only queues its shutdown), so a [`Gate`] does.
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

    /// Admit no further callback and wait for the running ones.
    fn close(&self) {
        let me = thread::current().id();
        let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        state.closed = true;
        while state.running.iter().any(|id| *id != me) {
            state = self.settled.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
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
    let report = changed.clone();
    let gate = Arc::new(Gate::default());
    let admitted = gate.clone();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| match result {
        Ok(event) => {
            if matches!(event.kind, EventKind::Access(_)) {
                return;
            }
            if event.paths.iter().any(|entry| relevant(directory, &roots, &targets, entry)) {
                admitted.run(|| report(None));
            }
        }
        Err(error) => admitted.run(|| report(Some(error.to_string()))),
    })
    .map_err(|error| FsError::new(error.to_string(), FsErrorCode::IoError))?;
    if let Err(error) = watcher.watch(&root, RecursiveMode::NonRecursive) {
        let message = error.to_string();
        changed(Some(message.clone()));
        return Err(FsError::new(message, FsErrorCode::IoError));
    }
    Ok(Box::new(move || {
        gate.close();
        drop(watcher);
        Ok(())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        inner.run(move || reentrant.close());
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
