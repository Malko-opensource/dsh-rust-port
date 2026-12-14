//! `SkillWatchManager` of `@deepseek-ai/dsh-skill-filesystem`: keeps cached
//! skill catalogs fresh by invalidating the provider when a skill root
//! changes on disk.
//!
//! Kept from the original:
//! - roots are retained per owner (`shared:<path>`, `project:<root>`); at most
//!   `watchMaxProjects` project roots stay watched, oldest first out, and an
//!   eviction invalidates once;
//! - an existing root is watched at depth 1 (the root's entries and each
//!   direct child directory's entries); a missing root is followed from its
//!   nearest existing ancestor, one missing segment at a time, by polling
//!   every `watchPollIntervalMs`;
//! - the same relevance rules (`isRelevantWatchEvent`): direct bundle
//!   add/remove, flat `.md` add/change/remove, direct `SKILL.md`
//!   add/change/remove, the root's own removal; `.system` under the user DSH
//!   root is ignored;
//! - file additions and changes wait until the file's size is stable for
//!   `watchStabilityThresholdMs` (Chokidar `awaitWriteFinish`);
//! - relevant events of one batch coalesce into one invalidation; a root
//!   removal, a mode change or a watcher error marks the root unhealthy,
//!   invalidates, and re-opens it; each lookup re-probes the retained root;
//! - `watchUsePolling` polls instead of using native notifications, and
//!   `watchFollowSymlinks: false` keeps a symlinked root unresolved and
//!   treats symlinked entries as files;
//! - startup failures are logged (`skill-filesystem: failed to watch ...`)
//!   and make that lookup incomplete; runtime errors are logged
//!   (`skill-filesystem: watcher for ... failed: ...`);
//! - first-party `write`/`edit` observations (`fs/observed`) invalidate
//!   synchronously when the path could be a skill file of a retained root,
//!   with or without watching.
//!
//! How events are found: native notifications (the `notify` crate off
//! Windows, `crate::local_watch` on Windows) only say that a watched
//! directory changed; the manager then re-reads the root and its direct
//! child directories and compares with the previous reading to name the
//! Chokidar events (`add`, `addDir`, `change`, `unlink`, `unlinkDir`).
//! On macOS the anchor's FSEvents stream is recursive and never re-armed
//! (see `Backend`), and a native root also checks every poll interval that
//! it still exists: FSEvents reports nothing for a batch that removes the
//! watched root (unlinking its last file and then the root, as `rm -rf` of
//! an ancestor does). A directory that gains a watch is re-read once.
//! Known differences: removals are also seen at most one poll interval late
//! in polling mode, as in Chokidar's polling; Chokidar's `atomic`
//! unlink-then-add folding is not reproduced (both forms invalidate); a
//! child directory that cannot be watched is skipped silently.
use crate::plugins::fs::paths;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// `ResolvedWatchConfig`.
#[derive(Clone, Debug)]
pub struct WatchConfig {
    pub enabled: bool,
    pub use_polling: bool,
    pub stability: Duration,
    pub poll: Duration,
    pub max_projects: usize,
    pub follow_symlinks: bool,
}

/// The parts of a `SkillRoot` the watcher reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchRoot {
    pub path: String,
    pub skip_system: bool,
    pub project_root: Option<String>,
}

/// `SkillWatchEvent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchEvent {
    Add,
    AddDir,
    Change,
    Unlink,
    UnlinkDir,
}

/// `RootWatchMode`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Root { anchor: String },
    Ancestor { anchor: String, next: String },
}

/// `containedSegments`.
pub fn contained_segments(root: &str, path: &str) -> Option<Vec<String>> {
    let child = paths::relative(root, path);
    if child.is_empty() {
        return Some(Vec::new());
    }
    let sep = paths::sep();
    if child == ".." || child.starts_with(&format!("..{sep}")) || paths::is_absolute(&child) {
        return None;
    }
    Some(child.split(sep).map(str::to_owned).collect())
}

/// `isRelevantWatchEvent`.
pub fn is_relevant_watch_event(root: &str, skip_system: bool, event: WatchEvent, path: &str) -> bool {
    let Some(segments) = contained_segments(root, path) else {
        return false;
    };
    let directory = matches!(event, WatchEvent::AddDir | WatchEvent::UnlinkDir);
    match segments.as_slice() {
        [] => directory,
        [first, ..] if skip_system && first == ".system" => false,
        [name] => directory || name.ends_with(".md"),
        [_, file] => file == "SKILL.md" && !directory,
        _ => false,
    }
}

