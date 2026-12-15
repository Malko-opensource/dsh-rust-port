//! The streaming part of the `subprocess` seam (packages/subprocess):
//! `stdout`/`stderr: 'pipe'` hands the caller the raw output streams and
//! `control: 'pipe'` adds a separate byte-mode duplex channel the child
//! inherits at fd 7, announced by `DSH_SUBPROCESS_CONTROL=pipe`
//! (`@deepseek-ai/dsh-subprocess/control`). The collect-mode spawn keeps its
//! own spec ([`super::subprocess::SpawnSpec`]); a piped spawn is a separate
//! spec, [`PipedSpawnSpec`], so the collect callers are unchanged.
//!
//! The local provider ([`spawn_piped_local`]) uses the fallback owner of the
//! collect mode: a detached `setsid` group signalled with a TERM -> KILL
//! ladder over `grace_ms`, started by `terminate()` or the spec's abort
//! signal. Unix only: elsewhere the spawn fails with a `SubprocessError`.
use super::signal::{AbortSignal, MAX_TIMER_DELAY_MS};
use super::subprocess::{child_env, ErrorValue, Outcome, StdinMode};
use crate::plugin_host::BoxFuture;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// `SUBPROCESS_CONTROL_FD`: the child's end of the control channel.
pub const CONTROL_FD: i32 = 7;
/// `SUBPROCESS_CONTROL_ENV`: set to `pipe` in a child that has the channel.
pub const CONTROL_ENV: &str = "DSH_SUBPROCESS_CONTROL";

/// A spawn whose output streams belong to the caller (`SubprocessSpawnSpec`
/// with `stdout`/`stderr: 'pipe'` and an optional `control: 'pipe'`).
#[derive(Clone, Debug)]
pub struct PipedSpawnSpec {
    pub argv: Vec<String>,
    pub cwd: String,
    /// `'ignore'` or `{ data }` (written, then closed).
    pub stdin: StdinMode,
    /// `control: 'pipe'`.
    pub control: bool,
    pub grace_ms: f64,
    pub signal: Option<AbortSignal>,
    /// Explicit entries merged onto the scrubbed parent base; `None` removes
    /// an ambient entry (`env` with `undefined`).
    pub env: Vec<(String, Option<String>)>,
}

/// A live piped subprocess (`SubprocessHandle` with piped streams).
pub struct PipedHandle {
    pub pid: i32,
    #[cfg(unix)]
    pub stdout: Option<tokio::net::unix::pipe::Receiver>,
    #[cfg(unix)]
    pub stderr: Option<tokio::net::unix::pipe::Receiver>,
    /// The caller's end of the control channel, when requested.
    #[cfg(unix)]
    pub control: Option<tokio::net::UnixStream>,
    done: watch::Receiver<Option<Outcome>>,
    terminate: Arc<dyn Fn() + Send + Sync>,
    /// Set (under its lock) just before the child is reaped.
    reaped: Arc<std::sync::Mutex<bool>>,
}

/// Kills a piped child's group only while the child is not reaped: its pid,
/// and so its group id, cannot be reused before then.
#[derive(Clone)]
pub struct GroupKiller {
    pid: i32,
    reaped: Arc<std::sync::Mutex<bool>>,
}

impl GroupKiller {
    /// SIGKILL the group unless the child was already reaped.
    pub fn kill_unreaped(&self) {
        let reaped = self.reaped.lock().unwrap();
        if !*reaped {
            kill_group(self.pid, Kill::Kill);
        }
    }
}

impl PipedHandle {
    /// A killer that stays valid after the handle is gone.
    pub fn group_killer(&self) -> GroupKiller {
        GroupKiller { pid: self.pid, reaped: self.reaped.clone() }
    }

    /// Resolves with the exit facts of the spawned command.
    pub async fn done(&self) -> Outcome {
        exited(&mut self.done.clone()).await
    }

    /// The exit observer (`None` until the command exits).
    pub fn exit(&self) -> watch::Receiver<Option<Outcome>> {
        self.done.clone()
    }

    /// Begin the termination ladder; idempotent, a no-op once the group is gone.
    pub fn terminate(&self) {
        (self.terminate)()
    }
}

