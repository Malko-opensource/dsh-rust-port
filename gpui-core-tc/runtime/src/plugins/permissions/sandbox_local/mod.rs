//! `@deepseek-ai/dsh-sandbox-local` (packages/sandbox/sandbox-local, original
//! 841f76d): the local process-sandbox provider. It selects the platform
//! runner chain (Linux bwrap then Landlock; macOS Seatbelt; Windows the ACL
//! restricted-token runner), probes competing candidates once, and reports
//! each wrap's enforcement and stderr classification facts. Missing or
//! unusable confinement fails closed; the original argv is never returned.
//!
//! The windows-acl rung owns the write grants: one STANDING workspace-root
//! grant per workspace (the cross-session reuse cache, never revoked) and
//! one revocable grant on a RANDOM private temp directory per live
//! session/workspace pair (revoked and removed when the provider unloads).
//! The runner receives both SIDs and grants nothing itself. The rung
//! reports partial enforcement (hard links, unconfined reads, AppContainer
//! ACLs).
//!
//! Registration: the plugin provides `sandbox` as a
//! [`SandboxHandle`](crate::plugins::permissions::sandbox::SandboxHandle);
//! consumers read `ctx.get::<SandboxHandle>("sandbox")`.
//!
//! Differences from the original host:
//! - The Landlock launcher (`landlock-run`, a native binary of
//!   `@deepseek-ai/node-addon-system`) is resolved like the original's
//!   `launcherPath()`, with no config field or environment override (the
//!   original has neither; tests replace it through the internals hook).
//!   The port looks for the platform package's `bin/landlock-run` in the
//!   installed product ([`landlock_launcher_candidates`]); the original
//!   resolves the package through Node's module resolution. Without the file
//!   the rung probes unusable, as in the original.
//! - The windows-acl runner is a hidden mode of the shipped binary
//!   ([`windows_acl::runner`](super::windows_acl::runner)), not
//!   `node lib/runner.js`; the argv contract after the prefix is unchanged.
//! - A spawn or filesystem failure's `cause` carries Node's code
//!   (`ENOENT`, `EACCES`) but Rust's OS message text.
pub mod profiles;
#[cfg(test)]
mod tests;

use super::sandbox::{
    canonical_path, tmpdir, ConfinedArgv, ErrorCause, RunnerFailureRule, SandboxEnforcement,
    SandboxError, SandboxExecutionPolicy, SandboxHandle, SandboxMode, SandboxProvider,
};
use super::windows_acl::{self, AclError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use profiles::{bwrap_profile_args, landlock_profile_args, seatbelt_profile_args, LAUNCHER_BIN, LAUNCHER_FAILURE_EXIT};
use serde_json::Value;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

pub const PACKAGE: &str = "@deepseek-ai/dsh-sandbox-local";

/// The windows-acl runner's documented failure exit.
const WINDOWS_ACL_RUNNER_FAILURE_EXIT: i32 = 127;

/// One rung of a platform chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runner {
    Bwrap,
    Landlock,
    Seatbelt,
    WindowsAcl,
}

/// `PLATFORM_CHAINS`: selection is by platform first, probes second.
fn platform_chain(platform: &str) -> Vec<Runner> {
    match platform {
        "linux" => vec![Runner::Bwrap, Runner::Landlock],
        "darwin" => vec![Runner::Seatbelt],
        "win32" => vec![Runner::WindowsAcl],
        _ => Vec::new(),
    }
}

/// `process.platform` of this build.
fn host_platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        std::env::consts::OS
    }
}

