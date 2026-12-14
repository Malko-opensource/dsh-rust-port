//! The managed Node child of one PTC environment: the subset of
//! `ctx.subprocess.spawn` the original requests (`stdin: 'ignore'`,
//! `stdout`/`stderr`/`control: 'pipe'`, detached group, `graceMs`
//! termination) and the inherited control channel of
//! `@deepseek-ai/dsh-subprocess/control` (a duplex socket at fd 7, announced
//! by `DSH_SUBPROCESS_CONTROL=pipe`).
//!
//! Spine ask: the port's `subprocess` service has no `control` channel and
//! no streaming pipes, so this module launches the child itself (as
//! `sdk_cli::js_host` does). Unix only; on other hosts the launch fails with
//! a `worker-exit` diagnostic.
use crate::plugins::shell::signal::AbortSignal;
use std::time::Duration;
use tokio::sync::watch;

/// `STARTUP_ENVIRONMENT_NAMES`: native search, Windows system and temp paths kept in the child environment.
pub const STARTUP_ENVIRONMENT_NAMES: [&str; 6] = ["PATH", "PATHEXT", "SYSTEMROOT", "WINDIR", "TEMP", "TMP"];
/// `SUBPROCESS_CONTROL_FD`.
pub const CONTROL_FD: i32 = 7;
/// `SUBPROCESS_CONTROL_ENV`.
pub const CONTROL_ENV: &str = "DSH_SUBPROCESS_CONTROL";

/// `SubprocessOutcome`.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub exit_code: Option<i64>,
    pub signal: Option<String>,
}

/// A spawn failure with Node's error identity (for `isRunnerSpawnFailure`).
#[derive(Clone, Debug)]
pub struct SpawnError {
    pub message: String,
    pub failure: crate::plugins::permissions::sandbox::SpawnFailure,
}

/// A live child: its group, output pipes, control socket and exit.
pub struct Spawned {
    pub pid: i32,
    pub stdout: Option<tokio::net::unix::pipe::Receiver>,
    pub stderr: Option<tokio::net::unix::pipe::Receiver>,
    pub control: Option<tokio::net::UnixStream>,
    /// `None` until the process exits.
    pub exit: watch::Receiver<Option<Outcome>>,
}

/// The child environment: every ambient entry removed except the startup
/// names (`ELECTRON_RUN_AS_NODE` included in the removal), plus the
/// control marker.
fn child_env() -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(key, _)| STARTUP_ENVIRONMENT_NAMES.contains(&key.to_uppercase().as_str()))
        .collect();
    env.push((CONTROL_ENV.into(), "pipe".into()));
    env
}

/// Launch the child. `fork`/`exec` runs on the blocking pool (plain data in
/// and out); the pipes and socket are adopted by the runtime afterwards.
#[cfg(unix)]
pub async fn spawn(argv: Vec<String>, cwd: String) -> Result<Spawned, SpawnError> {
    use std::os::fd::OwnedFd;
    let (mut child, stdout, stderr, host) = crate::offthread::blocking(move || launch(&argv, &cwd)).await?;
    let pid = child.id() as i32;
    let pipe = |fd: Option<OwnedFd>| fd.and_then(|fd| tokio::net::unix::pipe::Receiver::from_owned_fd(fd).ok());
    let stdout = pipe(stdout);
    let stderr = pipe(stderr);
    let control = host.set_nonblocking(true).ok().and_then(|_| tokio::net::UnixStream::from_std(host).ok());
    let (exited, exit) = watch::channel(None);
    tokio::spawn(async move {
        let status = crate::offthread::blocking(move || child.wait()).await;
        let outcome = match status {
            Ok(status) => outcome_of(status),
            Err(_) => Outcome { exit_code: None, signal: None },
        };
        let _ = exited.send(Some(outcome));
    });
    Ok(Spawned { pid, stdout, stderr, control, exit })
}

#[cfg(unix)]
type Launched = (
    std::process::Child,
    Option<std::os::fd::OwnedFd>,
    Option<std::os::fd::OwnedFd>,
    std::os::unix::net::UnixStream,
);

