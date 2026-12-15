use super::{
    contract,
    win_io::{Action, DirectoryRead, Port, Wake},
};
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

#[path = "poll.rs"]
mod poll;

type Changed = Arc<dyn Fn(Result<(), String>) + Send + Sync>;
const UNLINK_WAIT: Duration = Duration::from_millis(100);
const CHANGE_WAIT: Duration = Duration::from_millis(50);

pub(super) struct Worker {
    stop: Arc<AtomicBool>,
    port: Arc<Port>,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    pub fn start(
        path: &Path,
        directory: bool,
        changed: Changed,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<Self>, String> {
        let root = contract::root(path, directory);
        if editor_temp(root) {
            return Ok(None);
        }
        let port = Arc::new(Port::new().map_err(|e| e.to_string())?);
        let stop = Arc::new(AtomicBool::new(false));
        let mut state = State {
            path: path.to_owned(),
            root: root.to_owned(),
            directory,
            port: port.clone(),
            stop: stop.clone(),
            changed,
            next_key: 1,
            readers: HashMap::new(),
            root_id: None,
            parent_id: None,
            entries: HashMap::new(),
            aliases: HashMap::new(),
            alias_ids: HashMap::new(),
            pending_unlinks: HashSet::new(),
            flush_at: None,
            last_change: HashMap::new(),
        };
        let polling = if let Some(options) = poll::Options::environment() {
            let Some(watcher) =
                poll::Polling::open(&mut state, options, cancelled).map_err(|e| e.to_string())?
            else {
                return Ok(None);
            };
            Some(watcher)
        } else {
            // The parent's handle identifies rename/removal of the root itself.
            // Some ACLs allow reading the chosen root without listing its parent.
            if let Some(parent) = root.parent() {
                state.parent_id = state.install(parent, Role::Parent).ok();
            }
            if cancelled() {
                return Err("The operation was aborted".into());
            }
            let root_read = state.install_root().map_err(|e| e.to_string())?;
            // For a missing file's missing parent the restricted ignored callback
            // also ignores Chokidar's fallback to the grandparent.
            if !root_read && (!directory || state.parent_id.is_none()) {
                return Ok(None);
            }
            if root_read {
                state.scan(true, cancelled).map_err(|e| e.to_string())?;
            } else if directory {
                state
                    .sync_path(root, true, false)
                    .map_err(|e| e.to_string())?;
            }
            state.sync_aliases(cancelled).map_err(|e| e.to_string())?;
            None
        };
        if cancelled() {
            return Err("The operation was aborted".into());
        }
        let thread = thread::Builder::new()
            .name("local-fs-watch".into())
            .spawn(move || {
                if let Err(error) = state.run(polling) {
                    if !state.stop.load(Ordering::Acquire) {
                        (state.changed)(Err(error.to_string()));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Some(Self { stop, port, thread }))
    }

    pub fn close(self) -> Result<(), String> {
        self.stop.store(true, Ordering::Release);
        let wake = self.port.stop().map_err(|e| e.to_string());
        self.thread
            .join()
            .map_err(|_| "Local filesystem watcher thread failed".to_string())?;
        wake.and_then(|_| self.port.close_result())
    }
}

#[derive(Clone)]
enum Role {
    Root,
    Parent,
    Aliases(PathBuf),
}

#[derive(Clone)]
struct Entry {
    directory: bool,
    creation: u64,
    modified: u64,
    accessed: u64,
    size: u64,
}

impl Entry {
    fn read(path: &Path) -> io::Result<Option<(Self, Option<PathBuf>)>> {
        let own = match fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) if absent(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let (metadata, alias) = if own.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            let lookup = || -> io::Result<_> {
                let target = dunce::canonicalize(path)?;
                Ok((fs::metadata(&target)?, Some(target)))
            };
            match lookup() {
                Ok(value) => value,
                Err(e) if absent(&e) => return Ok(None),
                Err(e) => return Err(e),
            }
        } else {
            (own, None)
        };
        let directory = metadata.is_dir();
        Ok(Some((
            Self {
                directory,
                creation: metadata.creation_time(),
                modified: metadata.last_write_time(),
                accessed: metadata.last_access_time(),
                size: metadata.file_size(),
            },
            alias.filter(|_| !directory),
        )))
    }

    fn changed(&self, previous: &Self, native_modify: bool) -> bool {
        if self.directory {
            return false;
        }
        self.modified != previous.modified
            || self.creation != previous.creation
            || self.size != previous.size
            || (native_modify && (self.accessed == 0 || self.accessed <= self.modified))
    }
}

struct State {
    path: PathBuf,
    root: PathBuf,
    directory: bool,
    port: Arc<Port>,
    stop: Arc<AtomicBool>,
    changed: Changed,
    next_key: usize,
    readers: HashMap<usize, (Role, DirectoryRead)>,
    root_id: Option<usize>,
    parent_id: Option<usize>,
    entries: HashMap<PathBuf, Entry>,
    // Visible child symlinks to files need notifications from their referents,
    // including writes made through a different directory.
    aliases: HashMap<PathBuf, PathBuf>,
    alias_ids: HashMap<PathBuf, usize>,
    pending_unlinks: HashSet<PathBuf>,
    flush_at: Option<Instant>,
    last_change: HashMap<PathBuf, Instant>,
}

impl State {
    fn install(&mut self, folder: &Path, role: Role) -> io::Result<usize> {
        let key = self.next_key;
        self.next_key = key.checked_add(1).ok_or(io::ErrorKind::Other)?;
        let reader = DirectoryRead::open(&self.port, key, folder)?;
        self.readers.insert(key, (role, reader));
        Ok(key)
    }

    fn install_root(&mut self) -> io::Result<bool> {
        match self.install(&self.root.clone(), Role::Root) {
            Ok(key) => {
                self.root_id = Some(key);
                Ok(true)
            }
            Err(e) if absent(&e) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn notify(&self, path: &Path) {
        if !self.stop.load(Ordering::Acquire) && contract::notify(self.directory, &self.path, path)
        {
            (self.changed)(Ok(()));
        }
    }

    fn allowed(&self, path: &Path) -> bool {
        !contract::ignored(self.directory, &self.root, &self.path, path) && !editor_temp(path)
    }

    fn modification(&mut self, path: &Path) {
        let now = Instant::now();
        if self
            .last_change
            .get(path)
            .is_some_and(|last| now.duration_since(*last) < CHANGE_WAIT)
        {
            return;
        }
        self.last_change.insert(path.to_owned(), now);
        self.notify(path);
    }

    fn removed(&mut self, path: &Path) {
        if let Some(prior) = self.entries.remove(path) {
            if prior.directory {
                self.notify(path);
            } else if self.pending_unlinks.insert(path.to_owned()) {
                self.flush_at
                    .get_or_insert_with(|| Instant::now() + UNLINK_WAIT);
            }
        }
    }

    fn sync_path(&mut self, path: &Path, initial: bool, native_modify: bool) -> io::Result<()> {
        let Some((current, alias)) = Entry::read(path)? else {
            self.removed(path);
            return Ok(());
        };
        self.record_entry(path, current, alias, initial, native_modify);
        Ok(())
    }

    fn record_entry(
        &mut self,
        path: &Path,
        current: Entry,
        alias: Option<PathBuf>,
        initial: bool,
        native_modify: bool,
    ) {
        if let Some(referent) = alias {
            self.aliases.insert(path.to_owned(), referent);
        } else {
            self.aliases.remove(path);
        }
        if self
            .entries
            .get(path)
            .is_some_and(|old| old.directory != current.directory)
        {
            self.removed(path);
        }
        let previous = self.entries.insert(path.to_owned(), current.clone());
        if !initial {
            if let Some(previous) = previous {
                if current.changed(&previous, native_modify) {
                    self.modification(path);
                }
            } else if !current.directory && self.pending_unlinks.remove(path) {
                self.modification(path);
            } else {
                self.notify(path);
            }
        }
    }

    fn scan(&mut self, initial: bool, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        let mut seen = HashSet::new();
        let listing = match fs::read_dir(&self.root) {
            Ok(listing) => listing,
            Err(e) if absent(&e) => {
                self.lost_root();
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        for item in listing {
            if cancelled() || self.stop.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let path = item?.path();
            if self.allowed(&path) {
                self.sync_path(&path, initial, false)?;
                seen.insert(path);
            }
        }
        let missing: Vec<_> = self
            .entries
            .keys()
            .filter(|k| !seen.contains(*k))
            .cloned()
            .collect();
        for path in missing {
            self.removed(&path);
        }
        self.aliases.retain(|k, _| seen.contains(k));
        Ok(())
    }

    fn sync_aliases(&mut self, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        let dirs: HashSet<_> = self
            .aliases
            .values()
            .filter_map(|p| p.parent().map(Path::to_owned))
            .collect();
        self.alias_ids.retain(|dir, key| {
            if dirs.contains(dir) {
                true
            } else {
                self.readers.remove(key);
                false
            }
        });
        for folder in dirs {
            if cancelled() || self.stop.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            if !self.alias_ids.contains_key(&folder) {
                match self.install(&folder, Role::Aliases(folder.clone())) {
                    Ok(key) => {
                        self.alias_ids.insert(folder, key);
                    }
                    Err(error) if absent(&error) => {}
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(())
    }

    fn lost_root(&mut self) {
        let Some(key) = self.root_id.take() else {
            let root = self.root.clone();
            self.aliases.remove(&root);
            self.removed(&root);
            return;
        };
        self.readers.remove(&key);
        let paths: Vec<_> = self.entries.keys().cloned().collect();
        for path in paths {
            self.removed(&path);
        }
        self.aliases.clear();
        self.notify(&self.root);
    }

    fn root_event(&mut self, action: Action) -> io::Result<()> {
        match action {
            Action::Remove => self.lost_root(),
            Action::Add if self.root_id.is_none() => {
                if self.install_root()? {
                    self.notify(&self.root);
                    self.scan(false, &|| false)?;
                } else if self.directory {
                    self.sync_path(&self.root.clone(), false, false)?;
                }
            }
            Action::Modify if self.directory && self.root_id.is_none() => {
                self.sync_path(&self.root.clone(), false, true)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn process(&mut self, role: &Role, name: &Path, action: Action) -> io::Result<()> {
        match role {
            Role::Parent if Some(name.as_os_str()) == self.root.file_name() => {
                self.root_event(action)?
            }
            Role::Parent => {}
            Role::Root => {
                let path = self.root.join(name);
                if self.allowed(&path) {
                    if action == Action::Remove {
                        self.aliases.remove(&path);
                        self.removed(&path);
                    } else {
                        self.sync_path(&path, false, action == Action::Modify)?;
                    }
                }
            }
            Role::Aliases(folder) => {
                let target = folder.join(name);
                let links: Vec<_> = self
                    .aliases
                    .iter()
                    .filter(|(_, real)| **real == target)
                    .map(|(alias, _)| alias.clone())
                    .collect();
                for link in links {
                    if action == Action::Remove {
                        self.removed(&link);
                    } else {
                        self.sync_path(&link, false, action == Action::Modify)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn completed(&mut self, key: usize, bytes: io::Result<u32>) -> io::Result<()> {
        // A cancelled read may have completed on a handle that was replaced.
        // Keys identify individual installations, even for the same path.
        let Some((role, reader)) = self.readers.get_mut(&key) else {
            return Ok(());
        };
        let role = role.clone();
        match reader.completed(bytes) {
            Ok(Some(records)) => {
                for record in records {
                    self.process(&role, &record.path, record.action)?;
                }
            }
            Ok(None) => {
                if matches!(role, Role::Parent) {
                    // Churn among siblings can overflow this supplemental
                    // watch. Only the identity and presence of our root count.
                    let same = self
                        .root_id
                        .and_then(|id| self.readers.get(&id))
                        .is_some_and(|(_, r)| r.still_names(&self.root).unwrap_or(false));
                    if !same {
                        self.root_event(Action::Remove)?;
                        self.root_event(Action::Add)?;
                    }
                } else if self.root_id.is_some() {
                    self.scan(false, &|| false)?;
                }
            }
            Err(e) => {
                let folder = match &role {
                    Role::Root => Some(self.root.as_path()),
                    Role::Parent => self.root.parent(),
                    Role::Aliases(folder) => Some(folder.as_path()),
                };
                let vanished = absent(&e)
                    || (e.kind() == io::ErrorKind::PermissionDenied
                        && folder.is_some_and(|p| !reader.still_names(p).unwrap_or(false)));
                if !vanished {
                    return Err(e);
                }
                self.readers.remove(&key);
                match role {
                    Role::Root => self.lost_root(),
                    Role::Parent => self.parent_id = None,
                    Role::Aliases(folder) => {
                        self.alias_ids.remove(&folder);
                        let links: Vec<_> = self
                            .aliases
                            .iter()
                            .filter(|(_, v)| v.parent() == Some(&folder))
                            .map(|(k, _)| k.clone())
                            .collect();
                        for link in links {
                            self.removed(&link);
                        }
                    }
                }
            }
        }
        self.sync_aliases(&|| false)
    }

    fn run(&mut self, mut polling: Option<poll::Polling>) -> io::Result<()> {
        while !self.stop.load(Ordering::Acquire) {
            let next_sample = if let Some(poller) = polling.as_mut() {
                poller.tick(self)?
            } else {
                None
            };
            let now = Instant::now();
            if self.flush_at.is_some_and(|deadline| deadline <= now) {
                self.flush_at = None;
                for path in std::mem::take(&mut self.pending_unlinks) {
                    self.notify(&path);
                }
            }
            self.last_change
                .retain(|_, t| now.duration_since(*t) < CHANGE_WAIT);
            let timeout = self
                .flush_at
                .into_iter()
                .chain(next_sample)
                .min()
                .map(|deadline| deadline.saturating_duration_since(now));
            // A failed user-mode wake during teardown must not strand a
            // blocked worker. This only checks the stop flag, never the disk.
            let shutdown_check = Duration::from_secs(10);
            match self
                .port
                .next(Some(timeout.unwrap_or(shutdown_check).min(shutdown_check)))?
            {
                Wake::Stop => break,
                Wake::Timer => {}
                Wake::Read(key, bytes) => self.completed(key, bytes)?,
            }
        }
        Ok(())
    }
}

fn absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

// Chokidar 5.0.0's default atomic mode ignores this editor-file pattern
// before calling the fs-local ignored predicate. JS "." excludes these four
// line terminators regardless of the platform path separator.
fn editor_temp(path: &Path) -> bool {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN
        .get_or_init(|| {
            Regex::new(
                r"\.[^\r\n\x{2028}\x{2029}]*\.sw[px]\z|~\z|\.subl[^\r\n\x{2028}\x{2029}]*\.tmp",
            )
            .unwrap()
        })
        .is_match(&path.to_string_lossy())
}