/// `STATIC_ENFORCEMENT`: what a rung claims when selected without a probe.
fn static_enforcement(runner: Runner) -> SandboxEnforcement {
    match runner {
        Runner::WindowsAcl => SandboxEnforcement::Partial,
        _ => SandboxEnforcement::Full,
    }
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

/// `DENIAL_SIGNATURES`.
fn denial_signatures(runner: Runner) -> Vec<String> {
    match runner {
        Runner::Bwrap => strings(&["read-only file system"]),
        Runner::Landlock => strings(&["permission denied"]),
        Runner::Seatbelt => strings(&["operation not permitted"]),
        Runner::WindowsAcl => strings(&["access is denied", "access to the path", "permission denied", "operation not permitted"]),
    }
}

const RUNNER_COMMAND_DENIAL_SIGNATURES: [&str; 2] = ["read-only file system", "permission denied"];

/// `RUNNER_FAILURE_RULES`.
fn runner_failure_rules(runner: Runner) -> Vec<RunnerFailureRule> {
    let rule = match runner {
        Runner::Bwrap => RunnerFailureRule {
            fatal_signatures: strings(&["bwrap: "]),
            ..Default::default()
        },
        Runner::Landlock => RunnerFailureRule {
            allowed_exit_codes: Some(vec![LAUNCHER_FAILURE_EXIT]),
            fatal_signatures: vec![format!("{LAUNCHER_BIN}: ")],
            informational_lines: Some(vec![format!("{LAUNCHER_BIN}: partial enforcement (older Landlock ABI)")]),
        },
        Runner::Seatbelt => RunnerFailureRule {
            fatal_signatures: strings(&["sandbox-exec: "]),
            ..Default::default()
        },
        Runner::WindowsAcl => RunnerFailureRule {
            allowed_exit_codes: Some(vec![WINDOWS_ACL_RUNNER_FAILURE_EXIT]),
            fatal_signatures: strings(&["windows-acl-run: "]),
            informational_lines: None,
        },
    };
    vec![rule]
}

// ------------------------------------------------------------ ACL backend

/// One write capability's grants (`AclWriteGrant`).
pub trait WriteGrant: Send {
    fn add(&mut self, path: &str, standing: bool) -> Result<(), ErrorCause>;
    fn dispose(&mut self) -> Result<(), ErrorCause>;
}

/// The windows-acl surface the rung uses; tests inject a fake.
pub trait AclBackend: Send + Sync {
    fn create_grant(&self, write_sid: &str) -> Result<Box<dyn WriteGrant>, ErrorCause>;
    fn workspace_write_sid(&self, workspace_root: &str) -> String;
    fn temp_write_sid(&self, temp_dir: &str) -> String;
    fn is_temp_root_inside_workspace(&self, workspace_root: &str, temp_root: &str) -> Result<bool, ErrorCause>;
}

/// An `AclError` as a `cause`.
pub fn acl_cause(error: &AclError) -> ErrorCause {
    let mut cause = ErrorCause::new(error.name(), error.to_string());
    match error {
        AclError::Win32 { api, code, .. } => {
            cause.code = Some(windows_acl::error::WIN32_ERROR.into());
            cause.api = Some(api.clone());
            cause.win32_code = Some(*code);
        }
        AclError::Aggregate { errors, .. } => cause.errors = errors.iter().map(acl_cause).collect(),
        AclError::Message(_) => {}
    }
    cause
}

/// The Node error code of an IO failure: libuv's name for the raw OS code
/// (the errno itself on POSIX; `uv_translate_sys_error` on Windows, where
/// for example ERROR_ACCESS_DENIED is EPERM, not EACCES), falling back to
/// the error kind when there is no raw code or the table has no entry.
fn node_error_code(error: &std::io::Error) -> Option<&'static str> {
    error
        .raw_os_error()
        .and_then(raw_error_code)
        .or_else(|| kind_error_code(error.kind()))
}

#[cfg(unix)]
fn raw_error_code(raw: i32) -> Option<&'static str> {
    Some(match raw {
        libc::ENOENT => "ENOENT",
        libc::EACCES => "EACCES",
        libc::EPERM => "EPERM",
        libc::EEXIST => "EEXIST",
        libc::ENOTDIR => "ENOTDIR",
        libc::EISDIR => "EISDIR",
        libc::ENOTEMPTY => "ENOTEMPTY",
        libc::EROFS => "EROFS",
        libc::ENOSPC => "ENOSPC",
        libc::EBUSY => "EBUSY",
        libc::ENAMETOOLONG => "ENAMETOOLONG",
        libc::EINVAL => "EINVAL",
        libc::EXDEV => "EXDEV",
        libc::EMLINK => "EMLINK",
        libc::EFBIG => "EFBIG",
        libc::EINTR => "EINTR",
        libc::ELOOP => "ELOOP",
        libc::EIO => "EIO",
        libc::EMFILE => "EMFILE",
        libc::ENFILE => "ENFILE",
        _ => return None,
    })
}

#[cfg(windows)]
fn raw_error_code(raw: i32) -> Option<&'static str> {
    libuv_windows_error_code(raw as u32)
}

#[cfg(not(any(unix, windows)))]
fn raw_error_code(_raw: i32) -> Option<&'static str> {
    None
}

