//! The managed Node child of one PTC environment: the subset of
//! `ctx.subprocess.spawn` the original requests (`stdin: 'ignore'`,
//! `stdout`/`stderr`/`control: 'pipe'`, detached group, `graceMs`
//! termination) and the inherited control channel of
//! `@deepseek-ai/dsh-subprocess/control` (a duplex socket at fd 7, announced
//! by `DSH_SUBPROCESS_CONTROL=pipe`).
//!
//! The child is launched through the subprocess seam's piped spawn
//! (`plugins::shell::piped_spawn`, the local provider). Unix only; on other
//! hosts the launch fails with a `worker-exit` diagnostic.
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

/// An output pipe of the child (stdout or stderr).
#[cfg(unix)]
pub type OutputPipe = tokio::net::unix::pipe::Receiver;
/// The child's end of the fd-7 control socket, host side.
#[cfg(unix)]
pub type ControlStream = tokio::net::UnixStream;
#[cfg(not(unix))]
pub use unsupported::{Unsupported as ControlStream, Unsupported as OutputPipe};

/// Off Unix no child is ever spawned ([`spawn`] fails with `worker-exit`),
/// so the pipe and socket types are uninhabited: code that would read them
/// type-checks but can never run.
#[cfg(not(unix))]
mod unsupported {
    use std::io;
    use std::pin::Pin;
    use std::task::{Context, Poll};
    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

    pub enum Unsupported {}

    impl Unsupported {
        pub fn into_split(self) -> (Self, Self) {
            match self {}
        }
    }

    impl AsyncRead for Unsupported {
        fn poll_read(self: Pin<&mut Self>, _: &mut Context<'_>, _: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }
    }

    impl AsyncWrite for Unsupported {
        fn poll_write(self: Pin<&mut Self>, _: &mut Context<'_>, _: &[u8]) -> Poll<io::Result<usize>> {
            match *self.get_mut() {}
        }
        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }
        fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }
    }
}

/// A live child: its group, output pipes, control socket and exit.
pub struct Spawned {
    pub pid: i32,
    pub stdout: Option<OutputPipe>,
    pub stderr: Option<OutputPipe>,
    pub control: Option<ControlStream>,
    /// `None` until the process exits.
    pub exit: watch::Receiver<Option<Outcome>>,
    /// Kills the group if the owner goes away first.
    pub guard: GroupGuard,
}

/// Kills the child's process group when dropped before the child was
/// reaped: an owner dropped by a panic, a timeout or the runtime's shutdown
/// (whose tasks, the termination ladder included, never run again) leaves no
/// Node process behind. The decision is made under the reaper's lock, so a
/// reaped (possibly reused) id is never signalled.
pub struct GroupGuard {
    #[cfg(unix)]
    killer: crate::plugins::shell::piped_spawn::GroupKiller,
}

impl Drop for GroupGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        self.killer.kill_unreaped();
    }
}

/// The child environment request: every ambient entry removed except the
/// startup names (`ELECTRON_RUN_AS_NODE` included in the removal); the
/// subprocess seam adds the control marker.
fn env_request() -> Vec<(String, Option<String>)> {
    std::env::vars_os()
        .filter_map(|(key, _)| key.into_string().ok())
        .filter(|key| !STARTUP_ENVIRONMENT_NAMES.contains(&key.to_uppercase().as_str()))
        .map(|key| (key, None))
        .collect()
}

/// Launch the child through the subprocess seam's piped spawn
/// (`stdin: 'ignore'`, `stdout`/`stderr`/`control: 'pipe'`, detached group).
#[cfg(unix)]
pub async fn spawn(argv: Vec<String>, cwd: String) -> Result<Spawned, SpawnError> {
    use crate::plugins::shell::piped_spawn::{spawn_piped_local, PipedSpawnSpec};
    use crate::plugins::shell::subprocess::StdinMode;
    let program = argv.first().cloned().unwrap_or_default();
    let spec = PipedSpawnSpec {
        argv,
        cwd,
        stdin: StdinMode::Ignore,
        control: true,
        // The worker runs its own TERM -> KILL ladder ([`terminate`]).
        grace_ms: 1.0,
        signal: None,
        env: env_request(),
    };
    let mut handle = spawn_piped_local(spec).await.map_err(|error| SpawnError {
        message: error.message.clone(),
        failure: crate::plugins::permissions::sandbox::SpawnFailure {
            code: error.code.clone(),
            syscall: error.syscall.clone(),
            path: error.path.clone().or(Some(program.clone())),
        },
    })?;
    let exit = forward_exit(handle.exit());
    let guard = GroupGuard { killer: handle.group_killer() };
    Ok(Spawned { pid: handle.pid, stdout: handle.stdout.take(), stderr: handle.stderr.take(), control: handle.control.take(), exit, guard })
}

/// The seam's exit facts as this module's [`Outcome`].
fn forward_exit(
    mut source: watch::Receiver<Option<crate::plugins::shell::subprocess::Outcome>>,
) -> watch::Receiver<Option<Outcome>> {
    let (sender, receiver) = watch::channel(None);
    tokio::spawn(async move {
        let outcome = match source.wait_for(Option::is_some).await {
            Ok(outcome) => outcome.clone().map(|outcome| Outcome { exit_code: outcome.exit_code, signal: outcome.signal }),
            Err(_) => Some(Outcome { exit_code: None, signal: None }),
        };
        let _ = sender.send(outcome);
    });
    receiver
}

#[cfg(not(unix))]
pub async fn spawn(argv: Vec<String>, _cwd: String) -> Result<Spawned, SpawnError> {
    Err(SpawnError {
        message: "PTC Node processes need a Unix host in this build".into(),
        failure: crate::plugins::permissions::sandbox::SpawnFailure { code: None, syscall: None, path: argv.first().cloned() },
    })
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
