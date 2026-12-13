//! The child processes the manager runs (pnpm, git), as execa runs them:
//! captured or ignored stdio, a deadline (`timeout`), a silence bound, a
//! cancel signal, and a terminated process group. Blocking reads and the
//! wait run through `offthread::blocking`; chunks come back over a channel
//! to the awaiting task on the runtime thread, which alone calls `on_chunk`.
use crate::plugin_host::registries::Signal;
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

/// Which pipe a chunk came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

impl Stream {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
        }
    }
}

/// One process to start. The environment is complete (`extendEnv: false`).
pub struct Spawn {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: std::path::PathBuf,
    pub env: Vec<(String, String)>,
    /// Capture stdout and stderr (`pipe`); otherwise both are ignored.
    pub capture: bool,
    /// Lead a new process group, terminated as a unit (`killDescendants`).
    pub group: bool,
}

/// How a run is bounded.
#[derive(Default)]
pub struct Bounds {
    pub timeout: Option<Duration>,
    pub idle: Option<Duration>,
    pub signal: Option<Signal>,
    /// Kill with SIGKILL at once instead of SIGTERM, then SIGKILL after 5 s.
    pub kill_hard: bool,
    /// How long pipes may keep draining after the process exited; `None` waits for them.
    pub drain: Option<Duration>,
}

/// How a run ended.
#[derive(Debug, Default)]
pub struct Outcome {
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub timed_out: bool,
    pub stalled: bool,
    pub cancelled: bool,
    /// The pipes were still open when the drain bound elapsed.
    pub cut: bool,
    /// The spawn failure (`ENOENT` for a missing program).
    pub spawn_error: Option<String>,
    pub spawn_code: Option<&'static str>,
    /// The deadline a timed-out run outlived.
    pub timeout_ms: u128,
    /// The first failure reading the pipes, consuming a chunk or recording
    /// the run (`failure` of runProfilePnpm); the run was terminated for it.
    pub failure: Option<String>,
}

impl Outcome {
    /// execa's `failed`.
    pub fn failed(&self) -> bool {
        self.exit_code != Some(0) || self.timed_out || self.cancelled || self.spawn_error.is_some()
    }
    /// execa's `shortMessage` for a failed run of `command`.
    pub fn short_message(&self, command: &str, file: &str) -> String {
        if let Some(code) = self.spawn_code {
            return format!("Command failed with {code}: {command}\nspawn {file} {code}");
        }
        if let Some(error) = &self.spawn_error {
            return format!("Command failed: {command}\n{error}");
        }
        if self.timed_out {
            return format!("Command timed out after {} milliseconds: {command}", self.timeout_ms);
        }
        if self.cancelled {
            return format!("Command was canceled: {command}");
        }
        if let Some(signal) = self.signal {
            return format!("Command was killed with {}: {command}", signal_name(signal));
        }
        format!("Command failed with exit code {}: {command}", self.exit_code.unwrap_or(1))
    }
}

fn signal_name(signal: i32) -> String {
    #[cfg(unix)]
    {
        match signal {
            libc::SIGTERM => "SIGTERM (Termination)".into(),
            libc::SIGKILL => "SIGKILL (Forced termination)".into(),
            libc::SIGINT => "SIGINT (User interruption with CTRL-C)".into(),
            other => format!("signal {other}"),
        }
    }
    #[cfg(not(unix))]
    {
        format!("signal {signal}")
    }
}

/// Send `signal` to a process, or to its group when it leads one.
pub fn kill(pid: u32, group: bool, hard: bool) {
    #[cfg(unix)]
    {
        let Ok(pid) = libc::pid_t::try_from(pid) else { return };
        let target = if group { -pid } else { pid };
        // SAFETY: plain signal delivery to a process this module started.
        unsafe {
            libc::kill(target, if hard { libc::SIGKILL } else { libc::SIGTERM });
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (pid, group, hard);
    }
}

fn spawn_code(error: &std::io::Error) -> Option<&'static str> {
    match error.kind() {
        std::io::ErrorKind::NotFound => Some("ENOENT"),
        std::io::ErrorKind::PermissionDenied => Some("EACCES"),
        _ => None,
    }
}

async fn fired(signal: &mut Option<Signal>) {
    match signal {
        Some(signal) => {
            if signal.wait_for(|aborted| *aborted).await.is_err() {
                std::future::pending::<()>().await;
            }
        }
        None => std::future::pending().await,
    }
}

async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

