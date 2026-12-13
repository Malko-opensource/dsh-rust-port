//! Desktop lifetime of the auxiliary report. Only a reaped child releases the active slot.
#[path = "operation_report_job_contract.rs"]
mod contract;
#[cfg(windows)]
#[path = "operation_report_job_windows.rs"]
mod windows;
#[path = "operation_report_worker.rs"]
mod worker;

pub(crate) use contract::JOURNAL_DIRECTORY;
use ported_runtime::operation_history::JournalStatus;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub(crate) fn worker_mode() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    (args.next().as_deref() == Some(std::ffi::OsStr::new(worker::SWITCH)) && args.next().is_none())
        .then(|| if worker::run().is_ok() { 0 } else { 1 })
}

#[derive(Default)]
struct Abort {
    at: Mutex<Option<Instant>>,
    changed: Condvar,
}
impl Abort {
    fn request(&self) {
        self.at.lock().unwrap().get_or_insert_with(Instant::now);
        self.changed.notify_all();
    }
    fn time(&self) -> Option<Instant> {
        *self.at.lock().unwrap()
    }
    fn pause(&self, remaining: Duration, already_cancelled: bool) {
        let duration = remaining.min(Duration::from_millis(4));
        if already_cancelled {
            thread::sleep(duration);
        } else {
            let _wait = self
                .changed
                .wait_timeout_while(self.at.lock().unwrap(), duration, |at| at.is_none())
                .unwrap();
        }
    }
}

#[derive(Default)]
struct State {
    active: Option<Arc<Abort>>,
    stop_deadline: Option<Instant>,
    warned: bool,
}

#[derive(Default)]
struct Jobs {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
pub(crate) struct Supervisor(Arc<Jobs>);

impl Supervisor {
    pub(crate) fn planned(&self) -> bool {
        self.0.state.lock().unwrap().stop_deadline.is_none()
    }

    pub(crate) fn start(
        &self,
        report_path: PathBuf,
        directory: PathBuf,
        journal: Option<JournalStatus>,
    ) {
        let mut state = self.0.state.lock().unwrap();
        if state.stop_deadline.is_some() || state.active.is_some() {
            return;
        }
        let signal = Arc::new(Abort::default());
        state.active = Some(signal.clone());
        let jobs = Arc::clone(&self.0);
        let start = Instant::now();
        let launch = thread::Builder::new()
            .name("report-supervisor".into())
            .spawn(move || {
                if let Ok(program) = std::env::current_exe() {
                    let frame = worker::frame(&report_path, &directory, journal);
                    if let Ok(frame) = frame {
                        let _outcome = collect(
                            &program,
                            frame,
                            &signal,
                            start,
                            contract::TIMEOUT_MS as f64,
                            contract::CLEANUP_MS as f64,
                        );
                    }
                }
                jobs.state.lock().unwrap().active = None;
                jobs.changed.notify_all();
            });
        if launch.is_err() {
            state.active = None;
            self.0.changed.notify_all();
        }
    }

    pub(crate) fn resume(&self) {
        let mut state = self.0.state.lock().unwrap();
        state.stop_deadline = None;
        state.warned = false;
    }

