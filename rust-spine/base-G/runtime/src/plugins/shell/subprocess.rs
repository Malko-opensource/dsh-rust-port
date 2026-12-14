//! The `subprocess` capability seam (packages/subprocess/subprocess) and its
//! local provider (packages/subprocess/subprocess-local), narrowed to the
//! ordinary piped spawn the bash and PowerShell executors use.
//!
//! Ported: `SubprocessRuntime.spawn` with explicit stdio dispositions
//! (ignore / data stdin, bounded collection with spill), the scrubbed parent
//! environment (`scrubbedParentEnv`, `childEnv` with Windows key semantics),
//! the detached-group fallback owner (POSIX `setsid` group signalling with a
//! TERM → KILL grace ladder), the Windows kill-on-close Job owner when a Job
//! can be created (owned in-process rather than by the private Job runner),
//! with `taskkill /T /F` as the fallback only, the pipe-drain grace after
//! exit, abort-signal termination, synchronous spec validation, and disposal
//! of live ranges with the service.
//!
//! Piped output streams and the `control` channel are a separate spec
//! ([`super::piped_spawn`]). Not ported here (still the original's only):
//! Linux systemd scopes as managed ranges, the spawn runner process and its
//! IPC, `stdin: 'pipe'`, `inherit` dispositions, `spawnTerminal`, and the
//! proxy-environment overlay of `scrubbedParentEnv`. The Windows Job target
//! is launched in-process with the runner's own steps (libuv-order lookup,
//! suspended `CreateProcessW`, Job assignment, primary-thread resume).
use super::collector::{private_spill_dir, OutputCollector, OutputReader, SpillOptions};
use super::signal::{AbortReason, AbortSignal, MAX_TIMER_DELAY_MS};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;
use tokio::sync::watch;

/// Namespace prefix reserved for harness-managed child facts (`DSH_ENV_PREFIX`).
pub const DSH_ENV_PREFIX: &str = "DSH_";

/// stdin disposition (`SubprocessStdinMode`, without `pipe`).
#[derive(Clone, Debug, PartialEq)]
pub enum StdinMode {
    Ignore,
    Data(String),
}

/// Bounded collection of one output stream (`SubprocessCollect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collect {
    pub max_bytes: u64,
    /// Whole-stream spill cap; `None` keeps only the in-memory tail.
    pub spill_max_bytes: Option<u64>,
}

/// A fully specified spawn (`SubprocessSpawnSpec`).
#[derive(Clone, Debug)]
pub struct SpawnSpec {
    pub argv: Vec<String>,
    pub cwd: String,
    pub stdin: StdinMode,
    pub stdout: Collect,
    pub stderr: Collect,
    pub grace_ms: f64,
    pub signal: Option<AbortSignal>,
    /// Explicit entries merged after the scrub; `None` removes an ambient entry.
    pub env: Vec<(String, Option<String>)>,
}

/// Exit facts of one closed process (`SubprocessOutcome`).
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// Node's `exitCode`; a Windows Job target's code is the unsigned
    /// `GetExitCodeProcess` value (`decodeUint32`), so it can exceed `i32`.
    pub exit_code: Option<i64>,
    pub signal: Option<String>,
}

/// A thrown value as the original would carry it: an `Error` with a name,
/// a message and an optional errno-style `code`; a Node spawn error also
/// carries its `syscall` (`spawn <file>`) and `path` (the file).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ErrorValue {
    pub name: String,
    pub message: String,
    pub code: Option<String>,
    pub syscall: Option<String>,
    pub path: Option<String>,
}

impl ErrorValue {
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            name: "Error".into(),
            message: message.into(),
            ..Self::default()
        }
    }

    pub fn coded(name: &str, message: impl Into<String>, code: &str) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            code: Some(code.into()),
            ..Self::default()
        }
    }

    /// `String(error)`.
    pub fn display(&self) -> String {
        if self.message.is_empty() {
            self.name.clone()
        } else {
            format!("{}: {}", self.name, self.message)
        }
    }
}

/// Why `done` rejected: a provider failure, or the exact cancellation reason.
#[derive(Clone, Debug, PartialEq)]
pub enum Rejection {
    Error(ErrorValue),
    Aborted(AbortReason),
}

impl Rejection {
    pub fn display(&self) -> String {
        match self {
            Self::Error(error) => error.display(),
            Self::Aborted(reason) => reason.display(),
        }
    }
}

pub type DoneState = Option<Result<Outcome, Rejection>>;

/// A live subprocess (`SubprocessHandle`), collect-mode only.
#[derive(Clone)]
pub struct SubprocessHandle {
    pub stdout: Arc<dyn OutputReader>,
    pub stderr: Arc<dyn OutputReader>,
    done: watch::Receiver<DoneState>,
    terminate: Arc<dyn Fn() + Send + Sync>,
}

impl SubprocessHandle {
    pub fn new(
        stdout: Arc<dyn OutputReader>,
        stderr: Arc<dyn OutputReader>,
        done: watch::Receiver<DoneState>,
        terminate: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self {
            stdout,
            stderr,
            done,
            terminate,
        }
    }

    /// Resolves with the exit facts; rejects for spawn or provider failures.
    pub async fn done(&self) -> Result<Outcome, Rejection> {
        let mut done = self.done.clone();
        let settled = done.wait_for(Option::is_some).await;
        match settled {
            Ok(state) => state.clone().expect("settled"),
            Err(_) => Err(Rejection::Error(ErrorValue::error(
                "subprocess provider dropped the outcome",
            ))),
        }
    }

    /// Begin the documented termination procedure; idempotent.
    pub fn terminate(&self) {
        (self.terminate)()
    }
}

/// The subprocess service (`SubprocessRuntime`).
pub trait SubprocessRuntime: Send + Sync {
    /// Start one managed child; throws synchronously for an invalid or pre-aborted spec.
    fn spawn(&self, spec: SpawnSpec) -> Result<SubprocessHandle, ErrorValue>;
    /// Start one child whose stdout/stderr stream to the caller, with an
    /// optional control channel ([`super::piped_spawn`]). A provider without
    /// piped streams refuses.
    fn spawn_piped(
        &self,
        spec: super::piped_spawn::PipedSpawnSpec,
    ) -> crate::plugin_host::BoxFuture<'static, Result<super::piped_spawn::PipedHandle, ErrorValue>> {
        let _ = spec;
        Box::pin(async {
            Err(ErrorValue::coded(
                "SubprocessError",
                "this subprocess provider does not support piped streams",
                "SUBPROCESS_UNSUPPORTED",
            ))
        })
    }
}

/// The value provided as `ctx.subprocess`.
pub struct SubprocessService(pub Arc<dyn SubprocessRuntime>);

/// Credential-shaped names (`SENSITIVE_ENV_PATTERN`, case-insensitive).
fn sensitive(key: &str) -> bool {
    let upper = key.to_uppercase();
    ["KEY", "PASSWORD", "SECRET", "TOKEN"]
        .iter()
        .any(|word| upper.contains(word))
}

/// The ambient environment minus credential-shaped and `DSH_*` names (`scrubbedParentEnv`).
pub fn scrubbed_parent_env() -> Vec<(String, String)> {
    std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(key, _)| !sensitive(key) && !key.to_uppercase().starts_with(DSH_ENV_PREFIX))
        .collect()
}

/// Merge explicit entries onto the scrubbed base with the target's key semantics (`childEnv`).
pub fn child_env(extra: &[(String, Option<String>)], windows: bool) -> Vec<(String, String)> {
    let mut entries: Vec<(String, Option<String>)> = scrubbed_parent_env()
        .into_iter()
        .map(|(key, value)| (key, Some(value)))
        .collect();
    for (key, value) in extra {
        if windows {
            let normalized = key.to_uppercase();
            entries.retain(|(inherited, _)| inherited.to_uppercase() != normalized);
        } else {
            entries.retain(|(inherited, _)| inherited != key);
        }
        entries.push((key.clone(), value.clone()));
    }
    entries
        .into_iter()
        .filter_map(|(key, value)| Some((key, value?)))
        .collect()
}

/// Validate the synchronous part of a spawn request (`validateSubprocessSpec`).
pub fn validate_spec(spec: &SpawnSpec) -> Result<(), ErrorValue> {
    if !spec.grace_ms.is_finite() || spec.grace_ms <= 0.0 || spec.grace_ms > MAX_TIMER_DELAY_MS {
        return Err(ErrorValue::error(format!(
            "subprocess graceMs must be a positive finite number no greater than {}",
            MAX_TIMER_DELAY_MS as u64
        )));
    }
    if let Some(reason) = spec.signal.as_ref().and_then(AbortSignal::reason) {
        return Err(ErrorValue {
            name: "AbortError".into(),
            message: format!("aborted before spawn: {}", reason.display()),
            ..ErrorValue::default()
        });
    }
    if spec.argv.first().is_none_or(String::is_empty) {
        return Err(ErrorValue::coded(
            "SubprocessError",
            "invalid argv: expected a non-empty program name at argv[0]",
            "SUBPROCESS_INVALID_ARGV",
        ));
    }
    Ok(())
}

/// The Node error of a failed `child_process.spawn` (`spawn <file> <CODE>`).
pub fn spawn_error(program: &str, error: &std::io::Error) -> ErrorValue {
    let code = errno_name(error);
    ErrorValue {
        syscall: Some(format!("spawn {program}")),
        path: Some(program.to_owned()),
        ..ErrorValue::coded("Error", format!("spawn {program} {code}"), &code)
    }
}

/// The Job launcher's `CreateProcessW` failure (`asSpawnError`): the Win32
/// code through `WINDOWS_SPAWN_ERROR_CODES` (spawn-runner.ts:71); only EACCES
/// and ENOENT keep the program in the syscall and path.
#[cfg_attr(not(windows), allow(dead_code))]
fn job_spawn_error(program: &str, win32_code: i32) -> ErrorValue {
    let code = match win32_code {
        2 | 3 | 267 => "ENOENT",
        5 => "EPERM",
        193 => "EFTYPE",
        740 => "EACCES",
        _ => "UNKNOWN",
    };
    if matches!(code, "EACCES" | "ENOENT") {
        return ErrorValue {
            syscall: Some(format!("spawn {program}")),
            path: Some(program.to_owned()),
            ..ErrorValue::coded("Error", format!("spawn {program} {code}"), code)
        };
    }
    ErrorValue {
        syscall: Some("spawn".into()),
        ..ErrorValue::coded("Error", format!("spawn {code}"), code)
    }
}