/// `isPotentialSkillPath`.
pub fn is_potential_skill_path(root: &str, skip_system: bool, path: &str) -> bool {
    let Some(segments) = contained_segments(root, path) else {
        return false;
    };
    match segments.as_slice() {
        [first, ..] if skip_system && first == ".system" => false,
        [name] => name.ends_with(".md"),
        [_, file] => file == "SKILL.md",
        _ => false,
    }
}

fn absent(error: &std::io::Error) -> bool {
    matches!(crate::plugins::fs::service::errno_code(error), Some("ENOENT" | "ENOTDIR"))
}

fn io_text(error: &std::io::Error, syscall: &str, path: &str) -> String {
    crate::plugins::spill::cleanup::error_text(error, syscall, std::path::Path::new(path))
}

/// `realpath` of an existing directory, in Node's spelling (no `\\?\`).
fn canonical(path: &str) -> Result<String, String> {
    let real = std::fs::canonicalize(path).map_err(|error| io_text(&error, "realpath", path))?;
    let text = real.to_string_lossy().into_owned();
    Ok(if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        local.to_owned()
    } else {
        text
    })
}

/// `resolveRootWatchMode`.
pub fn resolve_root_watch_mode(root: &str, follow_symlinks: bool) -> Result<Mode, String> {
    let mut candidate = root.to_owned();
    loop {
        match std::fs::metadata(&candidate) {
            Ok(info) if info.is_dir() => {
                let preserve_link = candidate == root
                    && !follow_symlinks
                    && std::fs::symlink_metadata(&candidate)
                        .map_err(|error| io_text(&error, "lstat", &candidate))?
                        .file_type()
                        .is_symlink();
                let anchor = if preserve_link { paths::resolve(&[&candidate]) } else { canonical(&candidate)? };
                if candidate == root {
                    return Ok(Mode::Root { anchor });
                }
                let relative = paths::relative(&candidate, root);
                let first = relative.split(paths::sep()).next().unwrap_or_default().to_owned();
                if first.is_empty() {
                    return Ok(Mode::Root { anchor });
                }
                let next = paths::join(&[&anchor, &first]);
                return Ok(Mode::Ancestor { anchor, next });
            }
            Ok(_) => {}
            Err(error) if absent(&error) => {}
            Err(error) => return Err(io_text(&error, "stat", &candidate)),
        }
        let parent = paths::dirname(&candidate);
        if parent == candidate {
            return Ok(Mode::Ancestor { anchor: candidate, next: root.to_owned() });
        }
        candidate = parent;
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Stamp {
    directory: bool,
    size: u64,
    modified: Option<SystemTime>,
}

fn stamp(path: &str, follow: bool) -> Option<Stamp> {
    let info = if follow {
        std::fs::metadata(path).or_else(|_| std::fs::symlink_metadata(path))
    } else {
        std::fs::symlink_metadata(path)
    };
    info.ok().map(|info| Stamp { directory: info.is_dir(), size: info.len(), modified: info.modified().ok() })
}

/// One reading of a root at depth 1.
#[derive(Clone, Debug, Default, PartialEq)]
struct Reading {
    present: bool,
    /// The root directory's own identity (device, inode); `None` when absent
    /// or where the platform has none to offer.
    identity: Option<(u64, u64)>,
    entries: BTreeMap<String, Stamp>,
    /// Direct child directory → its `SKILL.md`.
    skill_files: BTreeMap<String, Option<Stamp>>,
}

/// The identity of the directory at `path` (following links).
fn identity(path: &str) -> Option<(u64, u64)> {
    let info = std::fs::metadata(path).ok().filter(std::fs::Metadata::is_dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((info.dev(), info.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = info;
        None
    }
}

fn read_root(anchor: &str, follow: bool) -> Reading {
    let mut reading = Reading {
        present: std::fs::metadata(anchor).is_ok_and(|info| info.is_dir()),
        identity: identity(anchor),
        ..Reading::default()
    };
    let Ok(entries) = std::fs::read_dir(anchor) else {
        return reading;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = paths::join(&[anchor, &name]);
        let Some(found) = stamp(&path, follow) else { continue };
        if found.directory {
            reading.skill_files.insert(name.clone(), stamp(&paths::join(&[&path, "SKILL.md"]), follow));
        }
        reading.entries.insert(name, found);
    }
    reading
}

fn appeared(found: &Stamp) -> WatchEvent {
    if found.directory {
        WatchEvent::AddDir
    } else {
        WatchEvent::Add
    }
}

fn vanished(found: &Stamp) -> WatchEvent {
    if found.directory {
        WatchEvent::UnlinkDir
    } else {
        WatchEvent::Unlink
    }
}

fn compare(events: &mut Vec<(WatchEvent, String)>, path: String, before: Option<&Stamp>, after: Option<&Stamp>) {
    match (before, after) {
        (None, Some(after)) => events.push((appeared(after), path)),
        (Some(before), None) => events.push((vanished(before), path)),
        (Some(before), Some(after)) if before.directory != after.directory => {
            events.push((vanished(before), path.clone()));
            events.push((appeared(after), path));
        }
        (Some(before), Some(after)) if !after.directory && before != after => events.push((WatchEvent::Change, path)),
        _ => {}
    }
}

/// The Chokidar events between two readings of `anchor`.
fn events_between(anchor: &str, before: &Reading, after: &Reading) -> Vec<(WatchEvent, String)> {
    let mut events = Vec::new();
    // A root replaced in place (removed and recreated, or renamed onto) is a
    // removal followed by an addition: an inotify watch stays on the old
    // directory, so the root must be re-opened (Windows compares the volume
    // and file index the same way).
    let replaced = before.present && after.present && before.identity != after.identity;
    if (before.present && !after.present) || replaced {
        events.push((WatchEvent::UnlinkDir, anchor.to_owned()));
    }
    let names: HashSet<&String> = before.entries.keys().chain(after.entries.keys()).collect();
    let mut names: Vec<&String> = names.into_iter().collect();
    names.sort();
    for name in names {
        let path = paths::join(&[anchor, name]);
        compare(&mut events, path.clone(), before.entries.get(name), after.entries.get(name));
        let old = before.skill_files.get(name).and_then(Option::as_ref);
        let new = after.skill_files.get(name).and_then(Option::as_ref);
        compare(&mut events, paths::join(&[&path, "SKILL.md"]), old, new);
    }
    events
}

/// Off macOS the anchor and its child directories share one watcher:
/// inotify adds and removes watches without losing queued events. On macOS
/// `notify`'s FSEvents backend stops its stream and starts a new one "since
/// now" on every `watch`/`unwatch` call, so events that arrive while a child
/// directory is being added or removed are dropped and the catalog can stay
/// stale until the next unrelated change. There the anchor's stream is
/// opened once, recursively (FSEvents is recursive natively; a reread is
/// still depth 1), and is never re-armed; only a child directory that is a
/// symlink (its target may lie outside the anchor) gets a stream of its own.
#[cfg(unix)]
struct Backend {
    watcher: notify::RecommendedWatcher,
    /// Child directories watched besides the anchor: `None` on the shared
    /// watcher, `Some` with a watcher of their own.
    children: HashMap<String, Option<notify::RecommendedWatcher>>,
}

#[cfg(windows)]
struct Backend {
    watches: HashMap<String, crate::local_watch::LocalWatch>,
}

#[cfg(not(any(unix, windows)))]
struct Backend;

struct Active {
    generation: u64,
    mode: Mode,
    reading: Reading,
    backend: Option<Backend>,
}

struct Watched {
    root: WatchRoot,
    active: Option<Active>,
    unhealthy: bool,
}

enum Message {
    Ensure(WatchRoot, mpsc::Sender<Result<(), String>>),
    Release(String),
    Changed(String, u64),
    Failed(String, u64, String),
    Dispose(mpsc::Sender<()>),
}

struct Shared {
    config: WatchConfig,
    /// The runtime the manager was made on: invalidations are posted to it
    /// (thread policy: host state only on the runtime thread).
    runtime: Option<tokio::runtime::Handle>,
    invalidate: Box<dyn Fn() + Send + Sync>,
    warn: Box<dyn Fn(String) + Send + Sync>,
    closing: AtomicBool,
    generations: AtomicU64,
}

#[derive(Default)]
struct Book {
    /// Retained roots by path, with their owners, in retention order.
    roots: Vec<(WatchRoot, HashSet<String>)>,
    /// Project roots in observation order (oldest first).
    projects: Vec<(String, Vec<String>)>,
}

impl Book {
    fn retain(&mut self, root: &WatchRoot, owner: &str) {
        match self.roots.iter_mut().find(|(retained, _)| retained.path == root.path) {
            Some((_, owners)) => {
                owners.insert(owner.to_owned());
            }
            None => self.roots.push((root.clone(), HashSet::from([owner.to_owned()]))),
        }
    }

    /// `true` when the root lost its last owner.
    fn release(&mut self, path: &str, owner: &str) -> bool {
        let Some(index) = self.roots.iter().position(|(root, _)| root.path == path) else {
            return false;
        };
        self.roots[index].1.remove(owner);
        if self.roots[index].1.is_empty() {
            self.roots.remove(index);
            return true;
        }
        false
    }
}

/// `SkillWatchManager`.
pub struct WatchManager {
    shared: Arc<Shared>,
    book: Mutex<Book>,
    worker: Mutex<Option<(mpsc::Sender<Message>, std::thread::JoinHandle<()>)>>,
}

impl WatchManager {
    pub fn new(
        config: WatchConfig,
        invalidate: impl Fn() + Send + Sync + 'static,
        warn: impl Fn(String) + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            shared: Arc::new(Shared {
                config,
                runtime: tokio::runtime::Handle::try_current().ok(),
                invalidate: Box::new(invalidate),
                warn: Box::new(warn),
                closing: AtomicBool::new(false),
                generations: AtomicU64::new(0),
            }),
            book: Mutex::default(),
            worker: Mutex::new(None),
        })
    }

    fn sender(&self) -> Option<mpsc::Sender<Message>> {
        if !self.shared.config.enabled || self.shared.closing.load(Ordering::SeqCst) {
            return None;
        }
        let mut worker = self.worker.lock().unwrap();
        if worker.is_none() {
            let (sender, receiver) = mpsc::channel();
            let shared = self.shared.clone();
            let own = sender.clone();
            let handle = std::thread::Builder::new()
                .name("skill-filesystem watcher".into())
                .spawn(move || Worker { shared, sender: own, roots: HashMap::new(), pending: HashMap::new(), queued: false }.run(receiver))
                .ok()?;
            *worker = Some((sender, handle));
        }
        worker.as_ref().map(|(sender, _)| sender.clone())
    }

    /// `observeRoots`: retain this lookup's roots and make sure each is
    /// watched; an error when a watcher could not be started.
    pub fn observe_roots(&self, roots: &[WatchRoot]) -> Result<(), String> {
        if self.shared.closing.load(Ordering::SeqCst) {
            return Ok(());
        }
        let mut ensure: Vec<WatchRoot> = Vec::new();
        let mut released: Vec<String> = Vec::new();
        let mut evicted = false;
        {
            let mut book = self.book.lock().unwrap();
            let mut projects: Vec<(String, Vec<&WatchRoot>)> = Vec::new();
            for root in roots {
                match &root.project_root {
                    None => {
                        book.retain(root, &format!("shared:{}", root.path));
                        ensure.push(root.clone());
                    }
                    Some(project) => match projects.iter_mut().find(|(p, _)| p == project) {
                        Some((_, grouped)) => grouped.push(root),
                        None => projects.push((project.clone(), vec![root])),
                    },
                }
            }
            for (project, grouped) in projects {
                let owner = format!("project:{project}");
                book.projects.retain(|(p, _)| *p != project);
                let mut paths: Vec<String> = Vec::new();
                for root in &grouped {
                    if !paths.contains(&root.path) {
                        paths.push(root.path.clone());
                    }
                }
                book.projects.push((project, paths));
                for root in grouped {
                    book.retain(root, &owner);
                    ensure.push(root.clone());
                }
            }
            while book.projects.len() > self.shared.config.max_projects {
                let (project, paths) = book.projects.remove(0);
                let owner = format!("project:{project}");
                for path in paths {
                    if book.release(&path, &owner) {
                        released.push(path);
                    }
                }
                evicted = true;
            }
        }
        if let Some(sender) = self.sender() {
            for path in released {
                let _ = sender.send(Message::Release(path));
            }
            let mut replies = Vec::new();
            for root in ensure {
                let (reply, receive) = mpsc::channel();
                if sender.send(Message::Ensure(root, reply)).is_ok() {
                    replies.push(receive);
                }
            }
            let mut failure = None;
            for receive in replies {
                if let Ok(Err(error)) = receive.recv() {
                    failure.get_or_insert(error);
                }
            }
            if let Some(error) = failure {
                return Err(error);
            }
        }
        if evicted {
            (self.shared.invalidate)();
        }
        Ok(())
    }

    /// `observeHostMutation`.
    pub fn observe_host_mutation(&self, path: &str) {
        if self.shared.closing.load(Ordering::SeqCst) {
            return;
        }
        let normalized = paths::resolve(&[path]);
        let relevant = self
            .book
            .lock()
            .unwrap()
            .roots
            .iter()
            .any(|(root, _)| is_potential_skill_path(&root.path, root.skip_system, &normalized));
        if relevant {
            (self.shared.invalidate)();
        }
    }

    /// `dispose`: close every watcher; later calls do nothing.
    pub fn dispose(&self) {
        self.shared.closing.store(true, Ordering::SeqCst);
        {
            let mut book = self.book.lock().unwrap();
            book.roots.clear();
            book.projects.clear();
        }
        let worker = self.worker.lock().unwrap().take();
        if let Some((sender, handle)) = worker {
            if handle.thread().id() == std::thread::current().id() {
                // Disposed from a callback on the watcher thread itself: it
                // stops after the current message.
                let (reply, _) = mpsc::channel();
                let _ = sender.send(Message::Dispose(reply));
                return;
            }
            let (reply, done) = mpsc::channel();
            if sender.send(Message::Dispose(reply)).is_ok() {
                let _ = done.recv();
            }
            let _ = handle.join();
        }
    }

    /// The retained root paths (tests).
    pub fn retained(&self) -> Vec<String> {
        self.book.lock().unwrap().roots.iter().map(|(root, _)| root.path.clone()).collect()
    }
}

struct Pending {
    root: String,
    event: WatchEvent,
    size: Option<u64>,
    since: Instant,
}

struct Worker {
    shared: Arc<Shared>,
    sender: mpsc::Sender<Message>,
    roots: HashMap<String, Watched>,
    /// Files waiting for a stable size, by path.
    pending: HashMap<String, Pending>,
    queued: bool,
}

impl Worker {
    fn run(mut self, receiver: mpsc::Receiver<Message>) {
        let mut last_tick = Instant::now();
        let mut backlog: std::collections::VecDeque<Message> = std::collections::VecDeque::new();
        loop {
            let message = if let Some(message) = backlog.pop_front() {
                Some(message)
            } else if self.needs_ticks() {
                let wait = self.shared.config.poll.saturating_sub(last_tick.elapsed());
                match receiver.recv_timeout(wait) {
                    Ok(message) => Some(message),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match receiver.recv() {
                    Ok(message) => Some(message),
                    Err(_) => break,
                }
            };
            match message {
                Some(Message::Dispose(reply)) => {
                    self.close_all();
                    let _ = reply.send(());
                    return;
                }
                Some(Message::Ensure(root, reply)) => {
                    let _ = reply.send(self.ensure(root));
                }
                Some(Message::Release(path)) => {
                    if let Some(mut watched) = self.roots.remove(&path) {
                        self.close(&mut watched);
                    }
                }
                Some(Message::Changed(path, generation)) => {
                    // A notification per event (a recursive macOS stream can
                    // send many): the ones already queued for this root
                    // happened before the re-read below, so it covers them.
                    while let Ok(next) = receiver.try_recv() {
                        if !matches!(&next, Message::Changed(other, g) if *other == path && *g == generation) {
                            backlog.push_back(next);
                        }
                    }
                    self.changed(&path, generation);
                }
                Some(Message::Failed(path, generation, error)) => {
                    if self.current(&path, generation) {
                        self.failed(&path, &error);
                    }
                }
                None => {}
            }
            if self.needs_ticks() && last_tick.elapsed() >= self.shared.config.poll {
                last_tick = Instant::now();
                self.tick();
            }
            self.flush();
        }
        self.close_all();
    }

    fn closing(&self) -> bool {
        self.shared.closing.load(Ordering::SeqCst)
    }

    fn needs_ticks(&self) -> bool {
        !self.pending.is_empty()
            || self.roots.values().any(|watched| match &watched.active {
                Some(active) => matches!(active.mode, Mode::Ancestor { .. }) || active.backend.is_none() || cfg!(target_os = "macos"),
                None => false,
            })
    }

    fn queue_invalidation(&mut self) {
        self.queued = true;
    }

    /// One queued invalidation, posted to the runtime thread: it touches
    /// host state (the registry, then `skills/change` listeners), which the
    /// thread policy keeps off this thread, and a listener that looks the
    /// catalog up again reaches `observe_roots`, which waits for this
    /// thread. The original likewise runs it on the event loop, never inside
    /// the watcher callback. Without a runtime (a manager made outside one)
    /// it runs here, as before.
    fn flush(&mut self) {
        if std::mem::take(&mut self.queued) && !self.closing() {
            match &self.shared.runtime {
                Some(runtime) => {
                    let shared = self.shared.clone();
                    runtime.spawn(async move {
                        if !shared.closing.load(Ordering::SeqCst) {
                            (shared.invalidate)();
                        }
                    });
                }
                None => (self.shared.invalidate)(),
            }
        }
    }

    fn current(&self, path: &str, generation: u64) -> bool {
        !self.closing()
            && self.roots.get(path).and_then(|watched| watched.active.as_ref()).is_some_and(|active| active.generation == generation)
    }

    fn close(&mut self, watched: &mut Watched) {
        if let Some(active) = watched.active.take() {
            self.pending.retain(|_, pending| pending.root != watched.root.path);
            drop_backend(active.backend);
        }
    }

    fn close_all(&mut self) {
        let roots: Vec<Watched> = self.roots.drain().map(|(_, watched)| watched).collect();
        for mut watched in roots {
            self.close(&mut watched);
        }
    }

    /// `ensureCurrentWatcher`.
    fn ensure(&mut self, root: WatchRoot) -> Result<(), String> {
        if self.closing() {
            return Ok(());
        }
        let path = root.path.clone();
        let watched = self.roots.entry(path.clone()).or_insert(Watched { root, active: None, unhealthy: true });
        if let (Some(active), false) = (&watched.active, watched.unhealthy) {
            let current = resolve_root_watch_mode(&path, self.shared.config.follow_symlinks)?;
            if current == active.mode {
                return Ok(());
            }
        }
        self.replace(&path)
    }

    /// `replaceWatcher` + `openStableWatcher`.
    fn replace(&mut self, path: &str) -> Result<(), String> {
        let Some(mut watched) = self.roots.remove(path) else {
            return Ok(());
        };
        self.close(&mut watched);
        let result = self.open_stable(&watched.root.path);
        match result {
            Ok(active) => {
                watched.active = Some(active);
                watched.unhealthy = false;
                self.roots.insert(path.to_owned(), watched);
                Ok(())
            }
            Err(error) => {
                watched.unhealthy = true;
                if !self.closing() {
                    (self.shared.warn)(format!("skill-filesystem: failed to watch {path}: {error}"));
                }
                self.roots.insert(path.to_owned(), watched);
                Err(error)
            }
        }
    }

    fn open_stable(&mut self, path: &str) -> Result<Active, String> {
        let follow = self.shared.config.follow_symlinks;
        loop {
            let mode = resolve_root_watch_mode(path, follow)?;
            let active = self.open(path, mode.clone())?;
            if resolve_root_watch_mode(path, follow)? == mode {
                return Ok(active);
            }
            drop_backend(active.backend);
        }
    }

    fn open(&mut self, path: &str, mode: Mode) -> Result<Active, String> {
        let generation = self.shared.generations.fetch_add(1, Ordering::SeqCst) + 1;
        let anchor = match &mode {
            Mode::Root { anchor } => Some(anchor.clone()),
            Mode::Ancestor { .. } => None,
        };
        let Some(anchor) = anchor else {
            return Ok(Active { generation, mode, reading: Reading::default(), backend: None });
        };
        let follow = self.shared.config.follow_symlinks;
        if self.shared.config.use_polling {
            let reading = read_root(&anchor, follow);
            return Ok(Active { generation, mode, reading, backend: None });
        }
        let mut backend = open_backend(&self.sender, path, generation, &anchor)?;
        let reading = read_root(&anchor, follow);
        sync_backend(&mut backend, &self.sender, path, generation, &anchor, &reading);
        Ok(Active { generation, mode, reading, backend: Some(backend) })
    }

    /// A native notification for `path`'s root: re-read and name the events.
    fn changed(&mut self, path: &str, generation: u64) {
        if !self.current(path, generation) {
            return;
        }
        self.reread(path);
    }

    fn reread(&mut self, path: &str) {
        let follow = self.shared.config.follow_symlinks;
        let Some(watched) = self.roots.get_mut(path) else { return };
        let Some(active) = watched.active.as_mut() else { return };
        let Mode::Root { anchor } = active.mode.clone() else { return };
        let reading = read_root(&anchor, follow);
        let events = events_between(&anchor, &active.reading, &reading);
        if let Some(backend) = active.backend.as_mut() {
            sync_backend(backend, &self.sender, path, active.generation, &anchor, &reading);
        }
        active.reading = reading;
        let skip_system = watched.root.skip_system;
        let mut rewatch = false;
        for (event, target) in events {
            if matches!(event, WatchEvent::Add | WatchEvent::Change) {
                let size = stamp(&target, follow).map(|found| found.size);
                self.pending
                    .entry(target)
                    .and_modify(|pending| {
                        pending.size = size;
                        pending.since = Instant::now();
                    })
                    .or_insert(Pending { root: path.to_owned(), event, size, since: Instant::now() });
                continue;
            }
            self.pending.remove(&target);
            if !is_relevant_watch_event(&anchor, skip_system, event, &target) {
                continue;
            }
            self.queue_invalidation();
            if target == anchor && event == WatchEvent::UnlinkDir {
                rewatch = true;
            }
        }
        if rewatch {
            if let Some(watched) = self.roots.get_mut(path) {
                watched.unhealthy = true;
            }
            self.rewatch(path);
        }
    }

    /// `handleWatcherError`.
    fn failed(&mut self, path: &str, error: &str) {
        (self.shared.warn)(format!("skill-filesystem: watcher for {path} failed: {error}"));
        if let Some(watched) = self.roots.get_mut(path) {
            watched.unhealthy = true;
        }
        self.queue_invalidation();
        self.rewatch(path);
    }

    /// `scheduleRewatch`: re-open, then invalidate once more on success.
    fn rewatch(&mut self, path: &str) {
        if self.closing() || !self.roots.contains_key(path) {
            return;
        }
        if self.replace(path).is_ok() {
            self.queue_invalidation();
        }
    }

    fn tick(&mut self) {
        let follow = self.shared.config.follow_symlinks;
        let paths: Vec<String> = self.roots.keys().cloned().collect();
        for path in paths {
            let Some(active) = self.roots.get(&path).and_then(|watched| watched.active.as_ref()) else { continue };
            let polled = active.backend.is_none();
            match active.mode.clone() {
                before @ Mode::Ancestor { .. } => {
                    match resolve_root_watch_mode(&path, follow) {
                        Err(error) => self.failed(&path, &error),
                        Ok(current) if current != before => {
                            self.queue_invalidation();
                            if let Some(watched) = self.roots.get_mut(&path) {
                                watched.unhealthy = true;
                            }
                            self.rewatch(&path);
                        }
                        Ok(_) => {}
                    }
                }
                Mode::Root { .. } if polled => self.reread(&path),
                // FSEvents drops the events of a batch that removes the
                // watched root itself (a file unlinked and then its root
                // removed are both unreported), so a native macOS root
                // checks every poll interval that it still exists and is
                // still the same directory.
                Mode::Root { anchor } if cfg!(target_os = "macos") => {
                    if active.reading.present && identity(&anchor) != active.reading.identity {
                        self.reread(&path);
                    }
                }
                Mode::Root { .. } => {}
            }
        }
        let stability = self.shared.config.stability;
        let mut settled = Vec::new();
        for (target, pending) in self.pending.iter_mut() {
            let size = stamp(target, follow).map(|found| found.size);
            if size.is_none() {
                settled.push((target.clone(), None));
            } else if size != pending.size {
                pending.size = size;
                pending.since = Instant::now();
            } else if pending.since.elapsed() >= stability {
                settled.push((target.clone(), Some((pending.root.clone(), pending.event))));
            }
        }
        for (target, outcome) in settled {
            self.pending.remove(&target);
            let Some((root, event)) = outcome else { continue };
            let Some(Mode::Root { anchor }) = self.roots.get(&root).and_then(|w| w.active.as_ref()).map(|a| a.mode.clone()) else {
                continue;
            };
            let skip_system = self.roots[&root].root.skip_system;
            if is_relevant_watch_event(&anchor, skip_system, event, &target) {
                self.queue_invalidation();
            }
        }
    }
}

fn drop_backend(backend: Option<Backend>) {
    #[cfg(windows)]
    if let Some(backend) = backend {
        for (_, watch) in backend.watches {
            let _ = watch.close();
        }
        return;
    }
    drop(backend);
}

#[cfg(unix)]
fn new_watcher(sender: &mpsc::Sender<Message>, path: &str, generation: u64) -> Result<notify::RecommendedWatcher, String> {
    use notify::EventKind;
    let sender = Mutex::new(sender.clone());
    let key = path.to_owned();
    notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        let message = match result {
            Ok(event) if matches!(event.kind, EventKind::Access(_)) => return,
            Ok(_) => Message::Changed(key.clone(), generation),
            Err(error) => Message::Failed(key.clone(), generation, error.to_string()),
        };
        let _ = sender.lock().unwrap().send(message);
    })
    .map_err(|error| error.to_string())
}

#[cfg(unix)]
fn open_backend(sender: &mpsc::Sender<Message>, path: &str, generation: u64, anchor: &str) -> Result<Backend, String> {
    use notify::{RecursiveMode, Watcher};
    let mode = if cfg!(target_os = "macos") { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
    let mut watcher = new_watcher(sender, path, generation)?;
    watcher.watch(std::path::Path::new(anchor), mode).map_err(|error| error.to_string())?;
    Ok(Backend { watcher, children: HashMap::new() })
}

/// Watch `reading`'s child directories. A directory that gained a watch
/// after `reading` was taken is re-read once more (`Changed` to the worker
/// itself), so a `SKILL.md` written in between is not missed.
#[cfg(unix)]
fn sync_backend(backend: &mut Backend, sender: &mpsc::Sender<Message>, path: &str, generation: u64, anchor: &str, reading: &Reading) {
    use notify::{RecursiveMode, Watcher};
    let own_stream = cfg!(target_os = "macos");
    let wanted: HashSet<String> = reading
        .entries
        .iter()
        .filter(|(_, found)| found.directory)
        .map(|(name, _)| paths::join(&[anchor, name]))
        .filter(|directory| {
            !own_stream || std::fs::symlink_metadata(directory).is_ok_and(|info| info.file_type().is_symlink())
        })
        .collect();
    let stale: Vec<String> = backend.children.keys().filter(|directory| !wanted.contains(*directory)).cloned().collect();
    for directory in stale {
        if let Some(None) = backend.children.remove(&directory) {
            let _ = backend.watcher.unwatch(std::path::Path::new(&directory));
        }
    }
    let mut added = false;
    for directory in wanted {
        if backend.children.contains_key(&directory) {
            continue;
        }
        let target = std::path::Path::new(&directory);
        let watch = if own_stream {
            new_watcher(sender, path, generation)
                .and_then(|mut watcher| watcher.watch(target, RecursiveMode::NonRecursive).map(|()| Some(watcher)).map_err(|e| e.to_string()))
        } else {
            backend.watcher.watch(target, RecursiveMode::NonRecursive).map(|()| None).map_err(|e| e.to_string())
        };
        if let Ok(watch) = watch {
            backend.children.insert(directory, watch);
            added = true;
        }
    }
    if added {
        let _ = sender.send(Message::Changed(path.to_owned(), generation));
    }
}

#[cfg(windows)]
fn watch_directory(
    sender: &mpsc::Sender<Message>,
    path: &str,
    generation: u64,
    directory: &str,
) -> Result<crate::local_watch::LocalWatch, String> {
    let sender = Mutex::new(sender.clone());
    let key = path.to_owned();
    // `LocalWatch::open` also reports its own startup failure through the
    // callback; that failure is returned instead.
    let opened = Arc::new(AtomicBool::new(false));
    let started = opened.clone();
    let watch = crate::local_watch::LocalWatch::open(
        std::path::Path::new(directory),
        true,
        move |result| {
            let message = match result {
                Ok(()) => Message::Changed(key.clone(), generation),
                Err(_) if !started.load(Ordering::SeqCst) => return,
                Err(error) => Message::Failed(key.clone(), generation, error),
            };
            let _ = sender.lock().unwrap().send(message);
        },
        || false,
    )?;
    opened.store(true, Ordering::SeqCst);
    Ok(watch)
}

#[cfg(windows)]
fn open_backend(sender: &mpsc::Sender<Message>, path: &str, generation: u64, anchor: &str) -> Result<Backend, String> {
    let root = watch_directory(sender, path, generation, anchor)?;
    Ok(Backend { watches: HashMap::from([(anchor.to_owned(), root)]) })
}

#[cfg(windows)]
fn sync_backend(backend: &mut Backend, sender: &mpsc::Sender<Message>, path: &str, generation: u64, anchor: &str, reading: &Reading) {
    let wanted: HashSet<String> = std::iter::once(anchor.to_owned())
        .chain(reading.entries.iter().filter(|(_, found)| found.directory).map(|(name, _)| paths::join(&[anchor, name])))
        .collect();
    let stale: Vec<String> = backend.watches.keys().filter(|directory| !wanted.contains(*directory)).cloned().collect();
    for directory in stale {
        if let Some(watch) = backend.watches.remove(&directory) {
            let _ = watch.close();
        }
    }
    let mut added = false;
    for directory in wanted {
        if !backend.watches.contains_key(&directory) {
            if let Ok(watch) = watch_directory(sender, path, generation, &directory) {
                backend.watches.insert(directory, watch);
                added = true;
            }
        }
    }
    // As on Unix: re-read once so a change made before the watch began is seen.
    if added {
        let _ = sender.send(Message::Changed(path.to_owned(), generation));
    }
}

#[cfg(not(any(unix, windows)))]
fn open_backend(_: &mpsc::Sender<Message>, _: &str, _: u64, _: &str) -> Result<Backend, String> {
    Err("Filesystem watching is not supported on this platform.".into())
}

#[cfg(not(any(unix, windows)))]
fn sync_backend(_: &mut Backend, _: &mpsc::Sender<Message>, _: &str, _: u64, _: &str, _: &Reading) {}

#[cfg(test)]
mod reading_tests {
    use super::*;

    #[test]
    fn a_replaced_root_reads_as_removed_then_re_added() {
        let anchor = if cfg!(windows) { r"C:\r" } else { "/r" };
        let old = Reading { present: true, identity: Some((1, 10)), ..Reading::default() };
        let same = Reading { present: true, identity: Some((1, 10)), ..Reading::default() };
        let new = Reading { present: true, identity: Some((1, 11)), ..Reading::default() };
        assert_eq!(events_between(anchor, &old, &same), vec![]);
        assert_eq!(events_between(anchor, &old, &new), vec![(WatchEvent::UnlinkDir, anchor.to_owned())]);
        assert_eq!(events_between(anchor, &old, &Reading::default()), vec![(WatchEvent::UnlinkDir, anchor.to_owned())]);
    }
}
