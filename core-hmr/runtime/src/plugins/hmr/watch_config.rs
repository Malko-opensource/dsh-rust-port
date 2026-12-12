//! Exact-path watching for live profile patch files outside module roots
//! (packages/boot/hmr/src/watch-config.ts).
//!
//! The original watches the nearest existing parent of the target with
//! Chokidar at the depth of the missing parents and ignores every path that
//! is not the target or one of its ancestors, so sibling files (writer locks)
//! never reach a native watcher. Refresh callbacks run serially: an event
//! marks the registration dirty, and one running loop calls `refresh` until
//! no event arrived during the last call.
//!
//! Backend: Chokidar's polling mode (`usePolling`), one `stat` of the target
//! every `interval` milliseconds (default 100) on the runtime thread, so no
//! foreign thread exists and host state is never touched off the runtime
//! thread. The target itself is polled, which covers additions under parents
//! that were missing at registration. Chokidar's `awaitWriteFinish` runs on
//! top exactly as its `_emit`/`_awaitWriteFinish` do (chokidar 5.0.0
//! index.js:469-652): configuration watches enable it by default (2000 ms
//! stability, 100 ms poll); while a write is pending every event for the path
//! only moves its last-change time. A removal the poll observes runs
//! `_remove` (index.js:709-760), which cancels the pending write: a pending
//! `add` then emits nothing, a pending `change` emits `unlink`, and a later
//! creation starts a new wait. A stability poll that finds the file missing
//! stops polling (index.js:621); the removal the next poll sees cancels it.
//! A delete-and-recreate between two polls is a `change`, so a stability
//! poll that landed in that gap stays stopped, as in Chokidar. Before readiness the
//! initial `add` of an existing target is emitted at once (`ignoreInitial:
//! false`; awaitWriteFinish starts only after `ready`).
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use super::urls::{node_error, resolve};
use crate::plugin_host::BoxFuture;

/// A refresh callback: rebuilds configuration from the current files.
pub type Refresh = Arc<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>;
/// The owning context's `logger.warn`.
pub type Warn = Arc<dyn Fn(String) + Send + Sync>;

/// Chokidar `awaitWriteFinish`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AwaitWriteFinish {
    pub stability_threshold: Duration,
    pub poll_interval: Duration,
}

impl Default for AwaitWriteFinish {
    fn default() -> Self {
        Self { stability_threshold: Duration::from_millis(2000), poll_interval: Duration::from_millis(100) }
    }
}

/// The Chokidar options a configuration watch reads from the HMR config.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchOptions {
    pub await_write_finish: Option<AwaitWriteFinish>,
    /// Polling interval (`interval`, default 100 ms).
    pub interval: Duration,
}

impl Default for WatchOptions {
    fn default() -> Self {
        Self { await_write_finish: Some(AwaitWriteFinish::default()), interval: Duration::from_millis(100) }
    }
}

fn millis(value: Option<&Value>, default: Duration) -> Duration {
    value
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map_or(default, |value| Duration::from_micros((value * 1000.0) as u64))
}

impl WatchOptions {
    /// `{ awaitWriteFinish: true, ...options }` normalized as Chokidar does:
    /// `true` or an object enables it with defaults filled in, anything falsy
    /// disables it.
    pub fn from_config(config: &Value) -> Self {
        let defaults = AwaitWriteFinish::default();
        let await_write_finish = match config.get("awaitWriteFinish") {
            None => Some(defaults),
            Some(Value::Object(options)) => Some(AwaitWriteFinish {
                stability_threshold: millis(options.get("stabilityThreshold"), defaults.stability_threshold),
                poll_interval: millis(options.get("pollInterval"), defaults.poll_interval),
            }),
            Some(value) if crate::profile_tree::truthy(Some(value)) => Some(defaults),
            Some(_) => None,
        };
        Self { await_write_finish, interval: millis(config.get("interval"), Duration::from_millis(100)) }
    }
}