/// libuv's `uv_translate_sys_error` for the Win32 codes file operations
/// return (libuv src/win/error.c).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn libuv_windows_error_code(raw: u32) -> Option<&'static str> {
    Some(match raw {
        // FILE_NOT_FOUND, PATH_NOT_FOUND, INVALID_DRIVE, INVALID_NAME,
        // BAD_PATHNAME, DIRECTORY, INVALID_REPARSE_DATA
        2 | 3 | 15 | 123 | 161 | 267 | 4392 => "ENOENT",
        // INVALID_HANDLE, INVALID_FLAGS
        6 | 1004 => "EBADF",
        // BROKEN_PIPE
        109 => "EOF",
        // NOT_ENOUGH_MEMORY, OUTOFMEMORY
        8 | 14 => "ENOMEM",
        // NOT_SUPPORTED
        50 => "ENOTSUP",
        // ACCESS_DENIED, PRIVILEGE_NOT_HELD
        5 | 1314 => "EPERM",
        // NOACCESS
        998 => "EFAULT",
        // ELEVATION_REQUIRED, CANT_ACCESS_FILE
        740 | 1920 => "EACCES",
        // FILE_EXISTS, ALREADY_EXISTS
        80 | 183 => "EEXIST",
        // INVALID_FUNCTION
        1 => "EISDIR",
        // DIR_NOT_EMPTY
        145 => "ENOTEMPTY",
        // SHARING_VIOLATION, LOCK_VIOLATION
        32 | 33 => "EBUSY",
        // NOT_SAME_DEVICE
        17 => "EXDEV",
        // FILENAME_EXCED_RANGE, BUFFER_OVERFLOW
        206 | 111 => "ENAMETOOLONG",
        // INVALID_PARAMETER
        87 => "EINVAL",
        // HANDLE_DISK_FULL, DISK_FULL
        39 | 112 => "ENOSPC",
        // WRITE_PROTECT
        19 => "EROFS",
        // TOO_MANY_LINKS has no entry in libuv's table: UV_UNKNOWN.
        1142 => "UNKNOWN",
        // CANT_RESOLVE_FILENAME
        1921 => "ELOOP",
        // TOO_MANY_OPEN_FILES
        4 => "EMFILE",
        _ => return None,
    })
}

fn kind_error_code(kind: std::io::ErrorKind) -> Option<&'static str> {
    use std::io::ErrorKind::*;
    Some(match kind {
        NotFound => "ENOENT",
        PermissionDenied => "EACCES",
        AlreadyExists => "EEXIST",
        NotADirectory => "ENOTDIR",
        IsADirectory => "EISDIR",
        DirectoryNotEmpty => "ENOTEMPTY",
        ReadOnlyFilesystem => "EROFS",
        StorageFull => "ENOSPC",
        ResourceBusy => "EBUSY",
        InvalidFilename => "ENAMETOOLONG",
        InvalidInput => "EINVAL",
        CrossesDevices => "EXDEV",
        TooManyLinks => "EMLINK",
        FileTooLarge => "EFBIG",
        Interrupted => "EINTR",
        _ => return None,
    })
}

/// A Node-style fs failure (`ENOENT: no such file or directory, <syscall> '<path>'`).
fn io_cause(error: &std::io::Error, syscall: &str, path: &str) -> ErrorCause {
    let code = node_error_code(error);
    let mut cause = ErrorCause::new(
        "Error",
        match code {
            Some(code) => format!("{code}: {error}, {syscall} '{path}'"),
            None => format!("{error}, {syscall} '{path}'"),
        },
    );
    cause.code = code.map(str::to_owned);
    cause.syscall = Some(syscall.to_owned());
    cause.path = Some(path.to_owned());
    cause
}

/// The resource folder an installed product ships the Landlock launcher in:
/// `bin/landlock-run` of the `@deepseek-ai/node-addon-system-<platform>`
/// package that the original's `launcherPath()` resolves.
pub const LANDLOCK_RESOURCE_DIR: &str = "node-addon-system";

/// The original's platform package name for this host
/// (`@deepseek-ai/node-addon-system-${process.platform}-${process.arch}`).
pub(crate) fn landlock_platform_package(os: &str, arch: &str) -> String {
    let platform = match os {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let arch = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        other => other,
    };
    format!("@deepseek-ai/node-addon-system-{platform}-{arch}")
}

/// Where an installed product's `landlock-run` can be, for the running
/// executable: at each install root (beside the executable, and the root of
/// the `runtime/cli/bin` layout), the shipped resource folder
/// (`node-addon-system/bin/landlock-run`, the ripgrep resource layout), then
/// the npm platform package as the original installs it
/// (`node_modules/<platform package>/bin/landlock-run`).
pub(crate) fn landlock_launcher_candidates(exe: &std::path::Path, package: &str) -> Vec<std::path::PathBuf> {
    let mut roots = Vec::new();
    if let Some(dir) = exe.parent() {
        roots.push(dir.to_path_buf());
        if dir.ends_with("runtime/cli/bin") {
            if let Some(root) = dir.parent().and_then(std::path::Path::parent).and_then(std::path::Path::parent) {
                roots.push(root.to_path_buf());
            }
        }
    }
    let mut candidates = Vec::new();
    for root in &roots {
        candidates.push(root.join(LANDLOCK_RESOURCE_DIR).join("bin").join(LAUNCHER_BIN));
        candidates.push(root.join("node_modules").join(package).join("bin").join(LAUNCHER_BIN));
    }
    candidates
}

/// The packaged launcher for `exe` (`launcherPath()`): the first existing
/// candidate, as a trusted physical path. None when the product ships no
/// launcher, so the Landlock rung probes unusable, as the original does when
/// its platform package is absent.
pub(crate) fn packaged_landlock_launcher_for(exe: &std::path::Path, package: &str) -> Option<String> {
    landlock_launcher_candidates(exe, package)
        .into_iter()
        .find(|candidate| candidate.is_file())
        .and_then(|candidate| trusted_launcher(candidate.to_str()?).ok())
}