/// A checked Win32 call that failed (`Win32Error`, code `WIN32_ERROR`):
/// `<api> failed (Win32 <code>): <detail>`, the detail defaulting to the
/// system text of the code.
#[cfg_attr(not(windows), allow(dead_code))]
fn win32_error(api: &str, error: &std::io::Error, detail: Option<&str>) -> ErrorValue {
    let code = error.raw_os_error().unwrap_or(0) as u32;
    let text = error.to_string();
    let system = text.split(" (os error").next().unwrap_or(&text).trim().to_owned();
    ErrorValue::coded(
        "Win32Error",
        format!("{api} failed (Win32 {code}): {}", detail.map_or(system, str::to_owned)),
        "WIN32_ERROR",
    )
}

/// libuv's `uv_translate_sys_error` (src/win/error.c), its Win32 `ERROR_*`
/// cases: how a Node `spawn` names a Win32 failure (the no-Job fallback
/// launches through Node). Unlisted codes are `UNKNOWN`.
#[cfg(windows)]
fn libuv_win32_code(raw: i32) -> Option<&'static str> {
    #[allow(clippy::wildcard_imports)]
    use windows_sys::Win32::Foundation::*;
    Some(match raw as u32 {
        ERROR_ELEVATION_REQUIRED | ERROR_CANT_ACCESS_FILE => "EACCES",
        ERROR_ADDRESS_ALREADY_ASSOCIATED => "EADDRINUSE",
        ERROR_NO_DATA => "EAGAIN",
        ERROR_INVALID_FLAGS | ERROR_INVALID_HANDLE => "EBADF",
        ERROR_LOCK_VIOLATION | ERROR_PIPE_BUSY | ERROR_SHARING_VIOLATION => "EBUSY",
        ERROR_OPERATION_ABORTED => "ECANCELED",
        ERROR_NO_UNICODE_TRANSLATION => "ECHARSET",
        ERROR_CONNECTION_ABORTED => "ECONNABORTED",
        ERROR_CONNECTION_REFUSED => "ECONNREFUSED",
        ERROR_NETNAME_DELETED => "ECONNRESET",
        ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS => "EEXIST",
        ERROR_NOACCESS => "EFAULT",
        ERROR_HOST_UNREACHABLE => "EHOSTUNREACH",
        ERROR_INSUFFICIENT_BUFFER | ERROR_INVALID_DATA | ERROR_INVALID_PARAMETER | ERROR_SYMLINK_NOT_SUPPORTED => "EINVAL",
        ERROR_BEGINNING_OF_MEDIA | ERROR_BUS_RESET | ERROR_CRC | ERROR_DEVICE_DOOR_OPEN | ERROR_DEVICE_REQUIRES_CLEANING | ERROR_DISK_CORRUPT | ERROR_EOM_OVERFLOW | ERROR_FILEMARK_DETECTED | ERROR_GEN_FAILURE | ERROR_INVALID_BLOCK_LENGTH | ERROR_IO_DEVICE | ERROR_NO_DATA_DETECTED | ERROR_NO_SIGNAL_SENT | ERROR_OPEN_FAILED | ERROR_SETMARK_DETECTED | ERROR_SIGNAL_REFUSED => "EIO",
        ERROR_CANT_RESOLVE_FILENAME => "ELOOP",
        ERROR_TOO_MANY_OPEN_FILES => "EMFILE",
        ERROR_BUFFER_OVERFLOW | ERROR_FILENAME_EXCED_RANGE => "ENAMETOOLONG",
        ERROR_NETWORK_UNREACHABLE => "ENETUNREACH",
        ERROR_BAD_PATHNAME | ERROR_DIRECTORY | ERROR_ENVVAR_NOT_FOUND | ERROR_FILE_NOT_FOUND | ERROR_INVALID_NAME | ERROR_INVALID_DRIVE | ERROR_INVALID_REPARSE_DATA | ERROR_MOD_NOT_FOUND | ERROR_PATH_NOT_FOUND => "ENOENT",
        ERROR_NOT_ENOUGH_MEMORY | ERROR_OUTOFMEMORY => "ENOMEM",
        ERROR_CANNOT_MAKE | ERROR_DISK_FULL | ERROR_EA_TABLE_FULL | ERROR_END_OF_MEDIA | ERROR_HANDLE_DISK_FULL => "ENOSPC",
        ERROR_NOT_CONNECTED => "ENOTCONN",
        ERROR_DIR_NOT_EMPTY => "ENOTEMPTY",
        ERROR_NOT_SUPPORTED => "ENOTSUP",
        ERROR_BROKEN_PIPE => "EOF",
        ERROR_ACCESS_DENIED | ERROR_PRIVILEGE_NOT_HELD => "EPERM",
        ERROR_BAD_PIPE | ERROR_PIPE_NOT_CONNECTED => "EPIPE",
        ERROR_WRITE_PROTECT => "EROFS",
        ERROR_SEM_TIMEOUT => "ETIMEDOUT",
        ERROR_NOT_SAME_DEVICE => "EXDEV",
        ERROR_INVALID_FUNCTION => "EISDIR",
        ERROR_META_EXPANSION_TOO_LONG => "E2BIG",
        ERROR_BAD_EXE_FORMAT => "EFTYPE",
        _ => return None,
    })
}

fn errno_name(error: &std::io::Error) -> String {
    #[cfg(windows)]
    if let Some(raw) = error.raw_os_error() {
        return libuv_win32_code(raw).unwrap_or("UNKNOWN").into();
    }
    #[cfg(unix)]
    if let Some(raw) = error.raw_os_error() {
        let name = match raw {
            libc::ENOENT => "ENOENT",
            libc::EACCES => "EACCES",
            libc::EPERM => "EPERM",
            libc::ENOTDIR => "ENOTDIR",
            libc::E2BIG => "E2BIG",
            libc::ENOEXEC => "ENOEXEC",
            libc::EMFILE => "EMFILE",
            libc::ENOMEM => "ENOMEM",
            libc::EAGAIN => "EAGAIN",
            libc::EINVAL => "EINVAL",
            libc::ELOOP => "ELOOP",
            libc::ENAMETOOLONG => "ENAMETOOLONG",
            _ => "",
        };
        if !name.is_empty() {
            return name.into();
        }
    }
    match error.kind() {
        std::io::ErrorKind::NotFound => "ENOENT".into(),
        std::io::ErrorKind::PermissionDenied => "EACCES".into(),
        _ => "UNKNOWN".into(),
    }
}

