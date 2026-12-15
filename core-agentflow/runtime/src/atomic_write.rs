use crate::atomic_policy::*;
use sha2::{Digest, Sha256};
use std::{
    fmt, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

pub(crate) fn mkdir(dir: &Path, mode: Option<u32>) -> io::Result<()> {
    #[cfg(unix)]
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    if let Some(bits) = mode {
        builder.mode(bits);
    }
    #[cfg(not(unix))]
    let _ = mode;
    builder.create(dir)
}

pub(crate) fn exclusive(path: &Path, mode: u32) -> io::Result<fs::File> {
    let mut opts = fs::OpenOptions::new();
    opts.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(mode);
    }
    #[cfg(windows)]
    if mode & 0o200 == 0 {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_READONLY;
        opts.attributes(FILE_ATTRIBUTE_READONLY);
    }
    #[cfg(not(any(unix, windows)))]
    let _ = mode;
    opts.open(path)
}

pub(crate) fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

// On normal exits release errors propagate just as they do in a JS finally block.
// A panic still releases an owned sibling. No guard is created for a failed open.
struct OwnedPath(PathBuf);
impl OwnedPath {
    fn release(mut self) -> io::Result<()> {
        let path = std::mem::take(&mut self.0);
        remove(&path)
    }
}
impl Drop for OwnedPath {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = remove(&self.0);
        }
    }
}

#[cfg(windows)]
pub(crate) fn node_error(error: &io::Error) -> &'static str {
    use windows_sys::Win32::Foundation::*;
    // The profile shares its writer protocol with Node/libuv (src/win/error.c).
    match error.raw_os_error().map(|v| v as u32) {
        Some(ERROR_ACCESS_DENIED | ERROR_PRIVILEGE_NOT_HELD) => "EPERM",
        Some(ERROR_CANT_ACCESS_FILE | ERROR_ELEVATION_REQUIRED | 10013) => "EACCES",
        Some(ERROR_LOCK_VIOLATION | ERROR_SHARING_VIOLATION | ERROR_PIPE_BUSY) => "EBUSY",
        _ => "",
    }
}

fn eperm(error: &io::Error) -> bool {
    #[cfg(windows)]
    {
        node_error(error) == "EPERM"
    }
    #[cfg(unix)]
    {
        error.raw_os_error() == Some(libc::EPERM)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = error;
        false
    }
}
fn rename_retry(error: &io::Error) -> bool {
    #[cfg(windows)]
    {
        WINDOWS_TRANSIENT_RENAME_ERRORS.contains(&node_error(error))
    }
    #[cfg(not(windows))]
    {
        let _ = error;
        false
    }
}

fn replace(temp: &Path, target: &Path) -> io::Result<()> {
    let mut delay = WINDOWS_RENAME_RETRY_INITIAL_MS;
    for retries in 0.. {
        match fs::rename(temp, target) {
            Err(error) if retries < WINDOWS_RENAME_RETRY_LIMIT && rename_retry(&error) => {
                std::thread::sleep(Duration::from_millis(delay));
                delay = (delay * 2).min(WINDOWS_RENAME_RETRY_MAX_MS);
            }
            result => return result,
        }
    }
    unreachable!()
}

pub fn write_file_atomic(
    path: &Path,
    content: &[u8],
    mode: u32,
    dir_mode: Option<u32>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    mkdir(parent, dir_mode)?;
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    let temp = sibling(path, &format!(".{}.tmp", &nonce[..12]));
    let mut file = exclusive(&temp, mode)?;
    let mut guard = OwnedPath(temp);
    let result = file.write_all(content);
    drop(file);
    result?;
    replace(&guard.0, path)?;
    guard.0.clear();
    Ok(())
}