/// The nearest existing ancestor of a configuration path.
#[derive(Debug, PartialEq, Eq)]
pub struct WatchTarget {
    /// The target spelled below the canonical root.
    pub filename: PathBuf,
    pub root: PathBuf,
    /// Missing directory levels between `root` and the target.
    pub depth: usize,
}

/// `findWatchRoot()`: walk up from the target's parent to the first existing
/// directory; a regular file there is an error, as is reaching the
/// filesystem root without finding one.
pub fn find_watch_root(filename: &Path) -> Result<WatchTarget, String> {
    let filename = resolve(filename);
    let mut root = filename.parent().map(Path::to_path_buf).unwrap_or_else(|| filename.clone());
    let mut depth = 0;
    loop {
        let found = std::fs::metadata(&root).map_err(|error| (error.kind(), node_error(&error, "stat", &root)));
        let found = found.and_then(|metadata| {
            if !metadata.is_dir() {
                return Ok(Err(format!("config watch parent is not a directory: {}", root.display())));
            }
            std::fs::canonicalize(&root)
                .map(Ok)
                .map_err(|error| (error.kind(), node_error(&error, "realpath", &root)))
        });
        match found {
            Ok(Ok(canonical)) => {
                let rest = filename.strip_prefix(&root).unwrap_or(&filename);
                return Ok(WatchTarget { filename: canonical.join(rest), root: canonical, depth });
            }
            Ok(Err(not_directory)) => return Err(not_directory),
            Err((kind, message)) => {
                if kind != std::io::ErrorKind::NotFound {
                    return Err(message);
                }
                let parent = root.parent().map(Path::to_path_buf);
                match parent {
                    Some(parent) if parent != root => {
                        root = parent;
                        depth += 1;
                    }
                    _ => return Err(message),
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileEvent {
    Add,
    Change,
    Unlink,
}

/// What a poll reads of the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stat {
    ino: u64,
    size: u64,
    mtime_ns: i128,
}

fn stat(path: &Path) -> std::io::Result<Stat> {
    let metadata = std::fs::metadata(path)?;
    #[cfg(unix)]
    let (ino, mtime_ns) = {
        use std::os::unix::fs::MetadataExt;
        (metadata.ino(), metadata.mtime() as i128 * 1_000_000_000 + metadata.mtime_nsec() as i128)
    };
    #[cfg(not(unix))]
    let (ino, mtime_ns) = (
        0,
        metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |elapsed| elapsed.as_nanos() as i128),
    );
    Ok(Stat { ino, size: metadata.len(), mtime_ns })
}

/// Chokidar's `_pendingWrites` entry.
struct PendingWrite {
    event: FileEvent,
    last_change: Instant,
    /// The size read by the previous stability poll.
    previous: Option<u64>,
    /// When the next stability poll runs; `None` once its stat failed (the
    /// entry then stays and absorbs every later event, as in Chokidar).
    check_at: Option<Instant>,
}

#[derive(Default)]
struct State {
    /// The last polled identity; `None` while the target is missing.
    last: Option<Stat>,
    ready: bool,
    closed: bool,
    pending: Option<PendingWrite>,
    dirty: bool,
    running: bool,
}

struct Shared {
    /// The path as the caller spelled it (diagnostics).
    filename: PathBuf,
    target: WatchTarget,
    options: WatchOptions,
    refresh: Refresh,
    warn: Warn,
    state: Mutex<State>,
    /// `true` while no refresh loop runs.
    idle: tokio::sync::watch::Sender<bool>,
    registrations: Arc<Mutex<HashSet<PathBuf>>>,
    /// Wakes the poller when a new pending write needs its stability poll.
    rescheduled: tokio::sync::Notify,
}

/// One exact configuration watch; [`ExactWatch::close`] disposes it.
pub struct ExactWatch {
    shared: Arc<Shared>,
    poller: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl Shared {
    /// Chokidar `_emit` for one observed event of the target.
    fn observe(self: &Arc<Self>, event: FileEvent) {
        let now = Instant::now();
        let emit = {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                return;
            }
            let ready = state.ready;
            match (&self.options.await_write_finish, state.pending.as_mut()) {
                (Some(_), Some(pending)) => {
                    if !super::mutant(5) { pending.last_change = now; }
                    false
                }
                (Some(awf), None) if event != FileEvent::Unlink && ready => {
                    state.pending = Some(PendingWrite {
                        event,
                        last_change: now,
                        previous: None,
                        check_at: Some(now + awf.poll_interval),
                    });
                    self.rescheduled.notify_one();
                    false
                }
                // Chokidar throttles bare `change` events to one per 50 ms;
                // the 100 ms poll can never deliver two within that window.
                _ => true,
            }
        };
        if emit {
            self.changed(event);
        }
    }

    /// Chokidar `_remove` for the target (index.js:709-760): a write still
    /// waiting to stabilize is cancelled; a pending `add` then emits nothing,
    /// anything else emits `unlink`. A later creation starts a new wait.
    fn removed(self: &Arc<Self>) {
        let emit = {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                return;
            }
            match (self.options.await_write_finish, state.pending.take()) {
                (Some(_), Some(pending)) => if super::mutant(17) { state.pending = Some(pending); false } else { pending.event != FileEvent::Add },
                _ => true,
            }
        };
        if emit {
            self.changed(FileEvent::Unlink);
        }
    }

    /// The pending write's due stability poll.
    fn check_pending(self: &Arc<Self>) {
        let Some(awf) = self.options.await_write_finish else { return };
        let now = Instant::now();
        let read = stat(&self.target.filename);
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return;
        }
        let Some(pending) = state.pending.as_mut() else { return };
        let current = match read {
            Ok(current) => current,
            Err(error) => {
                pending.check_at = None;
                drop(state);
                if error.kind() != std::io::ErrorKind::NotFound {
                    (self.warn)(node_error(&error, "stat", &self.target.filename));
                }
                return;
            }
        };
        if pending.previous.is_some_and(|previous| previous != current.size) {
            pending.last_change = now;
        }
        if now.duration_since(pending.last_change) >= awf.stability_threshold {
            let event = pending.event;
            state.pending = None;
            drop(state);
            self.changed(event);
        } else {
            pending.previous = Some(current.size);
            pending.check_at = Some(now + awf.poll_interval);
        }
    }

    /// One poll of the target: an addition, change or removal since the last.
    fn poll(self: &Arc<Self>) {
        let current = stat(&self.target.filename).ok();
        let event = {
            let mut state = self.state.lock().unwrap();
            let previous = std::mem::replace(&mut state.last, current);
            match (previous, current) {
                (None, Some(_)) => Some(FileEvent::Add),
                (Some(_), None) => Some(FileEvent::Unlink),
                (Some(previous), Some(current)) if previous != current => Some(FileEvent::Change),
                _ => None,
            }
        };
        match event {
            Some(FileEvent::Unlink) => self.removed(),
            Some(event) => self.observe(event),
            None => {}
        }
    }

    fn awf_due(&self) -> Option<Instant> {
        self.state.lock().unwrap().pending.as_ref().and_then(|pending| pending.check_at)
    }

    /// `onChange` of watch-config.ts: mark dirty and run the serial loop.
    fn changed(self: &Arc<Self>, _event: FileEvent) {
        {
            let mut state = self.state.lock().unwrap();
            state.dirty = true;
            if state.running && !super::mutant(4) {
                return;
            }
            state.running = true;
            state.dirty = false;
        }
        self.idle.send_replace(false);
        // The loop is an async function called at once: its first refresh
        // starts (and takes its queue position) before this returns.
        let mut first = Some((self.refresh)());
        let shared = self.clone();
        crate::plugin_host::Invocation::spawn(async move {
            loop {
                let refresh = match first.take() {
                    Some(refresh) => refresh,
                    None => {
                        let mut state = shared.state.lock().unwrap();
                        if !state.dirty {
                            state.running = false;
                            break;
                        }
                        state.dirty = false;
                        drop(state);
                        (shared.refresh)()
                    }
                };
                if let Err(error) = refresh.await {
                    (shared.warn)(format!("config reload at {} failed", shared.filename.display()));
                    (shared.warn)(error);
                }
            }
            shared.idle.send_replace(true);
        });
    }
}

impl ExactWatch {
    /// `watchConfig()`: start watching `filename`. `registrations` is the
    /// owner's set of registered canonical targets.
    pub fn start(
        filename: &Path,
        options: WatchOptions,
        refresh: Refresh,
        warn: Warn,
        registrations: Arc<Mutex<HashSet<PathBuf>>>,
    ) -> Result<ExactWatch, String> {
        let target = find_watch_root(filename)?;
        {
            let mut registered = registrations.lock().unwrap();
            if registered.contains(&target.filename) {
                return Err(format!("config path already registered: {}", filename.display()));
            }
            registered.insert(target.filename.clone());
        }
        let shared = Arc::new(Shared {
            filename: filename.to_path_buf(),
            target,
            options,
            refresh,
            warn,
            state: Mutex::default(),
            idle: tokio::sync::watch::channel(true).0,
            registrations,
            rescheduled: tokio::sync::Notify::new(),
        });
        // Initial scan (`ignoreInitial: false`): an existing target is added
        // before `ready`, so its refresh starts at once.
        if super::mutant(11) { shared.state.lock().unwrap().ready = true; }
        shared.poll();
        shared.state.lock().unwrap().ready = true;
        let interval = shared.options.interval.max(Duration::from_millis(1));
        let poller = {
            let shared = shared.clone();
            tokio::spawn(async move {
                let mut next_poll = Instant::now() + interval;
                loop {
                    let due = shared.awf_due();
                    let wake = due.map_or(next_poll, |due| due.min(next_poll));
                    tokio::select! {
                        _ = tokio::time::sleep_until(wake) => {}
                        _ = shared.rescheduled.notified() => continue,
                    }
                    let now = Instant::now();
                    if now >= next_poll {
                        shared.poll();
                        next_poll = now + interval;
                    }
                    if shared.awf_due().is_some_and(|due| due <= Instant::now()) {
                        shared.check_pending();
                    }
                }
            })
        };
        Ok(ExactWatch { shared, poller: Mutex::new(Some(poller)) })
    }

    /// The canonical target this watch registered.
    pub fn target(&self) -> &Path {
        &self.shared.target.filename
    }

    /// Close the watcher, release the registration and, unless the caller
    /// runs inside the refresh being removed, wait for the running refresh.
    pub async fn close(&self, in_transaction: bool) {
        self.close_now();
        if !in_transaction && !super::mutant(13) {
            let mut idle = self.shared.idle.subscribe();
            let _ = idle.wait_for(|idle| *idle).await;
        }
    }

    /// Stop the watcher and release the registration without waiting.
    pub fn close_now(&self) {
        self.shared.state.lock().unwrap().closed = true;
        if let Some(poller) = self.poller.lock().unwrap().take() {
            poller.abort();
        }
        self.shared.registrations.lock().unwrap().remove(&self.shared.target.filename);
    }

    /// Deliver an event as the watcher would (tests drive the state machine
    /// without the filesystem, as the original specs emit on the watcher).
    #[cfg(test)]
    pub(super) fn emit(&self, event: FileEvent) {
        match event {
            FileEvent::Unlink => self.shared.removed(),
            other => self.shared.observe(other),
        }
    }
}

impl Drop for ExactWatch {
    fn drop(&mut self) {
        if let Some(poller) = self.poller.lock().unwrap().take() {
            poller.abort();
        }
    }
}
