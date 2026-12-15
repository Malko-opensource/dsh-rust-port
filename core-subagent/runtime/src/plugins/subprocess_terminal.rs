//! `spawnTerminal` / `SubprocessTerminalHandle` of `@deepseek-ai/dsh-subprocess` (packages/subprocess/subprocess
//! src/types.ts) with the local provider of packages/subprocess/subprocess-local (src/terminal.ts,
//! src/shell-activity.ts and `terminalEnvironment` / `resolveExecutable` of src/index.ts).
//!
//! Unix: `forkpty`. No thread is started: the master side is non-blocking and its reads, writes and the child's
//! `waitpid` are polled by tasks on the runtime thread (thread policy). Output reaches the consumer through a bounded
//! tokio channel, which gives the back-pressure node-pty's `pause()` gives.
//!
//! Known differences from subprocess-local:
//! - Process observation reads `ps -A -o pid=,ppid=,pgid=` (tree plus process groups) instead of the platform
//!   inspector's start-identity table; members are fenced by pid only, and Linux systemd scopes (managed ranges) are
//!   not used. `inputWaiting` is always false (the original's macOS inspector also reports false; its Linux syscall
//!   scan is not ported).
//! - Output is polled (1 to 16 ms back-off) rather than event driven.
//! - Windows uses ConPTY (`subprocess_terminal_windows.rs`), type-checked only; see its own differences.
//! - There is no host-exit force kill (`terminateForHostExit`).
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use std::sync::Arc;
use tokio::sync::mpsc;

/// Signals a terminal accepts (`SubprocessTerminalSignal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalSignal {
    Int,
    Term,
    Kill,
    Tstp,
    Hup,
}

impl TerminalSignal {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "SIGINT" => Self::Int,
            "SIGTERM" => Self::Term,
            "SIGKILL" => Self::Kill,
            "SIGTSTP" => Self::Tstp,
            "SIGHUP" => Self::Hup,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Int => "SIGINT",
            Self::Term => "SIGTERM",
            Self::Kill => "SIGKILL",
            Self::Tstp => "SIGTSTP",
            Self::Hup => "SIGHUP",
        }
    }

    #[cfg(unix)]
    fn number(self) -> i32 {
        match self {
            Self::Int => libc::SIGINT,
            Self::Term => libc::SIGTERM,
            Self::Kill => libc::SIGKILL,
            Self::Tstp => libc::SIGTSTP,
            Self::Hup => libc::SIGHUP,
        }
    }
}

/// `SubprocessTerminalEnvironment.platform`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalPlatform {
    Posix,
    Windows,
}

/// `SubprocessTerminalEnvironment`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalEnvironment {
    pub platform: TerminalPlatform,
    pub default_shell: Option<String>,
}

/// `SubprocessTerminalSpawnSpec`; `env` entries are layered after the scrubbed parent environment.
#[derive(Clone, Debug)]
pub struct TerminalSpawnSpec {
    pub argv: Vec<String>,
    pub cwd: String,
    pub env: Vec<(String, String)>,
    pub rows: u16,
    pub cols: u16,
    pub terminal_type: String,
    pub shell_activity: bool,
    pub grace_ms: f64,
    pub signal: Option<Signal>,
}

/// `SubprocessOutcome` of the top-level process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalOutcome {
    pub exit_code: Option<i64>,
    pub signal: Option<String>,
}

/// `SubprocessTerminalForeground`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalForeground {
    pub process_group_id: i64,
    pub input_waiting: bool,
}

/// `SubprocessTerminalActivity.state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityState {
    Idle,
    Busy,
    Unknown,
}

/// `SubprocessTerminalActivity`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerminalActivity {
    pub state: ActivityState,
    pub revision: f64,
}

/// A provider failure: the error `name` and its message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalError {
    pub name: String,
    pub message: String,
}

impl TerminalError {
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            name: "Error".into(),
            message: message.into(),
        }
    }

    pub fn named(name: &str, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for TerminalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// `SubprocessTerminalHandle`: one live terminal process and its owned OS session.
pub trait TerminalHandle: Send + Sync {
    fn pid(&self) -> i64;
    /// `output`: UTF-8 bytes in delivery order, ending after queued output once the terminal exits. Taken once.
    fn take_output(&self) -> Option<mpsc::Receiver<Vec<u8>>>;
    /// `done`: the top-level process outcome.
    fn done(&self) -> BoxFuture<'static, Result<TerminalOutcome, String>>;
    fn write(&self, data: String) -> BoxFuture<'static, Result<(), String>>;
    fn resize(&self, cols: u16, rows: u16) -> BoxFuture<'static, Result<(), String>>;
    fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>>;
    fn inspect_activity(&self) -> BoxFuture<'static, Result<TerminalActivity, String>>;
    fn signal_foreground(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, String>>;
    /// Idempotent; a failure is retryable.
    fn terminate(&self) -> BoxFuture<'static, Result<(), String>>;
}

/// The terminal half of the subprocess seam.
pub trait SubprocessTerminals: Send + Sync {
    fn terminal_environment(&self) -> BoxFuture<'static, Result<TerminalEnvironment, TerminalError>>;
    fn spawn_terminal(
        &self,
        spec: TerminalSpawnSpec,
    ) -> BoxFuture<'static, Result<Arc<dyn TerminalHandle>, TerminalError>>;
    /// `resolveExecutable(command)`: a verified executable path.
    fn resolve_executable(&self, command: String) -> BoxFuture<'static, Result<String, TerminalError>>;
    /// Remove a file a launch created (the original runs `rm -f -- path` through the provider).
    fn remove_file(&self, path: String) -> BoxFuture<'static, Result<(), String>>;
}

/// `scrubbedParentEnv` + `childEnv` of packages/subprocess (the same rule as the shell worker's
/// `plugins::shell::subprocess::child_env`, which is not mounted in the shared crate yet): the ambient environment
/// minus credential-shaped (`KEY`, `PASSWORD`, `SECRET`, `TOKEN`) and `DSH_*` names, then `extra` with the target's
/// key semantics.
/// DEDUP at integration: copy of `plugins::shell::subprocess::child_env` (not mounted yet).
pub fn child_env(extra: &[(String, Option<String>)], windows: bool) -> Vec<(String, String)> {
    let sensitive = |key: &str| {
        let upper = key.to_uppercase();
        ["KEY", "PASSWORD", "SECRET", "TOKEN"].iter().any(|word| upper.contains(word)) || upper.starts_with("DSH_")
    };
    let mut entries: Vec<(String, Option<String>)> = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(key, _)| !sensitive(key))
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
    entries.into_iter().filter_map(|(key, value)| Some((key, value?))).collect()
}

/// POSIX signal names Node reports (`os.constants.signals`).
/// DEDUP at integration: copy of `plugins::shell::subprocess::signal_name` (not mounted yet).
#[cfg(unix)]
pub fn signal_name(number: i32) -> String {
    let known: &[(i32, &str)] = &[
        (libc::SIGHUP, "SIGHUP"), (libc::SIGINT, "SIGINT"), (libc::SIGQUIT, "SIGQUIT"), (libc::SIGILL, "SIGILL"),
        (libc::SIGTRAP, "SIGTRAP"), (libc::SIGABRT, "SIGABRT"), (libc::SIGBUS, "SIGBUS"), (libc::SIGFPE, "SIGFPE"),
        (libc::SIGKILL, "SIGKILL"), (libc::SIGUSR1, "SIGUSR1"), (libc::SIGSEGV, "SIGSEGV"), (libc::SIGUSR2, "SIGUSR2"),
        (libc::SIGPIPE, "SIGPIPE"), (libc::SIGALRM, "SIGALRM"), (libc::SIGTERM, "SIGTERM"), (libc::SIGCHLD, "SIGCHLD"),
        (libc::SIGCONT, "SIGCONT"), (libc::SIGSTOP, "SIGSTOP"), (libc::SIGTSTP, "SIGTSTP"), (libc::SIGTTIN, "SIGTTIN"),
        (libc::SIGTTOU, "SIGTTOU"), (libc::SIGURG, "SIGURG"), (libc::SIGXCPU, "SIGXCPU"), (libc::SIGXFSZ, "SIGXFSZ"),
        (libc::SIGVTALRM, "SIGVTALRM"), (libc::SIGPROF, "SIGPROF"), (libc::SIGWINCH, "SIGWINCH"), (libc::SIGIO, "SIGIO"),
        (libc::SIGSYS, "SIGSYS"),
    ];
    known
        .iter()
        .find(|(value, _)| *value == number)
        .map_or_else(|| format!("SIG{number}"), |(_, name)| (*name).to_owned())
}

pub const EXECUTABLE_NOT_FOUND: &str = "SubprocessExecutableNotFoundError";

/// The local provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalTerminals;

impl SubprocessTerminals for LocalTerminals {
    fn terminal_environment(&self) -> BoxFuture<'static, Result<TerminalEnvironment, TerminalError>> {
        Box::pin(async { Ok(local_environment()) })
    }

    fn spawn_terminal(
        &self,
        spec: TerminalSpawnSpec,
    ) -> BoxFuture<'static, Result<Arc<dyn TerminalHandle>, TerminalError>> {
        Box::pin(async move { spawn_local(spec) })
    }

    fn resolve_executable(&self, command: String) -> BoxFuture<'static, Result<String, TerminalError>> {
        Box::pin(async move { resolve_executable(&command) })
    }

    fn remove_file(&self, path: String) -> BoxFuture<'static, Result<(), String>> {
        Box::pin(async move {
            match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.to_string()),
            }
        })
    }
}