/// Run one process to its end, calling `on_chunk` for each captured chunk
/// and `on_spawn` with its pid once it started.
pub async fn run(
    spawn: Spawn,
    mut bounds: Bounds,
    mut on_chunk: impl FnMut(Stream, &[u8]) -> Result<(), String>,
    on_spawn: impl FnOnce(u32) -> Result<(), String>,
) -> Outcome {
    let mut outcome = Outcome::default();
    if bounds.signal.as_ref().is_some_and(|signal| *signal.borrow()) {
        outcome.cancelled = true;
        return outcome;
    }
    let mut command = Command::new(&spawn.program);
    command.args(&spawn.args).current_dir(&spawn.cwd).env_clear().envs(spawn.env.iter().map(|(k, v)| (k, v)));
    command.stdin(Stdio::null());
    let pipe = || if spawn.capture { Stdio::piped() } else { Stdio::null() };
    command.stdout(pipe()).stderr(pipe());
    #[cfg(unix)]
    if spawn.group {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            outcome.spawn_code = spawn_code(&error);
            outcome.spawn_error = Some(error.to_string());
            return outcome;
        }
    };
    let pid = child.id();
    outcome.pid = Some(pid);
    let mut killed_at: Option<Instant> = None;
    if let Err(error) = on_spawn(pid) {
        outcome.failure = Some(error);
        kill(pid, spawn.group, bounds.kill_hard);
        killed_at = Some(Instant::now());
    }
    let (tx, mut rx) = mpsc::unbounded_channel::<Result<(Stream, Vec<u8>), String>>();
    let mut pumps = Vec::new();
    for (stream, pipe) in [
        (Stream::Stdout, child.stdout.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>)),
        (Stream::Stderr, child.stderr.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>)),
    ] {
        let Some(mut pipe) = pipe else { continue };
        let tx = tx.clone();
        pumps.push(tokio::spawn(crate::offthread::blocking(move || {
            let mut buffer = vec![0u8; 65536];
            loop {
                match pipe.read(&mut buffer) {
                    Ok(0) => break,
                    Err(error) => {
                        let _ = tx.send(Err(error.to_string()));
                        break;
                    }
                    Ok(n) => {
                        if tx.send(Ok((stream, buffer[..n].to_vec()))).is_err() {
                            break;
                        }
                    }
                }
            }
        })));
    }
    drop(tx);
    let (status_tx, mut status_rx) = watch::channel(None::<std::io::Result<std::process::ExitStatus>>);
    tokio::spawn(crate::offthread::blocking(move || {
        let status = child.wait();
        let _ = status_tx.send(Some(status));
    }));
    let started = Instant::now();
    let deadline = bounds.timeout.map(|timeout| started + timeout);
    let mut idle_deadline = bounds.idle.map(|idle| started + idle);
    let mut pipes_open = spawn.capture;
    // A failed reading or consumer ends the run: the tree is terminated.
    let mut record = |outcome: &mut Outcome, killed_at: &mut Option<Instant>, chunk: Result<(Stream, Vec<u8>), String>| {
        let failed = match chunk {
            Err(error) => Err(error),
            Ok((stream, bytes)) => {
                let consumed = on_chunk(stream, &bytes);
                match stream {
                    Stream::Stdout => outcome.stdout.extend_from_slice(&bytes),
                    Stream::Stderr => outcome.stderr.extend_from_slice(&bytes),
                }
                consumed
            }
        };
        if let Err(error) = failed {
            if outcome.failure.is_none() {
                outcome.failure = Some(error);
            }
            if killed_at.is_none() {
                kill(pid, spawn.group, false);
                *killed_at = Some(Instant::now());
            }
        }
    };
    let status = loop {
        let escalate = killed_at.filter(|_| !bounds.kill_hard).map(|at| at + Duration::from_secs(5));
        tokio::select! {
            biased;
            changed = status_rx.changed() => {
                if changed.is_err() { break None; }
                if let Some(status) = status_rx.borrow_and_update().as_ref() {
                    break status.as_ref().ok().copied();
                }
            }
            chunk = rx.recv(), if pipes_open => match chunk {
                Some(chunk) => {
                    if let Some(idle) = bounds.idle { if killed_at.is_none() { idle_deadline = Some(Instant::now() + idle); } }
                    record(&mut outcome, &mut killed_at, chunk);
                }
                None => pipes_open = false,
            },
            _ = until(deadline), if killed_at.is_none() && deadline.is_some() => {
                outcome.timed_out = true;
                outcome.timeout_ms = bounds.timeout.map_or(0, |t| t.as_millis());
                kill(pid, spawn.group, bounds.kill_hard);
                killed_at = Some(Instant::now());
            }
            _ = until(idle_deadline), if killed_at.is_none() && idle_deadline.is_some() && spawn.capture => {
                outcome.stalled = true;
                kill(pid, spawn.group, bounds.kill_hard);
                killed_at = Some(Instant::now());
            }
            _ = fired(&mut bounds.signal), if killed_at.is_none() => {
                outcome.cancelled = true;
                kill(pid, spawn.group, bounds.kill_hard);
                killed_at = Some(Instant::now());
            }
            _ = until(escalate), if escalate.is_some() => {
                kill(pid, spawn.group, true);
                killed_at = Some(Instant::now() - Duration::from_secs(3600));
                bounds.kill_hard = true;
            }
        }
    };
    if let Some(status) = status {
        outcome.exit_code = status.code();
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            outcome.signal = status.signal();
        }
    }
    // A terminated tree whose leader exited first keeps its SIGKILL timer: a
    // descendant that survived SIGTERM is killed 5 s after it, as execa's
    // `forceKillAfterDelay` does while the run's pipes are still held.
    if let (Some(at), false, true) = (killed_at, bounds.kill_hard, spawn.group) {
        let escalate = at + Duration::from_secs(5);
        tokio::spawn(async move {
            tokio::time::sleep_until(escalate).await;
            let tree = super::run_tree::RunTree { pid: Some(i64::from(pid)), grouped: true };
            if super::run_tree::tree_alive(tree, &mut Default::default()) {
                kill(pid, true, true);
            }
        });
    }
    // The tail drains after exit, under the bound when one is given.
    if pipes_open {
        let drain_deadline = bounds.drain.map(|drain| Instant::now() + drain);
        loop {
            tokio::select! {
                chunk = rx.recv() => match chunk {
                    Some(chunk) => record(&mut outcome, &mut killed_at, chunk),
                    None => break,
                },
                _ = until(drain_deadline), if drain_deadline.is_some() => {
                    outcome.cut = true;
                    break;
                }
            }
        }
    }
    outcome
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn sh(script: &str) -> Spawn {
        Spawn {
            program: "/bin/sh".into(),
            args: vec!["-c".into(), script.into()],
            cwd: std::env::temp_dir(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            capture: true,
            group: true,
        }
    }

    #[tokio::test]
    async fn captures_streams_and_exit_codes() {
        let mut chunks = Vec::new();
        let outcome = run(sh("echo out; echo err >&2; exit 3"), Bounds::default(), |s, b| { chunks.push((s, b.to_vec())); Ok(()) }, |_| Ok(())).await;
        assert_eq!(outcome.exit_code, Some(3));
        assert_eq!(outcome.stdout, b"out\n");
        assert_eq!(outcome.stderr, b"err\n");
        assert!(!chunks.is_empty());
        assert!(outcome.failed());
    }

    #[tokio::test]
    async fn bounds_a_silent_or_slow_run_and_cancels() {
        let idle = run(sh("sleep 30"), Bounds { idle: Some(Duration::from_millis(100)), ..Default::default() }, |_, _| Ok(()), |_| Ok(())).await;
        assert!(idle.stalled && !idle.timed_out);
        let slow = run(sh("sleep 30"), Bounds { timeout: Some(Duration::from_millis(100)), kill_hard: true, ..Default::default() }, |_, _| Ok(()), |_| Ok(())).await;
        assert!(slow.timed_out);
        let (tx, rx) = watch::channel(false);
        let task = tokio::spawn(run(sh("sleep 30"), Bounds { signal: Some(rx), ..Default::default() }, |_, _| Ok(()), |_| Ok(())));
        tokio::time::sleep(Duration::from_millis(100)).await;
        tx.send(true).unwrap();
        assert!(task.await.unwrap().cancelled);
        let missing = run(Spawn { program: "/nonexistent/pnpm".into(), ..sh("") }, Bounds::default(), |_, _| Ok(()), |_| Ok(())).await;
        assert_eq!(missing.spawn_code, Some("ENOENT"));
    }
}