    pub(crate) fn stop(&self) {
        let mut state = self.0.state.lock().unwrap();
        let deadline = *state.stop_deadline.get_or_insert_with(|| {
            Instant::now() + Duration::from_millis(contract::SHUTDOWN_WAIT_MS)
        });
        if let Some(signal) = &state.active {
            signal.request();
        }
        let (mut state, _) = self
            .0
            .changed
            .wait_timeout_while(
                state,
                deadline.saturating_duration_since(Instant::now()),
                |state| state.active.is_some(),
            )
            .unwrap();
        if state.active.is_some() && !state.warned {
            state.warned = true;
            eprintln!("{}", contract::SHUTDOWN_WARNING);
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Outcome {
    appended: bool,
    timed_out: bool,
    cancelled: bool,
}

impl Outcome {
    fn exit(mut self, affirmative: bool, success: bool, failed: bool) -> Self {
        self.appended = affirmative && success && !failed && !self.cancelled;
        self
    }
}

struct ChildGuard {
    process: Child,
    // Closing this handle on parent process death terminates the assigned child.
    #[cfg(windows)]
    _job: Option<std::os::windows::io::OwnedHandle>,
    exited: bool,
}

impl ChildGuard {
    fn spawn(mut command: Command) -> io::Result<Self> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
        }
        let process = command.spawn()?;
        #[allow(unused_mut)]
        let mut guard = Self {
            process,
            #[cfg(windows)]
            _job: None,
            exited: false,
        };
        #[cfg(windows)]
        {
            guard._job = Some(windows::attach(&guard.process)?);
        }
        Ok(guard)
    }

    fn terminate_and_reap(
        &mut self,
        terminate: impl FnOnce(&mut Child) -> io::Result<()>,
    ) -> (ExitStatus, bool) {
        let failed = terminate(&mut self.process).is_err();
        (self.reap(), failed)
    }

    fn reap(&mut self) -> ExitStatus {
        // TerminateProcess is asynchronous. Even when it fails, retain ownership
        // and wait for the real process handle to become signalled.
        loop {
            if let Ok(status) = self.process.wait() {
                self.exited = true;
                return status;
            }
            thread::sleep(Duration::from_millis(4));
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if !self.exited {
            drop(self.process.stdin.take());
            let _ = self.process.kill();
            self.reap();
        }
    }
}

fn collect(
    program: &Path,
    frame: Vec<u8>,
    signal: &Abort,
    start: Instant,
    timeout_ms: f64,
    cancellation_grace_ms: f64,
) -> Result<Outcome, &'static str> {
    let safe_integer =
        |n: f64| n.is_finite() && n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0;
    if !safe_integer(timeout_ms)
        || !safe_integer(cancellation_grace_ms)
        || cancellation_grace_ms < 1.0
        || timeout_ms <= cancellation_grace_ms
    {
        return Err(contract::INVALID_DEADLINES);
    }
    let timeout = Duration::from_millis(timeout_ms as u64);
    let grace = Duration::from_millis(cancellation_grace_ms as u64);
    let mut command = Command::new(program);
    command.arg(worker::SWITCH);
    Ok(collect_with(frame, signal, start, timeout, grace, || {
        ChildGuard::spawn(command)
    }))
}

fn collect_with(
    frame: Vec<u8>,
    signal: &Abort,
    start: Instant,
    timeout: Duration,
    grace: Duration,
    launch: impl FnOnce() -> io::Result<ChildGuard>,
) -> Outcome {
    if signal.time().is_some() {
        return Outcome {
            cancelled: true,
            ..Outcome::default()
        };
    }
    let Ok(mut child) = launch() else {
        return Outcome::default();
    };
    let mut input = child.process.stdin.take().expect("piped worker input");
    let mut output = child.process.stdout.take().expect("piped worker output");
    let (cancel_tx, cancel_rx) = mpsc::channel();
    // Keep pipe back-pressure independent of both budget timers.
    let writer =
        thread::Builder::new()
            .name("report-input".into())
            .spawn(move || -> io::Result<()> {
                input.write_all(&frame)?;
                input.flush()?;
                if cancel_rx.recv().is_ok() {
                    input.write_all(&[worker::CANCEL])?;
                    input.flush()?;
                }
                Ok(())
            });
    let Ok(writer) = writer else {
        return Outcome::default();
    };
    let mut failed = false;
    let mut outcome = Outcome::default();
    // Relative durations also admit every positive JS safe millisecond value on
    // targets whose absolute Instant range is smaller.
    let collection_deadline = timeout - grace;
    let mut force_at = None;
    let status = loop {
        let abort = signal.time().map(|at| at.saturating_duration_since(start));
        match child.process.try_wait() {
            Ok(Some(status)) => {
                child.exited = true;
                outcome.cancelled |= abort.is_some();
                break status;
            }
            Ok(None) => (),
            Err(_) => failed = true,
        }
        let now = start.elapsed();
        if force_at.is_none() && (abort.is_some() || now >= collection_deadline) {
            let cancelled_at = abort
                .unwrap_or(collection_deadline)
                .min(collection_deadline);
            outcome.timed_out = abort.is_none_or(|at| at >= collection_deadline);
            outcome.cancelled = true;
            failed |= cancel_tx.send(()).is_err();
            force_at = Some((cancelled_at + grace).min(timeout));
        }
        let next = force_at.unwrap_or(collection_deadline);
        if force_at.is_some() && now >= next {
            let (exit, termination_failed) = child.terminate_and_reap(Child::kill);
            failed |= termination_failed;
            break exit;
        }
        signal.pause(next.saturating_sub(start.elapsed()), force_at.is_some());
    };
    drop(cancel_tx);
    failed |= !matches!(writer.join(), Ok(Ok(())));
    let mut response = Vec::with_capacity(2);
    failed |= output.by_ref().take(2).read_to_end(&mut response).is_err();
    outcome.exit(response == [1], status.success(), failed)
}

#[cfg(test)]
#[path = "operation_report_job_tests.rs"]
pub(crate) mod tests;