fn local_environment() -> TerminalEnvironment {
    let windows = cfg!(windows);
    let non_empty = |value: Option<String>| value.filter(|value| !value.is_empty());
    let default_shell = if windows {
        non_empty(std::env::var("ComSpec").ok())
    } else {
        non_empty(std::env::var("SHELL").ok()).or_else(login_shell)
    };
    TerminalEnvironment {
        platform: if windows {
            TerminalPlatform::Windows
        } else {
            TerminalPlatform::Posix
        },
        default_shell,
    }
}

#[cfg(unix)]
fn login_shell() -> Option<String> {
    // userInfo().shell
    let entry = unsafe { libc::getpwuid(libc::getuid()) };
    if entry.is_null() {
        return None;
    }
    let shell = unsafe { (*entry).pw_shell };
    if shell.is_null() {
        return None;
    }
    let shell = unsafe { std::ffi::CStr::from_ptr(shell) }
        .to_string_lossy()
        .into_owned();
    (!shell.is_empty()).then_some(shell)
}

#[cfg(not(unix))]
fn login_shell() -> Option<String> {
    None
}

/// `resolveExecutable` of subprocess-local against the scrubbed child environment's PATH.
pub fn resolve_executable(command: &str) -> Result<String, TerminalError> {
    if command.is_empty() {
        return Err(TerminalError::error(
            "subprocess-local: executable must be non-empty",
        ));
    }
    let absolute = std::path::Path::new(command).is_absolute();
    let quoted = serde_json::to_string(command).unwrap_or_default();
    if !absolute && (command.contains('/') || (cfg!(windows) && command.contains('\\'))) {
        return Err(TerminalError::error(format!(
            "subprocess-local: command {quoted} is a relative path; use an absolute path or a bare PATH name"
        )));
    }
    let candidates = if absolute {
        vec![std::path::PathBuf::from(command)]
    } else {
        executable_candidates(command)
    };
    for candidate in candidates {
        if is_executable_file(&candidate) {
            return Ok(candidate.to_string_lossy().into_owned());
        }
    }
    Err(TerminalError::named(
        EXECUTABLE_NOT_FOUND,
        if absolute {
            format!("subprocess-local: command {quoted} is not an executable file")
        } else {
            format!("subprocess-local: command {quoted} was not found on PATH")
        },
    ))
}

fn env_value(env: &[(String, String)], name: &str) -> Option<String> {
    if let Some((_, value)) = env.iter().find(|(key, _)| key == name) {
        return Some(value.clone());
    }
    if !cfg!(windows) {
        return None;
    }
    env.iter()
        .find(|(key, _)| key.to_uppercase() == name)
        .map(|(_, value)| value.clone())
}

fn executable_candidates(command: &str) -> Vec<std::path::PathBuf> {
    let env = child_env(&[], cfg!(windows));
    let path = env_value(&env, "PATH").unwrap_or_default();
    let extensions: Vec<String> =
        if cfg!(windows) && std::path::Path::new(command).extension().is_none() {
            env_value(&env, "PATHEXT")
                .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into())
                .split(';')
                .map(str::to_string)
                .collect()
        } else {
            vec![String::new()]
        };
    let cwd = std::env::current_dir().unwrap_or_default();
    let delimiter = if cfg!(windows) { ';' } else { ':' };
    let mut out = Vec::new();
    for directory in path.split(delimiter) {
        for extension in &extensions {
            // path.resolve(cwd, directory, command + extension); an empty directory is the cwd.
            out.push(cwd.join(directory).join(format!("{command}{extension}")));
        }
    }
    out
}

