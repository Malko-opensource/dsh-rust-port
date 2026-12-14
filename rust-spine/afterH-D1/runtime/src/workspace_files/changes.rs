//! One pull-driven generation owns its observation listener and native target
//! watch. Invalidation carries identity only; the next pull reads current stat.
use super::{active, changes_contract as contract, internal, OfficeWorkspaceFiles};
use crate::{
    file_version::FileVersion,
    fs_observation::{Listener, ObservationEvents, Registrar},
    local_watch::LocalWatch,
    office_preview::{Failure, Result, Scope},
    remote_details::{
        D_workspace_file_outside_workspace, D_workspace_file_watch_unsupported, RemoteDetails,
    },
    remote_failure::RemoteFailure,
    wire::WireText,
    workspaces::{input_path, path_units},
};
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Condvar, Mutex,
    },
};
use tokio::sync::oneshot;

use super::changes_contract::{Change, WatchFrame};

impl OfficeWorkspaceFiles {
    pub fn with_observation_events(mut self, events: Arc<ObservationEvents>) -> Self {
        self.observations = events;
        self
    }
    pub fn observation_events(&self) -> &ObservationEvents {
        &self.observations
    }
}

fn watch_error(path: &WireText, message: String) -> Failure {
    RemoteFailure {
        message: message.as_str().into(),
        failure: RemoteDetails::workspace_file_watch_unsupported(
            D_workspace_file_watch_unsupported {
                f_path: path.clone(),
            },
        ),
    }
    .into()
}

// fs-local keeps the process path stable across creation below a symlinked
// ancestor. Only genuinely absent components can enter the missing suffix.
pub(super) fn resolve(display: &Path) -> io::Result<PathBuf> {
    let mut ancestor = display;
    let mut missing: Vec<OsString> = Vec::new();
    loop {
        match dunce::canonicalize(ancestor) {
            Ok(mut real) => {
                if !missing.is_empty() && !fs::metadata(&real)?.is_dir() {
                    return Err(io::Error::from(io::ErrorKind::NotADirectory));
                }
                for name in missing.iter().rev() {
                    real.push(name);
                }
                return Ok(real);
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if ancestor.parent().is_none() {
                    return Ok(display.to_owned());
                }
                let name = ancestor.file_name().ok_or(e)?;
                missing.push(name.into());
                ancestor = ancestor
                    .parent()
                    .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            }
            Err(e) => return Err(e),
        }
    }
}

#[cfg(not(windows))]
pub(super) fn contains(root: &Path, path: &Path) -> bool {
    path.starts_with(root)
}

#[cfg(windows)]
pub(super) fn contains(root: &Path, path: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    // Node win32.relative compares case-insensitively. Preserve unpaired UTF-16
    // units rather than collapsing distinct names to a replacement character.
    fn folded(name: &std::ffi::OsStr) -> Vec<u16> {
        let mut result = Vec::new();
        for ch in char::decode_utf16(name.encode_wide()) {
            match ch {
                Ok(ch) => {
                    for lower in ch.to_lowercase() {
                        result.extend_from_slice(lower.encode_utf16(&mut [0; 2]));
                    }
                }
                Err(invalid) => result.push(invalid.unpaired_surrogate()),
            }
        }
        result
    }
    let mut path = path.components();
    root.components().all(|part| {
        path.next()
            .is_some_and(|p| folded(part.as_os_str()) == folded(p.as_os_str()))
    })
}

struct Target {
    root: PathBuf,
    path: PathBuf,
    key: WireText,
    descends: bool,
}
impl Target {
    fn resolve(
        files: &OfficeWorkspaceFiles,
        scope: &Scope,
        path: &WireText,
        stopped: &(dyn Fn() -> bool + Sync),
    ) -> Result<Self> {
        let root = files.current_root(scope, &|| stopped())?;
        let root = files
            .host
            .workspace_display_path(&root, &root)
            .map_err(internal)?;
        let root_key = resolve(&root).map_err(internal)?;
        active(&|| stopped())?;
        let display = files
            .host
            .workspace_display_path(&root, &input_path(&path.0).map_err(internal)?)
            .map_err(internal)?;
        let path = resolve(&display).map_err(internal)?;
        let descends = contract::descent(
            &path_units(&root).map_err(internal)?,
            &path_units(&display).map_err(internal)?,
        )
        .is_some();
        Ok(Self {
            root: root_key,
            key: WireText(path_units(&path).map_err(internal)?),
            path,
            descends,
        })
    }
    fn stat(&self, requested: &WireText) -> Result<Option<(bool, WireText)>> {
        let mut options = fs::File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::{
                FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
            };
            options
                .access_mode(FILE_READ_ATTRIBUTES)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            #[cfg(any(target_os = "linux", target_os = "android"))]
            options.custom_flags(libc::O_PATH);
            #[cfg(target_os = "macos")]
            options.custom_flags(libc::O_EVTONLY | libc::O_NONBLOCK);
            #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos")))]
            options.custom_flags(libc::O_NONBLOCK);
        }
        let handle = match options.open(&self.path) {
            Ok(file) => file,
            Err(e) if super::absent(&e) => return Ok(None),
            Err(e) => return Err(internal(e)),
        };
        let directory = handle.metadata().map_err(internal)?.is_dir();
        let version = FileVersion::from_entry(&handle)
            .map_err(internal)?
            .wire_version();
        if directory && !self.descends {
            let canonical = resolve(&self.path).map_err(internal)?;
            if !contains(&self.root, &canonical) {
                return Err(RemoteFailure {
                    message: contract::OUTSIDE.into(),
                    failure: RemoteDetails::workspace_file_outside_workspace(
                        D_workspace_file_outside_workspace {
                            f_path: requested.clone(),
                        },
                    ),
                }
                .into());
            }
            // Bind the containment check to the same directory handle whose
            // metadata we are about to publish, even across a path replacement.
            let named = options.open(&canonical).map_err(internal)?;
            if same_file::Handle::from_file(handle).map_err(internal)?
                != same_file::Handle::from_file(named).map_err(internal)?
            {
                return Err(internal(
                    "Workspace watch directory changed during resolution",
                ));
            }
        }
        Ok(Some((directory, version)))
    }
}