/// POSIX signal names Node reports (`os.constants.signals`).
#[cfg(unix)]
pub fn signal_name(number: i32) -> String {
    let known: &[(i32, &str)] = &[
        (libc::SIGHUP, "SIGHUP"),
        (libc::SIGINT, "SIGINT"),
        (libc::SIGQUIT, "SIGQUIT"),
        (libc::SIGILL, "SIGILL"),
        (libc::SIGTRAP, "SIGTRAP"),
        (libc::SIGABRT, "SIGABRT"),
        (libc::SIGBUS, "SIGBUS"),
        (libc::SIGFPE, "SIGFPE"),
        (libc::SIGKILL, "SIGKILL"),
        (libc::SIGUSR1, "SIGUSR1"),
        (libc::SIGSEGV, "SIGSEGV"),
        (libc::SIGUSR2, "SIGUSR2"),
        (libc::SIGPIPE, "SIGPIPE"),
        (libc::SIGALRM, "SIGALRM"),
        (libc::SIGTERM, "SIGTERM"),
        (libc::SIGCHLD, "SIGCHLD"),
        (libc::SIGCONT, "SIGCONT"),
        (libc::SIGSTOP, "SIGSTOP"),
        (libc::SIGTSTP, "SIGTSTP"),
        (libc::SIGTTIN, "SIGTTIN"),
        (libc::SIGTTOU, "SIGTTOU"),
        (libc::SIGURG, "SIGURG"),
        (libc::SIGXCPU, "SIGXCPU"),
        (libc::SIGXFSZ, "SIGXFSZ"),
        (libc::SIGVTALRM, "SIGVTALRM"),
        (libc::SIGPROF, "SIGPROF"),
        (libc::SIGWINCH, "SIGWINCH"),
        (libc::SIGIO, "SIGIO"),
        (libc::SIGSYS, "SIGSYS"),
    ];
    known
        .iter()
        .find(|(value, _)| *value == number)
        .map_or_else(|| format!("SIG{number}"), |(_, name)| (*name).to_owned())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TermSignal {
    Term,
    Kill,
}

/// The managed range of one spawned child: its detached group (POSIX), its
/// kill-on-close Job (Windows, when available — `launchWindowsJob`), or its
/// process tree (the Windows `fallbackOwner`).
struct RangeOwner {
    pid: u32,
    /// Serializes every final signal decision with the permanent stopped
    /// transition: the observer, the ladder, and host exit take it, so no
    /// signal leaves after the range was confirmed gone.
    decision: Mutex<()>,
    stopped: AtomicBool,
    direct_settled: AtomicBool,
    /// The last group member seen running (`liveMember`, Linux only).
    #[cfg(target_os = "linux")]
    live_member: Mutex<Option<u32>>,
    /// The Job that owns the whole range; closed at the stopped transition.
    #[cfg(windows)]
    job: Mutex<Option<std::os::windows::io::OwnedHandle>>,
    /// A Job API failure seen while the direct child still ran (`runnerFailure`
    /// before the target exit was published): it becomes the result.
    #[cfg(windows)]
    failure: Mutex<Option<ErrorValue>>,
    /// The runner's failed finish (`settleRange` after `finish(127)`): the
    /// range is never proven empty, so range observation rejects with it.
    #[cfg(windows)]
    range_failure: Mutex<Option<ErrorValue>>,
    /// The Job target's process handle (held open by the reaper until after
    /// the direct child settled), to order a failure against its exit.
    #[cfg(windows)]
    process: Mutex<Option<usize>>,
}

impl RangeOwner {
    fn new(pid: u32) -> Self {
        Self {
            pid,
            decision: Mutex::new(()),
            stopped: AtomicBool::new(false),
            direct_settled: AtomicBool::new(false),
            #[cfg(target_os = "linux")]
            live_member: Mutex::new(None),
            #[cfg(windows)]
            job: Mutex::new(None),
            #[cfg(windows)]
            failure: Mutex::new(None),
            #[cfg(windows)]
            range_failure: Mutex::new(None),
            #[cfg(windows)]
            process: Mutex::new(None),
        }
    }

    /// `runnerFailure` of the Job owner; the caller holds the decision lock.
    /// A failed Job call is an infrastructure failure, not a verdict about
    /// the range: the owned Job is released (terminated, then closed, which
    /// kills on close), the range counts as stopped, and a failure before the
    /// direct child settled becomes the result.
    #[cfg(windows)]
    fn fail_job_locked(&self, error: ErrorValue) {
        // The runner polls the direct exit before the Job, so a target that
        // already exited has its exit published first; only a failure while
        // it still runs replaces the direct result.
        if !self.direct_settled.load(Ordering::SeqCst) && self.target_running() {
            self.failure.lock().unwrap().get_or_insert(error);
        }
        self.range_failure.lock().unwrap().get_or_insert_with(|| {
            ErrorValue::coded(
                "SubprocessError",
                "subprocess-local: Windows Job runner exited with exit code 127 before proving its managed range empty",
                "SUBPROCESS_RUNNER_FAILED",
            )
        });
        if let Some(job) = self.job.lock().unwrap().take() {
            // Closing the handle still kills on close when this fails.
            let _ = win_job::terminate(&job);
        }
        self.stop_locked();
    }

    /// Whether the Job target's direct process has not exited yet; the caller
    /// holds the decision lock and the direct child has not settled.
    #[cfg(windows)]
    fn target_running(&self) -> bool {
        use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
        use windows_sys::Win32::System::Threading::WaitForSingleObject;
        self.process
            .lock()
            .unwrap()
            .is_some_and(|handle| unsafe { WaitForSingleObject(handle as _, 0) } == WAIT_TIMEOUT)
    }

    /// The range observation's rejection (`SUBPROCESS_RUNNER_FAILED`), if the
    /// owner failed instead of proving the range empty.
    fn range_failure(&self) -> Option<ErrorValue> {
        #[cfg(windows)]
        {
            self.range_failure.lock().unwrap().clone()
        }
        #[cfg(not(windows))]
        None
    }

    /// The Job failure that replaces the direct result, if one came first.
    fn take_failure(&self) -> Option<ErrorValue> {
        #[cfg(windows)]
        {
            let _decision = self.decision.lock().unwrap();
            self.failure.lock().unwrap().take()
        }
        #[cfg(not(windows))]
        None
    }

    /// The direct child was reaped; recorded under the decision lock so a
    /// signal sent before it still targets the handle-held (unreused) pid.
    fn settle_direct(&self) {
        let _decision = self.decision.lock().unwrap();
        self.direct_settled.store(true, Ordering::SeqCst);
    }

    /// The permanent stopped transition; the caller holds the decision lock.
    fn stop_locked(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        #[cfg(windows)]
        drop(self.job.lock().unwrap().take());
    }

    /// One observer step: true once the range is confirmed gone (and stays so).
    fn confirm_stopped(&self) -> bool {
        let _decision = self.decision.lock().unwrap();
        if self.alive() {
            return false;
        }
        self.stop_locked();
        true
    }

    /// Whether the range still has a member; the caller holds the decision lock.
    fn alive(&self) -> bool {
        if self.stopped.load(Ordering::SeqCst) {
            return false;
        }
        #[cfg(unix)]
        {
            let result = unsafe { libc::kill(-(self.pid as i32), 0) };
            if result == 0 {
                // A group left holding only zombies is gone (`linuxProcessGroupLiveMember`).
                #[cfg(target_os = "linux")]
                if self.direct_settled.load(Ordering::SeqCst) {
                    let known = *self.live_member.lock().unwrap();
                    match linux_group_live_member(self.pid, known) {
                        GroupMember::NoneLive => return false,
                        GroupMember::Live(member) => *self.live_member.lock().unwrap() = Some(member),
                        GroupMember::Unknown => {}
                    }
                }
                return true;
            }
            let errno = std::io::Error::last_os_error().raw_os_error();
            if errno == Some(libc::ESRCH) {
                return false;
            }
            if errno == Some(libc::EPERM) {
                return true;
            }
            !self.direct_settled.load(Ordering::SeqCst)
        }
        #[cfg(windows)]
        {
            // `isJobEmpty`; a failed query is the owner's infrastructure failure.
            let counted = self.job.lock().unwrap().as_ref().map(win_job::active_processes);
            match counted {
                Some(Ok(count)) => count != 0,
                Some(Err(error)) => {
                    self.fail_job_locked(win32_error("QueryInformationJobObject", &error, Some("active process count")));
                    false
                }
                None => !self.direct_settled.load(Ordering::SeqCst),
            }
        }
    }

    fn signal(&self, signal: TermSignal) {
        let _decision = self.decision.lock().unwrap();
        if !self.alive() {
            self.stop_locked();
            return;
        }
        self.send(signal);
    }

    /// `owner.terminateForHostExit`: synchronous final kill unless already stopped.
    fn kill_now(&self) {
        let _decision = self.decision.lock().unwrap();
        if !self.stopped.load(Ordering::SeqCst) {
            self.send(TermSignal::Kill);
        }
    }

    /// Deliver one signal; the caller holds the decision lock.
    fn send(&self, signal: TermSignal) {
        #[cfg(windows)]
        {
            // Windows paths terminate immediately (`terminateJob(job, 1)`).
            let terminated = self.job.lock().unwrap().as_ref().map(win_job::terminate);
            match terminated {
                Some(Ok(())) => return,
                Some(Err(error)) => {
                    self.fail_job_locked(win32_error("TerminateJobObject", &error, None));
                    return;
                }
                None => {}
            }
        }
        signal_tree(self.pid, signal);
    }
}

/// The Windows kill-on-close Job of one ordinary target (`spawnCurrentTokenJobProcess`,
/// `isJobEmpty`, `terminateJob`), owned in-process instead of by a runner.
#[cfg(windows)]
mod win_job {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
        TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    fn checked(value: i32) -> std::io::Result<()> {
        if value == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// `createKillOnCloseJob`; failure selects the taskkill fallback (`probeWindowsJob`).
    pub fn create() -> std::io::Result<OwnedHandle> {
        let raw = unsafe { CreateJobObjectW(null(), null()) };
        if raw.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        checked(unsafe {
            SetInformationJobObject(
                job.as_raw_handle() as _,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                std::mem::size_of_val(&limits) as u32,
            )
        })?;
        Ok(job)
    }

    pub fn assign(job: &OwnedHandle, process: RawHandle) -> std::io::Result<()> {
        checked(unsafe { AssignProcessToJobObject(job.as_raw_handle() as _, process as _) })
    }

    pub fn active_processes(job: &OwnedHandle) -> std::io::Result<u32> {
        let mut accounting: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { std::mem::zeroed() };
        checked(unsafe {
            QueryInformationJobObject(
                job.as_raw_handle() as _,
                JobObjectBasicAccountingInformation,
                (&raw mut accounting).cast(),
                std::mem::size_of_val(&accounting) as u32,
                null_mut(),
            )
        })?;
        Ok(accounting.ActiveProcesses)
    }

    /// `terminateJob(job, 1)`; a failure is the caller's infrastructure failure.
    pub fn terminate(job: &OwnedHandle) -> std::io::Result<()> {
        checked(unsafe { TerminateJobObject(job.as_raw_handle() as _, 1) })
    }

    /// One ordinary target started by the Job launcher: its process handle
    /// and the parent ends of its pipes.
    pub struct Launched {
        pub pid: u32,
        pub process: OwnedHandle,
        pub stdin: Option<std::fs::File>,
        pub stdout: Option<std::fs::File>,
        pub stderr: Option<std::fs::File>,
    }

    /// Why a Job launch failed: `CreateProcessW` itself (`asSpawnError`), or
    /// another checked Win32 call (`Win32Error`: api, error, detail).
    pub enum LaunchError {
        Create(std::io::Error),
        Win32(&'static str, std::io::Error, Option<String>),
        /// A plain `Error` (no Win32 identity).
        Plain(String),
    }

    fn win32(api: &'static str, detail: Option<String>) -> LaunchError {
        LaunchError::Win32(api, std::io::Error::last_os_error(), detail)
    }

    /// `quoteArg`: MSVCRT quoting of one argv entry.
    pub fn quote_arg(argument: &str) -> String {
        if argument.is_empty() {
            return "\"\"".into();
        }
        if !argument.chars().any(|c| c == '"' || c.is_whitespace()) {
            return argument.into();
        }
        let chars: Vec<char> = argument.chars().collect();
        let mut quoted = String::from("\"");
        let mut index = 0;
        while index < chars.len() {
            let mut backslashes = 0;
            while index < chars.len() && chars[index] == '\\' {
                backslashes += 1;
                index += 1;
            }
            if index == chars.len() {
                quoted.push_str(&"\\".repeat(backslashes * 2));
            } else if chars[index] == '"' {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
                quoted.push('"');
            } else {
                quoted.push_str(&"\\".repeat(backslashes));
                quoted.push(chars[index]);
            }
            index += 1;
        }
        quoted.push('"');
        quoted
    }

    /// `encodeWindowsEnvironment`: entries sorted by upper-cased key, each
    /// `key=value\0`, then a final `\0`.
    pub fn environment_block(env: &[(String, String)]) -> Vec<u16> {
        let mut entries: Vec<&(String, String)> = env.iter().collect();
        entries.sort_by(|left, right| {
            left.0.to_uppercase().encode_utf16().cmp(right.0.to_uppercase().encode_utf16())
        });
        let joined = entries.iter().map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join("\0");
        format!("{joined}\0\0").encode_utf16().collect()
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn pipe() -> Result<(OwnedHandle, OwnedHandle), LaunchError> {
        use windows_sys::Win32::System::Pipes::CreatePipe;
        let (mut read, mut write) = (null_mut(), null_mut());
        if unsafe { CreatePipe(&mut read, &mut write, null(), 0) } == 0 {
            return Err(win32("CreatePipe", None));
        }
        Ok(unsafe { (OwnedHandle::from_raw_handle(read as RawHandle), OwnedHandle::from_raw_handle(write as RawHandle)) })
    }

    fn null_device() -> Result<OwnedHandle, LaunchError> {
        use windows_sys::Win32::Foundation::{GENERIC_READ, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
        let name = wide("NUL");
        let raw = unsafe {
            CreateFileW(name.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut())
        };
        if raw == INVALID_HANDLE_VALUE {
            return Err(win32("CreateFileW", Some("NUL".into())));
        }
        Ok(unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) })
    }

    /// Serializes the window in which this launcher's child ends are
    /// inheritable: no two Job launches hand each other their pipes.
    static INHERITABLE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// `spawnCurrentTokenJobProcess` / `spawnJobProcess`: create the target
    /// suspended with hidden windows and exactly its three standard handles,
    /// assign it to `job`, then resume its primary thread (the creation-time
    /// thread handle). A failed assignment terminates the never-run target;
    /// a failed resume leaves it to the caller's Job, which kills on close.
    pub fn spawn_job_process(
        job: &OwnedHandle,
        application: &str,
        argv: &[String],
        cwd: &str,
        env: &[(String, String)],
        stdin_data: bool,
    ) -> Result<Launched, LaunchError> {
        use windows_sys::Win32::Foundation::{SetHandleInformation, HANDLE_FLAG_INHERIT};
        use windows_sys::Win32::System::Threading::{
            CreateProcessW, DeleteProcThreadAttributeList, InitializeProcThreadAttributeList, ResumeThread,
            TerminateProcess, UpdateProcThreadAttribute, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT,
            EXTENDED_STARTUPINFO_PRESENT, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, STARTF_USESHOWWINDOW,
            STARTF_USESTDHANDLES, STARTUPINFOEXW,
        };
        let (child_stdin, parent_stdin) = if stdin_data {
            let (read, write) = pipe()?;
            (read, Some(write))
        } else {
            (null_device()?, None)
        };
        let (parent_stdout, child_stdout) = pipe()?;
        let (parent_stderr, child_stderr) = pipe()?;
        let inherited = [child_stdin.as_raw_handle(), child_stdout.as_raw_handle(), child_stderr.as_raw_handle()];

        let mut command_line = wide(&argv.iter().map(|arg| quote_arg(arg)).collect::<Vec<_>>().join(" "));
        let application = wide(application);
        let directory = wide(cwd);
        let environment = environment_block(env);

        let mut size = 0usize;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        let mut list = vec![0usize; size.div_ceil(std::mem::size_of::<usize>()).max(1)];
        let list_ptr = list.as_mut_ptr().cast::<std::ffi::c_void>();
        if unsafe { InitializeProcThreadAttributeList(list_ptr, 1, 0, &mut size) } == 0 {
            return Err(win32("InitializeProcThreadAttributeList", None));
        }
        struct List(*mut std::ffi::c_void);
        impl Drop for List {
            fn drop(&mut self) {
                unsafe { DeleteProcThreadAttributeList(self.0) };
            }
        }
        let _list = List(list_ptr);
        if unsafe {
            UpdateProcThreadAttribute(
                list_ptr,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                inherited.as_ptr().cast(),
                std::mem::size_of_val(&inherited),
                null_mut(),
                null(),
            )
        } == 0
        {
            return Err(win32("UpdateProcThreadAttribute", Some("handle list".into())));
        }
        let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        // Hidden initial windows, console inheritance kept (no CREATE_NO_WINDOW).
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW;
        startup.StartupInfo.wShowWindow = 0; // SW_HIDE
        startup.StartupInfo.hStdInput = inherited[0] as _;
        startup.StartupInfo.hStdOutput = inherited[1] as _;
        startup.StartupInfo.hStdError = inherited[2] as _;
        startup.lpAttributeList = list_ptr;
        let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

        let created = {
            let _inheritable = INHERITABLE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            for (handle, label) in inherited.iter().zip(["stdin", "stdout", "stderr"]) {
                if unsafe { SetHandleInformation(*handle as _, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) } == 0 {
                    let error = win32("SetHandleInformation", Some(format!("{label} (enable inherit)")));
                    for handle in &inherited {
                        unsafe { SetHandleInformation(*handle as _, HANDLE_FLAG_INHERIT, 0) };
                    }
                    return Err(error);
                }
            }
            let created = unsafe {
                CreateProcessW(
                    application.as_ptr(),
                    command_line.as_mut_ptr(),
                    null(),
                    null(),
                    1,
                    CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
                    environment.as_ptr().cast(),
                    directory.as_ptr(),
                    (&raw const startup).cast(),
                    &mut info,
                )
            };
            let failure = std::io::Error::last_os_error();
            // The launcher spawns nothing else; clearing is best-effort.
            for handle in &inherited {
                unsafe { SetHandleInformation(*handle as _, HANDLE_FLAG_INHERIT, 0) };
            }
            if created == 0 {
                Err(failure)
            } else {
                Ok(())
            }
        };
        drop((child_stdin, child_stdout, child_stderr));
        created.map_err(LaunchError::Create)?;
        if info.hProcess.is_null() || info.hThread.is_null() {
            if !info.hProcess.is_null() {
                unsafe { TerminateProcess(info.hProcess, 1) };
            }
            for handle in [info.hThread, info.hProcess] {
                if !handle.is_null() {
                    drop(unsafe { OwnedHandle::from_raw_handle(handle as RawHandle) });
                }
            }
            return Err(LaunchError::Plain(format!(
                "CreateProcessW succeeded but returned null process/thread handles (pid {})",
                info.dwProcessId
            )));
        }
        let process = unsafe { OwnedHandle::from_raw_handle(info.hProcess as RawHandle) };
        let thread = unsafe { OwnedHandle::from_raw_handle(info.hThread as RawHandle) };
        let pid = info.dwProcessId;
        if let Err(error) = assign(job, process.as_raw_handle()) {
            unsafe { TerminateProcess(process.as_raw_handle() as _, 1) };
            return Err(LaunchError::Win32("AssignProcessToJobObject", error, Some(format!("pid {pid}"))));
        }
        if unsafe { ResumeThread(thread.as_raw_handle() as _) } == u32::MAX {
            let error = win32("ResumeThread", Some(format!("pid {pid}")));
            // The caller also closes the kill-on-close Job before it unlocks.
            unsafe { TerminateProcess(process.as_raw_handle() as _, 1) };
            return Err(error);
        }
        drop(thread);
        Ok(Launched {
            pid,
            process,
            stdin: parent_stdin.map(std::fs::File::from),
            stdout: Some(std::fs::File::from(parent_stdout)),
            stderr: Some(std::fs::File::from(parent_stderr)),
        })
    }

    /// `pollProcessExit` to completion: the direct exit code (a `u32`), or the
    /// failing wait/exit-code call.
    pub fn wait(process: &OwnedHandle) -> Result<u32, (&'static str, std::io::Error)> {
        use windows_sys::Win32::Foundation::WAIT_FAILED;
        use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
        if unsafe { WaitForSingleObject(process.as_raw_handle() as _, INFINITE) } == WAIT_FAILED {
            return Err(("WaitForSingleObject", std::io::Error::last_os_error()));
        }
        let mut code = 0u32;
        if unsafe { GetExitCodeProcess(process.as_raw_handle() as _, &mut code) } == 0 {
            return Err(("GetExitCodeProcess", std::io::Error::last_os_error()));
        }
        Ok(code)
    }
}

#[cfg(target_os = "linux")]
enum GroupMember {
    Live(u32),
    NoneLive,
    Unknown,
}

/// `parseProcStat`: pid, state, process group.
#[cfg(target_os = "linux")]
fn read_linux_stat(pid: u32) -> Option<(u32, String, i64)> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    if open == 0 || close <= open {
        return None;
    }
    let parsed_pid: u32 = text[..open].trim().parse().ok()?;
    let rest: Vec<&str> = text.get(close + 2..)?.split_whitespace().collect();
    let state = (*rest.first()?).to_owned();
    for field in rest.get(1..6)? {
        field.parse::<i64>().ok()?;
    }
    let pgrp: i64 = rest[2].parse().ok()?;
    if state.chars().count() != 1 || rest.get(19).is_none() {
        return None;
    }
    Some((parsed_pid, state, pgrp))
}

#[cfg(target_os = "linux")]
fn quiescent(state: &str) -> bool {
    matches!(state, "Z" | "X" | "x")
}

/// `linuxProcessGroupLiveMember`: a running member of the group, `NoneLive`
/// when every member is a zombie, `Unknown` when /proc says nothing.
#[cfg(target_os = "linux")]
fn linux_group_live_member(group: u32, known: Option<u32>) -> GroupMember {
    if let Some(known) = known {
        if let Some((_, state, pgrp)) = read_linux_stat(known) {
            if pgrp == i64::from(group) && !quiescent(&state) {
                return GroupMember::Live(known);
            }
        }
    }
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return GroupMember::Unknown;
    };
    let mut matched = false;
    for entry in entries.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|name| {
            name.bytes().all(|byte| byte.is_ascii_digit()).then(|| name.parse::<u32>().ok()).flatten()
        }) else {
            continue;
        };
        let Some((pid, state, pgrp)) = read_linux_stat(pid) else {
            continue;
        };
        if pgrp != i64::from(group) {
            continue;
        }
        matched = true;
        if !quiescent(&state) {
            return GroupMember::Live(pid);
        }
    }
    if matched {
        GroupMember::NoneLive
    } else {
        GroupMember::Unknown
    }
}