fn is_executable_file(path: &std::path::Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        unsafe { libc::access(c.as_ptr(), libc::X_OK) == 0 }
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[cfg(windows)]
#[path = "subprocess_terminal_windows.rs"]
mod windows;

#[cfg(windows)]
fn spawn_local(spec: TerminalSpawnSpec) -> Result<Arc<dyn TerminalHandle>, TerminalError> {
    windows::spawn(spec).map(|handle| handle as Arc<dyn TerminalHandle>)
}

#[cfg(not(any(unix, windows)))]
fn spawn_local(_spec: TerminalSpawnSpec) -> Result<Arc<dyn TerminalHandle>, TerminalError> {
    Err(TerminalError::named(
        "SubprocessError",
        "subprocess: terminals are unavailable",
    ))
}

#[cfg(unix)]
fn spawn_local(spec: TerminalSpawnSpec) -> Result<Arc<dyn TerminalHandle>, TerminalError> {
    unix::spawn(spec).map(|handle| handle as Arc<dyn TerminalHandle>)
}

/// `ShellActivity` / `prepareShellActivity` (src/shell-activity.ts): interactive bash and zsh report prompt and
/// command transitions to a private state file.
pub mod activity {
    use super::{ActivityState, TerminalActivity, TerminalError};
    use std::path::{Path, PathBuf};

    pub struct ShellActivity {
        directory: PathBuf,
        pub argv: Vec<String>,
        pub env: Vec<(String, String)>,
        revision: f64,
        observed: String,
        invalidated: Option<String>,
    }

    fn quote(value: &str) -> String {
        format!("'{}'", value.replace('\'', "'\\''"))
    }

    impl ShellActivity {
        pub fn invalidate(&mut self) {
            self.invalidated = Some(self.read());
            self.revision += 1.0;
        }

        pub fn inspect(&mut self, pid: i64) -> TerminalActivity {
            let record = self.read();
            if record != self.observed {
                self.observed = record.clone();
                self.revision += 1.0;
            }
            let state = match parse_record(&record) {
                Some((record_pid, state))
                    if Some(&record) != self.invalidated.as_ref()
                        && record_pid == pid.to_string() =>
                {
                    state
                }
                _ => ActivityState::Unknown,
            };
            TerminalActivity {
                state,
                revision: self.revision,
            }
        }

        pub fn dispose(&self) {
            let _ = std::fs::remove_dir_all(&self.directory);
        }

        pub fn directory(&self) -> &Path {
            &self.directory
        }

        fn read(&self) -> String {
            std::fs::read(self.directory.join("state"))
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default()
        }
    }

    /// `/^(\d+):(\d+):(idle|busy)\n?$/u`.
    pub fn parse_record(record: &str) -> Option<(String, ActivityState)> {
        let body = record.strip_suffix('\n').unwrap_or(record);
        let mut parts = body.splitn(3, ':');
        let pid = parts.next()?;
        let sequence = parts.next()?;
        let state = parts.next()?;
        let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        if !digits(pid) || !digits(sequence) {
            return None;
        }
        let state = match state {
            "idle" => ActivityState::Idle,
            "busy" => ActivityState::Busy,
            _ => return None,
        };
        Some((pid.to_string(), state))
    }

    fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path)?.write_all(text.as_bytes())
    }

    #[cfg(unix)]
    fn make_temp_dir() -> std::io::Result<PathBuf> {
        use std::os::unix::ffi::OsStrExt;
        let template = std::env::temp_dir().join("dsh-shell-XXXXXX");
        let mut bytes = template.as_os_str().as_bytes().to_vec();
        bytes.push(0);
        let pointer = unsafe { libc::mkdtemp(bytes.as_mut_ptr().cast()) };
        if pointer.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        bytes.pop();
        Ok(PathBuf::from(std::ffi::OsStr::from_bytes(&bytes)))
    }

    #[cfg(not(unix))]
    fn make_temp_dir() -> std::io::Result<PathBuf> {
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }

    /// `prepareShellActivity(spec, env, platform)`.
    pub fn prepare(
        argv: &[String],
        requested: bool,
        env: &[(String, String)],
    ) -> Result<Option<ShellActivity>, TerminalError> {
        if !requested || cfg!(windows) || argv.len() != 2 || argv[1] != "-i" {
            return Ok(None);
        }
        let shell = Path::new(&argv[0])
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if shell != "bash" && shell != "zsh" {
            return Ok(None);
        }
        let directory =
            make_temp_dir().map_err(|error| TerminalError::error(error.to_string()))?;
        let result = write_hooks(&directory, &shell, argv, env);
        if result.is_err() {
            let _ = std::fs::remove_dir_all(&directory);
        }
        result
            .map(Some)
            .map_err(|error| TerminalError::error(error.to_string()))
    }

    fn write_hooks(
        directory: &Path,
        shell: &str,
        argv: &[String],
        env: &[(String, String)],
    ) -> std::io::Result<ShellActivity> {
        let path = |name: &str| directory.join(name).to_string_lossy().into_owned();
        let state = quote(&path("state"));
        let guards = quote(&path("guards"));
        let make = |argv: Vec<String>, env: Vec<(String, String)>| ShellActivity {
            directory: directory.to_path_buf(),
            argv,
            env,
            revision: 0.0,
            observed: String::new(),
            invalidated: None,
        };
        if shell == "bash" {
            let rc = path("bashrc");
            let ps0 = quote(&format!(
                "$(builtin printf '%s:%s:busy' \"$__dsh_shell_pid\" \"$__dsh_shell_sequence\" >| {state})"
            ));
            let lines = [
                "[[ ! -r ~/.bashrc ]] || builtin source ~/.bashrc".to_string(),
                "if (( BASH_VERSINFO[0] > 4 || (BASH_VERSINFO[0] == 4 && BASH_VERSINFO[1] >= 4) )) && [[ ! $(declare -p PROMPT_COMMAND PS0 2>/dev/null) =~ declare\\ -[^[:space:]]*r ]]; then".into(),
                "  __dsh_shell_pid=$BASHPID; __dsh_shell_sequence=0".into(),
                "  __dsh_shell_idle() {".into(),
                "    local result=$?".into(),
                "    if [[ $BASHPID == \"$__dsh_shell_pid\" ]]; then".into(),
                "      (( ++__dsh_shell_sequence ))".into(),
                "      local activity=idle".into(),
                format!("      builtin trap -p >| {guards}"),
                format!("      [[ ! -s {guards} ]] || activity=unknown"),
                format!("      builtin printf '%s:%s:%s\\n' \"$BASHPID\" \"$__dsh_shell_sequence\" \"$activity\" >| {state}"),
                "    fi".into(),
                "    return \"$result\"".into(),
                "  }".into(),
                "  if [[ $(declare -p PROMPT_COMMAND 2>/dev/null) == \"declare -a \"* ]]; then".into(),
                "    PROMPT_COMMAND+=(__dsh_shell_idle)".into(),
                "  else".into(),
                "    PROMPT_COMMAND=\"${PROMPT_COMMAND}\"$'\\n'\"__dsh_shell_idle\"".into(),
                "  fi".into(),
                format!("  PS0+={ps0}"),
                "fi".into(),
                String::new(),
            ];
            write_new(Path::new(&rc), &lines.join("\n"))?;
            return Ok(make(
                vec![argv[0].clone(), "--rcfile".into(), rc, "-i".into()],
                env.to_vec(),
            ));
        }
        let zdotdir = env
            .iter()
            .find(|(key, _)| key == "ZDOTDIR")
            .map(|(_, value)| value);
        let lines = [
            match zdotdir {
                None => "unset ZDOTDIR".to_string(),
                Some(value) => format!("ZDOTDIR={}", quote(value)),
            },
            "[[ ! -r ${ZDOTDIR:-$HOME}/.zshenv ]] || builtin source \"${ZDOTDIR:-$HOME}/.zshenv\"".into(),
            "typeset -g __dsh_shell_pid=$$ __dsh_shell_sequence=0".into(),
            "__dsh_shell_activity() {".into(),
            "  (( ZSH_SUBSHELL == 0 && $$ == __dsh_shell_pid )) || return".into(),
            "  (( ++__dsh_shell_sequence ))".into(),
            format!("  builtin printf '%s:%s:%s\\n' \"$$\" \"$__dsh_shell_sequence\" \"$1\" >| {state}"),
            "  return 0".into(),
            "}".into(),
            "__dsh_shell_idle() {".into(),
            format!("  {{ builtin trap; zle -F; }} >| {guards}"),
            "  if [[ $CONTEXT != start || -n $BUFFER ]]; then __dsh_shell_activity busy".into(),
            format!("  elif [[ -s {guards} || -n ${{(k)functions[(I)TRAP*]}} ]]; then __dsh_shell_activity unknown"),
            "  else __dsh_shell_activity idle; fi".into(),
            "}".into(),
            "__dsh_shell_busy() { __dsh_shell_activity busy }".into(),
            "__dsh_shell_init() {".into(),
            "  autoload -Uz add-zle-hook-widget add-zsh-hook".into(),
            "  add-zle-hook-widget line-init __dsh_shell_idle".into(),
            "  add-zle-hook-widget line-finish __dsh_shell_busy".into(),
            "  add-zsh-hook preexec __dsh_shell_busy".into(),
            "  precmd_functions=(${precmd_functions:#__dsh_shell_init})".into(),
            "}".into(),
            "typeset -ga precmd_functions".into(),
            "precmd_functions+=(__dsh_shell_init)".into(),
            String::new(),
        ];
        write_new(&directory.join(".zshenv"), &lines.join("\n"))?;
        let mut env: Vec<(String, String)> = env
            .iter()
            .filter(|(key, _)| key != "ZDOTDIR")
            .cloned()
            .collect();
        env.push((
            "ZDOTDIR".into(),
            directory.to_string_lossy().into_owned(),
        ));
        Ok(make(argv.to_vec(), env))
    }
}

#[cfg(unix)]
mod unix {
    use super::activity::{self, ShellActivity};
    use super::{
        ActivityState, TerminalActivity, TerminalError, TerminalForeground, TerminalHandle,
        TerminalOutcome, TerminalSignal, TerminalSpawnSpec,
    };
    use crate::plugin_host::BoxFuture;
    use std::collections::{BTreeSet, HashMap};
    use std::ffi::CString;
    use std::sync::{Arc, Mutex, Weak};
    use tokio::sync::{mpsc, watch};
    use tokio::time::{sleep, Duration, Instant};

    type Cleanup = watch::Receiver<Option<Result<(), String>>>;

    struct State {
        output: Option<mpsc::Receiver<Vec<u8>>>,
        tracked: BTreeSet<i32>,
        activity_key: String,
        activity_revision: f64,
        quiescent: bool,
        cleanup: Option<Cleanup>,
        shell: Option<ShellActivity>,
    }

    pub(super) struct UnixTerminal {
        me: Weak<UnixTerminal>,
        pid: i32,
        master: i32,
        grace: Duration,
        outcome: watch::Sender<Option<TerminalOutcome>>,
        auto_terminate: bool,
        state: Mutex<State>,
    }

    impl Drop for UnixTerminal {
        fn drop(&mut self) {
            unsafe { libc::close(self.master) };
            if let Some(shell) = self.state.get_mut().ok().and_then(|state| state.shell.take()) {
                shell.dispose();
            }
        }
    }

    fn checked(what: &str, value: &str) -> Result<CString, TerminalError> {
        CString::new(value).map_err(|_| {
            TerminalError::error(format!(
                "The argument '{what}' must be a string without null bytes. Received {}",
                serde_json::to_string(value).unwrap_or_default()
            ))
        })
    }

    /// Program candidates in `execvp` order, resolved before the fork.
    fn exec_candidates(program: &str, env: &[(String, String)]) -> Vec<CString> {
        if program.contains('/') {
            return CString::new(program).into_iter().collect();
        }
        let path = env
            .iter()
            .find(|(key, _)| key == "PATH")
            .map(|(_, value)| value.as_str())
            // The libc default search path when PATH is unset (`_PATH_DEFPATH` on macOS, glibc's `/bin:/usr/bin`).
            .unwrap_or(if cfg!(target_os = "linux") { "/bin:/usr/bin" } else { "/usr/bin:/bin" });
        path.split(':')
            .filter_map(|directory| {
                let directory = if directory.is_empty() { "." } else { directory };
                CString::new(format!("{directory}/{program}")).ok()
            })
            .collect()
    }