pub(crate) fn exited(pid: u32) -> bool {
    #[cfg(unix)]
    {
        // Signal zero probes existence without delivering a signal.
        unsafe {
            libc::kill(pid as i32, 0) == -1
                && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        }
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::{
            Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, STILL_ACTIVE, WAIT_OBJECT_0},
            System::Threading::*,
        };
        // Use the same access check and exit-status probe as uv_kill(pid, 0).
        unsafe {
            let handle = OpenProcess(
                PROCESS_TERMINATE | PROCESS_QUERY_INFORMATION | PROCESS_SYNCHRONIZE,
                0,
                pid,
            );
            if handle.is_null() {
                return io::Error::last_os_error().raw_os_error()
                    == Some(ERROR_INVALID_PARAMETER as i32);
            }
            let mut status = 0;
            let gone = GetExitCodeProcess(handle, &mut status) != 0
                && (status != STILL_ACTIVE as u32
                    || WaitForSingleObject(handle, 0) == WAIT_OBJECT_0);
            CloseHandle(handle);
            gone
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = pid;
        false
    }
}

fn holder_exited(record: &[u8]) -> bool {
    let Some(digits) = record.strip_suffix(b"\n") else {
        return false;
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let pid = std::str::from_utf8(digits)
        .ok()
        .and_then(|s| s.parse::<u32>().ok());
    pid.is_some_and(|n| n > 0 && n <= i32::MAX as u32 && n != std::process::id() && exited(n))
}

fn record_lock(path: &Path) -> io::Result<OwnedPath> {
    let mut file = exclusive(path, 0o600)?;
    let owner = OwnedPath(path.to_owned());
    let result = writeln!(file, "{}", std::process::id());
    drop(file);
    result?;
    Ok(owner)
}
fn take_over(path: &Path) -> io::Result<bool> {
    let Some(record) = fs::read(path).ok().filter(|r| holder_exited(r)) else {
        return Ok(false);
    };
    let hash: String = Sha256::digest(&record)[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let claim = sibling(path, &format!(".takeover-{hash}"));
    let guard = match record_lock(&claim) {
        Ok(guard) => guard,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists || eperm(&e) => return Ok(false),
        Err(e) => return Err(e),
    };
    let removed = fs::read(path).ok().as_ref() == Some(&record)
        && holder_exited(&record)
        && remove(path).is_ok();
    drop(guard);
    Ok(removed)
}

/// The exact cancellation value is kept by identity, including non-string values.
#[derive(Clone)]
pub struct AbortReason {
    pub is_error: bool,
    pub value: Arc<dyn std::any::Any + Send + Sync>,
    pub message: String,
}
impl fmt::Debug for AbortReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AbortReason").field(&self.message).finish()
    }
}