/// `validateSubprocessSpec` for a piped spawn.
pub fn validate_piped(spec: &PipedSpawnSpec) -> Result<(), ErrorValue> {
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

/// The environment of a piped child (`controlEnvironment`): [`child_env`]
/// plus the control marker; a caller-supplied marker is refused.
pub fn piped_env(spec: &PipedSpawnSpec) -> Result<Vec<(String, String)>, ErrorValue> {
    let mut env = child_env(&spec.env, cfg!(windows));
    if env.iter().any(|(key, _)| key.to_uppercase() == CONTROL_ENV) {
        return Err(ErrorValue::error(format!("{CONTROL_ENV} is reserved for subprocess control-channel setup")));
    }
    if spec.control {
        env.push((CONTROL_ENV.into(), "pipe".into()));
    }
    Ok(env)
}

/// Spawn a piped child with the local provider. `fork`/`exec` runs on the
/// blocking pool (plain data in and out); the pipes and socket are adopted
/// by the runtime afterwards.
#[cfg(unix)]
pub fn spawn_piped_local(spec: PipedSpawnSpec) -> BoxFuture<'static, Result<PipedHandle, ErrorValue>> {
    Box::pin(async move {
        validate_piped(&spec)?;
        let env = piped_env(&spec)?;
        // The launch owns its child even when the caller stops waiting: an
        // unclaimed handle kills its group (the exit observer reaps it).
        let (claim, claimed) = tokio::sync::oneshot::channel();
        tokio::spawn(async move {
            if let Err(Ok(unclaimed)) = claim.send(start(spec, env).await) {
                kill_group(unclaimed.pid, Kill::Kill);
            }
        });
        claimed.await.unwrap_or_else(|_| Err(ErrorValue::error("subprocess launch ended without a result")))
    })
}

#[cfg(unix)]
async fn start(spec: PipedSpawnSpec, env: Vec<(String, String)>) -> Result<PipedHandle, ErrorValue> {
    use std::os::fd::OwnedFd;
    {
        let grace_ms = spec.grace_ms;
        let signal = spec.signal.clone();
        let data = match &spec.stdin {
            StdinMode::Data(data) => Some(data.clone()),
            StdinMode::Ignore => None,
        };
        let control_requested = spec.control;
        let launched = crate::offthread::blocking(move || launch(&spec, env)).await?;
        let Launched { mut child, stdin, stdout, stderr, control } = launched;
        let pid = child.id() as i32;
        let pipe = |fd: Option<OwnedFd>| fd.and_then(|fd| tokio::net::unix::pipe::Receiver::from_owned_fd(fd).ok());
        let stdout = pipe(stdout);
        let stderr = pipe(stderr);
        let control = control
            .and_then(|host| host.set_nonblocking(true).ok().map(|()| host))
            .and_then(|host| tokio::net::UnixStream::from_std(host).ok());
        // A requested stream that cannot be adopted fails the spawn.
        if stdout.is_none() || stderr.is_none() || (control_requested && control.is_none()) {
            kill_group(pid, Kill::Kill);
            let _ = crate::offthread::blocking(move || child.wait()).await;
            return Err(ErrorValue::error("subprocess stream adoption failed"));
        }
        if let (Some(data), Some(stdin)) = (data, stdin) {
            tokio::spawn(crate::offthread::blocking(move || {
                use std::io::Write;
                let mut stdin = std::fs::File::from(stdin);
                let _ = stdin.write_all(data.as_bytes());
            }));
        }
        let (exited_tx, done) = watch::channel(None);
        let reaped = Arc::new(std::sync::Mutex::new(false));
        let reaper = reaped.clone();
        tokio::spawn(async move {
            let status = crate::offthread::blocking(move || {
                // Wait for the exit without reaping, then reap under the
                // lock a [`GroupKiller`] checks: no kill can reach a reused id.
                wait_unreaped(pid);
                let mut reaped = reaper.lock().unwrap();
                *reaped = true;
                child.wait()
            })
            .await;
            let outcome = match status {
                Ok(status) => outcome_of(status),
                Err(_) => Outcome { exit_code: None, signal: None },
            };
            let _ = exited_tx.send(Some(outcome));
        });
        let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ladder_exit = done.clone();
        let terminate: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            if started.swap(true, std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            let mut exit = ladder_exit.clone();
            tokio::spawn(async move { terminate_group(pid, &mut exit, grace_ms).await });
        });
        if let Some(signal) = signal {
            let on_abort = terminate.clone();
            let mut exit = done.clone();
            tokio::spawn(async move {
                tokio::select! {
                    _ = signal.wait() => on_abort(),
                    _ = exit.wait_for(Option::is_some) => {}
                }
            });
        }
        Ok(PipedHandle { pid, stdout, stderr, control, done, terminate, reaped })
    }
}

/// Block until `pid` has exited, leaving it unreaped (`waitid` with
/// `WNOWAIT`); returns early on any error other than an interruption.
#[cfg(unix)]
fn wait_unreaped(pid: i32) {
    loop {
        // SAFETY: a zeroed siginfo_t is a valid out-parameter for waitid.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let result = unsafe { libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, libc::WEXITED | libc::WNOWAIT) };
        if result == 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return;
        }
    }
}