    pub(super) fn spawn(spec: TerminalSpawnSpec) -> Result<Arc<UnixTerminal>, TerminalError> {
        let program = spec.argv.first().cloned().unwrap_or_default();
        if program.is_empty() {
            return Err(TerminalError::named(
                "SubprocessError",
                "subprocess-local: terminal argv must contain a program",
            ));
        }
        if let Some(signal) = &spec.signal {
            if *signal.borrow() {
                return Err(TerminalError::named(
                    "AbortError",
                    "This operation was aborted",
                ));
            }
        }
        for (index, value) in spec.argv.iter().enumerate() {
            let what = if index == 0 {
                "file".to_string()
            } else {
                format!("args[{}]", index - 1)
            };
            checked(&what, value)?;
        }
        // unixTerminal.js: `cwd = opt.cwd || process.cwd()`, and the child's `PWD` is that directory.
        let cwd_text = if spec.cwd.is_empty() {
            std::env::current_dir()
                .map(|dir| dir.to_string_lossy().into_owned())
                .unwrap_or_default()
        } else {
            spec.cwd.clone()
        };
        let cwd = checked("options.cwd", &cwd_text)?;
        let extras: Vec<(String, Option<String>)> = spec
            .env
            .iter()
            .map(|(key, value)| (key.clone(), Some(value.clone())))
            .collect();
        let env = super::child_env(&extras, false);
        for (key, value) in &env {
            let what = format!("options.env['{key}']");
            checked(&what, key)?;
            checked(&what, value)?;
        }
        let shell = activity::prepare(&spec.argv, spec.shell_activity, &env)?;
        let (argv, mut env) = match &shell {
            Some(shell) => (shell.argv.clone(), shell.env.clone()),
            None => (spec.argv.clone(), env),
        };
        env.retain(|(key, _)| key != "TERM");
        env.push(("TERM".into(), spec.terminal_type.clone()));
        env.retain(|(key, _)| key != "PWD");
        env.push(("PWD".into(), cwd_text.clone()));
        let c_env: Vec<CString> = env
            .iter()
            .filter_map(|(key, value)| CString::new(format!("{key}={value}")).ok())
            .collect();
        let c_argv: Vec<CString> = argv
            .iter()
            .filter_map(|arg| CString::new(arg.as_str()).ok())
            .collect();
        let candidates = exec_candidates(&argv[0], &env);
        let mut argv_ptrs: Vec<*const libc::c_char> = c_argv.iter().map(|arg| arg.as_ptr()).collect();
        argv_ptrs.push(std::ptr::null());
        let mut env_ptrs: Vec<*const libc::c_char> = c_env.iter().map(|entry| entry.as_ptr()).collect();
        env_ptrs.push(std::ptr::null());
        let mut size = libc::winsize {
            ws_row: spec.rows,
            ws_col: spec.cols,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // `/bin/sh <file> args...` for a script without a shebang; slot 1 is filled in the child.
        let sh_path = CString::new("/bin/sh").unwrap();
        let mut sh_argv: Vec<*const libc::c_char> = vec![sh_path.as_ptr(), std::ptr::null()];
        sh_argv.extend(c_argv.iter().skip(1).map(|arg| arg.as_ptr()));
        sh_argv.push(std::ptr::null());
        let chdir_failed: &[u8] = b"chdir(2) failed.: ";
        let exec_failed: &[u8] = b"execvp(3) failed.: ";
        // Prepared before the fork: the child may only call async-signal-safe functions (no allocation, no
        // strerror, no locks another thread could hold at the fork).
        let errors = errno_messages();
        let mut termios = node_pty_termios();
        let close_limit = inherited_fd_limit();
        let mut master: libc::c_int = -1;
        // node-pty blocks every signal across the fork and restores the mask in the parent (pty.cc).
        let mut all: libc::sigset_t = unsafe { std::mem::zeroed() };
        let mut previous: libc::sigset_t = unsafe { std::mem::zeroed() };
        unsafe {
            libc::sigfillset(&mut all);
            libc::pthread_sigmask(libc::SIG_SETMASK, &all, &mut previous);
        }
        // SAFETY: the child only calls async-signal-safe functions on data prepared before the fork.
        let pid = unsafe { libc::forkpty(&mut master, std::ptr::null_mut(), &mut termios, &mut size) };
        if pid == 0 {
            unsafe {
                // Default dispositions first, then an empty mask (node-pty: `pty_sanitize_signals`).
                for signal in 1..65 {
                    if signal != libc::SIGKILL && signal != libc::SIGSTOP {
                        libc::signal(signal, libc::SIG_DFL);
                    }
                }
                let mut empty: libc::sigset_t = std::mem::zeroed();
                libc::sigemptyset(&mut empty);
                libc::sigprocmask(libc::SIG_SETMASK, &empty, std::ptr::null_mut());
                // The shell keeps only the slave on 0, 1 and 2 (node-pty: POSIX_SPAWN_CLOEXEC_DEFAULT on macOS,
                // `pty_close_inherited_fds` on Linux).
                close_inherited_fds(close_limit);
                let report = |prefix: &[u8]| {
                    let errno = *errno_location();
                    libc::write(2, prefix.as_ptr().cast(), prefix.len());
                    match errors.iter().find(|(code, _)| *code == errno) {
                        Some((_, text)) => {
                            libc::write(2, text.as_ptr().cast(), text.len());
                        }
                        None => {
                            // strerror's "Unknown error: N", formatted without allocating.
                            let label = b"Unknown error: ";
                            libc::write(2, label.as_ptr().cast(), label.len());
                            let mut digits = [0u8; 12];
                            let mut at = digits.len();
                            let negative = errno < 0;
                            let mut value = (errno as i64).unsigned_abs();
                            loop {
                                at -= 1;
                                digits[at] = b'0' + (value % 10) as u8;
                                value /= 10;
                                if value == 0 {
                                    break;
                                }
                            }
                            if negative {
                                at -= 1;
                                digits[at] = b'-';
                            }
                            libc::write(2, digits[at..].as_ptr().cast(), digits.len() - at);
                        }
                    }
                    libc::write(2, b"\n".as_ptr().cast(), 1);
                };
                // macOS: node-pty's spawn-helper exits 1 without a message when chdir or execvp fails; Linux: the
                // forked child prints perror text first.
                let silent = cfg!(any(target_os = "macos", target_os = "ios"));
                if *cwd.as_ptr() != 0 && libc::chdir(cwd.as_ptr()) != 0 {
                    if !silent {
                        report(chdir_failed);
                    }
                    libc::_exit(1);
                }
                // execvp: try each PATH candidate; EACCES is remembered and reported if nothing runs; a file the
                // kernel cannot execute (ENOEXEC) is run by /bin/sh.
                let mut denied = false;
                for candidate in &candidates {
                    libc::execve(candidate.as_ptr(), argv_ptrs.as_ptr(), env_ptrs.as_ptr());
                    let errno = *errno_location();
                    if errno == libc::ENOEXEC {
                        sh_argv[1] = candidate.as_ptr();
                        libc::execve(sh_path.as_ptr(), sh_argv.as_ptr(), env_ptrs.as_ptr());
                        break;
                    }
                    if errno == libc::EACCES {
                        denied = true;
                    } else if !matches!(
                        errno,
                        libc::ENOENT | libc::ENOTDIR | libc::ESTALE | libc::ENODEV | libc::ETIMEDOUT
                    ) {
                        break;
                    }
                }
                if denied && *errno_location() != libc::ENOEXEC {
                    *errno_location() = libc::EACCES;
                }
                if !silent {
                    report(exec_failed);
                }
                libc::_exit(1);
            }
        }
        let fork_error = std::io::Error::last_os_error();
        unsafe {
            libc::pthread_sigmask(libc::SIG_SETMASK, &previous, std::ptr::null_mut());
        }
        if pid < 0 {
            if let Some(shell) = &shell {
                shell.dispose();
            }
            let _ = fork_error;
            return Err(TerminalError::error("forkpty(3) failed."));
        }
        // node-pty fails the spawn when the master cannot be made non-blocking.
        let configured = unsafe {
            let flags = libc::fcntl(master, libc::F_GETFL);
            flags >= 0
                && libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK) == 0
                && libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC) == 0
        };
        if !configured {
            let error = std::io::Error::last_os_error();
            unsafe {
                libc::close(master);
                libc::kill(pid, libc::SIGKILL);
            }
            tokio::spawn(reap_detached(pid));
            if let Some(shell) = &shell {
                shell.dispose();
            }
            let _ = error;
            return Err(TerminalError::error("Could not set master fd to nonblocking."));
        }
        let (tx, rx) = mpsc::channel(64);
        let terminal = Arc::new_cyclic(|me| UnixTerminal {
            me: me.clone(),
            pid,
            master,
            grace: Duration::from_secs_f64(spec.grace_ms.max(1.0) / 1000.0),
            outcome: watch::channel(None).0,
            auto_terminate: !spec.shell_activity,
            state: Mutex::new(State {
                output: Some(rx),
                tracked: BTreeSet::new(),
                activity_key: String::new(),
                activity_revision: 0.0,
                quiescent: false,
                cleanup: None,
                shell,
            }),
        });
        tokio::spawn(reap(Arc::downgrade(&terminal), pid));
        tokio::spawn(pump(Arc::downgrade(&terminal), master, tx));
        Ok(terminal)
    }


    /// `strerror` texts for the errnos a failed `chdir` / `execve` reports, read before the fork.
    fn errno_messages() -> Vec<(i32, String)> {
        [
            libc::ENOENT, libc::EACCES, libc::ENOTDIR, libc::ENOEXEC, libc::E2BIG, libc::ENOMEM, libc::ETXTBSY,
            libc::ELOOP, libc::ENAMETOOLONG, libc::EPERM, libc::EIO, libc::EFAULT, libc::EISDIR, libc::EMFILE,
            libc::ENFILE, libc::EINVAL,
        ]
        .into_iter()
        .map(|code| (code, std::io::Error::from_raw_os_error(code).to_string().split(" (os error").next().unwrap_or("").to_string()))
        .collect()
    }

    /// node-pty's slave settings (`pty.cc`, `PtyFork`): canonical input with UTF-8 erase, echo, CR→NL on input,
    /// NL→CRNL on output, the usual control characters, 38400 baud.
    fn node_pty_termios() -> libc::termios {
        let mut term: libc::termios = unsafe { std::mem::zeroed() };
        term.c_iflag = libc::ICRNL | libc::IXON | libc::IXANY | libc::IMAXBEL | libc::BRKINT | libc::IUTF8;
        term.c_oflag = libc::OPOST | libc::ONLCR;
        term.c_cflag = libc::CREAD | libc::CS8 | libc::HUPCL;
        term.c_lflag = libc::ICANON
            | libc::ISIG
            | libc::IEXTEN
            | libc::ECHO
            | libc::ECHOE
            | libc::ECHOK
            | libc::ECHOKE
            | libc::ECHOCTL;
        term.c_cc[libc::VEOF] = 4;
        term.c_cc[libc::VEOL] = 0xff;
        term.c_cc[libc::VEOL2] = 0xff;
        term.c_cc[libc::VERASE] = 0x7f;
        term.c_cc[libc::VWERASE] = 23;
        term.c_cc[libc::VKILL] = 21;
        term.c_cc[libc::VREPRINT] = 18;
        term.c_cc[libc::VINTR] = 3;
        term.c_cc[libc::VQUIT] = 0x1c;
        term.c_cc[libc::VSUSP] = 26;
        term.c_cc[libc::VSTART] = 17;
        term.c_cc[libc::VSTOP] = 19;
        term.c_cc[libc::VLNEXT] = 22;
        term.c_cc[libc::VDISCARD] = 15;
        term.c_cc[libc::VMIN] = 1;
        term.c_cc[libc::VTIME] = 0;
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            term.c_cc[libc::VDSUSP] = 25;
            term.c_cc[libc::VSTATUS] = 20;
        }
        unsafe {
            libc::cfsetispeed(&mut term, libc::B38400);
            libc::cfsetospeed(&mut term, libc::B38400);
        }
        term
    }

    /// The highest descriptor bound the child closes up to: the soft `RLIMIT_NOFILE`, at most 2^20.
    fn inherited_fd_limit() -> i32 {
        let mut limit: libc::rlimit = unsafe { std::mem::zeroed() };
        let current = if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } == 0 {
            limit.rlim_cur
        } else {
            1024
        };
        current.min(1 << 20) as i32
    }

    /// Close every descriptor above stderr (async-signal-safe).
    unsafe fn close_inherited_fds(limit: i32) {
        #[cfg(target_os = "linux")]
        {
            // node-pty: close_range(3, ~0U, CLOSE_RANGE_CLOEXEC) on Linux 5.9+ (4 = CLOSE_RANGE_CLOEXEC); the loop
            // covers older kernels (node-pty's own fallback stops at the first unused descriptor above 15).
            if libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, 4u32) == 0 {
                return;
            }
        }
        let mut fd = 3;
        while fd < limit {
            libc::close(fd);
            fd += 1;
        }
    }

    /// Reap a child nobody owns without blocking a runtime worker.
    async fn reap_detached(pid: i32) {
        loop {
            let mut status = 0;
            let reaped = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
            if reaped == pid || (reaped < 0 && last_errno() != libc::EINTR) {
                return;
            }
            sleep(Duration::from_millis(20)).await;
        }
    }

    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
    unsafe fn errno_location() -> *mut libc::c_int {
        libc::__error()
    }

    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "freebsd")))]
    unsafe fn errno_location() -> *mut libc::c_int {
        libc::__errno_location()
    }

    fn last_errno() -> i32 {
        std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
    }

    /// Wait for the top-level exit (`onExit`); polled so no thread or SIGCHLD handler is needed.
    async fn reap(terminal: Weak<UnixTerminal>, pid: i32) {
        loop {
            let mut status = 0;
            let reaped = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
            let outcome = if reaped == pid {
                if libc::WIFSIGNALED(status) {
                    Some(TerminalOutcome {
                        exit_code: None,
                        signal: Some(super::signal_name(
                            libc::WTERMSIG(status),
                        )),
                    })
                } else if libc::WIFEXITED(status) {
                    Some(TerminalOutcome {
                        exit_code: Some(libc::WEXITSTATUS(status) as i64),
                        signal: None,
                    })
                } else {
                    None
                }
            } else if reaped < 0 && last_errno() != libc::EINTR {
                Some(TerminalOutcome {
                    exit_code: None,
                    signal: None,
                })
            } else {
                None
            };
            if let Some(outcome) = outcome {
                let Some(terminal) = terminal.upgrade() else {
                    return;
                };
                terminal.outcome.send_replace(Some(outcome));
                if terminal.auto_terminate {
                    let _ = terminal.terminate().await;
                }
                return;
            }
            if terminal.strong_count() == 0 {
                // Nobody owns the handle any more: kill, then keep reaping without blocking so no zombie is left.
                unsafe {
                    libc::kill(pid, libc::SIGKILL);
                }
                reap_detached(pid).await;
                return;
            }
            sleep(Duration::from_millis(20)).await;
        }
    }

    /// Read the master side until EOF, EIO, or the exit plus a drained buffer.
    async fn pump(terminal: Weak<UnixTerminal>, master: i32, tx: mpsc::Sender<Vec<u8>>) {
        let mut buffer = vec![0u8; 65536];
        let mut idle_ms = 1u64;
        let mut open = true;
        loop {
            // The fd stays open while the handle lives; stop once it is gone.
            let Some(owner) = terminal.upgrade() else {
                break;
            };
            let read = unsafe { libc::read(master, buffer.as_mut_ptr().cast(), buffer.len()) };
            if read > 0 {
                drop(owner);
                idle_ms = 1;
                if open && tx.send(buffer[..read as usize].to_vec()).await.is_err() {
                    open = false;
                }
                continue;
            }
            if read == 0 {
                break;
            }
            let errno = last_errno();
            if errno == libc::EINTR {
                continue;
            }
            if errno != libc::EAGAIN && errno != libc::EWOULDBLOCK {
                break;
            }
            if owner.exited() {
                break;
            }
            drop(owner);
            sleep(Duration::from_millis(idle_ms)).await;
            idle_ms = (idle_ms * 2).min(16);
        }
        drop(tx);
    }

    /// One `ps` table: pid → (ppid, pgid).
    fn process_table() -> Result<HashMap<i32, (i32, i32)>, String> {
        let output = std::process::Command::new("/bin/ps")
            .args(["-A", "-o", "pid=,ppid=,pgid="])
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err("process table unavailable".into());
        }
        let mut rows = HashMap::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let fields: Vec<i32> = line
                .split_whitespace()
                .filter_map(|field| field.parse().ok())
                .collect();
            if fields.len() == 3 {
                rows.insert(fields[0], (fields[1], fields[2]));
            }
        }
        Ok(rows)
    }

    fn alive(pid: i32) -> bool {
        unsafe { libc::kill(pid, 0) == 0 || last_errno() == libc::EPERM }
    }

    impl UnixTerminal {
        fn exited(&self) -> bool {
            self.outcome.borrow().is_some()
        }

        /// The tree below the shell and the members of its process groups (`descendants`).
        fn descendants(&self) -> Result<Vec<i32>, String> {
            let table = process_table()?;
            let mut members: BTreeSet<i32> = BTreeSet::new();
            if !self.exited() && table.contains_key(&self.pid) {
                let mut frontier = vec![self.pid];
                while let Some(parent) = frontier.pop() {
                    for (pid, (ppid, _)) in &table {
                        if *ppid == parent && members.insert(*pid) {
                            frontier.push(*pid);
                        }
                    }
                }
                let mut groups: BTreeSet<i32> = members
                    .iter()
                    .filter_map(|pid| table.get(pid).map(|row| row.1))
                    .collect();
                groups.insert(self.pid);
                for (pid, (_, pgid)) in &table {
                    if groups.contains(pgid) {
                        members.insert(*pid);
                    }
                }
            }
            members.remove(&self.pid);
            let mut state = self.state.lock().unwrap();
            state.tracked.extend(members);
            state
                .tracked
                .retain(|pid| table.contains_key(pid) && alive(*pid));
            Ok(state.tracked.iter().copied().collect())
        }

        fn foreground(&self) -> Option<i64> {
            let group = unsafe { libc::tcgetpgrp(self.master) };
            (group > 0).then_some(group as i64)
        }

        fn signal_members(members: &[i32], signal: i32) {
            for pid in members {
                if alive(*pid) {
                    unsafe { libc::kill(*pid, signal) };
                }
            }
        }

        async fn wait_members(&self, members: Vec<i32>) -> Vec<i32> {
            let until = Instant::now() + self.grace;
            let mut survivors: Vec<i32> = members.into_iter().filter(|pid| alive(*pid)).collect();
            while !survivors.is_empty() && Instant::now() < until {
                let left = until.saturating_duration_since(Instant::now());
                sleep(left.min(Duration::from_millis(25)).max(Duration::from_millis(1))).await;
                survivors.retain(|pid| alive(*pid));
            }
            survivors
        }

        async fn stop_descendants(&self) -> Result<Vec<i32>, String> {
            let captured = self.descendants()?;
            Self::signal_members(&captured, libc::SIGTERM);
            let mut members = self.wait_members(captured).await;
            for pid in self.descendants()? {
                if !members.contains(&pid) {
                    members.push(pid);
                }
            }
            Self::signal_members(&members, libc::SIGKILL);
            let mut survivors = self.wait_members(members).await;
            for pid in self.descendants()? {
                if !survivors.contains(&pid) {
                    survivors.push(pid);
                }
            }
            survivors.retain(|pid| alive(*pid));
            Ok(survivors)
        }

        async fn wait_exit(&self) {
            let mut outcome = self.outcome.subscribe();
            let _ = tokio::time::timeout(self.grace, outcome.wait_for(Option::is_some)).await;
        }

        async fn stop_shell(&self) -> Result<(), String> {
            for signal in [libc::SIGTERM, libc::SIGKILL] {
                if !self.exited() {
                    unsafe { libc::kill(self.pid, signal) };
                    self.wait_exit().await;
                }
            }
            if !self.exited() {
                return Err(format!(
                    "terminal cleanup failed; surviving pid: {}",
                    self.pid
                ));
            }
            Ok(())
        }

        async fn close_once(&self) -> Result<(), String> {
            let survivors = self.stop_descendants().await?;
            if !survivors.is_empty() {
                return Err(surviving(&survivors));
            }
            self.stop_shell().await?;
            let survivors = self.stop_descendants().await?;
            if !survivors.is_empty() {
                return Err(surviving(&survivors));
            }
            Ok(())
        }
    }

    fn surviving(pids: &[i32]) -> String {
        let list: Vec<String> = pids.iter().map(|pid| pid.to_string()).collect();
        format!(
            "terminal cleanup failed; surviving pids: {}",
            list.join(", ")
        )
    }

    fn errno_code(errno: i32) -> &'static str {
        match errno {
            libc::ESRCH => "ESRCH",
            libc::EPERM => "EPERM",
            libc::EINVAL => "EINVAL",
            _ => "EUNKNOWN",
        }
    }

    async fn settled(mut cleanup: Cleanup) -> Result<(), String> {
        match cleanup.wait_for(Option::is_some).await {
            Ok(value) => value.clone().unwrap(),
            Err(_) => Err("terminal cleanup was dropped".into()),
        }
    }

    impl TerminalHandle for UnixTerminal {
        fn pid(&self) -> i64 {
            self.pid as i64
        }

        fn take_output(&self) -> Option<mpsc::Receiver<Vec<u8>>> {
            self.state.lock().unwrap().output.take()
        }

        fn done(&self) -> BoxFuture<'static, Result<TerminalOutcome, String>> {
            let mut outcome = self.outcome.subscribe();
            Box::pin(async move {
                match outcome.wait_for(Option::is_some).await {
                    Ok(value) => Ok(value.clone().unwrap()),
                    Err(_) => Err("terminal process handle was dropped".into()),
                }
            })
        }

        fn write(&self, data: String) -> BoxFuture<'static, Result<(), String>> {
            let start = if self.exited() {
                Err("terminal process has exited".to_string())
            } else {
                if let Some(shell) = self.state.lock().unwrap().shell.as_mut() {
                    shell.invalidate();
                }
                Ok(())
            };
            let me = self.me.clone();
            Box::pin(async move {
                start?;
                let bytes = data.into_bytes();
                let mut written = 0;
                while written < bytes.len() {
                    let Some(owner) = me.upgrade() else {
                        return Err("terminal process has exited".into());
                    };
                    if owner.exited() {
                        return Err("terminal process has exited".into());
                    }
                    let count = unsafe {
                        libc::write(
                            owner.master,
                            bytes[written..].as_ptr().cast(),
                            bytes.len() - written,
                        )
                    };
                    drop(owner);
                    if count >= 0 {
                        written += count as usize;
                        continue;
                    }
                    let errno = last_errno();
                    if errno == libc::EINTR {
                        continue;
                    }
                    if errno == libc::EAGAIN || errno == libc::EWOULDBLOCK {
                        sleep(Duration::from_millis(2)).await;
                        continue;
                    }
                    return Err(std::io::Error::from_raw_os_error(errno).to_string());
                }
                Ok(())
            })
        }

        fn resize(&self, cols: u16, rows: u16) -> BoxFuture<'static, Result<(), String>> {
            let result = if self.exited() {
                Err("terminal process has exited".to_string())
            } else {
                let size = libc::winsize {
                    ws_row: rows,
                    ws_col: cols,
                    ws_xpixel: 0,
                    ws_ypixel: 0,
                };
                if unsafe { libc::ioctl(self.master, libc::TIOCSWINSZ, &size as *const libc::winsize) } == 0 {
                    Ok(())
                } else {
                    Err(std::io::Error::last_os_error().to_string())
                }
            };
            Box::pin(async move { result })
        }

        fn inspect_foreground(
            &self,
        ) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
            let result = self.descendants().map(|_| {
                self.foreground().map(|group| TerminalForeground {
                    process_group_id: group,
                    input_waiting: false,
                })
            });
            Box::pin(async move { result })
        }

        fn inspect_activity(&self) -> BoxFuture<'static, Result<TerminalActivity, String>> {
            let quiescent = self.state.lock().unwrap().quiescent;
            let mut state = if quiescent {
                ActivityState::Idle
            } else {
                ActivityState::Unknown
            };
            let mut revision = 0.0;
            if !quiescent {
                let shell = {
                    let mut guard = self.state.lock().unwrap();
                    guard
                        .shell
                        .as_mut()
                        .map(|shell| shell.inspect(self.pid as i64))
                }
                .unwrap_or(TerminalActivity {
                    state: ActivityState::Unknown,
                    revision: 0.0,
                });
                revision = shell.revision;
                state = match self.descendants() {
                    Err(_) => ActivityState::Unknown,
                    Ok(descendants) if !descendants.is_empty() => ActivityState::Busy,
                    Ok(_) if self.exited() => {
                        if cfg!(target_os = "linux") {
                            ActivityState::Idle
                        } else {
                            ActivityState::Unknown
                        }
                    }
                    Ok(_) => match self.foreground() {
                        None => ActivityState::Unknown,
                        Some(group) if group == self.pid as i64 => shell.state,
                        Some(_) => ActivityState::Busy,
                    },
                };
            }
            let key = format!(
                "{}:{}",
                revision,
                match state {
                    ActivityState::Idle => "idle",
                    ActivityState::Busy => "busy",
                    ActivityState::Unknown => "unknown",
                }
            );
            let mut guard = self.state.lock().unwrap();
            if key != guard.activity_key {
                guard.activity_key = key;
                guard.activity_revision += 1.0;
            }
            let activity = TerminalActivity {
                state,
                revision: guard.activity_revision,
            };
            Box::pin(async move { Ok(activity) })
        }

        fn signal_foreground(
            &self,
            signal: TerminalSignal,
        ) -> BoxFuture<'static, Result<i64, String>> {
            if let Some(shell) = self.state.lock().unwrap().shell.as_mut() {
                shell.invalidate();
            }
            let result = (|| {
                let _ = self.descendants();
                let Some(group) = self.foreground() else {
                    return Err(format!(
                        "cannot resolve foreground process group for terminal {}",
                        self.pid
                    ));
                };
                if signal == TerminalSignal::Kill && group == self.pid as i64 {
                    return Err("refusing to SIGKILL the terminal shell; terminate the terminal session instead".to_string());
                }
                if unsafe { libc::kill(-(group as i32), signal.number()) } != 0 {
                    return Err(format!("kill {}", errno_code(last_errno())));
                }
                Ok(group)
            })();
            Box::pin(async move { result })
        }

        fn terminate(&self) -> BoxFuture<'static, Result<(), String>> {
            let mut state = self.state.lock().unwrap();
            if let Some(cleanup) = state.cleanup.clone() {
                return Box::pin(settled(cleanup));
            }
            let (tx, rx) = watch::channel(None);
            state.cleanup = Some(rx.clone());
            drop(state);
            // The cleanup task holds the handle until it settles.
            let me = self.me.upgrade();
            tokio::spawn(async move {
                let Some(me) = me else {
                    tx.send_replace(Some(Err("terminal process handle was dropped".into())));
                    return;
                };
                let result = me.close_once().await;
                let mut state = me.state.lock().unwrap();
                match &result {
                    Ok(()) => {
                        state.quiescent = true;
                        if let Some(shell) = state.shell.take() {
                            shell.dispose();
                        }
                    }
                    Err(_) => state.cleanup = None,
                }
                drop(state);
                tx.send_replace(Some(result));
            });
            Box::pin(settled(rx))
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
    }

    fn spec(argv: &[&str]) -> TerminalSpawnSpec {
        TerminalSpawnSpec {
            argv: argv.iter().map(|arg| arg.to_string()).collect(),
            cwd: std::env::temp_dir().to_string_lossy().into_owned(),
            env: vec![("DSH_TEST_MARK".into(), "pty".into())],
            rows: 24,
            cols: 80,
            terminal_type: "xterm-256color".into(),
            shell_activity: true,
            grace_ms: 500.0,
            signal: None,
        }
    }

    async fn read_all(handle: &Arc<dyn TerminalHandle>) -> String {
        let mut output = handle.take_output().unwrap();
        let mut bytes = Vec::new();
        while let Some(chunk) = output.recv().await {
            bytes.extend(chunk);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn a_terminal_runs_its_program_with_term_size_and_env_and_reports_the_exit() {
        runtime().block_on(async {
            let handle = LocalTerminals
                .spawn_terminal(spec(&["/bin/sh", "-c", "stty size; printf '%s/%s' \"$TERM\" \"$DSH_TEST_MARK\"; exit 3"]))
                .await
                .unwrap();
            let text = read_all(&handle).await;
            assert!(text.contains("24 80"), "{text:?}");
            assert!(text.contains("xterm-256color/pty"), "{text:?}");
            let outcome = handle.done().await.unwrap();
            assert_eq!(outcome, TerminalOutcome { exit_code: Some(3), signal: None });
            assert_eq!(handle.write("x".into()).await.unwrap_err(), "terminal process has exited");
            handle.terminate().await.unwrap();
        });
    }

    #[test]
    fn input_resize_foreground_signal_and_terminate() {
        runtime().block_on(async {
            let handle = LocalTerminals
                .spawn_terminal(spec(&["/bin/sh", "-c", "read line; stty size; echo got:$line; sleep 30"]))
                .await
                .unwrap();
            let mut output = handle.take_output().unwrap();
            handle.resize(100, 30).await.unwrap();
            handle.write("abc\r".into()).await.unwrap();
            let mut text = String::new();
            while !text.contains("got:abc") {
                text.push_str(&String::from_utf8_lossy(&output.recv().await.unwrap()));
            }
            assert!(text.contains("30 100"), "{text:?}");
            let foreground = handle.inspect_foreground().await.unwrap().unwrap();
            assert_eq!(foreground.process_group_id, handle.pid());
            assert!(!foreground.input_waiting);
            assert_eq!(
                handle.signal_foreground(TerminalSignal::Kill).await.unwrap_err(),
                "refusing to SIGKILL the terminal shell; terminate the terminal session instead"
            );
            let activity = handle.inspect_activity().await.unwrap();
            assert_eq!(activity.state, ActivityState::Busy, "sleep is a live descendant");
            handle.terminate().await.unwrap();
            // sh reports the TERM-ended sleep's status (143) as its own exit.
            let outcome = handle.done().await.unwrap();
            assert!(outcome.exit_code == Some(143) || outcome.signal.is_some(), "{outcome:?}");
            assert_eq!(handle.inspect_activity().await.unwrap().state, ActivityState::Idle);
            while output.recv().await.is_some() {}
        });
    }

    /// `PWD` is the terminal's directory (unixTerminal.js `env.PWD = cwd`), and an empty cwd is the host's.
    #[test]
    fn pwd_is_the_terminal_directory() {
        runtime().block_on(async {
            let dir = std::env::temp_dir().to_string_lossy().into_owned();
            let handle = LocalTerminals.spawn_terminal(spec(&["/bin/sh", "-c", "printf '<%s>' \"$PWD\""])).await.unwrap();
            assert_eq!(read_all(&handle).await, format!("<{dir}>"));
            let mut here = spec(&["/bin/sh", "-c", "printf '<%s>' \"$PWD\"; pwd -P"]);
            here.cwd = String::new();
            let handle = LocalTerminals.spawn_terminal(here).await.unwrap();
            let current = std::env::current_dir().unwrap().to_string_lossy().into_owned();
            assert!(read_all(&handle).await.starts_with(&format!("<{current}>")));
        });
    }

    /// The shell receives only the slave on 0, 1 and 2: descriptors the host holds without close-on-exec stay out.
    #[test]
    fn the_shell_inherits_no_descriptor_above_stderr() {
        runtime().block_on(async {
            let path = std::ffi::CString::new("/dev/null").unwrap();
            let low = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) };
            // The lowest free descriptor at or above 200: forcing 200 with
            // dup2 would close a descriptor another test thread owns.
            let high = unsafe { libc::fcntl(low, libc::F_DUPFD, 200) };
            assert!(low > 2 && high >= 200);
            let script = format!(
                "for fd in {low} {high}; do if [ -e /dev/fd/$fd ]; then echo LEAK-$fd; else echo CLEAN-$fd; fi; done"
            );
            let handle = LocalTerminals.spawn_terminal(spec(&["/bin/sh", "-c", &script])).await.unwrap();
            let text = read_all(&handle).await;
            unsafe {
                libc::close(low);
                libc::close(high);
            }
            assert!(text.contains(&format!("CLEAN-{low}")) && text.contains(&format!("CLEAN-{high}")), "{text:?}");
            handle.terminate().await.unwrap();
        });
    }

    /// node-pty's slave settings: UTF-8 erase, echo, canonical input, IXANY and IMAXBEL.
    #[test]
    fn the_slave_starts_with_node_pty_termios() {
        runtime().block_on(async {
            let handle = LocalTerminals.spawn_terminal(spec(&["/bin/sh", "-c", "stty -a"])).await.unwrap();
            let text = read_all(&handle).await;
            for flag in [" iutf8", " ixany", " imaxbel", " icanon", " echo ", " onlcr", " icrnl"] {
                assert!(text.contains(flag), "{flag} missing in {text:?}");
            }
            assert!(!text.contains("-iutf8") && !text.contains("-ixany"), "{text:?}");
            handle.terminate().await.unwrap();
        });
    }

    #[test]
    fn a_missing_program_fails_inside_the_terminal() {
        runtime().block_on(async {
            let handle = LocalTerminals.spawn_terminal(spec(&["dsh-no-such-program-x", "-i"])).await.unwrap();
            let text = read_all(&handle).await;
            // node-pty: the macOS spawn-helper exits 1 silently; the Linux fork child prints perror text.
            if cfg!(target_os = "macos") {
                assert_eq!(text, "");
            } else {
                assert_eq!(text, "execvp(3) failed.: No such file or directory\r\n");
            }
            assert_eq!(handle.done().await.unwrap().exit_code, Some(1));
            let mut missing_dir = spec(&["/bin/sh", "-c", "echo ran"]);
            missing_dir.cwd = "/dsh-no-such-directory-x".into();
            let handle = LocalTerminals.spawn_terminal(missing_dir).await.unwrap();
            let text = read_all(&handle).await;
            if cfg!(target_os = "macos") {
                assert_eq!(text, "");
            } else {
                assert_eq!(text, "chdir(2) failed.: No such file or directory\r\n");
            }
            assert_eq!(handle.done().await.unwrap().exit_code, Some(1));
            // execvp runs a file without a shebang through /bin/sh (ENOEXEC).
            let dir = std::env::temp_dir().join(format!("dsh-noexec-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let script = dir.join("plain-script");
            std::fs::write(&script, "echo from-plain-script \"$1\"\n").unwrap();
            std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
            let handle = LocalTerminals
                .spawn_terminal(spec(&[script.to_str().unwrap(), "arg-one"]))
                .await
                .unwrap();
            let text = read_all(&handle).await;
            assert_eq!(text, "from-plain-script arg-one\r\n");
            assert_eq!(handle.done().await.unwrap().exit_code, Some(0));
            let _ = std::fs::remove_dir_all(&dir);
            let empty = LocalTerminals.spawn_terminal(spec(&[""])).await.err().unwrap();
            assert_eq!(empty.message, "subprocess-local: terminal argv must contain a program");
        });
    }

    #[test]
    fn executable_resolution_follows_subprocess_local() {
        assert_eq!(resolve_executable("/bin/sh").unwrap(), "/bin/sh");
        assert!(resolve_executable("sh").unwrap().ends_with("/sh"));
        let missing = resolve_executable("dsh-no-such-program-x").unwrap_err();
        assert_eq!(missing.name, EXECUTABLE_NOT_FOUND);
        assert_eq!(missing.message, "subprocess-local: command \"dsh-no-such-program-x\" was not found on PATH");
        assert_eq!(resolve_executable("/etc").unwrap_err().message, "subprocess-local: command \"/etc\" is not an executable file");
        assert_eq!(
            resolve_executable("bin/sh").unwrap_err().message,
            "subprocess-local: command \"bin/sh\" is a relative path; use an absolute path or a bare PATH name"
        );
    }

    #[test]
    fn shell_activity_hooks_follow_the_original() {
        let env = vec![("HOME".to_string(), "/h".to_string())];
        assert!(activity::prepare(&["/bin/bash".into(), "-l".into()], true, &env).unwrap().is_none());
        assert!(activity::prepare(&["/bin/fish".into(), "-i".into()], true, &env).unwrap().is_none());
        assert!(activity::prepare(&["/bin/bash".into(), "-i".into()], false, &env).unwrap().is_none());
        let bash = activity::prepare(&["/bin/bash".into(), "-i".into()], true, &env).unwrap().unwrap();
        let rc = bash.directory().join("bashrc");
        assert_eq!(bash.argv, vec!["/bin/bash".to_string(), "--rcfile".into(), rc.to_string_lossy().into_owned(), "-i".into()]);
        let text = std::fs::read_to_string(&rc).unwrap();
        assert!(text.starts_with("[[ ! -r ~/.bashrc ]] || builtin source ~/.bashrc\n"));
        assert!(text.ends_with("\nfi\n"), "{text:?}");
        assert!(text.contains("  PS0+='$(builtin printf '\\''%s:%s:busy'\\'' \"$__dsh_shell_pid\" \"$__dsh_shell_sequence\" >| "), "{text:?}");
        bash.dispose();
        let zsh = activity::prepare(&["/bin/zsh".into(), "-i".into()], true, &env).unwrap().unwrap();
        assert_eq!(zsh.argv, vec!["/bin/zsh".to_string(), "-i".into()]);
        let dir = zsh.directory().to_string_lossy().into_owned();
        assert_eq!(zsh.env.last().unwrap(), &("ZDOTDIR".to_string(), dir));
        let text = std::fs::read_to_string(zsh.directory().join(".zshenv")).unwrap();
        assert!(text.starts_with("unset ZDOTDIR\n"));
        zsh.dispose();
        assert!(!zsh.directory().exists());
        assert_eq!(activity::parse_record("12:3:idle\n"), Some(("12".into(), ActivityState::Idle)));
        assert_eq!(activity::parse_record("12:3:busy"), Some(("12".into(), ActivityState::Busy)));
        assert_eq!(activity::parse_record("12:x:busy"), None);
        assert_eq!(activity::parse_record("12:3:idle\n\n"), None);
    }

    /// `prepareShellActivity` replayed against the original's files (record/activity.mjs, Node 24.22.3).
    #[test]
    fn shell_activity_files_match_the_original_byte_for_byte() {
        let recorded: serde_json::Value =
            serde_json::from_str(include_str!("terminal/shell_activity_corpus.json")).unwrap();
        for (shell, env) in [("/bin/bash", vec![]), ("/bin/zsh", vec![]), ("/bin/zsh", vec![("ZDOTDIR".to_string(), "/z d'ir".to_string())])] {
            let map: serde_json::Map<String, serde_json::Value> =
                env.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect();
            let key = format!("{shell} {}", serde_json::Value::Object(map));
            let expected = &recorded[&key];
            let activity = activity::prepare(&[shell.to_string(), "-i".into()], true, &env).unwrap().unwrap();
            let dir = activity.directory().to_string_lossy().into_owned();
            let file = if shell.ends_with("bash") { "bashrc" } else { ".zshenv" };
            let text = std::fs::read_to_string(activity.directory().join(file)).unwrap().replace(&dir, "<DIR>");
            assert_eq!(text, expected["text"].as_str().unwrap(), "{key}");
            let argv: Vec<String> = activity.argv.iter().map(|arg| arg.replace(&dir, "<DIR>")).collect();
            assert_eq!(serde_json::json!(argv), expected["argv"], "{key}");
            let env_json: serde_json::Map<String, serde_json::Value> = activity
                .env
                .iter()
                .map(|(k, v)| (k.clone(), serde_json::Value::String(v.replace(&dir, "<DIR>"))))
                .collect();
            assert_eq!(serde_json::Value::Object(env_json), expected["env"], "{key}");
            activity.dispose();
        }
    }

    #[test]
    fn an_interactive_bash_reports_idle_at_its_prompt() {
        runtime().block_on(async {
            let mut spec = spec(&["/bin/bash", "-i"]);
            spec.env.push(("HOME".into(), std::env::temp_dir().to_string_lossy().into_owned()));
            let handle = LocalTerminals.spawn_terminal(spec).await.unwrap();
            let mut output = handle.take_output().unwrap();
            let deadline = tokio::time::Instant::now() + tokio::time::Duration::from_secs(10);
            let mut state = ActivityState::Unknown;
            while tokio::time::Instant::now() < deadline {
                let _ = tokio::time::timeout(tokio::time::Duration::from_millis(100), output.recv()).await;
                state = handle.inspect_activity().await.unwrap().state;
                if state == ActivityState::Idle {
                    break;
                }
            }
            handle.terminate().await.unwrap();
            // macOS ships bash 3.2, whose hooks stay off (bash >= 4.4 only): activity stays unknown there.
            let version = std::process::Command::new("/bin/bash").args(["-c", "echo ${BASH_VERSINFO[0]}"]).output().unwrap();
            let major: u32 = String::from_utf8_lossy(&version.stdout).trim().parse().unwrap_or(0);
            assert_eq!(state, if major >= 5 { ActivityState::Idle } else { ActivityState::Unknown });
        });
    }
}