type AbortCallback = Box<dyn FnOnce(AbortReason) + Send>;
#[derive(Default)]
struct AbortState {
    reason: Option<AbortReason>,
    next_id: u64,
    handlers: std::collections::BTreeMap<u64, AbortCallback>,
}
#[derive(Default)]
struct AbortEvents {
    state: Mutex<AbortState>,
    wake: Condvar,
}
#[derive(Clone, Default)]
pub struct AbortSignal {
    events: Arc<AbortEvents>,
}
pub(crate) struct AbortSubscription {
    signal: AbortSignal,
    id: Option<u64>,
}
impl Drop for AbortSubscription {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            self.signal
                .events
                .state
                .lock()
                .unwrap()
                .handlers
                .remove(&id);
        }
    }
}
impl AbortSignal {
    pub fn abort(&self, reason: String) {
        self.abort_with(Arc::new(reason.clone()), reason);
    }
    pub fn abort_with(&self, value: Arc<dyn std::any::Any + Send + Sync>, message: String) {
        let is_error = value.is::<crate::error_classes::NativeError>() || value.is::<io::Error>();
        self.abort_reason(AbortReason {
            value,
            message,
            is_error,
        });
    }
    pub fn abort_error<E: std::error::Error + Send + Sync + 'static>(&self, error: E) {
        let message = error.to_string();
        self.abort_reason(AbortReason {
            value: Arc::new(error),
            message,
            is_error: true,
        });
    }
    pub(crate) fn abort_reason(&self, reason: AbortReason) {
        let handlers = {
            let mut state = self.events.state.lock().unwrap();
            if state.reason.is_some() {
                return;
            }
            state.reason = Some(reason.clone());
            std::mem::take(&mut state.handlers)
        };
        self.events.wake.notify_all();
        for callback in handlers.into_values() {
            callback(reason.clone());
        }
    }
    pub fn reason(&self) -> Option<AbortReason> {
        self.events.state.lock().unwrap().reason.clone()
    }
    pub(crate) fn on_abort(
        &self,
        handler: impl FnOnce(AbortReason) + Send + 'static,
    ) -> AbortSubscription {
        let mut state = self.events.state.lock().unwrap();
        if let Some(reason) = state.reason.clone() {
            drop(state);
            handler(reason);
            return AbortSubscription {
                signal: self.clone(),
                id: None,
            };
        }
        let id = state.next_id;
        state.next_id += 1;
        state.handlers.insert(id, Box::new(handler));
        AbortSubscription {
            signal: self.clone(),
            id: Some(id),
        }
    }
    fn check(&self) -> Result<(), LockError> {
        self.reason()
            .map_or(Ok(()), |reason| Err(LockError::Aborted(reason)))
    }
    fn wait(&self, time: Duration) -> Result<(), LockError> {
        let (state, _) = self
            .events
            .wake
            .wait_timeout_while(self.events.state.lock().unwrap(), time, |s| {
                s.reason.is_none()
            })
            .unwrap();
        state
            .reason
            .clone()
            .map_or(Ok(()), |cause| Err(LockError::WaitAborted { cause }))
    }
}

#[derive(Debug)]
pub enum LockError {
    Io(io::Error),
    Timeout { lock_path: PathBuf },
    Aborted(AbortReason),
    WaitAborted { cause: AbortReason },
}
impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Timeout { lock_path } => write!(
                f,
                "atomic-write: timed out waiting for the writer lock at {}",
                lock_path.display()
            ),
            Self::Aborted(reason) => f.write_str(&reason.message),
            Self::WaitAborted { .. } => f.write_str("The operation was aborted"),
        }
    }
}
impl std::error::Error for LockError {}
impl From<io::Error> for LockError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<LockError> for String {
    fn from(error: LockError) -> Self {
        error.to_string()
    }
}
impl LockError {
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::Timeout { .. } => Some("FILE_LOCK_TIMEOUT"),
            Self::WaitAborted { .. } => Some("ABORT_ERR"),
            _ => None,
        }
    }
}
#[derive(Default)]
pub struct LockOptions<'a> {
    pub wait: Option<Duration>,
    pub signal: Option<&'a AbortSignal>,
}