#[cfg(all(test, unix))]
mod escalation_tests {
    use super::*;

    #[tokio::test]
    async fn kills_a_descendant_that_survives_sigterm_after_the_leader_exited() {
        let spawn = Spawn {
            program: "/bin/sh".into(),
            args: vec!["-c".into(), "(trap '' TERM; sleep 30) & sleep 30".into()],
            cwd: std::env::temp_dir(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            capture: true,
            group: true,
        };
        let outcome = run(
            spawn,
            Bounds { idle: Some(Duration::from_millis(200)), drain: Some(Duration::from_millis(100)), ..Default::default() },
            |_, _| Ok(()),
            |_| Ok(()),
        )
        .await;
        assert!(outcome.stalled);
        let tree = super::super::run_tree::RunTree { pid: outcome.pid.map(i64::from), grouped: true };
        assert!(super::super::run_tree::tree_alive(tree, &mut Default::default()), "the TERM-proof descendant is still running");
        tokio::time::sleep(Duration::from_millis(5500)).await;
        assert!(!super::super::run_tree::tree_alive(tree, &mut Default::default()), "SIGKILL reached the group 5 s after SIGTERM");
    }

    #[tokio::test]
    async fn a_failing_consumer_ends_the_run() {
        let spawn = Spawn {
            program: "/bin/sh".into(),
            args: vec!["-c".into(), "echo first; sleep 30".into()],
            cwd: std::env::temp_dir(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            capture: true,
            group: true,
        };
        let outcome = run(spawn, Bounds::default(), |_, _| Err("disk full".into()), |_| Ok(())).await;
        assert_eq!(outcome.failure.as_deref(), Some("disk full"));
        assert_ne!(outcome.exit_code, Some(0));
    }
}