#[cfg(not(unix))]
pub fn spawn_piped_local(spec: PipedSpawnSpec) -> BoxFuture<'static, Result<PipedHandle, ErrorValue>> {
    let _ = spec;
    Box::pin(async {
        Err(ErrorValue::coded(
            "SubprocessError",
            "piped subprocess streams need a Unix host in this build",
            "SUBPROCESS_UNSUPPORTED",
        ))
    })
}

#[cfg(unix)]
struct Launched {
    child: std::process::Child,
    stdin: Option<std::os::fd::OwnedFd>,
    stdout: Option<std::os::fd::OwnedFd>,
    stderr: Option<std::os::fd::OwnedFd>,
    control: Option<std::os::unix::net::UnixStream>,
}

#[cfg(unix)]
fn launch(spec: &PipedSpawnSpec, env: Vec<(String, String)>) -> Result<Launched, ErrorValue> {
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    let program = &spec.argv[0];
    let fail = |error: std::io::Error| super::subprocess::spawn_error(program, &error);
    let pair = if spec.control {
        Some(std::os::unix::net::UnixStream::pair().map_err(fail)?)
    } else {
        None
    };
    let child_fd = pair.as_ref().map(|(_, child_end)| child_end.as_raw_fd());
    let mut command = Command::new(program);
    command
        .args(&spec.argv[1..])
        .current_dir(&spec.cwd)
        .env_clear()
        .envs(env)
        .stdin(match spec.stdin {
            StdinMode::Ignore => Stdio::null(),
            StdinMode::Data(_) => Stdio::piped(),
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: only async-signal-safe calls (setsid, dup2, fcntl) run between fork and exec.
    unsafe {
        command.pre_exec(move || {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            match child_fd {
                None => {}
                Some(fd) if fd == CONTROL_FD => {
                    let flags = libc::fcntl(CONTROL_FD, libc::F_GETFD);
                    if flags == -1 || libc::fcntl(CONTROL_FD, libc::F_SETFD, flags & !libc::FD_CLOEXEC) == -1 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                Some(fd) => {
                    if libc::dup2(fd, CONTROL_FD) == -1 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
            }
            Ok(())
        });
    }
    let mut child = command.spawn().map_err(fail)?;
    let control = pair.map(|(host, child_end)| {
        drop(child_end);
        host
    });
    Ok(Launched {
        stdin: child.stdin.take().map(OwnedFd::from),
        stdout: child.stdout.take().map(OwnedFd::from),
        stderr: child.stderr.take().map(OwnedFd::from),
        child,
        control,
    })
}

#[cfg(unix)]
fn outcome_of(status: std::process::ExitStatus) -> Outcome {
    use std::os::unix::process::ExitStatusExt;
    match status.signal() {
        Some(signal) => Outcome { exit_code: None, signal: Some(super::subprocess::signal_name(signal)) },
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

/// The termination ladder of a detached group: TERM, then KILL after
/// `grace_ms` if the leader has not exited; stragglers of the group are
/// killed once the leader is gone.
pub async fn terminate_group(pid: i32, exit: &mut watch::Receiver<Option<Outcome>>, grace_ms: f64) {
    if exit.borrow().is_some() {
        kill_group(pid, Kill::Kill);
        return;
    }
    kill_group(pid, Kill::Term);
    let grace = Duration::from_millis(grace_ms as u64);
    if tokio::time::timeout(grace, exited(exit)).await.is_err() {
        kill_group(pid, Kill::Kill);
        exited(exit).await;
    } else {
        kill_group(pid, Kill::Kill);
    }
}

enum Kill {
    Term,
    Kill,
}

fn kill_group(pid: i32, signal: Kill) {
    #[cfg(unix)]
    unsafe {
        let number = match signal {
            Kill::Term => libc::SIGTERM,
            Kill::Kill => libc::SIGKILL,
        };
        libc::kill(-pid, number);
    }
    #[cfg(not(unix))]
    let _ = (pid, signal);
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::plugins::shell::signal::{AbortController, AbortReason};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn spec(script: &str, control: bool) -> PipedSpawnSpec {
        PipedSpawnSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), script.into()],
            cwd: "/".into(),
            stdin: StdinMode::Ignore,
            control,
            grace_ms: 200.0,
            signal: None,
            env: vec![("PIPED_PROBE".into(), Some("seen".into())), ("HOME".into(), None)],
        }
    }

    async fn read_all(receiver: Option<tokio::net::unix::pipe::Receiver>) -> String {
        let mut text = String::new();
        receiver.unwrap().read_to_string(&mut text).await.unwrap();
        text
    }

    /// Streams arrive as the child writes them; the environment merges the
    /// explicit entries (a tombstone removes an ambient entry) and the
    /// control marker appears only with the channel.
    #[tokio::test]
    async fn streams_output_and_the_environment() {
        let handle = spawn_piped_local(spec(
            "echo \"out:$PIPED_PROBE:${HOME-unset}:${DSH_SUBPROCESS_CONTROL-none}\"; echo err >&2; exit 3",
            false,
        ))
        .await
        .unwrap();
        assert!(handle.control.is_none());
        let mut handle = handle;
        let (stdout, stderr) = (handle.stdout.take(), handle.stderr.take());
        assert_eq!(read_all(stdout).await, "out:seen:unset:none\n");
        assert_eq!(read_all(stderr).await, "err\n");
        assert_eq!(handle.done().await, Outcome { exit_code: Some(3), signal: None });
        let mut data = spec("cat", false);
        data.stdin = StdinMode::Data("piped input".into());
        let mut handle = spawn_piped_local(data).await.unwrap();
        assert_eq!(read_all(handle.stdout.take()).await, "piped input");
    }

    /// `control: 'pipe'`: a duplex byte channel at the child's fd 7,
    /// announced by `DSH_SUBPROCESS_CONTROL=pipe`.
    #[tokio::test]
    async fn the_control_channel_is_a_duplex_at_fd_7() {
        let mut handle = spawn_piped_local(spec(
            "echo \"$DSH_SUBPROCESS_CONTROL\"; read line <&7; echo \"got:$line\" >&7",
            true,
        ))
        .await
        .unwrap();
        let mut control = handle.control.take().expect("control channel");
        control.write_all(b"ping\n").await.unwrap();
        let mut reply = String::new();
        control.read_to_string(&mut reply).await.unwrap();
        assert_eq!(reply, "got:ping\n");
        assert_eq!(read_all(handle.stdout.take()).await, "pipe\n");
        assert_eq!(handle.done().await.exit_code, Some(0));
    }

    /// A caller that stops waiting for the spawn leaves no running child.
    #[tokio::test]
    async fn an_abandoned_spawn_kills_its_child() {
        let marker = std::env::temp_dir().join(format!("piped-abandoned-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker);
        let script = format!("sleep 1; touch '{}'", marker.display());
        let pending = spawn_piped_local(spec(&script, false));
        drop(pending);
        // The launch task still runs; give it the chance to spawn and kill.
        let started = tokio::time::Instant::now();
        let abandoned = tokio::spawn(spawn_piped_local(spec(&script, false)));
        tokio::task::yield_now().await;
        abandoned.abort();
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(started.elapsed() >= Duration::from_millis(1500));
        assert!(!marker.exists(), "an abandoned child ran to completion");
    }

    /// The abort signal and `terminate()` run the TERM -> KILL ladder on the
    /// group; a pre-aborted spec and an empty argv are refused before spawn.
    #[tokio::test]
    async fn abort_and_terminate_end_the_group() {
        let controller = AbortController::new();
        let mut aborted = spec("sleep 30", false);
        aborted.signal = Some(controller.signal());
        let handle = spawn_piped_local(aborted).await.unwrap();
        controller.abort(AbortReason::Other("stop".into()));
        assert_eq!(handle.done().await.signal.as_deref(), Some("SIGTERM"));
        let stubborn = spawn_piped_local(spec("trap '' TERM; sleep 30", false)).await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        stubborn.terminate();
        stubborn.terminate();
        assert_eq!(stubborn.done().await.signal.as_deref(), Some("SIGKILL"));
        let mut early = spec("true", false);
        early.signal = Some(controller.signal());
        assert_eq!(spawn_piped_local(early).await.err().unwrap().message, "aborted before spawn: stop");
        let mut empty = spec("true", false);
        empty.argv = vec![String::new()];
        assert_eq!(spawn_piped_local(empty).await.err().unwrap().code.as_deref(), Some("SUBPROCESS_INVALID_ARGV"));
        let mut reserved = spec("true", false);
        reserved.env.push(("dsh_subprocess_control".into(), Some("x".into())));
        assert_eq!(
            spawn_piped_local(reserved).await.err().unwrap().message,
            "DSH_SUBPROCESS_CONTROL is reserved for subprocess control-channel setup"
        );
        let missing = PipedSpawnSpec { argv: vec!["/nonexistent/program".into()], ..spec("", false) };
        let error = spawn_piped_local(missing).await.err().unwrap();
        assert_eq!(error.message, "spawn /nonexistent/program ENOENT");
    }
}