enum Event {
    Pull,
    Observed(WireText),
    Native,
    Failed(String),
    Close,
}
type Reply = oneshot::Sender<Result<WatchFrame>>;
#[derive(Default)]
struct State {
    sender: Option<mpsc::Sender<Event>>,
    // The request scopes each stream to the original Session, root and spelling.
    identity: Option<(WireText, WireText, WireText)>,
    waiter: Option<Reply>,
    ended: Option<Failure>,
    close_error: Option<Failure>,
}
#[derive(Default)]
pub struct ChangeStream {
    driver: Arc<Driver>,
}
impl ChangeStream {
    pub fn cancel(&self) {
        self.driver.cancel();
    }
    pub fn close(&self) -> Result<()> {
        self.driver.close()
    }
    pub async fn next(
        &self,
        files: Arc<OfficeWorkspaceFiles>,
        scope: Scope,
        path: WireText,
    ) -> Result<WatchFrame> {
        self.driver.next(files, scope, path).await
    }
}
impl Drop for ChangeStream {
    fn drop(&mut self) {
        self.driver.cancel();
    }
}
#[derive(Default)]
struct Driver {
    state: Mutex<State>,
    stopped: AtomicBool,
    done: Condvar,
}
impl Driver {
    fn cancel(&self) {
        self.stopped.store(true, Ordering::Release);
        let state = self.state.lock().unwrap();
        if let Some(sender) = &state.sender {
            let _ = sender.send(Event::Close);
        }
    }
    fn close(&self) -> Result<()> {
        self.cancel();
        let state = self.state.lock().unwrap();
        let state = self.done.wait_while(state, |s| s.sender.is_some()).unwrap();
        state.close_error.clone().map_or(Ok(()), Err)
    }
    fn cancelled(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }
    fn publish(&self, frame: WatchFrame) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        active(&|| self.cancelled())?;
        let reply = state.waiter.take().ok_or(Failure::Cancelled)?;
        reply.send(Ok(frame)).map_err(|_| Failure::Cancelled)
    }
    fn finish(&self, result: Result<()>, close: Result<()>) {
        let mut state = self.state.lock().unwrap();
        let failure = close
            .as_ref()
            .err()
            .cloned()
            .or_else(|| result.err())
            .unwrap_or(Failure::Cancelled);
        state.close_error = close.err();
        state.ended = Some(failure.clone());
        state.sender = None;
        if let Some(waiter) = state.waiter.take() {
            let _ = waiter.send(Err(failure));
        }
        self.done.notify_all();
    }
    async fn next(
        self: &Arc<Self>,
        files: Arc<OfficeWorkspaceFiles>,
        scope: Scope,
        path: WireText,
    ) -> Result<WatchFrame> {
        let (reply, rx) = oneshot::channel();
        {
            let mut state = self.state.lock().unwrap();
            if let Some(failure) = &state.ended {
                return Err(failure.clone());
            }
            active(&|| self.cancelled())?;
            if state.waiter.is_some() {
                return Err(super::bad_request(
                    "A change stream already has a pending pull",
                ));
            }
            let identity = (
                scope.session_id.clone(),
                scope.workspace_root.clone(),
                path.clone(),
            );
            if state.identity.as_ref().is_some_and(|old| old != &identity) {
                return Err(super::bad_request("Change stream arguments changed"));
            }
            state.waiter = Some(reply);
            if let Some(sender) = &state.sender {
                let _ = sender.send(Event::Pull);
            } else {
                let (tx, events) = mpsc::channel();
                state.identity = Some(identity);
                state.sender = Some(tx.clone());
                let owner = Arc::clone(self);
                if let Err(error) = std::thread::Builder::new()
                    .name("workspace-changes".into())
                    .spawn(move || {
                        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            owner.run(files, scope, path, tx, events)
                        }))
                        .is_err()
                        {
                            owner
                                .finish(Err(internal("Workspace change listener stopped")), Ok(()));
                        }
                    })
                {
                    state.sender = None;
                    state.waiter = None;
                    state.ended = Some(internal(&error));
                    self.done.notify_all();
                    return Err(internal(error));
                }
            }
        }
        rx.await.map_err(internal)?
    }
    fn run(
        &self,
        files: Arc<OfficeWorkspaceFiles>,
        scope: Scope,
        path: WireText,
        tx: mpsc::Sender<Event>,
        events: mpsc::Receiver<Event>,
    ) {
        if self.cancelled() {
            self.finish(Err(Failure::Cancelled), Ok(()));
            return;
        }
        let observed = tx.clone();
        let mount = files.observations.register(|registrar| {
            registrar.on(
                contract::OBSERVED,
                Listener::Observed(Arc::new(move |target, _, _| {
                    let _ = observed.send(Event::Observed(target.f_targetKey.value().clone()));
                })),
            )
        });
        let mut watcher = None;
        let result = (|| {
            let stopped = || self.cancelled();
            let target = Target::resolve(&files, &scope, &path, &stopped)?;
            active(&stopped)?;
            target.stat(&path)?;
            active(&stopped)?;
            let directory = target.stat(&path)?.is_some_and(|(directory, _)| directory);
            active(&stopped)?;
            // Native backends can report a fatal callback before returning a handle.
            let failed = Arc::new(Mutex::new(None));
            let failure = failed.clone();
            let callback = move |notice: std::result::Result<(), String>| {
                let event = match notice {
                    Ok(()) => Event::Native,
                    Err(message) => {
                        *failure.lock().unwrap() = Some(message.clone());
                        Event::Failed(message)
                    }
                };
                let _ = tx.send(event);
            };
            let opened = LocalWatch::open(&target.path, directory, callback, || {
                stopped() || failed.lock().unwrap().is_some()
            });
            match opened {
                Ok(watch) => watcher = Some(watch),
                Err(e) => {
                    if let Some(error) = failed.lock().unwrap().take() {
                        return Err(watch_error(&path, error));
                    }
                    active(&stopped)?;
                    return Err(watch_error(&path, e));
                }
            }
            files.current_root(&scope, &stopped)?;
            if let Some(error) = failed.lock().unwrap().take() {
                return Err(watch_error(&path, error));
            }
            self.publish(WatchFrame::Ready)?;
            let mut invalidations = 0usize;
            let live = || -> Result<()> {
                active(&stopped)?;
                if let Some(error) = failed.lock().unwrap().as_ref() {
                    return Err(internal(error));
                }
                Ok(())
            };
            while let Ok(event) = events.recv() {
                live()?;
                match event {
                    Event::Close => break,
                    Event::Failed(error) => return Err(internal(error)),
                    Event::Observed(key) if key != target.key => continue,
                    Event::Native | Event::Observed(_) => {
                        invalidations = invalidations.saturating_add(1)
                    }
                    Event::Pull => (),
                }
                if invalidations == 0 || self.state.lock().unwrap().waiter.is_none() {
                    continue;
                }
                invalidations -= 1;
                files.current_root(&scope, &stopped)?;
                let latest = target.stat(&path)?;
                files.current_root(&scope, &stopped)?;
                let absolute_path = target.key.clone();
                let change = match latest {
                    Some((_, version)) => Change::Present {
                        absolute_path,
                        version,
                    },
                    None => Change::Absent {
                        absolute_path,
                        absent: true,
                    },
                };
                live()?;
                self.publish(WatchFrame::Change { change })?;
            }
            Ok(())
        })();
        let close = watcher.map_or(Ok(()), |watch| watch.close().map_err(internal));
        drop(mount);
        self.finish(result, close);
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;
    #[test]
    fn a_missing_or_regular_outside_target_is_refused_if_it_becomes_a_directory() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        fs::create_dir(&root).unwrap();
        let path = dir.path().join("future");
        let key = WireText(path_units(&resolve(&path).unwrap()).unwrap());
        let target = Target {
            root: resolve(&root).unwrap(),
            path: path.clone(),
            key: key.clone(),
            descends: false,
        };
        assert!(target.stat(&key).unwrap().is_none());
        fs::write(&path, b"file").unwrap();
        assert!(!target.stat(&key).unwrap().unwrap().0);
        fs::remove_file(&path).unwrap();
        fs::create_dir(path).unwrap();
        assert!(target
            .stat(&key)
            .unwrap_err()
            .into_ipc()
            .contains("workspace-file/outside-workspace"));
    }

    #[cfg(unix)]
    #[test]
    fn a_child_spelling_can_watch_a_directory_through_a_workspace_link() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("workspace");
        let outside = dir.path().join("elsewhere");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        let link = root.join("child");
        symlink(&outside, &link).unwrap();
        let display = path_units(&link).unwrap();
        let target = Target {
            root: resolve(&root).unwrap(),
            path: resolve(&link).unwrap(),
            key: WireText(path_units(&resolve(&link).unwrap()).unwrap()),
            descends: contract::descent(&path_units(&root).unwrap(), &display).is_some(),
        };
        assert!(target.stat(&WireText(display)).unwrap().unwrap().0);
    }
}