fn packaged_landlock_launcher() -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let package = landlock_platform_package(std::env::consts::OS, std::env::consts::ARCH);
    packaged_landlock_launcher_for(&std::env::current_exe().ok()?, &package)
}

/// The landlock launcher as a trusted absolute physical path.
pub(crate) fn trusted_launcher(path: &str) -> Result<String, String> {
    if !std::path::Path::new(path).is_absolute() {
        return Err(format!("must be an absolute path, got {}", Value::String(path.to_owned())));
    }
    crate::plugins::permissions::sandbox::realpath(path)
        .map_err(|error| format!("cannot be resolved ({error}): {}", Value::String(path.to_owned())))
}

/// The real backend: `windows_acl` on Windows; elsewhere grants fail closed.
struct NativeAcl;

impl AclBackend for NativeAcl {
    fn create_grant(&self, write_sid: &str) -> Result<Box<dyn WriteGrant>, ErrorCause> {
        #[cfg(windows)]
        {
            struct Native(windows_acl::AclWriteGrant);
            impl WriteGrant for Native {
                fn add(&mut self, path: &str, standing: bool) -> Result<(), ErrorCause> {
                    self.0.add(path, standing).map_err(|error| acl_cause(&error))
                }
                fn dispose(&mut self) -> Result<(), ErrorCause> {
                    self.0.dispose().map_err(|error| acl_cause(&error))
                }
            }
            windows_acl::AclWriteGrant::create(write_sid)
                .map(|grant| Box::new(Native(grant)) as Box<dyn WriteGrant>)
                .map_err(|error| acl_cause(&error))
        }
        #[cfg(not(windows))]
        {
            let _ = write_sid;
            Err(ErrorCause::new("Error", "AclWriteGrant requires Windows"))
        }
    }
    fn workspace_write_sid(&self, workspace_root: &str) -> String {
        windows_acl::workspace_write_sid(workspace_root)
    }
    fn temp_write_sid(&self, temp_dir: &str) -> String {
        windows_acl::temp_write_sid(temp_dir)
    }
    fn is_temp_root_inside_workspace(&self, workspace_root: &str, temp_root: &str) -> Result<bool, ErrorCause> {
        for path in [workspace_root, temp_root] {
            crate::plugins::permissions::sandbox::realpath(path).map_err(|error| io_cause(&error, "realpath", path))?;
        }
        windows_acl::is_temp_root_inside_workspace(workspace_root, temp_root).map_err(|error| acl_cause(&error))
    }
}

/// `aclPreparationFailure`.
fn acl_preparation_failure(step: &str, error: ErrorCause, cleanup: Vec<ErrorCause>) -> SandboxError {
    let failed = if cleanup.is_empty() {
        format!("{step} failed")
    } else {
        format!("{step} failed and its cleanup also failed")
    };
    let message = format!(
        "sandbox-local: windows-acl {failed}: {}. The command did not run; check that the current user can change permissions on the workspace and temp directories, or run with danger-full-access.",
        error.to_js_string()
    );
    let cause = if cleanup.is_empty() {
        error
    } else {
        let mut aggregate = ErrorCause::new("AggregateError", format!("sandbox-local windows-acl {failed}"));
        aggregate.errors = std::iter::once(error).chain(cleanup).collect();
        aggregate
    };
    SandboxError::preparation(message, "SANDBOX_PREPARATION_FAILED").with_cause(cause)
}

// --------------------------------------------------------------- internals

type Probe = Arc<dyn Fn() -> bool + Send + Sync>;

/// Test hooks (`SandboxInternals`).
#[derive(Clone, Default)]
pub struct SandboxInternals {
    /// Replaces the host platform for chain selection.
    pub platform: Option<String>,
    /// Replaces the platform's chain wholesale.
    pub chain: Option<Vec<Runner>>,
    pub probe_bwrap: Option<Probe>,
    /// The Landlock probe: `None` reads as unusable.
    pub probe_landlock: Option<Arc<dyn Fn(&str) -> Option<SandboxEnforcement> + Send + Sync>>,
    pub probe_seatbelt: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub landlock_launcher: Option<String>,
    pub seatbelt_exec: Option<String>,
    /// Replaces the windows-acl runner argv prefix (a fake runner).
    pub windows_acl_runner_args: Option<Vec<String>>,
    pub probe_windows_acl: Option<Probe>,
    /// Replaces the ambient temp root (`os.tmpdir()`) of grant materialization.
    pub temp_root: Option<String>,
    /// Replaces the private-temp-directory removal.
    pub rm_temp_dir: Option<Arc<dyn Fn(&str) -> Result<(), ErrorCause> + Send + Sync>>,
    /// Replaces the windows-acl grant surface.
    pub acl: Option<Arc<dyn AclBackend>>,
}

/// One live session/workspace pair's private temp directory and capability.
struct TempCapability {
    key: (String, String),
    dir: String,
    write_sid: String,
    grant: Box<dyn WriteGrant>,
}