#[cfg(unix)]
fn launch(argv: &[String], cwd: &str) -> Result<Launched, SpawnError> {
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    let program = &argv[0];
    let fail = |error: std::io::Error| SpawnError {
        message: format!("spawn {program} {}", node_code(&error).unwrap_or_else(|| error.to_string())),
        failure: crate::plugins::permissions::sandbox::SpawnFailure::of_spawn(program, &error),
    };
    let (host, child_end) = std::os::unix::net::UnixStream::pair().map_err(fail)?;
    let child_fd = child_end.as_raw_fd();
    let mut command = Command::new(program);
    command
        .args(&argv[1..])
        .current_dir(cwd)
        .env_clear()
        .envs(child_env())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: only async-signal-safe calls (setsid, dup2, fcntl) run between fork and exec.
    unsafe {
        command.pre_exec(move || {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            if child_fd == CONTROL_FD {
                let flags = libc::fcntl(CONTROL_FD, libc::F_GETFD);
                if flags == -1 || libc::fcntl(CONTROL_FD, libc::F_SETFD, flags & !libc::FD_CLOEXEC) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
            } else if libc::dup2(child_fd, CONTROL_FD) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().map_err(fail)?;
    drop(child_end);
    let stdout = child.stdout.take().map(OwnedFd::from);
    let stderr = child.stderr.take().map(OwnedFd::from);
    Ok((child, stdout, stderr, host))
}

#[cfg(not(unix))]
pub async fn spawn(argv: Vec<String>, _cwd: String) -> Result<Spawned, SpawnError> {
    Err(SpawnError {
        message: "PTC Node processes need a Unix host in this build".into(),
        failure: crate::plugins::permissions::sandbox::SpawnFailure { code: None, syscall: None, path: Some(argv[0].clone()) },
    })
}

#[cfg(unix)]
fn node_code(error: &std::io::Error) -> Option<String> {
    match error.raw_os_error() {
        Some(libc::ENOENT) => Some("ENOENT".into()),
        Some(libc::EACCES) => Some("EACCES".into()),
        _ => None,
    }
}

#[cfg(unix)]
fn outcome_of(status: std::process::ExitStatus) -> Outcome {
    use std::os::unix::process::ExitStatusExt;
    match status.signal() {
        Some(signal) => Outcome { exit_code: None, signal: Some(crate::plugins::shell::subprocess::signal_name(signal)) },
        None => Outcome { exit_code: status.code().map(i64::from), signal: None },
    }
}

/// Wait for exit, if it has not happened.
pub async fn exited(exit: &mut watch::Receiver<Option<Outcome>>) -> Outcome {
    match exit.wait_for(Option::is_some).await {
        Ok(outcome) => outcome.clone().expect("exit outcome"),
        Err(_) => Outcome { exit_code: None, signal: None },
    }
}

/// The documented termination ladder of a detached group: TERM, then KILL
/// after `grace_ms` if the leader has not exited.
pub async fn terminate(pid: i32, exit: &mut watch::Receiver<Option<Outcome>>, grace_ms: f64) {
    if exit.borrow().is_some() {
        kill_group(pid, Signal::Kill);
        return;
    }
    kill_group(pid, Signal::Term);
    let grace = Duration::from_millis(grace_ms as u64);
    if tokio::time::timeout(grace, exited(exit)).await.is_err() {
        kill_group(pid, Signal::Kill);
        exited(exit).await;
    } else {
        // Reap stragglers of the group after the leader exits.
        kill_group(pid, Signal::Kill);
    }
}

enum Signal {
    Term,
    Kill,
}

fn kill_group(pid: i32, signal: Signal) {
    #[cfg(unix)]
    unsafe {
        let number = match signal {
            Signal::Term => libc::SIGTERM,
            Signal::Kill => libc::SIGKILL,
        };
        libc::kill(-pid, number);
    }
    #[cfg(not(unix))]
    let _ = (pid, signal);
}

/// Wait for `signal` to abort.
pub async fn aborted(signal: &Option<AbortSignal>) {
    match signal {
        Some(signal) => {
            signal.wait().await;
        }
        None => std::future::pending::<()>().await,
    }
}
