//! Drain both pipes while tracking the direct exit and the owned process range.
use super::{forward_env, SearchLimits};
use crate::office_preview::CancelCheck;
use std::{
    collections::VecDeque,
    ffi::OsString,
    io::{self, Read},
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
#[path = "search_windows.rs"]
mod platform;
#[cfg(unix)]
mod platform {
    use super::*;
    use std::{
        io::{PipeReader, PipeWriter},
        os::unix::process::{CommandExt, ExitStatusExt},
        process::{Child, Command, Stdio},
    };
    pub struct Target {
        child: Child,
        group: i32,
        released: bool,
    }
    impl Target {
        pub fn launch(
            exe: &Path,
            cwd: &Path,
            args: &[OsString],
        ) -> io::Result<(Self, PipeReader, PipeReader)> {
            let (out, writer): (PipeReader, PipeWriter) = io::pipe()?;
            let (err, diagnostic) = io::pipe()?;
            let child = Command::new(exe)
                .args(args)
                .current_dir(cwd)
                .env_clear()
                .envs(std::env::vars_os().filter(|(key, _)| forward_env(key)))
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(writer)
                .stderr(diagnostic)
                .spawn()?;
            Ok((
                Self {
                    group: child.id() as i32,
                    child,
                    released: false,
                },
                out,
                err,
            ))
        }
        pub fn terminate(&self, force: bool) -> io::Result<()> {
            if unsafe {
                libc::kill(
                    -self.group,
                    if force { libc::SIGKILL } else { libc::SIGTERM },
                )
            } < 0
            {
                let e = io::Error::last_os_error();
                if e.raw_os_error() != Some(libc::ESRCH) {
                    return Err(e);
                }
            }
            Ok(())
        }
        pub fn outcome(&mut self) -> io::Result<Option<(Option<i64>, Option<&'static str>)>> {
            let Some(exit) = self.child.try_wait()? else {
                return Ok(None);
            };
            // A descendant may have inherited neither pipe yet still belong
            // to the process group that this invocation owns.
            if unsafe { libc::kill(-self.group, 0) } == 0 {
                return Ok(None);
            }
            let e = io::Error::last_os_error();
            if e.raw_os_error() != Some(libc::ESRCH) {
                return Err(e);
            }
            self.released = true;
            let signal = exit.signal().map(|s| match s {
                libc::SIGTERM => "SIGTERM",
                libc::SIGKILL => "SIGKILL",
                libc::SIGINT => "SIGINT",
                libc::SIGPIPE => "SIGPIPE",
                libc::SIGSEGV => "SIGSEGV",
                libc::SIGABRT => "SIGABRT",
                libc::SIGHUP => "SIGHUP",
                _ => "unknown",
            });
            Ok(Some((exit.code().map(i64::from), signal)))
        }
    }
    impl Drop for Target {
        fn drop(&mut self) {
            if !self.released {
                let _ = self.terminate(true);
                let _ = self.child.wait();
            }
        }
    }
}

pub(super) struct Run {
    pub code: Option<i64>,
    pub signal: Option<&'static str>,
    pub stopped: bool,
    pub stderr: Vec<u8>,
}

enum Event {
    Bytes(Vec<u8>),
    End,
    Stderr(Vec<u8>),
    Failed(io::Error),
}

fn read_stdout(mut reader: impl Read, tx: mpsc::SyncSender<Event>) {
    let mut block = [0; 8192];
    loop {
        match reader.read(&mut block) {
            Ok(0) => {
                let _ = tx.send(Event::End);
                break;
            }
            Ok(n) => {
                if tx.send(Event::Bytes(block[..n].to_vec())).is_err() {
                    break;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                let _ = tx.send(Event::Failed(e));
                break;
            }
        }
    }
}

fn read_tail(mut reader: impl Read, cap: usize) -> io::Result<Vec<u8>> {
    let mut tail = VecDeque::new();
    let mut block = [0; 8192];
    loop {
        let n = match reader.read(&mut block) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let chunk = &block[n.saturating_sub(cap)..n];
        let keep = cap - chunk.len();
        tail.drain(..tail.len().saturating_sub(keep));
        tail.extend(chunk);
    }
    Ok(tail.into())
}

pub(super) fn run(
    exe: &Path,
    cwd: &Path,
    args: &[OsString],
    limits: &SearchLimits,
    deadline: Instant,
    cancelled: &CancelCheck<'_>,
    mut accept: impl FnMut(&[u8]) -> bool,
) -> io::Result<Run> {
    if !exe.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "packaged ripgrep requires an absolute executable path",
        ));
    }
    if cancelled() || Instant::now() >= deadline {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let (target, stdout, stderr) = platform::Target::launch(exe, cwd, args)?;
    thread::scope(|scope| {
        let mut target = target;
        let (tx, rx) = mpsc::sync_channel(4);
        let output_tx = tx.clone();
        thread::Builder::new()
            .name("rg-stdout".into())
            .spawn_scoped(scope, move || read_stdout(stdout, output_tx))?;
        let cap = limits.stderr_max_bytes as usize;
        thread::Builder::new()
            .name("rg-stderr".into())
            .spawn_scoped(scope, move || {
                let _ = tx.send(match read_tail(stderr, cap) {
                    Ok(data) => Event::Stderr(data),
                    Err(e) => Event::Failed(e),
                });
            })?;
        let grace = Duration::from_millis(limits.grace_ms as u64);
        let mut terminating = None;
        let mut forced = false;
        let mut stopped = false;
        let mut stdout_done = false;
        let mut stderr = None;
        let mut pending = Vec::new();
        let mut outcome = None;
        loop {
            let now = Instant::now();
            let abort = cancelled() || now >= deadline;
            if outcome.is_none() {
                outcome = target.outcome()?;
            }
            if outcome.is_none() && (abort || stopped) && terminating.is_none() {
                target.terminate(false)?;
                terminating = Some(now);
            }
            if outcome.is_none()
                && !forced
                && terminating.is_some_and(|at| now.duration_since(at) >= grace)
            {
                target.terminate(true)?;
                forced = true;
            }
            if stdout_done && stderr.is_some() {
                if let Some((code, signal)) = outcome {
                    return Ok(Run {
                        code,
                        signal,
                        stopped,
                        stderr: stderr.take().unwrap(),
                    });
                }
            }
            let wait = if now >= deadline {
                Duration::from_millis(5)
            } else {
                Duration::from_millis(10).min(deadline - now)
            };
            match rx.recv_timeout(wait) {
                Ok(Event::Bytes(chunk)) if !stopped && !abort => {
                    let mut rest = chunk.as_slice();
                    while let Some(i) = rest.iter().position(|b| *b == 0) {
                        pending.extend_from_slice(&rest[..i]);
                        if !accept(&pending) {
                            stopped = true;
                            pending.clear();
                            break;
                        }
                        pending.clear();
                        rest = &rest[i + 1..];
                    }
                    if !stopped {
                        pending.extend_from_slice(rest);
                    }
                }
                Ok(Event::Bytes(_)) => {}
                Ok(Event::End) => {
                    if !stopped && !abort && !pending.is_empty() && !accept(&pending) {
                        stopped = true;
                    }
                    stdout_done = true;
                }
                Ok(Event::Stderr(tail)) => stderr = Some(tail),
                Ok(Event::Failed(e)) => return Err(e),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) if stdout_done && stderr.is_some() => {
                    thread::sleep(wait)
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "ripgrep pipe reader stopped",
                    ))
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_stderr_is_the_exact_last_byte_window() {
        let input = (0..9000).map(|i| (i % 251) as u8).collect::<Vec<_>>();
        for cap in [1, 16, 8192, 8500, 10000] {
            assert_eq!(
                read_tail(input.as_slice(), cap).unwrap(),
                input[input.len().saturating_sub(cap)..]
            );
        }
    }
}