#[derive(Default)]
struct Grants {
    workspace: Vec<(String, Box<dyn WriteGrant>)>,
    temp: Vec<TempCapability>,
    /// Set by unload under this same lock: no grant is published after the
    /// drain, so none can outlive cleanup.
    closed: bool,
}

/// The local process-sandbox provider (`LocalSandboxProvider`).
pub struct LocalSandboxProvider {
    ctx: Context,
    runner_command: Option<Vec<String>>,
    configured_signatures: Vec<String>,
    probe_timeout: Duration,
    landlock_launcher: Option<String>,
    /// Test hooks.
    pub internals: Mutex<SandboxInternals>,
    /// The cached chain verdict: `Some(None)` is unavailable.
    selected: Mutex<Option<Option<(Runner, SandboxEnforcement)>>>,
    grants: Mutex<Grants>,
}

/// Run `program args` with no stdio, bounded by `timeout`; `None` when it
/// cannot start or times out (killed). Like the original's `spawnSync`, it
/// blocks the caller. Captured stdout goes to an anonymous file read after
/// exit: no reader thread (host-thread policy), and a chatty child cannot
/// fill a pipe and stall.
fn run_bounded(program: &str, args: &[String], timeout: Duration, capture: bool) -> Option<(i32, String)> {
    use std::io::{Read, Seek, SeekFrom};
    use std::process::{Command, Stdio};
    let mut captured = if capture { Some(tempfile::tempfile().ok()?) } else { None };
    let stdout = match &captured {
        Some(file) => Stdio::from(file.try_clone().ok()?),
        None => Stdio::null(),
    };
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let mut output = String::new();
    if let Some(file) = captured.as_mut() {
        if file.seek(SeekFrom::Start(0)).is_ok() {
            let _ = file.read_to_string(&mut output);
        }
    }
    status.and_then(|status| status.code()).map(|code| (code, output))
}

impl LocalSandboxProvider {
    /// Validate the configuration (`new LocalSandboxProvider`).
    pub fn new(ctx: &Context, config: &Value) -> Result<Self, String> {
        if !(config.is_null() || config.is_object()) {
            return Err("sandbox-local: config must be an object".into());
        }
        let list = |key: &str| -> Result<Vec<String>, String> {
            match config.get(key) {
                None | Some(Value::Null) => Ok(Vec::new()),
                Some(Value::Array(items)) => items
                    .iter()
                    .map(|item| item.as_str().map(str::to_owned).ok_or_else(|| format!("sandbox-local: {key} entries must be strings")))
                    .collect(),
                Some(_) => Err(format!("sandbox-local: {key} must be an array of strings")),
            }
        };
        let runner = list("runnerCommand")?;
        let signatures = list("runnerFailureSignatures")?;
        if runner.is_empty() && !signatures.is_empty() {
            return Err("sandbox-local: runnerFailureSignatures requires runnerCommand".into());
        }
        if !runner.is_empty() && signatures.is_empty() {
            return Err("sandbox-local: runnerCommand requires at least one runnerFailureSignatures entry".into());
        }
        if signatures
            .iter()
            .any(|signature| super::js_trim(signature).is_empty() || signature.contains(['\r', '\n']))
        {
            return Err("sandbox-local: runnerFailureSignatures entries must be non-empty single-line strings".into());
        }
        let probe_timeout_ms = match config.get("probeTimeoutMs") {
            None | Some(Value::Null) => 5_000,
            Some(value) => value
                .as_u64()
                .ok_or("sandbox-local: probeTimeoutMs must be a non-negative integer")?,
        };
        if probe_timeout_ms == 0 {
            return Err("sandbox-local: probeTimeoutMs must be a positive finite number".into());
        }
        // Resolved once to an absolute physical path: the probe and every
        // confined argv name this exact file, never a spelling the
        // command's own cwd or PATH could redirect.
        let landlock_launcher = packaged_landlock_launcher();
        Ok(Self {
            ctx: ctx.clone(),
            runner_command: (!runner.is_empty()).then_some(runner),
            configured_signatures: signatures,
            probe_timeout: Duration::from_millis(probe_timeout_ms),
            landlock_launcher,
            internals: Mutex::default(),
            selected: Mutex::new(None),
            grants: Mutex::default(),
        })
    }

    fn hooks(&self) -> SandboxInternals {
        self.internals.lock().unwrap().clone()
    }

    fn acl(&self) -> Arc<dyn AclBackend> {
        self.hooks().acl.unwrap_or_else(|| Arc::new(NativeAcl))
    }