#[cfg(unix)]
fn signal_tree(pid: u32, signal: TermSignal) {
    let number = match signal {
        TermSignal::Term => libc::SIGTERM,
        TermSignal::Kill => libc::SIGKILL,
    };
    unsafe {
        if libc::kill(-(pid as i32), number) != 0 {
            libc::kill(pid as i32, number);
        }
    }
}

/// `taskkill /PID <pid> /T /F`, outcome deliberately unchecked (`taskkillProcessTree`).
#[cfg(windows)]
fn signal_tree(pid: u32, _signal: TermSignal) {
    use std::os::windows::process::CommandExt;
    if pid == 0 {
        return;
    }
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000)
        .status();
}

/// One live range and its termination ladder (`bindManagedProcess` state):
/// shared by the handle, the abort listener, the direct-child reaper, and the
/// provider's live set, which keeps it until the RANGE exit is confirmed.
struct Ladder {
    owner: Arc<RangeOwner>,
    grace: Duration,
    started: AtomicBool,
    observing: AtomicBool,
    /// Turns true at the first confirmed range absence (`rangeExitObserved`).
    exited: watch::Sender<bool>,
    done: watch::Receiver<DoneState>,
    /// Drops this range from the provider's live set (`live.delete(handle)`).
    release: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Ladder {
    fn range_exited(&self) -> bool {
        *self.exited.borrow()
    }

    /// Ownership ends once BOTH the direct result is published and the whole
    /// range exited (`handle.done.then(release, release)` with `release`
    /// awaiting `waitForExit()`); each side calls this after its own transition.
    fn try_release(&self) {
        let mut release = self.release.lock().unwrap();
        if self.range_exited() && self.done.borrow().is_some() && self.owner.range_failure().is_none() {
            if let Some(release) = release.take() {
                release();
            }
        }
    }

    /// Start (once) the range observer (`observeRangeExit` / `waitForExit`).
    fn observe(self: &Arc<Self>) {
        if self.observing.swap(true, Ordering::SeqCst) {
            return;
        }
        let ladder = self.clone();
        std::thread::spawn(move || {
            while !ladder.owner.confirm_stopped() {
                std::thread::sleep(Duration::from_millis(15));
            }
            ladder.exited.send_replace(true);
            ladder.try_release();
        });
    }

    /// `terminateWithReason`: TERM now, KILL after grace unless the range exited.
    fn terminate(self: &Arc<Self>) {
        if self.range_exited() || self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        self.observe();
        self.owner.signal(TermSignal::Term);
        let ladder = self.clone();
        std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + ladder.grace;
            loop {
                if ladder.range_exited() {
                    return;
                }
                let left = deadline.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    break;
                }
                std::thread::sleep(left.min(Duration::from_millis(15)));
            }
            if !ladder.range_exited() {
                ladder.owner.signal(TermSignal::Kill);
            }
        });
    }

    /// `owner.terminateForHostExit`: synchronous final kill unless already stopped.
    fn kill_now(&self) {
        self.owner.kill_now();
    }

    /// Resolves at confirmed range exit (`waitForExit`).
    fn wait_exit(self: &Arc<Self>) -> impl std::future::Future<Output = ()> + Send + 'static {
        self.observe();
        let mut exited = self.exited.subscribe();
        async move {
            let _ = exited.wait_for(|exited| *exited).await;
        }
    }
}