pub fn with_file_lock<T, E: From<LockError>>(
    path: &Path,
    options: LockOptions,
    operation: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    let path = sibling(path, ".lock");
    let started = Instant::now();
    let timeout = options
        .wait
        .unwrap_or(Duration::from_millis(DEFAULT_LOCK_WAIT_MS));
    let mut delay = LOCK_RETRY_INITIAL_MS;
    let mut retried_unconfirmed = false;
    let guard = loop {
        if let Some(signal) = options.signal {
            signal.check()?;
        }
        match record_lock(&path) {
            Ok(guard) => break guard,
            Err(error) => {
                if error.kind() == io::ErrorKind::AlreadyExists
                    || (eperm(&error) && fs::symlink_metadata(&path).is_ok())
                {
                    if take_over(&path).map_err(LockError::Io)? {
                        continue;
                    }
                } else if cfg!(windows) && eperm(&error) && !retried_unconfirmed {
                    retried_unconfirmed = true;
                } else {
                    return Err(LockError::Io(error).into());
                }
            }
        }
        if started.elapsed() >= timeout {
            return Err(LockError::Timeout { lock_path: path }.into());
        }
        let duration = Duration::from_millis(delay);
        if let Some(signal) = options.signal {
            signal.wait(duration)?;
        } else {
            std::thread::sleep(duration);
        }
        delay = (delay * 2).min(LOCK_RETRY_MAX_MS);
    };
    let result = options
        .signal
        .map_or(Ok(()), AbortSignal::check)
        .map_err(E::from)
        .and_then(|()| operation());
    guard.release().map_err(LockError::Io)?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_or_incomplete_record_cannot_be_taken_even_after_the_deadline() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("settings");
        let lock = sibling(&target, ".lock");
        for record in [
            format!("{}\n", std::process::id()),
            String::new(),
            "0\n".into(),
            "9999999999\n".into(),
            "123".into(),
        ] {
            fs::write(&lock, &record).unwrap();
            let error = with_file_lock(
                &target,
                LockOptions {
                    wait: Some(Duration::ZERO),
                    signal: None,
                },
                || -> Result<(), LockError> { panic!("must not run") },
            )
            .unwrap_err();
            assert_eq!(error.code(), Some("FILE_LOCK_TIMEOUT"));
            assert_eq!(fs::read_to_string(&lock).unwrap(), record);
        }
    }

    #[test]
    fn abort_wakes_a_contender_and_a_failed_transaction_releases_its_own_lock() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("policy");
        let signal = Arc::new(AbortSignal::default());
        let owner = record_lock(&sibling(&target, ".lock")).unwrap();
        std::thread::scope(|scope| {
            let waiter = scope.spawn(|| {
                with_file_lock(
                    &target,
                    LockOptions {
                        wait: Some(Duration::from_secs(30)),
                        signal: Some(&signal),
                    },
                    || -> Result<(), LockError> { panic!("cancelled") },
                )
            });
            signal.abort("cancelled".into());
            assert!(
                matches!(waiter.join().unwrap(),Err(LockError::Aborted(reason) | LockError::WaitAborted {cause: reason}) if reason.message=="cancelled")
            );
        });
        owner.release().unwrap();
        let fail = with_file_lock(&target, Default::default(), || -> Result<(), String> {
            Err("failed".into())
        });
        assert_eq!(fail, Err("failed".into()));
        assert!(!sibling(&target, ".lock").exists());
    }

    #[test]
    fn cancellation_preserves_the_value_and_timer_abort_cause() {
        let signal = AbortSignal::default();
        let value: Arc<dyn std::any::Any + Send + Sync> = Arc::new(vec![1, 2, 3]);
        signal.abort_with(value.clone(), "requested stop".into());
        let Err(LockError::Aborted(original)) = signal.check() else {
            panic!("expected original reason")
        };
        assert!(Arc::ptr_eq(&value, &original.value));
        let during = signal.wait(Duration::ZERO).unwrap_err();
        assert_eq!(during.code(), Some("ABORT_ERR"));
        let LockError::WaitAborted { cause } = during else {
            panic!("expected timer error")
        };
        assert!(Arc::ptr_eq(&value, &cause.value));
    }

    #[cfg(windows)]
    #[test]
    fn read_only_mode_is_applied_when_the_temp_file_is_created() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("policy.json");
        write_file_atomic(&path, b"{}", 0o400, None).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        assert!(permissions.readonly());
        permissions.set_readonly(false);
        fs::set_permissions(path, permissions).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn atomic_replacement_preserves_the_link_referent_and_applies_the_requested_mode() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let tmp = tempfile::tempdir().unwrap();
        let referent = tmp.path().join("old");
        let path = tmp.path().join("published");
        fs::write(&referent, "old").unwrap();
        symlink(&referent, &path).unwrap();
        write_file_atomic(&path, b"next", 0o600, None).unwrap();
        assert_eq!(fs::read(&referent).unwrap(), b"old");
        assert_eq!(fs::read(&path).unwrap(), b"next");
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