    /// Wrap `argv` for `policy` (`confine`), synchronously.
    pub fn confine_now(
        &self,
        argv: &[String],
        policy: &SandboxExecutionPolicy,
        signal: Option<&Signal>,
    ) -> Result<ConfinedArgv, SandboxError> {
        if signal.is_some_and(|signal| *signal.borrow()) {
            return Err(SandboxError {
                name: "AbortError",
                code: "ABORT_ERR",
                message: "This operation was aborted".into(),
                cause: None,
            });
        }
        let policy = SandboxExecutionPolicy {
            workspace_root: canonical_path(&policy.workspace_root),
            ..policy.clone()
        };
        if let Some(runner) = &self.runner_command {
            let mut wrapped = runner.clone();
            wrapped.extend(bwrap_profile_args(&policy)?);
            wrapped.push("--".into());
            wrapped.extend(argv.iter().cloned());
            return Ok(ConfinedArgv {
                argv: wrapped,
                enforcement: SandboxEnforcement::Full,
                denial_signatures: strings(&RUNNER_COMMAND_DENIAL_SIGNATURES),
                runner_failure_rules: vec![RunnerFailureRule {
                    fatal_signatures: self.configured_signatures.clone(),
                    ..Default::default()
                }],
            });
        }
        let (runner, enforcement) = self.select_runner(policy.mode)?;
        let mut wrapped = self.runner_argv(runner, &policy)?;
        wrapped.push("--".into());
        wrapped.extend(argv.iter().cloned());
        Ok(ConfinedArgv {
            argv: wrapped,
            enforcement,
            denial_signatures: denial_signatures(runner),
            runner_failure_rules: runner_failure_rules(runner),
        })
    }

    fn runner_argv(&self, runner: Runner, policy: &SandboxExecutionPolicy) -> Result<Vec<String>, SandboxError> {
        Ok(match runner {
            Runner::Bwrap => {
                let mut out = vec!["bwrap".to_owned()];
                out.extend(bwrap_profile_args(policy)?);
                out
            }
            Runner::Landlock => {
                let launcher = self
                    .landlock_launcher()
                    .ok_or_else(|| SandboxError::unavailable(policy.mode, Some("the landlock-run launcher is not configured")))?;
                let mut out = vec![launcher];
                out.extend(landlock_profile_args(policy)?);
                out
            }
            Runner::Seatbelt => {
                let mut out = vec![self.seatbelt_exec()];
                out.extend(seatbelt_profile_args(policy)?);
                out
            }
            Runner::WindowsAcl => self.windows_acl_runner_argv(policy)?,
        })
    }

    /// The windows-acl runner argv (`windowsAclRunnerArgv`): a session's
    /// workspace-write call carries its grants' SIDs; read-only and
    /// agentless calls pass the ambient temp root and no SIDs.
    fn windows_acl_runner_argv(&self, policy: &SandboxExecutionPolicy) -> Result<Vec<String>, SandboxError> {
        let mut out = self.windows_acl_runner_invocation(policy.mode)?;
        let session = match (&policy.session_id, policy.mode) {
            (Some(session), SandboxMode::WorkspaceWrite) => session,
            _ => {
                out.extend(strings(&["--workspace", &policy.workspace_root, "--temp", &tmpdir(), "--mode", policy.mode.as_str()]));
                return Ok(out);
            }
        };
        let (temp_dir, temp_sid) = self.materialize_acl_grant(session, &policy.workspace_root)?;
        let write_sid = self.acl().workspace_write_sid(&policy.workspace_root);
        out.extend(strings(&[
            "--workspace", &policy.workspace_root,
            "--temp", &temp_dir,
            "--mode", policy.mode.as_str(),
            "--write-sid", &write_sid,
            "--temp-write-sid", &temp_sid,
        ]));
        Ok(out)
    }