type LiveRanges = Mutex<Vec<Arc<Ladder>>>;
type LiveSet = Arc<LiveRanges>;

/// Every provider's live set, for the synchronous host-exit kill.
static HOST_EXIT_SETS: Mutex<Vec<Weak<LiveRanges>>> = Mutex::new(Vec::new());
static HOST_EXIT_HOOK: std::sync::Once = std::sync::Once::new();

extern "C" {
    fn atexit(callback: extern "C" fn()) -> std::os::raw::c_int;
}

extern "C" fn host_exit_hook() {
    terminate_all_for_host_exit();
}

/// Force-kill every live range of every local provider, synchronously. Runs
/// from the C runtime's exit hook (the original's `process.prependListener('exit')`);
/// a host that leaves without `exit` (a fatal signal) must call it itself.
pub fn terminate_all_for_host_exit() {
    let Ok(mut sets) = HOST_EXIT_SETS.lock() else {
        return;
    };
    sets.retain(|set| set.strong_count() > 0);
    for set in sets.iter().filter_map(Weak::upgrade) {
        if let Ok(live) = set.lock() {
            for ladder in live.iter() {
                ladder.kill_now();
            }
        }
    }
}

/// The local provider (`LocalSubprocessRuntime`), fallback owner only.
pub struct LocalSubprocess {
    live: LiveSet,
}

impl LocalSubprocess {
    pub fn new() -> Arc<Self> {
        let live: LiveSet = Arc::default();
        if let Ok(mut sets) = HOST_EXIT_SETS.lock() {
            sets.retain(|set| set.strong_count() > 0);
            sets.push(Arc::downgrade(&live));
        }
        HOST_EXIT_HOOK.call_once(|| unsafe {
            atexit(host_exit_hook);
        });
        Arc::new(Self {
            live,
        })
    }

    /// `disposeManagedProcesses`: terminate every live range, then resolve once
    /// each one's direct result settled AND its whole range exited.
    pub fn dispose(&self) -> crate::plugin_host::BoxFuture<'static, ()> {
        // Admission and registration happen under this same lock (`spawn`),
        // so the snapshot holds every range launched before disposal began.
        let live: Vec<Arc<Ladder>> = {
            let live = self.live.lock().unwrap();
            live.clone()
        };
        for ladder in &live {
            ladder.terminate();
        }
        let waits: Vec<_> = live
            .iter()
            .map(|ladder| {
                let mut done = ladder.done.clone();
                let exit = ladder.wait_exit();
                let ladder = ladder.clone();
                async move {
                    let _ = done.wait_for(Option::is_some).await;
                    exit.await;
                    // Disposal itself drops the joined range (`.then(() => live.delete(handle))`),
                    // not only the observer that may still be on its way there.
                    ladder.try_release();
                }
            })
            .collect();
        let set = self.live.clone();
        Box::pin(async move {
            for wait in waits {
                wait.await;
            }
            // A range whose owner failed is never proven empty: it stays owned,
            // the provider force-stops what it still owns, and teardown fails
            // (`local subprocess teardown failed`). A disposer cannot throw
            // here, so the failure is reported.
            let failures: Vec<ErrorValue> = live.iter().filter_map(|ladder| ladder.owner.range_failure()).collect();
            if !failures.is_empty() {
                for ladder in set.lock().unwrap().iter() {
                    ladder.kill_now();
                }
                let message = match failures.as_slice() {
                    [only] => only.display(),
                    _ => "local subprocess teardown failed".to_owned(),
                };
                eprintln!("dsh-subprocess-local: {message}");
            }
        })
    }

    /// Force-stop this provider's live ranges synchronously (host exit).
    pub fn terminate_for_host_exit(&self) {
        for ladder in self.live.lock().unwrap().iter() {
            ladder.kill_now();
        }
    }

    /// How many ranges this provider still owns.
    pub fn live_count(&self) -> usize {
        self.live.lock().unwrap().len()
    }
}

fn collector(mode: &Collect, label: &str, spill_dir: &Option<std::path::PathBuf>) -> Arc<OutputCollector> {
    let spill = match (mode.spill_max_bytes, spill_dir) {
        (Some(max_bytes), Some(dir)) => Some(SpillOptions {
            max_bytes,
            dir: dir.clone(),
        }),
        _ => None,
    };
    Arc::new(OutputCollector::new(mode.max_bytes, label, spill))
}

/// One collected pipe. Closing the gate is the drain boundary
/// (`stopCollectors` destroys the pipes): the reader stops within one poll
/// interval and drops — closes — its end, whoever still holds the write end.
struct Gate {
    collector: Arc<OutputCollector>,
    open: AtomicBool,
}

const PIPE_POLL: Duration = Duration::from_millis(15);

/// Read a pipe without ever blocking past the gate (POSIX: non-blocking + poll).
#[cfg(unix)]
fn pump<P>(mut source: P, gate: Arc<Gate>) -> std::sync::mpsc::Receiver<()>
where
    P: Read + std::os::unix::io::AsRawFd + Send + 'static,
{
    let (closed, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let fd = source.as_raw_fd();
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            if flags != -1 {
                libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
            }
        }
        let mut buffer = vec![0u8; 64 * 1024];
        while gate.open.load(Ordering::SeqCst) {
            let mut poll = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let ready = unsafe { libc::poll(&mut poll, 1, PIPE_POLL.as_millis() as libc::c_int) };
            if ready < 0 {
                if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                break;
            }
            if ready == 0 {
                continue;
            }
            match source.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    if gate.open.load(Ordering::SeqCst) {
                        #[cfg(test)]
                        test_hooks::before_push(&buffer[..count]);
                        gate.collector.push(&buffer[..count]);
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock
                    ) => {}
                Err(_) => break,
            }
        }
        drop(source);
        let _ = closed.send(());
    });
    receiver
}