    /// Materialize one workspace-write policy's grants once per provider
    /// lifetime (`materializeAclGrant`); fail closed, cleaning up a half
    /// materialized temp capability.
    fn materialize_acl_grant(&self, session: &str, workspace_root: &str) -> Result<(String, String), SandboxError> {
        let acl = self.acl();
        let temp_root = self.hooks().temp_root.unwrap_or_else(tmpdir);
        let inside = acl
            .is_temp_root_inside_workspace(workspace_root, &temp_root)
            .map_err(|error| acl_preparation_failure("workspace and temp directory resolution", error, Vec::new()))?;
        if inside {
            return Err(SandboxError::preparation(
                format!("sandbox-local: windows-acl temp root must be outside the workspace: workspace={workspace_root}; temp={temp_root}. A private temp directory there would inherit the workspace grant, so the command did not run. Set TEMP and TMP to a directory outside the workspace, or open a workspace that does not contain the temp directory."),
                "SANDBOX_INVALID_TEMP_ROOT",
            ));
        }
        let mut grants = self.grants.lock().unwrap();
        if grants.closed {
            return Err(SandboxError::unavailable(
                SandboxMode::WorkspaceWrite,
                Some("the sandbox-local provider was unloaded; no new windows-acl grant is materialized"),
            ));
        }
        let write_sid = acl.workspace_write_sid(workspace_root);
        if !grants.workspace.iter().any(|(root, _)| root == workspace_root) {
            let mut grant = acl
                .create_grant(&write_sid)
                .map_err(|error| acl_preparation_failure("workspace grant", error, Vec::new()))?;
            if let Err(error) = grant.add(workspace_root, true) {
                // A standing ACE applied before a late failure is the intended
                // end state: only the SID is released.
                let cleanup = grant.dispose().err().into_iter().collect();
                return Err(acl_preparation_failure("workspace grant", error, cleanup));
            }
            grants.workspace.push((workspace_root.to_owned(), grant));
        }
        let key = (session.to_owned(), workspace_root.to_owned());
        if let Some(existing) = grants.temp.iter().find(|capability| capability.key == key) {
            return Ok((existing.dir.clone(), existing.write_sid.clone()));
        }
        let temp_dir = tempfile::Builder::new()
            .prefix("dsh-")
            .tempdir_in(&temp_root)
            .map(|dir| dir.keep().to_string_lossy().into_owned())
            .map_err(|error| {
                acl_preparation_failure(
                    "private temp directory creation",
                    io_cause(&error, "mkdtemp", &format!("{temp_root}/dsh-XXXXXX")),
                    Vec::new(),
                )
            })?;
        let temp_sid = acl.temp_write_sid(&temp_dir);
        let mut created: Option<Box<dyn WriteGrant>> = None;
        let attempt = acl.create_grant(&temp_sid).and_then(|grant| {
            let grant = created.insert(grant);
            grant.add(&temp_dir, false)
        });
        if let Err(error) = attempt {
            let mut cleanup = Vec::new();
            if let Some(mut grant) = created {
                if let Err(failure) = grant.dispose() {
                    cleanup.push(failure);
                }
            }
            if let Err(failure) = self.remove_temp_dir(&temp_dir) {
                cleanup.push(failure);
            }
            return Err(acl_preparation_failure("temp grant materialization", error, cleanup));
        }
        grants.temp.push(TempCapability {
            key,
            dir: temp_dir.clone(),
            write_sid: temp_sid.clone(),
            grant: created.expect("temp grant"),
        });
        Ok((temp_dir, temp_sid))
    }

    /// Dispose every write grant and remove the private temp directories;
    /// failures are warned, never thrown (`revokeAclGrants`).
    /// The provider stays closed to new materializations afterwards.
    pub fn revoke_acl_grants(&self) {
        let (workspace, temp) = {
            let mut grants = self.grants.lock().unwrap();
            grants.closed = true;
            (std::mem::take(&mut grants.workspace), std::mem::take(&mut grants.temp))
        };
        if workspace.is_empty() && temp.is_empty() {
            return;
        }
        let mut failures = Vec::new();
        let mut dirs = Vec::new();
        for mut grant in workspace.into_iter().map(|(_, grant)| grant) {
            if let Err(error) = grant.dispose() {
                failures.push(error);
            }
        }
        for mut capability in temp {
            if let Err(error) = capability.grant.dispose() {
                failures.push(error);
            }
            dirs.push(capability.dir);
        }
        for dir in dirs {
            if let Err(error) = self.remove_temp_dir(&dir) {
                failures.push(error);
            }
        }
        if !failures.is_empty() {
            self.ctx.warn(format!(
                "sandbox-local: windows-acl grant cleanup completed with {} failure(s)",
                failures.len()
            ));
            for failure in failures {
                self.ctx.warn(failure.to_js_string());
            }
        }
    }