/// Read a pipe without ever blocking past the gate (Windows: `PeekNamedPipe` polling).
#[cfg(windows)]
fn pump<P>(mut source: P, gate: Arc<Gate>) -> std::sync::mpsc::Receiver<()>
where
    P: Read + std::os::windows::io::AsRawHandle + Send + 'static,
{
    let (closed, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let handle = source.as_raw_handle();
        let mut buffer = vec![0u8; 64 * 1024];
        while gate.open.load(Ordering::SeqCst) {
            let mut available: u32 = 0;
            let ok = unsafe {
                windows_sys::Win32::System::Pipes::PeekNamedPipe(
                    handle as windows_sys::Win32::Foundation::HANDLE,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    &mut available,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                // ERROR_BROKEN_PIPE: every writer closed.
                break;
            }
            if available == 0 {
                std::thread::sleep(PIPE_POLL);
                continue;
            }
            let want = (available as usize).min(buffer.len());
            match source.read(&mut buffer[..want]) {
                Ok(0) => break,
                Ok(count) => {
                    if gate.open.load(Ordering::SeqCst) {
                        #[cfg(test)]
                        test_hooks::before_push(&buffer[..count]);
                        gate.collector.push(&buffer[..count]);
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        drop(source);
        let _ = closed.send(());
    });
    receiver
}

impl SubprocessRuntime for LocalSubprocess {
    fn spawn_piped(
        &self,
        spec: super::piped_spawn::PipedSpawnSpec,
    ) -> crate::plugin_host::BoxFuture<'static, Result<super::piped_spawn::PipedHandle, ErrorValue>> {
        super::piped_spawn::spawn_piped_local(spec)
    }
    fn spawn(&self, spec: SpawnSpec) -> Result<SubprocessHandle, ErrorValue> {
        validate_spec(&spec)?;
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| ErrorValue::error(format!("subprocess requires an async runtime: {error}")))?;
        let spill_dir = if spec.stdout.spill_max_bytes.is_some() || spec.stderr.spill_max_bytes.is_some() {
            match private_spill_dir() {
                Ok(dir) => Some(dir),
                Err(error) => {
                    eprintln!("dsh-subprocess-local: spill directory unavailable; only in-memory tails are retained: {error}");
                    None
                }
            }
        } else {
            None
        };
        let stdout = collector(&spec.stdout, "stdout", &spill_dir);
        let stderr = collector(&spec.stderr, "stderr", &spill_dir);
        let (publish, done) = watch::channel::<DoneState>(None);
        let program = spec.argv[0].clone();

        let env = child_env(&spec.env, cfg!(windows));
        // A kill-on-close Job when the capability is available now (`probeWindowsJob`
        // per spawn); otherwise the direct-child/taskkill fallback owner.
        #[cfg(windows)]
        let job = win_job::create().ok();
        #[cfg(not(windows))]
        let job: Option<()> = None;

        // Admission, launch, and registration are one step with respect to
        // disposal: `dispose` snapshots the live set under this same lock,
        // and a launch that fails releases its child before the lock ends.
        let mut live = self.live.lock().unwrap();
        let launched = match &job {
            #[cfg(windows)]
            Some(job) => launch_job_target(job, &spec, &env),
            _ => launch_fallback(&spec, &env),
        };
        let mut spawned = match launched {
            Ok(spawned) => spawned,
            Err(error) => {
                // A created target (failed assignment or resume) dies with its
                // kill-on-close Job before disposal can snapshot the live set.
                #[cfg(windows)]
                drop(job);
                drop(live);
                // Node reports spawn failures asynchronously: the handle exists and `done` rejects.
                publish.send_replace(Some(Err(Rejection::Error(error))));
                return Ok(SubprocessHandle::new(stdout, stderr, done, Arc::new(|| {})));
            }
        };
        #[cfg(test)]
        test_hooks::after_launch(&spec.argv);
        let owner = Arc::new(RangeOwner::new(spawned.id()));
        #[cfg(windows)]
        {
            *owner.job.lock().unwrap() = job;
            *owner.process.lock().unwrap() = spawned.process_handle();
        }
        #[cfg(not(windows))]
        let _ = job;
        let grace = super::signal::node_delay(spec.grace_ms);
        let ladder = Arc::new(Ladder {
            owner: owner.clone(),
            grace,
            started: AtomicBool::new(false),
            observing: AtomicBool::new(false),
            exited: watch::channel(false).0,
            done: done.clone(),
            release: Mutex::new(None),
        });
        {
            // Ownership ends only at confirmed range exit, not direct-child settlement.
            let set = Arc::downgrade(&self.live);
            let released = Arc::downgrade(&ladder);
            *ladder.release.lock().unwrap() = Some(Box::new(move || {
                if let (Some(set), Some(released)) = (set.upgrade(), released.upgrade()) {
                    set.lock().unwrap().retain(|entry| !Arc::ptr_eq(entry, &released));
                }
            }));
            live.push(ladder.clone());
            drop(live);
        }

        if let (StdinMode::Data(data), Some(mut input)) = (&spec.stdin, spawned.take_stdin()) {
            let data = data.clone().into_bytes();
            std::thread::spawn(move || {
                // Batch stdin is best-effort: outcome rides on exit and output.
                let _ = input.write_all(&data);
            });
        }
        let out_gate = Arc::new(Gate {
            collector: stdout.clone(),
            open: AtomicBool::new(true),
        });
        let err_gate = Arc::new(Gate {
            collector: stderr.clone(),
            open: AtomicBool::new(true),
        });
        let pumps = spawned.pump_outputs(&out_gate, &err_gate);

        if let Some(signal) = spec.signal.clone() {
            // The abort listener stays until the whole range exited (`removeEventListener`
            // in `observeRangeExit`), so an abort after direct settlement still terminates survivors.
            let listener = ladder.clone();
            let mut exited = ladder.exited.subscribe();
            runtime.spawn(async move {
                tokio::select! {
                    _ = signal.wait() => listener.terminate(),
                    _ = exited.wait_for(|exited| *exited) => {}
                }
            });
        }

        let reaper = ladder.clone();
        std::thread::spawn(move || {
            let status = spawned.wait(&program);
            reaper.owner.settle_direct();
            // A Job failure before the direct child settled is the result.
            let status = match reaper.owner.take_failure() {
                Some(failure) => Err(failure),
                None => status,
            };
            // `stopCollectors`: close both gates, then wait until both readers
            // stopped (each within one poll interval) BEFORE sealing, so no
            // chunk lands after the result is published.
            let stop = |pumps: &[std::sync::mpsc::Receiver<()>]| {
                out_gate.open.store(false, Ordering::SeqCst);
                err_gate.open.store(false, Ordering::SeqCst);
                for closed in pumps {
                    let _ = closed.recv();
                }
                out_gate.collector.seal();
                err_gate.collector.seal();
            };
            let outcome = match status {
                Ok(outcome) => outcome,
                Err(error) => {
                    // `fail`: terminate the range, stop the collectors, reject.
                    reaper.terminate();
                    stop(&pumps);
                    publish.send_replace(Some(Err(Rejection::Error(error))));
                    reaper.try_release();
                    return;
                }
            };
            // `release` once the range is gone; most ranges are gone already.
            reaper.observe();
            // Drain still-open collected pipes for at most the grace period, then
            // close them whoever still holds a write end.
            let deadline = std::time::Instant::now() + grace;
            for closed in &pumps {
                let left = deadline.saturating_duration_since(std::time::Instant::now());
                let _ = closed.recv_timeout(left);
            }
            stop(&pumps);
            publish.send_replace(Some(Ok(outcome)));
            reaper.try_release();
            drop(spawned);
        });

        let terminate_ladder = ladder.clone();
        Ok(SubprocessHandle::new(
            stdout,
            stderr,
            done,
            Arc::new(move || terminate_ladder.terminate()),
        ))
    }
}

/// One launched direct child: through `child_process.spawn` semantics
/// (std), or through the Windows Job launcher.
enum Spawned {
    Std(std::process::Child),
    #[cfg(windows)]
    Job(win_job::Launched),
}

impl Spawned {
    fn id(&self) -> u32 {
        match self {
            Spawned::Std(child) => child.id(),
            #[cfg(windows)]
            Spawned::Job(launched) => launched.pid,
        }
    }

    /// The Job target's process handle, for the owner's exit check.
    #[cfg(windows)]
    fn process_handle(&self) -> Option<usize> {
        match self {
            Spawned::Std(_) => None,
            Spawned::Job(launched) => {
                Some(std::os::windows::io::AsRawHandle::as_raw_handle(&launched.process) as usize)
            }
        }
    }

    fn take_stdin(&mut self) -> Option<Box<dyn Write + Send>> {
        match self {
            Spawned::Std(child) => child.stdin.take().map(|pipe| Box::new(pipe) as Box<dyn Write + Send>),
            #[cfg(windows)]
            Spawned::Job(launched) => launched.stdin.take().map(|pipe| Box::new(pipe) as Box<dyn Write + Send>),
        }
    }

    fn pump_outputs(&mut self, out: &Arc<Gate>, err: &Arc<Gate>) -> Vec<std::sync::mpsc::Receiver<()>> {
        let pumps = match self {
            Spawned::Std(child) => [
                child.stdout.take().map(|pipe| pump(pipe, out.clone())),
                child.stderr.take().map(|pipe| pump(pipe, err.clone())),
            ],
            #[cfg(windows)]
            Spawned::Job(launched) => [
                launched.stdout.take().map(|pipe| pump(pipe, out.clone())),
                launched.stderr.take().map(|pipe| pump(pipe, err.clone())),
            ],
        };
        pumps.into_iter().flatten().collect()
    }

    /// Wait for the direct child: its exit facts, or the coded failure.
    fn wait(&mut self, program: &str) -> Result<Outcome, ErrorValue> {
        match self {
            Spawned::Std(child) => child.wait().map(exit_outcome).map_err(|error| spawn_error(program, &error)),
            #[cfg(windows)]
            Spawned::Job(launched) => win_job::wait(&launched.process)
                .map(job_exit_outcome)
                .map_err(|(api, error)| win32_error(api, &error, None)),
        }
    }
}

/// `spawnSubprocess`: the detached-group / taskkill fallback through std.
fn launch_fallback(spec: &SpawnSpec, env: &[(String, String)]) -> Result<Spawned, ErrorValue> {
    let program = &spec.argv[0];
    let mut command = Command::new(program);
    command.args(&spec.argv[1..]).current_dir(&spec.cwd);
    command.env_clear();
    command.envs(env.iter().map(|(key, value)| (key, value)));
    command.stdin(match spec.stdin {
        StdinMode::Ignore => Stdio::null(),
        StdinMode::Data(_) => Stdio::piped(),
    });
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // `detached: true`: the child leads a new session and process group.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // `windowsHide: true`.
        command.creation_flags(0x0800_0000);
    }
    command.spawn().map(Spawned::Std).map_err(|error| spawn_error(program, &error))
}

/// The Windows Job launcher (`WindowsJobRunner.start`): resolve argv[0] in
/// libuv order (`.com` before `.exe` in each root), then create, assign and
/// resume the target. `CreateProcessW` failures map through `asSpawnError`;
/// any other Win32 failure keeps its `Win32Error` identity.
#[cfg(windows)]
fn launch_job_target(
    job: &std::os::windows::io::OwnedHandle,
    spec: &SpawnSpec,
    env: &[(String, String)],
) -> Result<Spawned, ErrorValue> {
    let program = &spec.argv[0];
    let host_env: Vec<(String, String)> = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect();
    let Some(application) =
        resolve_windows_executable(program, &spec.cwd, env, &executable_candidate_exists, &host_env)
    else {
        // `windowsPathNotFoundError`.
        return Err(ErrorValue {
            syscall: Some(format!("spawn {program}")),
            path: Some(program.clone()),
            ..ErrorValue::coded("Error", format!("spawn {program} ENOENT"), "ENOENT")
        });
    };
    let stdin_data = matches!(spec.stdin, StdinMode::Data(_));
    match win_job::spawn_job_process(job, &application, &spec.argv, &spec.cwd, env, stdin_data) {
        Ok(launched) => Ok(Spawned::Job(launched)),
        Err(win_job::LaunchError::Create(error)) => Err(job_spawn_error(program, error.raw_os_error().unwrap_or(0))),
        Err(win_job::LaunchError::Win32(api, error, detail)) => Err(win32_error(api, &error, detail.as_deref())),
        Err(win_job::LaunchError::Plain(message)) => Err(ErrorValue::error(message)),
    }
}

fn exit_outcome(status: std::process::ExitStatus) -> Outcome {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return Outcome {
                exit_code: None,
                signal: Some(signal_name(signal)),
            };
        }
    }
    // libuv reports `GetExitCodeProcess`'s DWORD unsigned (`decodeUint32`).
    #[cfg(windows)]
    if let Some(code) = status.code() {
        return job_exit_outcome(code as u32);
    }
    Outcome {
        exit_code: status.code().map(i64::from),
        signal: None,
    }
}

/// A Job target's direct exit (`decodeUint32`): the unsigned code as is, so
/// `0xC0000005` stays `3221225477`.
#[cfg_attr(not(windows), allow(dead_code))]
fn job_exit_outcome(code: u32) -> Outcome {
    Outcome {
        exit_code: Some(i64::from(code)),
        signal: None,
    }
}

/// `windowsEnvironmentValue`: the first key, in sorted order, whose
/// upper-cased form is `name`.
fn windows_environment_value<'a>(env: &'a [(String, String)], name: &str) -> Option<&'a str> {
    let mut keys: Vec<&(String, String)> = env.iter().collect();
    keys.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    keys.into_iter().find(|(key, _)| key.to_uppercase() == name).map(|(_, value)| value.as_str())
}

/// `windowsPathDirectories`: `;`-separated entries, each optionally quoted.
fn windows_path_directories(path: &str) -> Vec<String> {
    let path: Vec<char> = path.chars().collect();
    let index_of = |needle: char, from: usize| path.iter().skip(from).position(|&c| c == needle).map(|at| at + from);
    let mut directories = Vec::new();
    let mut start = 0;
    while start < path.len() {
        if path[start] == ';' {
            start += 1;
            continue;
        }
        let quote = path[start];
        let quoted = quote == '"' || quote == '\'';
        let from = if quoted { index_of(quote, start + 1).unwrap_or(path.len()) } else { start };
        let end = index_of(';', from).unwrap_or(path.len());
        let mut directory: &[char] = &path[start..end];
        if directory.first().is_some_and(|&c| c == '"' || c == '\'') {
            directory = &directory[1..];
        }
        if directory.last().is_some_and(|&c| c == '"' || c == '\'') {
            directory = &directory[..directory.len() - 1];
        }
        if !directory.is_empty() {
            directories.push(directory.iter().collect());
        }
        start = end + 1;
    }
    directories
}