    fn remove_temp_dir(&self, dir: &str) -> Result<(), ErrorCause> {
        if let Some(remove) = self.hooks().rm_temp_dir {
            return remove(dir);
        }
        match std::fs::remove_dir_all(dir) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(io_cause(&error, "rm", dir)),
            _ => Ok(()),
        }
    }

    /// The cached chain verdict (`selectRunner`).
    fn select_runner(&self, mode: SandboxMode) -> Result<(Runner, SandboxEnforcement), SandboxError> {
        let mut selected = self.selected.lock().unwrap();
        let verdict = *selected.get_or_insert_with(|| self.chain_verdict());
        verdict.ok_or_else(|| SandboxError::unavailable(mode, None))
    }

    /// Walk the chain: a sole candidate unprobed, several probed in order.
    fn chain_verdict(&self) -> Option<(Runner, SandboxEnforcement)> {
        let hooks = self.hooks();
        let chain = hooks
            .chain
            .clone()
            .unwrap_or_else(|| platform_chain(hooks.platform.as_deref().unwrap_or(host_platform())));
        match chain.as_slice() {
            [] => None,
            [sole] => Some((*sole, static_enforcement(*sole))),
            _ => chain
                .iter()
                .find_map(|runner| self.probe_runner(*runner).map(|enforcement| (*runner, enforcement))),
        }
    }

    /// One rung's functional probe (`probeRunner`): `None` is unusable.
    fn probe_runner(&self, runner: Runner) -> Option<SandboxEnforcement> {
        let hooks = self.hooks();
        let timeout = self.probe_timeout;
        let full = |passed: bool| passed.then_some(SandboxEnforcement::Full);
        match runner {
            Runner::Bwrap => full(match hooks.probe_bwrap {
                Some(probe) => probe(),
                None => {
                    let policy = SandboxExecutionPolicy {
                        mode: SandboxMode::ReadOnly,
                        workspace_root: "/".into(),
                        additional_writable_roots: None,
                        session_id: None,
                    };
                    let mut args = bwrap_profile_args(&policy).ok()?;
                    args.extend(strings(&["--", "true"]));
                    run_bounded("bwrap", &args, timeout, false).is_some_and(|(code, _)| code == 0)
                }
            }),
            Runner::Landlock => {
                let launcher = self.landlock_launcher();
                match hooks.probe_landlock {
                    Some(probe) => probe(launcher.as_deref().unwrap_or_default()),
                    None => {
                        let (code, stdout) = run_bounded(&launcher?, &strings(&["--probe"]), timeout, true)?;
                        (code == 0).then(|| {
                            if stdout.contains("partially enforced") {
                                SandboxEnforcement::Partial
                            } else {
                                SandboxEnforcement::Full
                            }
                        })
                    }
                }
            }
            Runner::Seatbelt => {
                let exec = self.seatbelt_exec();
                full(match hooks.probe_seatbelt {
                    Some(probe) => probe(&exec),
                    None => {
                        let policy = SandboxExecutionPolicy {
                            mode: SandboxMode::ReadOnly,
                            workspace_root: "/".into(),
                            additional_writable_roots: None,
                            session_id: None,
                        };
                        let mut args = seatbelt_profile_args(&policy).ok()?;
                        args.extend(strings(&["--", "true"]));
                        run_bounded(&exec, &args, timeout, false).is_some_and(|(code, _)| code == 0)
                    }
                })
            }
            Runner::WindowsAcl => {
                let passed = match hooks.probe_windows_acl {
                    Some(probe) => probe(),
                    None => {
                        let invocation = self.windows_acl_runner_invocation(SandboxMode::ReadOnly).ok()?;
                        let (program, rest) = invocation.split_first()?;
                        let temp = tmpdir();
                        let mut args = rest.to_vec();
                        args.extend(strings(&["--workspace", &temp, "--temp", &temp, "--mode", "read-only", "--", "cmd", "/c", "exit", "0"]));
                        run_bounded(program, &args, timeout, false).is_some_and(|(code, _)| code == 0)
                    }
                };
                passed.then_some(SandboxEnforcement::Partial)
            }
        }
    }

    fn landlock_launcher(&self) -> Option<String> {
        self.hooks().landlock_launcher.or_else(|| self.landlock_launcher.clone())
    }

    fn seatbelt_exec(&self) -> String {
        self.hooks().seatbelt_exec.unwrap_or_else(|| "sandbox-exec".into())
    }

    /// The windows-acl runner argv prefix: this binary's hidden runner mode.
    fn windows_acl_runner_invocation(&self, mode: SandboxMode) -> Result<Vec<String>, SandboxError> {
        if let Some(args) = self.hooks().windows_acl_runner_args {
            return Ok(args);
        }
        windows_acl::runner::runner_argv_prefix()
            .map_err(|error| SandboxError::unavailable(mode, Some(&format!("cannot locate the runner: {error}"))))
    }
}

/// The provider as the `sandbox` service.
struct Handle(Arc<LocalSandboxProvider>);

impl SandboxProvider for Handle {
    fn confine(
        &self,
        argv: Vec<String>,
        policy: SandboxExecutionPolicy,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>> {
        let result = self.0.confine_now(&argv, &policy, signal.as_ref());
        Box::pin(async move { result })
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// The diagnosis skill, registered while `skills` is present (Windows only).
struct AclSkill;

impl Plugin for AclSkill {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-sandbox-local#skills"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["skills"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        windows_acl::skill::register_acl_diagnosis_skill(ctx)
    }
}

struct SandboxLocalPlugin;

impl Plugin for SandboxLocalPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let provider = Arc::new(LocalSandboxProvider::new(ctx, &config)?);
        let handle: SandboxHandle = Arc::new(Handle(provider.clone()));
        ctx.provide("sandbox", Arc::new(handle), Some(Arc::new(Opaque)))?;
        ctx.provide("sandboxLocal", provider.clone(), Some(Arc::new(Opaque)))?;
        if cfg!(windows) && provider.runner_command.is_none() {
            ctx.plugin(Arc::new(AclSkill), Value::Null, Default::default())?;
        }
        // The temp grants are revoked with the provider; workspace grants stand.
        let owner: Weak<LocalSandboxProvider> = Arc::downgrade(&provider);
        ctx.effect(move || {
            if let Some(provider) = owner.upgrade() {
                provider.revoke_acl_grants();
            }
        })?;
        Ok(())
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(SandboxLocalPlugin)
}