/// `windowsSearchPathJoin`: a search root joined against the child's cwd.
fn windows_search_path_join(directory: &str, name: &str, cwd: &str) -> String {
    let slash = |c: Option<char>| matches!(c, Some('\\' | '/'));
    let dir: Vec<char> = directory.chars().collect();
    let cwd_chars: Vec<char> = cwd.chars().collect();
    let mut prefix: String = cwd.to_owned();
    let mut adjusted: String = directory.to_owned();
    if dir.len() > 2 && slash(dir.first().copied()) && slash(dir.get(1).copied()) {
        prefix = String::new();
    } else if !dir.is_empty() && slash(dir.first().copied()) {
        prefix = cwd_chars.iter().take(2).collect();
    } else if dir.len() >= 2 && dir[1] == ':' && (dir.len() < 3 || !slash(dir.get(2).copied())) {
        let drive: String = dir[..2].iter().collect();
        let cwd_drive: String = cwd_chars.iter().take(2).collect();
        if cwd_chars.len() < 2 || cwd_drive.to_lowercase() != drive.to_lowercase() {
            prefix = String::new();
        } else {
            adjusted = dir[2..].iter().collect();
        }
    } else if dir.len() > 2 && dir[1] == ':' {
        prefix = String::new();
    }
    let append = |base: String, part: &str| -> String {
        if base.is_empty() || part.is_empty() {
            return base + part;
        }
        if base.ends_with(['\\', '/', ':']) {
            base + part
        } else {
            format!("{base}\\{part}")
        }
    };
    append(append(prefix, &adjusted), name)
}

/// `windowsExecutableNames`: the exact name when it has an extension, then
/// `.com`, then `.exe`.
fn windows_executable_names(command: &str, name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let dot = chars.iter().position(|&c| c == '.');
    let has_extension = dot.is_some_and(|dot| dot + 1 < chars.len());
    let separator = if name.ends_with('.') { "" } else { "." };
    let mut names = Vec::new();
    if has_extension {
        names.push(command.to_owned());
    }
    names.push(format!("{command}{separator}com"));
    names.push(format!("{command}{separator}exe"));
    names
}

/// `resolveWindowsExecutable`: the Job launcher's libuv-order search for the
/// application name; argv[0] itself stays as given on the command line.
/// `env` is the child's environment, `current_env` the host's.
pub fn resolve_windows_executable(
    command: &str,
    cwd: &str,
    env: &[(String, String)],
    exists: &dyn Fn(&str) -> bool,
    current_env: &[(String, String)],
) -> Option<String> {
    let chars: Vec<char> = command.chars().collect();
    let mut name_start = chars.len();
    while name_start > 0 && !matches!(chars[name_start - 1], '\\' | '/' | ':') {
        name_start -= 1;
    }
    let directory: String = chars[..name_start].iter().collect();
    let name: String = chars[name_start..].iter().collect();
    let mut roots = Vec::new();
    if name_start != 0 {
        roots.push(directory);
    } else {
        if windows_environment_value(current_env, "NODEFAULTCURRENTDIRECTORYINEXEPATH").is_none() {
            roots.push(String::new());
        }
        let path = windows_environment_value(env, "PATH")
            .or_else(|| windows_environment_value(current_env, "PATH"))
            .unwrap_or("");
        roots.extend(windows_path_directories(path));
    }
    for root in roots {
        let base = windows_search_path_join(&root, &name, cwd);
        if let Some(found) = windows_executable_names(&base, &name).into_iter().find(|candidate| exists(candidate)) {
            return Some(found);
        }
    }
    None
}

/// `executableCandidateExists`: a non-directory, or a file or link entry.
#[cfg_attr(not(windows), allow(dead_code))]
fn executable_candidate_exists(candidate: &str) -> bool {
    match std::fs::metadata(candidate) {
        Ok(metadata) => !metadata.is_dir(),
        Err(_) => std::fs::symlink_metadata(candidate)
            .is_ok_and(|entry| entry.is_file() || entry.file_type().is_symlink()),
    }
}

/// `subprocessSpawnFailure(error, program)`: classify a platform spawn error.
pub fn spawn_failure(error: &ErrorValue, program: &str) -> ErrorValue {
    // Coded harness errors and errors without an errno keep their own identity.
    if error.name != "Error" {
        return error.clone();
    }
    let Some(code) = &error.code else {
        return error.clone();
    };
    let program = serde_json::Value::String(program.to_owned()).to_string();
    if code == "ENOENT" {
        return ErrorValue::coded(
            "SubprocessError",
            format!(
                "cannot start {program}: the program or the working directory does not exist ({})",
                error.message
            ),
            "SUBPROCESS_SPAWN_NOT_FOUND",
        );
    }
    ErrorValue::coded(
        "SubprocessError",
        format!("cannot start {program}: {}", error.message),
        "SUBPROCESS_SPAWN_FAILED",
    )
}

struct Opaque;
impl crate::plugin_host::ServiceBridge for Opaque {}

/// `@deepseek-ai/dsh-subprocess-local`: provides `subprocess`; live ranges
/// are terminated when the service is disposed (`local subprocess teardown`).
struct LocalSubprocessPlugin;

impl crate::plugin_host::Plugin for LocalSubprocessPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-subprocess-local"
    }
    fn apply(&self, ctx: &crate::plugin_host::Context, _config: serde_json::Value) -> Result<(), String> {
        let local = LocalSubprocess::new();
        ctx.provide(
            "subprocess",
            Arc::new(SubprocessService(local.clone())),
            Some(Arc::new(Opaque)),
        )?;
        // `local subprocess teardown`: the fiber's disposal joins every range's exit.
        ctx.effect_async(move || local.dispose())?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn crate::plugin_host::Plugin>> {
    (name == "@deepseek-ai/dsh-subprocess-local")
        .then(|| Arc::new(LocalSubprocessPlugin) as Arc<dyn crate::plugin_host::Plugin>)
}

/// Test seams for the ordering cases: a hook run inside `spawn` right after
/// launch (before registration) for an argv carrying a marker, and a pause
/// of a pipe reader between its gate check and its push for a marked chunk.
#[cfg(test)]
pub(crate) mod test_hooks {
    use std::sync::Mutex;
    use std::time::Duration;

    type Hook = Box<dyn FnOnce() + Send>;
    static LAUNCH: Mutex<Vec<(String, Hook)>> = Mutex::new(Vec::new());
    static PUSH: Mutex<Vec<(Vec<u8>, Duration)>> = Mutex::new(Vec::new());

    pub(crate) fn on_launch(marker: &str, hook: Hook) {
        LAUNCH.lock().unwrap().push((marker.to_owned(), hook));
    }

    pub(super) fn after_launch(argv: &[String]) {
        let hook = {
            let mut hooks = LAUNCH.lock().unwrap();
            hooks
                .iter()
                .position(|(marker, _)| argv.iter().any(|arg| arg.contains(marker.as_str())))
                .map(|index| hooks.remove(index).1)
        };
        if let Some(hook) = hook {
            hook();
        }
    }

    pub(crate) fn pause_push(marker: &[u8], delay: Duration) {
        PUSH.lock().unwrap().push((marker.to_vec(), delay));
    }

    pub(super) fn before_push(chunk: &[u8]) {
        let delay = {
            let mut pauses = PUSH.lock().unwrap();
            pauses
                .iter()
                .position(|(marker, _)| chunk.windows(marker.len()).any(|window| window == marker.as_slice()))
                .map(|index| pauses.remove(index).1)
        };
        if let Some(delay) = delay {
            std::thread::sleep(delay);
        }
    }
}

/// Pairs of the parent env entries a test can rely on.
#[cfg(test)]
pub(crate) fn env_map(entries: Vec<(String, String)>) -> std::collections::BTreeMap<String, String> {
    entries.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(script: &str) -> SpawnSpec {
        SpawnSpec {
            argv: vec!["bash".into(), "-c".into(), script.into()],
            cwd: std::env::temp_dir().to_string_lossy().into_owned(),
            stdin: StdinMode::Ignore,
            stdout: Collect {
                max_bytes: 64_000,
                spill_max_bytes: Some(1 << 20),
            },
            stderr: Collect {
                max_bytes: 64_000,
                spill_max_bytes: Some(1 << 20),
            },
            grace_ms: 3000.0,
            signal: None,
            env: vec![],
        }
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn collects_both_streams_and_exit_facts() {
        let local = LocalSubprocess::new();
        let handle = local.spawn(spec("echo out; echo err >&2; exit 3")).unwrap();
        let outcome = handle.done().await.unwrap();
        assert_eq!(outcome, Outcome { exit_code: Some(3), signal: None });
        assert_eq!(handle.stdout.read_from(0).text, "out\n");
        assert_eq!(handle.stderr.read_from(0).text, "err\n");
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn terminate_escalates_after_grace_for_term_trapping_children() {
        let local = LocalSubprocess::new();
        let mut trapping = spec("trap '' TERM; echo ready; sleep 30");
        trapping.grace_ms = 200.0;
        let handle = local.spawn(trapping).unwrap();
        while handle.stdout.read_from(0).text.is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        handle.terminate();
        let outcome = handle.done().await.unwrap();
        assert_eq!(outcome.signal.as_deref(), Some("SIGKILL"));
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn a_bad_cwd_rejects_done_like_node() {
        let local = LocalSubprocess::new();
        let mut bad = spec("true");
        bad.cwd = "/definitely/not/here".into();
        let handle = local.spawn(bad).unwrap();
        let Err(Rejection::Error(error)) = handle.done().await else {
            panic!("expected a spawn rejection");
        };
        assert_eq!(error.message, "spawn bash ENOENT");
        assert_eq!(
            spawn_failure(&error, "bash").message,
            "cannot start \"bash\": the program or the working directory does not exist (spawn bash ENOENT)"
        );
    }

    /// A TERM-trapping descendant that keeps the collected pipes open after
    /// the direct child exited: the drain boundary closes the pipes, the range
    /// stays owned, and disposal joins its exit (KILL after grace).
    #[tokio::test]
    #[cfg(unix)]
    async fn survivors_stay_owned_until_disposal_joins_their_exit() {
        let local = LocalSubprocess::new();
        let mut surviving = spec("(trap '' TERM; while :; do sleep 1; done) & echo started");
        surviving.grace_ms = 300.0;
        let handle = local.spawn(surviving).unwrap();
        let started = std::time::Instant::now();
        let outcome = tokio::time::timeout(Duration::from_secs(5), handle.done()).await.unwrap().unwrap();
        assert_eq!(outcome, Outcome { exit_code: Some(0), signal: None });
        assert!(started.elapsed() < Duration::from_secs(3), "the drain boundary bounds done");
        assert_eq!(handle.stdout.read_from(0).text, "started\n");
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(local.live_count(), 1, "the surviving group is still owned");
        tokio::time::timeout(Duration::from_secs(5), local.dispose()).await.expect("disposal joins the range exit");
        assert_eq!(local.live_count(), 0);
    }

    /// The drain boundary destroys the collected pipes (`stopCollectors`): a
    /// survivor that writes after it hits a closed pipe and dies of SIGPIPE,
    /// so its range ends without disposal.
    #[tokio::test]
    #[cfg(unix)]
    async fn the_drain_boundary_closes_the_pipes_for_survivors() {
        let local = LocalSubprocess::new();
        let mut surviving =
            spec("(trap '' TERM; sleep 0.6; while :; do echo late || exit 7; sleep 0.05; done) & echo started");
        surviving.grace_ms = 300.0;
        let handle = local.spawn(surviving).unwrap();
        tokio::time::timeout(Duration::from_secs(5), handle.done()).await.unwrap().unwrap();
        assert_eq!(handle.stdout.read_from(0).text, "started\n");
        let deadline = std::time::Instant::now() + Duration::from_secs(4);
        while local.live_count() > 0 && std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(local.live_count(), 0, "the late writer met a closed pipe");
        assert_eq!(handle.stdout.read_from(0).text, "started\n", "nothing is collected past the boundary");
    }

    fn settled(handle: &SubprocessHandle) -> bool {
        handle.done.borrow().is_some()
    }

    /// Codex shell2 blocker 1: a child launched just before disposal began is
    /// in disposal's snapshot.
    #[tokio::test]
    #[cfg(unix)]
    async fn disposal_cannot_miss_a_child_launched_just_before_it() {
        let local = LocalSubprocess::new();
        let marker = format!("launch-{}", uuid::Uuid::new_v4());
        let (disposing, disposal) = std::sync::mpsc::channel();
        {
            let local = local.clone();
            test_hooks::on_launch(
                &marker,
                Box::new(move || {
                    // Disposal begins on another thread while this launch is unregistered.
                    std::thread::spawn(move || {
                        let _ = disposing.send(local.dispose());
                    });
                    std::thread::sleep(Duration::from_millis(150));
                }),
            );
        }
        let handle = local.spawn(spec(&format!("sleep 30 # {marker}"))).unwrap();
        let disposal = disposal.recv_timeout(Duration::from_secs(5)).unwrap();
        tokio::time::timeout(Duration::from_secs(5), disposal).await.unwrap();
        assert!(settled(&handle), "disposal joined the child launched before it");
    }

    /// Codex shell2 blocker 2: a range that exits while its output still
    /// drains stays owned (and joined by disposal) until the result settles.
    #[tokio::test]
    #[cfg(unix)]
    async fn a_range_that_exits_while_output_drains_stays_owned_until_done() {
        let local = LocalSubprocess::new();
        // The grandchild leaves the group (a new session) holding both pipes.
        let mut escaping = spec("perl -e 'use POSIX; exit 0 if fork; POSIX::setsid(); sleep 3'");
        escaping.grace_ms = 1500.0;
        let handle = local.spawn(escaping).unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(!settled(&handle), "still draining");
        assert_eq!(local.live_count(), 1, "the range exited, the result did not");
        tokio::time::timeout(Duration::from_secs(5), local.dispose()).await.unwrap();
        assert!(settled(&handle), "disposal waited for the drained result");
    }

    /// Codex shell2 blocker 3: a reader paused between its gate check and its
    /// push lands before the result is published, never after.
    #[tokio::test]
    #[cfg(unix)]
    async fn no_chunk_lands_after_the_result_is_published() {
        let local = LocalSubprocess::new();
        let marker = format!("late-chunk-{}", uuid::Uuid::new_v4());
        test_hooks::pause_push(marker.as_bytes(), Duration::from_millis(400));
        let mut quick = spec(&format!("printf {marker}"));
        quick.grace_ms = 100.0;
        let handle = local.spawn(quick).unwrap();
        handle.done().await.unwrap();
        let first = handle.stdout.read_from(0).text;
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert_eq!(first, marker, "the paused chunk was collected before done");
        assert_eq!(handle.stdout.read_from(0).text, marker, "two reads of a finished command agree");
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn an_abort_after_direct_settlement_still_terminates_survivors() {
        let local = LocalSubprocess::new();
        let controller = super::super::signal::AbortController::new();
        let mut surviving = spec("(while :; do sleep 1; done) & echo started");
        surviving.grace_ms = 300.0;
        surviving.signal = Some(controller.signal());
        let handle = local.spawn(surviving).unwrap();
        handle.done().await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(local.live_count(), 1);
        controller.abort(AbortReason::Other("stop".into()));
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while local.live_count() > 0 && std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(local.live_count(), 0, "the abort listener outlives the direct child");
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn an_exited_range_is_released_without_disposal() {
        let local = LocalSubprocess::new();
        let handle = local.spawn(spec("echo done")).unwrap();
        handle.done().await.unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while local.live_count() > 0 && std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(local.live_count(), 0);
    }


    /// `resolveWindowsExecutable` (runner-launch.ts), cases recorded from the
    /// original's own functions in Node (core-shell/winresolve.mjs): libuv
    /// search order, `.com` before `.exe` in every root, quoted PATH entries,
    /// drive-relative and rooted search roots, NoDefaultCurrentDirectoryInExePath.
    #[test]
    fn windows_lookup_matches_the_job_launcher_search() {
        const RECORDED: &str = r#"["worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\bin\\worker.exe","C:\\bin\\worker.com"],{},"C:\\bin\\worker.com"]
["worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\work\\worker.exe","C:\\bin\\worker.com"],{},"C:\\work\\worker.exe"]
["worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\work\\worker.exe","C:\\bin\\worker.com"],{"NoDefaultCurrentDirectoryInExePath":"1"},"C:\\bin\\worker.com"]
["worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["D:\\quoted dir\\worker.exe"],{},"D:\\quoted dir\\worker.exe"]
["worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\work\\relative\\worker.exe"],{},"C:\\work\\relative\\worker.exe"]
["worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["E:\\q2\\worker.com"],{},"E:\\q2\\worker.com"]
["tool.cmd","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\bin\\tool.cmd","C:\\bin\\tool.cmd.com"],{},"C:\\bin\\tool.cmd"]
["sub\\worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\work\\sub\\worker.com","C:\\bin\\worker.com"],{},"C:\\work\\sub\\worker.com"]
["sub\\worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\bin\\worker.com"],{},null]
["worker.","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\bin\\worker.com"],{},"C:\\bin\\worker.com"]
["D:tools\\worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["D:tools\\worker.exe"],{},"D:tools\\worker.exe"]
["C:tools\\worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\work\\tools\\worker.exe","C:tools\\worker.exe"],{},"C:\\work\\tools\\worker.exe"]
["\\rooted\\worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["C:\\rooted\\worker.exe"],{},"C:\\rooted\\worker.exe"]
["\\\\srv\\share\\worker","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},["\\\\srv\\share\\worker.exe"],{},"\\\\srv\\share\\worker.exe"]
["worker","C:\\work",{},["C:\\host\\worker.exe"],{"PATH":"C:\\host"},"C:\\host\\worker.exe"]
["worker","C:\\work",{"path":"C:\\lower","PATH":"C:\\upper"},["C:\\lower\\worker.exe","C:\\upper\\worker.exe"],{},"C:\\upper\\worker.exe"]
["missing","C:\\work",{"Path":"C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\""},[],{},null]"#;
        let pairs = |value: &serde_json::Value| -> Vec<(String, String)> {
            value
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, value)| (key.clone(), value.as_str().unwrap().to_owned()))
                .collect()
        };
        for line in RECORDED.lines() {
            let case: serde_json::Value = serde_json::from_str(line).unwrap();
            let have: Vec<String> = case[3].as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_owned()).collect();
            let found = resolve_windows_executable(
                case[0].as_str().unwrap(),
                case[1].as_str().unwrap(),
                &pairs(&case[2]),
                &|candidate: &str| have.iter().any(|known| known == candidate),
                &pairs(&case[4]),
            );
            assert_eq!(found.as_deref(), case[5].as_str(), "{line}");
        }
    }

    #[test]
    fn job_exit_codes_keep_their_unsigned_value() {
        assert_eq!(job_exit_outcome(0xC000_0005).exit_code, Some(3_221_225_477));
        assert_eq!(job_exit_outcome(u32::MAX).exit_code, Some(4_294_967_295));
        assert_eq!(job_exit_outcome(1).exit_code, Some(1));
        // The std fallback's `ExitStatus::code()` is the same DWORD as an i32.
        assert_eq!(job_exit_outcome(-1_073_741_819_i32 as u32).exit_code, Some(3_221_225_477));
    }

    #[test]
    fn scrub_drops_credentials_and_managed_names() {
        std::env::set_var("SHELL_PORT_TEST_API_KEY", "x");
        std::env::set_var("dsh_shell_port_test", "x");
        std::env::set_var("SHELL_PORT_TEST_PLAIN", "y");
        let env = env_map(child_env(
            &[
                ("SHELL_PORT_TEST_API_KEY".into(), Some("kept".into())),
                ("SHELL_PORT_TEST_PLAIN".into(), None),
            ],
            false,
        ));
        assert_eq!(env.get("SHELL_PORT_TEST_API_KEY").map(String::as_str), Some("kept"));
        assert!(!env.contains_key("dsh_shell_port_test"));
        assert!(!env.contains_key("SHELL_PORT_TEST_PLAIN"));
    }

    #[test]
    fn validate_rejects_bad_grace_pre_aborted_and_empty_argv() {
        let mut bad = spec("true");
        bad.grace_ms = 0.0;
        assert!(validate_spec(&bad).unwrap_err().message.starts_with("subprocess graceMs"));
        let mut empty = spec("true");
        empty.argv = vec![String::new()];
        assert_eq!(validate_spec(&empty).unwrap_err().code.as_deref(), Some("SUBPROCESS_INVALID_ARGV"));
        let controller = super::super::signal::AbortController::new();
        controller.abort(AbortReason::Other("stop".into()));
        let mut aborted = spec("true");
        aborted.signal = Some(controller.signal());
        let error = validate_spec(&aborted).unwrap_err();
        assert_eq!((error.name.as_str(), error.message.as_str()), ("AbortError", "aborted before spawn: stop"));
    }
}
